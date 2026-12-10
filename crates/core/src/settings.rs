//! The app's own settings, stored as JSON in the user's app-data folder.

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::meeting::{MeetingSettings, Saved};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    Vietnamese,
    English,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    FollowWindows,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub theme: Theme,
    pub start_with_windows: bool,
    pub close_to_tray: bool,
    pub auto_connect: bool,
    pub low_battery_alert: bool,
    pub send_model_on_error: bool,
    /// Whether the Welcome flow has been finished or skipped.
    pub welcomed: bool,
    pub meeting: MeetingSettings,
    /// Keep the Device's own mic off, except while the Hold-to-talk key is held.
    pub hold_to_talk: bool,
    /// Windows settings to restore if the app quit during a meeting.
    pub meeting_saved: Option<Saved>,
    /// The last Device the app connected to, by Bluetooth id.
    pub last_device: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::Vietnamese,
            theme: Theme::FollowWindows,
            start_with_windows: true,
            close_to_tray: true,
            auto_connect: true,
            low_battery_alert: true,
            send_model_on_error: false,
            welcomed: false,
            meeting: MeetingSettings::default(),
            hold_to_talk: false,
            meeting_saved: None,
            last_device: None,
        }
    }
}

impl Settings {
    /// Loads settings, falling back to defaults for a missing or damaged file.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self).expect("settings always serialize"))?;
        std::fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_tolerates_bad_files() {
        let dir = std::env::temp_dir().join(format!("earmate-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        let mut s = Settings { language: Language::English, ..Default::default() };
        s.meeting.meeting_mic = Some("mic".into());
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);

        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());

        std::fs::write(&path, r#"{"language":"English"}"#).unwrap();
        let partial = Settings::load(&path);
        assert_eq!(partial.language, Language::English);
        assert!(partial.auto_connect, "missing fields take defaults");
        let _ = std::fs::remove_dir_all(dir);
    }
}
