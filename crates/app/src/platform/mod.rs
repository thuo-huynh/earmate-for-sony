//! Operating-system services. Windows gets the real thing; other platforms get stubs so the app
//! can be built and run in demo mode during development.

use earmate_core::protocol::ProtocolVersion;
use earmate_core::session::Transport;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairedDevice {
    pub id: String,
    pub name: String,
    pub connected: bool,
}

pub type Link = (Box<dyn Transport>, ProtocolVersion);

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

#[cfg(not(windows))]
mod other {
    use super::*;
    use earmate_core::meeting::AudioSystem;

    pub fn paired_devices() -> std::io::Result<Vec<PairedDevice>> {
        Ok(Vec::new())
    }

    pub fn open_device(_id: &str) -> std::io::Result<Link> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "Bluetooth is only supported on Windows"))
    }

    pub fn audio_system() -> Box<dyn earmate_core::meeting::AudioSystem + Send> {
        Box::new(NoAudio)
    }

    pub fn mic_in_use_by_other_apps() -> bool {
        false
    }

    pub fn headset_mic_on() -> Option<bool> {
        None
    }

    pub fn set_headset_mic(_on: bool) -> std::io::Result<()> {
        Ok(())
    }

    pub fn set_start_with_windows(_on: bool) -> std::io::Result<()> {
        Ok(())
    }

    pub fn open_uri(_uri: &str) {}

    pub fn launched_at_startup() -> bool {
        false
    }

    pub fn taskbar_slot(_width: i32, _offset: i32) -> Option<earmate_core::widget::Rect> {
        None
    }

    pub fn fullscreen_app_running() -> bool {
        false
    }

    pub fn notify(title: &str, body: &str) {
        eprintln!("[notification] {title}: {body}");
    }

    struct NoAudio;

    impl AudioSystem for NoAudio {
        fn ducking(&self) -> std::io::Result<earmate_core::meeting::Ducking> {
            Ok(earmate_core::meeting::Ducking::Reduce80)
        }
        fn set_ducking(&mut self, _value: earmate_core::meeting::Ducking) -> std::io::Result<()> {
            Ok(())
        }
        fn microphones(&self) -> std::io::Result<Vec<earmate_core::meeting::Mic>> {
            Ok(Vec::new())
        }
        fn call_mic(&self) -> std::io::Result<Option<String>> {
            Ok(None)
        }
        fn set_call_mic(&mut self, _id: &str) -> std::io::Result<()> {
            Ok(())
        }
    }
}
#[cfg(not(windows))]
pub use other::*;
