//! Windows implementations: Bluetooth RFCOMM, audio endpoints, the registry and notifications.

use std::sync::mpsc;
use std::time::Duration;

use earmate_core::meeting::{AudioSystem, Ducking, Mic};
use earmate_core::protocol::ProtocolVersion;
use earmate_core::session::Transport;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};
use winreg::RegKey;

use windows::core::{Interface, GUID, HSTRING, PCWSTR};
use windows::Devices::Bluetooth::Rfcomm::RfcommServiceId;
use windows::Devices::Bluetooth::{BluetoothCacheMode, BluetoothConnectionStatus, BluetoothDevice};
use windows::Devices::Enumeration::DeviceInformation;
use windows::Networking::Sockets::StreamSocket;
use windows::Storage::Streams::{DataReader, DataWriter, InputStreamOptions};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eCapture, eCommunications, AudioSessionStateActive, ERole, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    MMDeviceEnumerator, DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATE_DISABLED,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use super::{Link, PairedDevice};

fn io_err(e: windows::core::Error) -> std::io::Error {
    std::io::Error::other(e.message())
}

fn ensure_com() {
    // Safe to call repeatedly; S_FALSE / RPC_E_CHANGED_MODE are fine for our use.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

// ---------- Bluetooth ----------

pub fn paired_devices() -> std::io::Result<Vec<PairedDevice>> {
    let selector = BluetoothDevice::GetDeviceSelectorFromPairingState(true).map_err(io_err)?;
    let infos = DeviceInformation::FindAllAsyncAqsFilter(&selector).map_err(io_err)?.join().map_err(io_err)?;
    let mut out = Vec::new();
    for info in infos {
        let id = info.Id().map_err(io_err)?.to_string_lossy();
        let name = info.Name().map_err(io_err)?.to_string_lossy();
        let connected = BluetoothDevice::FromIdAsync(&HSTRING::from(&id))
            .and_then(|op| op.join())
            .and_then(|d| d.ConnectionStatus())
            .map(|s| s == BluetoothConnectionStatus::Connected)
            .unwrap_or(false);
        out.push(PairedDevice { id, name, connected });
    }
    Ok(out)
}

pub fn open_device(id: &str) -> std::io::Result<Link> {
    let device = BluetoothDevice::FromIdAsync(&HSTRING::from(id)).map_err(io_err)?.join().map_err(io_err)?;
    for version in [ProtocolVersion::V2, ProtocolVersion::V1] {
        let uuid = GUID::try_from(version.service_uuid()).map_err(|_| std::io::Error::other("bad uuid"))?;
        let service_id = RfcommServiceId::FromUuid(uuid).map_err(io_err)?;
        let result = device
            .GetRfcommServicesForIdWithCacheModeAsync(&service_id, BluetoothCacheMode::Uncached)
            .map_err(io_err)?
            .join()
            .map_err(io_err)?;
        let services = result.Services().map_err(io_err)?;
        if services.Size().map_err(io_err)? == 0 {
            continue;
        }
        let service = services.GetAt(0).map_err(io_err)?;
        let socket = StreamSocket::new().map_err(io_err)?;
        socket
            .ConnectAsync(&service.ConnectionHostName().map_err(io_err)?, &service.ConnectionServiceName().map_err(io_err)?)
            .map_err(io_err)?
            .join()
            .map_err(io_err)?;
        return Ok((Box::new(RfcommTransport::new(socket)?), version));
    }
    Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no Sony control service on this device"))
}

struct RfcommTransport {
    socket: StreamSocket,
    writer: DataWriter,
    rx: mpsc::Receiver<std::io::Result<Vec<u8>>>,
}

impl RfcommTransport {
    fn new(socket: StreamSocket) -> std::io::Result<Self> {
        let writer = DataWriter::CreateDataWriter(&socket.OutputStream().map_err(io_err)?).map_err(io_err)?;
        let reader = DataReader::CreateDataReader(&socket.InputStream().map_err(io_err)?).map_err(io_err)?;
        reader.SetInputStreamOptions(InputStreamOptions::Partial).map_err(io_err)?;
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new().name("rfcomm-reader".into()).spawn(move || loop {
            let n = match reader.LoadAsync(1024).and_then(|op| op.join()) {
                Ok(n) => n as usize,
                Err(e) => {
                    let _ = tx.send(Err(io_err(e)));
                    return;
                }
            };
            if n == 0 {
                let _ = tx.send(Err(disconnected()));
                return;
            }
            let mut buf = vec![0u8; n];
            if let Err(e) = reader.ReadBytes(&mut buf) {
                let _ = tx.send(Err(io_err(e)));
                return;
            }
            if tx.send(Ok(buf)).is_err() {
                return;
            }
        })?;
        Ok(Self { socket, writer, rx })
    }
}

impl Drop for RfcommTransport {
    /// Closing the socket ends the reader thread's pending read and frees the RFCOMM link,
    /// so reconnecting is not blocked by a stale connection.
    fn drop(&mut self) {
        let _ = self.socket.Close();
    }
}

fn disconnected() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "headphones disconnected")
}

impl Transport for RfcommTransport {
    fn send(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.writer.WriteBytes(bytes).map_err(io_err)?;
        self.writer.StoreAsync().map_err(io_err)?.join().map_err(io_err)?;
        Ok(())
    }

    fn recv(&mut self, timeout: Duration) -> std::io::Result<Option<Vec<u8>>> {
        match self.rx.recv_timeout(timeout) {
            Ok(r) => r.map(Some),
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(disconnected()),
        }
    }
}

// ---------- Audio (Meeting Mode) ----------

const AUDIO_KEY: &str = r"Software\Microsoft\Multimedia\Audio";
const DUCKING_VALUE: &str = "UserDuckingPreference";

pub fn audio_system() -> Box<dyn AudioSystem + Send> {
    Box::new(WindowsAudio)
}

struct WindowsAudio;

/// Undocumented but stable since Windows 7: the interface the Sound control panel uses to set
/// default endpoints. Only `SetDefaultEndpoint` is called; earlier slots are placeholders.
#[windows::core::interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: windows::core::IUnknown {
    fn get_mix_format(&self) -> windows::core::HRESULT;
    fn get_device_format(&self) -> windows::core::HRESULT;
    fn reset_device_format(&self) -> windows::core::HRESULT;
    fn set_device_format(&self) -> windows::core::HRESULT;
    fn get_processing_period(&self) -> windows::core::HRESULT;
    fn set_processing_period(&self) -> windows::core::HRESULT;
    fn get_share_mode(&self) -> windows::core::HRESULT;
    fn set_share_mode(&self) -> windows::core::HRESULT;
    fn get_property_value(&self) -> windows::core::HRESULT;
    fn set_property_value(&self) -> windows::core::HRESULT;
    fn set_default_endpoint(&self, device_id: PCWSTR, role: ERole) -> windows::core::HRESULT;
    /// What "Don't allow" / "Disable" in Sound settings calls. `visible` is a Win32 BOOL.
    fn set_endpoint_visibility(&self, device_id: PCWSTR, visible: i32) -> windows::core::HRESULT;
}

fn policy_config() -> std::io::Result<IPolicyConfig> {
    ensure_com();
    unsafe {
        let policy: windows::core::IUnknown = CoCreateInstance(&CLSID_POLICY_CONFIG, None, CLSCTX_ALL).map_err(io_err)?;
        policy.cast().map_err(io_err)
    }
}

fn is_headset_mic(id: &str, name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.contains("hands-free") || lower.contains("headset") || id.contains("BTHHFENUM")
}

/// The Bluetooth headset mics, enabled or not, as (endpoint id, enabled).
fn headset_mics() -> std::io::Result<Vec<(String, bool)>> {
    let e = enumerator()?;
    let mut out = Vec::new();
    unsafe {
        let coll = e.EnumAudioEndpoints(eCapture, DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_DISABLED.0)).map_err(io_err)?;
        for i in 0..coll.GetCount().map_err(io_err)? {
            let dev = coll.Item(i).map_err(io_err)?;
            let id = dev.GetId().map_err(io_err)?;
            let id_s = id.to_string().unwrap_or_default();
            windows::Win32::System::Com::CoTaskMemFree(Some(id.0 as _));
            let store = dev.OpenPropertyStore(STGM_READ).map_err(io_err)?;
            let name = store.GetValue(&PKEY_Device_FriendlyName).map(|v| v.to_string()).unwrap_or_default();
            if is_headset_mic(&id_s, &name) {
                out.push((id_s, dev.GetState().map_err(io_err)? == DEVICE_STATE_ACTIVE));
            }
        }
    }
    Ok(out)
}

/// Whether the headset's own mic is allowed. `None` when there is no headset mic.
/// While it is off, Bluetooth cannot switch to the hands-free call profile, so music stays stereo.
pub fn headset_mic_on() -> Option<bool> {
    let mics = headset_mics().ok()?;
    (!mics.is_empty()).then(|| mics.iter().any(|(_, on)| *on))
}

pub fn set_headset_mic(on: bool) -> std::io::Result<()> {
    let policy = policy_config()?;
    for (id, _) in headset_mics()? {
        let wide = HSTRING::from(id);
        unsafe { policy.set_endpoint_visibility(PCWSTR(wide.as_ptr()), on as i32) }.ok().map_err(io_err)?;
    }
    Ok(())
}

const CLSID_POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

fn enumerator() -> std::io::Result<IMMDeviceEnumerator> {
    ensure_com();
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(io_err)
}

impl AudioSystem for WindowsAudio {
    fn ducking(&self) -> std::io::Result<Ducking> {
        let v = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags(AUDIO_KEY, KEY_READ)
            .ok()
            .and_then(|k| k.get_value::<u32, _>(DUCKING_VALUE).ok());
        Ok(Ducking::from_registry(v))
    }

    fn set_ducking(&mut self, value: Ducking) -> std::io::Result<()> {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(AUDIO_KEY)?;
        key.set_value(DUCKING_VALUE, &value.to_registry())
    }

    fn microphones(&self) -> std::io::Result<Vec<Mic>> {
        let e = enumerator()?;
        let mut out = Vec::new();
        unsafe {
            let coll = e.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE).map_err(io_err)?;
            for i in 0..coll.GetCount().map_err(io_err)? {
                let dev = coll.Item(i).map_err(io_err)?;
                let id = dev.GetId().map_err(io_err)?;
                let id_s = id.to_string().unwrap_or_default();
                windows::Win32::System::Com::CoTaskMemFree(Some(id.0 as _));
                let store = dev.OpenPropertyStore(STGM_READ).map_err(io_err)?;
                let name = store.GetValue(&PKEY_Device_FriendlyName).map(|v| v.to_string()).unwrap_or_default();
                let is_headset = is_headset_mic(&id_s, &name);
                out.push(Mic { id: id_s, name, is_headset });
            }
        }
        Ok(out)
    }

    fn call_mic(&self) -> std::io::Result<Option<String>> {
        let e = enumerator()?;
        unsafe {
            match e.GetDefaultAudioEndpoint(eCapture, eCommunications) {
                Ok(dev) => {
                    let id = dev.GetId().map_err(io_err)?;
                    let s = id.to_string().ok();
                    windows::Win32::System::Com::CoTaskMemFree(Some(id.0 as _));
                    Ok(s)
                }
                Err(_) => Ok(None),
            }
        }
    }

    fn set_call_mic(&mut self, id: &str) -> std::io::Result<()> {
        let wide = HSTRING::from(id);
        unsafe { policy_config()?.set_default_endpoint(PCWSTR(wide.as_ptr()), eCommunications) }.ok().map_err(io_err)
    }
}

/// Whether any app other than Earmate is recording from a microphone right now: an active capture
/// session on any mic. (Windows' per-app "last used" registry record went stale on newer builds.)
pub fn mic_in_use_by_other_apps() -> bool {
    capture_session_active().unwrap_or(false)
}

fn capture_session_active() -> windows::core::Result<bool> {
    ensure_com();
    let own = std::process::id();
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let mics = e.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        for i in 0..mics.GetCount()? {
            let manager: IAudioSessionManager2 = mics.Item(i)?.Activate(CLSCTX_ALL, None)?;
            let sessions = manager.GetSessionEnumerator()?;
            for j in 0..sessions.GetCount()? {
                let session: IAudioSessionControl2 = sessions.GetSession(j)?.cast()?;
                let pid = session.GetProcessId().unwrap_or(0);
                if session.GetState()? == AudioSessionStateActive && pid != own && pid != 0 {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

// ---------- Shell ----------

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const STARTUP_TASK_ID: &str = "EarmateStartup";

pub fn set_start_with_windows(on: bool) -> std::io::Result<()> {
    // Packaged (Store) builds use the manifest's StartupTask; plain builds use the Run key.
    if let Ok(task) = windows::ApplicationModel::StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK_ID)).and_then(|op| op.join()) {
        if on {
            task.RequestEnableAsync().and_then(|op| op.join()).map_err(io_err)?;
        } else {
            task.Disable().map_err(io_err)?;
        }
        return Ok(());
    }
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY)?;
    if on {
        let exe = std::env::current_exe()?;
        key.set_value("Earmate", &format!("\"{}\" --minimized", exe.display()))
    } else {
        match key.delete_value("Earmate") {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            r => r,
        }
    }
}

pub fn open_uri(uri: &str) {
    let uri = HSTRING::from(uri);
    let verb = HSTRING::from("open");
    unsafe {
        ShellExecuteW(None, &verb, &uri, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
    }
}

pub fn notify(title: &str, body: &str) {
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let xml = format!(
        "<toast><visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual></toast>",
        esc(title),
        esc(body)
    );
    let _ = (|| -> windows::core::Result<()> {
        let doc = XmlDocument::new()?;
        doc.LoadXml(&HSTRING::from(xml))?;
        let toast = ToastNotification::CreateToastNotification(&doc)?;
        // Packaged builds have an identity; plain builds borrow PowerShell's so the toast still shows.
        let notifier = ToastNotificationManager::CreateToastNotifier().or_else(|_| {
            ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(
                r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe",
            ))
        })?;
        notifier.Show(&toast)
    })();
}

#[allow(dead_code)]
fn _assert_interfaces() {
    let _ = IPolicyConfig::IID;
    let _ = KEY_SET_VALUE;
}

/// True when a packaged build was started by its StartupTask at sign-in, so it should stay in
/// the tray. (Unpackaged builds get `--minimized` from the Run key instead.)
pub fn launched_at_startup() -> bool {
    use windows::ApplicationModel::Activation::ActivationKind;
    windows::ApplicationModel::AppInstance::GetActivatedEventArgs()
        .and_then(|args| args.Kind())
        .is_ok_and(|kind| kind == ActivationKind::StartupTask)
}

// ---------- Taskbar Widget ----------

/// Where the Taskbar Widget can sit, `width` physical pixels wide: on a bottom or top taskbar that
/// is always shown, `offset` pixels further left than just beside the tray. `None` when there is
/// no such place (ADR 0007).
pub fn taskbar_slot(width: i32, offset: i32) -> Option<earmate_core::widget::Rect> {
    use windows::core::w;
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_GETSTATE, ABS_AUTOHIDE, APPBARDATA};
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW, GetWindowRect, IsWindowVisible};

    let rect = |r: RECT| earmate_core::widget::Rect { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
    unsafe {
        let mut bar = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, ..Default::default() };
        if SHAppBarMessage(ABM_GETSTATE, &mut bar) as u32 & ABS_AUTOHIDE != 0 {
            return None;
        }
        let taskbar = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()).ok()?;
        if !IsWindowVisible(taskbar).as_bool() {
            return None;
        }
        let tray = FindWindowExW(Some(taskbar), None, w!("TrayNotifyWnd"), PCWSTR::null()).ok()?;
        let (mut t, mut n) = (RECT::default(), RECT::default());
        GetWindowRect(taskbar, &mut t).ok()?;
        GetWindowRect(tray, &mut n).ok()?;
        earmate_core::widget::taskbar_slot(rect(t), rect(n), width, 4, offset)
    }
}

/// Whether a full-screen game, video or presentation is running, when the Taskbar Widget hides.
pub fn fullscreen_app_running() -> bool {
    use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN};
    matches!(unsafe { SHQueryUserNotificationState() }, Ok(s) if s == QUNS_BUSY || s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE)
}
