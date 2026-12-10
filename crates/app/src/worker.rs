//! Background threads: one owns the Device connection, one runs Meeting Mode. The UI reads
//! [`Shared`] and sends [`Cmd`]s; neither side blocks the other.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use earmate_core::device::{Change, Device, DeviceState};
use earmate_core::meeting::{MeetingMode, Mic, Transition};
use earmate_core::profile::{self, Profile};
use earmate_core::session::{Session, SessionError, Transport};
use earmate_core::settings::Settings;

use crate::platform::{self, PairedDevice};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Searching,
    Connecting(String),
    Connected,
    NotFound,
}

#[derive(Debug, Clone)]
pub struct Connected {
    pub name: String,
    pub profile: Option<&'static Profile>,
    pub state: DeviceState,
}

pub struct Shared {
    pub status: Status,
    pub device: Option<Connected>,
    pub paired: Vec<PairedDevice>,
    pub mics: Vec<Mic>,
    /// Whether the Device's own mic is allowed; `None` when Windows has none.
    pub headset_mic: Option<bool>,
    pub meeting_active: bool,
    pub last_error: Option<String>,
    /// Whether the Taskbar Widget can be placed; set by the app's widget code.
    pub taskbar_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cmd {
    Connect(String),
    Retry,
    Change(Change),
}

pub type SharedRef = Arc<Mutex<Shared>>;
pub type SettingsRef = Arc<Mutex<Settings>>;

pub struct Handles {
    pub shared: SharedRef,
    pub cmd: Sender<Cmd>,
}

/// Starts both workers. `repaint` is called whenever [`Shared`] changes.
pub fn start(settings: SettingsRef, settings_path: PathBuf, demo: bool, repaint: impl Fn() + Send + Sync + Clone + 'static) -> Handles {
    let shared = Arc::new(Mutex::new(Shared {
        status: Status::Searching,
        device: None,
        paired: Vec::new(),
        mics: Vec::new(),
        headset_mic: None,
        meeting_active: false,
        last_error: None,
        taskbar_available: true,
    }));
    let (tx, rx) = mpsc::channel();
    {
        let (shared, settings, settings_path, repaint) = (shared.clone(), settings.clone(), settings_path.clone(), repaint.clone());
        std::thread::Builder::new()
            .name("device".into())
            .spawn(move || DeviceWorker { shared, settings, settings_path, rx, repaint, demo, last_low_alert: None }.run())
            .expect("spawn device worker");
    }
    {
        let shared = shared.clone();
        std::thread::Builder::new()
            .name("meeting".into())
            .spawn(move || meeting_loop(shared, settings, settings_path, repaint))
            .expect("spawn meeting worker");
    }
    Handles { shared, cmd: tx }
}

struct DeviceWorker<R: Fn()> {
    shared: SharedRef,
    settings: SettingsRef,
    settings_path: PathBuf,
    rx: Receiver<Cmd>,
    repaint: R,
    demo: bool,
    last_low_alert: Option<u8>,
}

const DEMO_ID: &str = "demo";

impl<R: Fn()> DeviceWorker<R> {
    fn set(&self, f: impl FnOnce(&mut Shared)) {
        f(&mut self.shared.lock().unwrap());
        (self.repaint)();
    }

    fn run(mut self) {
        let mut wanted: Option<String> = None;
        loop {
            let target = match wanted.take() {
                Some(id) => Some(id),
                None => self.pick_device(),
            };
            if let Some(id) = target {
                match self.open(&id) {
                    Ok(device) => {
                        if let Some(next) = self.serve(device, &id) {
                            wanted = Some(next);
                            continue;
                        }
                    }
                    Err(e) => self.set(|s| {
                        s.status = Status::NotFound;
                        s.last_error = Some(e.to_string());
                    }),
                }
            } else {
                self.set(|s| s.status = Status::NotFound);
            }
            // Wait before searching again, unless the user asks for something.
            match self.rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Cmd::Connect(id)) => wanted = Some(id),
                Ok(_) | Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// Chooses which paired Device to connect to: the last one used, else the first Sony one connected.
    fn pick_device(&mut self) -> Option<String> {
        if self.demo {
            self.set(|s| s.paired = vec![PairedDevice { id: DEMO_ID.into(), name: "WF-C710N".into(), connected: true }]);
            return Some(DEMO_ID.into());
        }
        let paired = platform::paired_devices().unwrap_or_default();
        let sony: Vec<PairedDevice> = paired.into_iter().filter(|d| profile::looks_like_sony(&d.name)).collect();
        self.set(|s| s.paired = sony.clone());
        let (auto, last) = {
            let st = self.settings.lock().unwrap();
            (st.auto_connect, st.last_device.clone())
        };
        if !auto {
            return None;
        }
        let connected: Vec<&PairedDevice> = sony.iter().filter(|d| d.connected).collect();
        connected.iter().find(|d| Some(&d.id) == last.as_ref()).or(connected.first()).map(|d| d.id.clone())
    }

    fn open(&mut self, id: &str) -> Result<Device<Box<dyn Transport>>, Box<dyn std::error::Error>> {
        let name = {
            let s = self.shared.lock().unwrap();
            s.paired.iter().find(|d| d.id == id).map(|d| d.name.clone()).unwrap_or_else(|| "Sony".into())
        };
        self.set(|s| s.status = Status::Connecting(name.clone()));
        let (transport, version): (Box<dyn Transport>, _) = if id == DEMO_ID {
            (Box::new(crate::demo::DemoDevice::default()), earmate_core::protocol::ProtocolVersion::V2)
        } else {
            platform::open_device(id)?
        };
        let device = Device::connect(Session::new(transport, version), name.clone())?;
        let state = device.state().clone();
        self.set(|s| {
            s.status = Status::Connected;
            s.last_error = None;
            s.device = Some(Connected { name: name.clone(), profile: profile::lookup(&name), state });
        });
        {
            let mut s = self.settings.lock().unwrap();
            if s.last_device.as_deref() != Some(id) {
                s.last_device = Some(id.into());
                let _ = s.save(&self.settings_path);
            }
        }
        Ok(device)
    }

    /// Runs while connected. Returns the id of another Device to switch to, if the user asked.
    fn serve(&mut self, mut device: Device<Box<dyn Transport>>, id: &str) -> Option<String> {
        let mut last_battery = Instant::now();
        let result: Result<Option<String>, SessionError> = (|| loop {
            while let Ok(cmd) = self.rx.try_recv() {
                match cmd {
                    Cmd::Change(c) => device.change(&c)?,
                    Cmd::Connect(other) if other != id => return Ok(Some(other)),
                    Cmd::Connect(_) | Cmd::Retry => {}
                }
                self.publish(&device);
            }
            if device.poll(Duration::from_millis(250))? {
                self.publish(&device);
            }
            if last_battery.elapsed() > Duration::from_secs(60) {
                device.refresh_battery()?;
                last_battery = Instant::now();
                self.publish(&device);
            }
        })();
        self.set(|s| {
            s.device = None;
            s.status = Status::Searching;
            if let Err(e) = &result {
                s.last_error = Some(e.to_string());
            }
        });
        result.ok().flatten()
    }

    fn publish(&mut self, device: &Device<Box<dyn Transport>>) {
        let state = device.state().clone();
        self.alert_low_battery(&state);
        self.set(|s| {
            if let Some(c) = s.device.as_mut() {
                c.state = state;
            }
        });
    }

    fn alert_low_battery(&mut self, state: &DeviceState) {
        let (enabled, lang) = {
            let s = self.settings.lock().unwrap();
            (s.low_battery_alert, s.language)
        };
        let Some(level) = state.battery.lowest() else { return };
        let was_low = self.last_low_alert.is_some();
        if level >= 20 {
            self.last_low_alert = None;
        } else if enabled && !was_low {
            self.last_low_alert = Some(level);
            let t = crate::i18n::get(lang);
            platform::notify(t.toast_battery_title, &t.toast_battery_body.replace("{}", &level.to_string()));
        }
    }
}

fn meeting_loop(shared: SharedRef, settings: SettingsRef, path: PathBuf, repaint: impl Fn()) {
    let mut audio = platform::audio_system();
    let mut mode = MeetingMode::resume(settings.lock().unwrap().meeting_saved.clone());
    let mut last_mics = Instant::now() - Duration::from_secs(60);
    loop {
        if last_mics.elapsed() > Duration::from_secs(30) {
            let mics = audio.microphones().unwrap_or_default();
            let headset_mic = platform::headset_mic_on();
            let mut s = shared.lock().unwrap();
            (s.mics, s.headset_mic) = (mics, headset_mic);
            drop(s);
            last_mics = Instant::now();
            repaint();
        }
        let (meeting, lang) = {
            let s = settings.lock().unwrap();
            (s.meeting.clone(), s.language)
        };
        let in_use = platform::mic_in_use_by_other_apps();
        let result = mode.update(&meeting, in_use, audio.as_mut());
        // Keep what to restore on disk, even after a partial failure, so a crash can undo it.
        {
            let mut s = settings.lock().unwrap();
            if s.meeting_saved.as_ref() != mode.saved() {
                s.meeting_saved = mode.saved().cloned();
                let _ = s.save(&path);
            }
        }
        shared.lock().unwrap().meeting_active = mode.is_active();
        match result {
            Ok(Some(t)) => {
                if t == Transition::Started && meeting.automatic {
                    let tr = crate::i18n::get(lang);
                    platform::notify(tr.toast_meeting_title, tr.toast_meeting_body);
                }
                repaint();
            }
            Ok(None) => {}
            Err(e) => {
                shared.lock().unwrap().last_error = Some(e.to_string());
                repaint();
            }
        }
        std::thread::sleep(Duration::from_millis(1500));
    }
}

/// Puts Windows back if a meeting is in progress (called when the app quits).
pub fn end_meeting(settings: &SettingsRef, path: &std::path::Path) {
    let mut s = settings.lock().unwrap();
    let mut mode = MeetingMode::resume(s.meeting_saved.take());
    let mut audio = platform::audio_system();
    let _ = mode.end(audio.as_mut());
    let _ = s.save(path);
}
