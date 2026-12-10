//! What the web UI sees and what it may ask for. The window only ever receives a [`Snapshot`]
//! and sends [`Action`]s; everything here is plain data, so it is tested without Tauri.

use serde::{Deserialize, Serialize};

use earmate_core::device::Change;
use earmate_core::meeting::{suggest_meeting_mic, MeetingSettings};
use earmate_core::profile::{self, FormFactor};
use earmate_core::protocol::{AutoPowerOff, Codec, EqBands, EqPreset, Level, ProtocolVersion, SoundMode};
use earmate_core::settings::{Language, Settings, Theme};
use earmate_core::widget::{self, Form, Placement, WidgetSettings};

use crate::worker::{Cmd, Connected, Shared, Status};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// `searching`, `connecting`, `connected` or `notFound`.
    pub status: &'static str,
    /// The Device being connected to, while `status` is `connecting`.
    pub connecting_to: Option<String>,
    pub device: Option<DeviceView>,
    pub paired: Vec<PairedView>,
    pub mics: Vec<MicView>,
    pub headset_mic: Option<bool>,
    pub meeting_active: bool,
    pub last_error: Option<String>,
    /// How the Widget shows right now: `full`, `compact` or `taskbar`; `None` while hidden.
    pub widget_form: Option<&'static str>,
    pub settings: SettingsView,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceView {
    pub name: String,
    /// File name under `/devices/`: the model's own picture, else one of the same shape.
    pub image: &'static str,
    pub verified: bool,
    pub earbuds: bool,
    pub battery: BatteryView,
    pub sound_mode: Option<SoundModeView>,
    pub eq: Option<EqView>,
    pub dsee: Option<bool>,
    pub speak_to_chat: Option<bool>,
    pub adaptive_volume: Option<bool>,
    pub auto_power_off: Option<&'static str>,
    pub firmware: Option<String>,
    pub codec: Option<String>,
    pub protocol: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct LevelView {
    pub percent: Option<u8>,
    pub charging: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BatteryView {
    pub single: Option<LevelView>,
    pub left: Option<LevelView>,
    pub right: Option<LevelView>,
    pub case: Option<LevelView>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum SoundModeView {
    NoiseCancelling,
    Ambient { level: u8, voice: bool },
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EqView {
    pub preset: Option<&'static str>,
    /// Clear Bass then the five bands, each -10..=10.
    pub bands: Option<[i8; 6]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PairedView {
    pub id: String,
    pub name: String,
    pub connected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MicView {
    pub id: String,
    pub name: String,
    pub is_headset: bool,
    pub suggested: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingView {
    pub enabled: bool,
    pub automatic: bool,
    pub keep_volume: bool,
    pub meeting_mic: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetView {
    pub enabled: bool,
    /// `desktop` or `taskbar`.
    pub placement: String,
    pub compact: bool,
    pub on_top: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    /// `vi` or `en`.
    pub language: &'static str,
    /// `system`, `light` or `dark`.
    pub theme: &'static str,
    pub start_with_windows: bool,
    pub close_to_tray: bool,
    pub auto_connect: bool,
    pub low_battery_alert: bool,
    pub send_model_on_error: bool,
    pub welcomed: bool,
    pub meeting: MeetingView,
    pub widget: WidgetView,
}

/// A request from the window.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum Action {
    SoundMode {
        mode: SoundModeView,
    },
    EqPreset {
        preset: String,
    },
    EqBands {
        bands: [i8; 6],
    },
    Dsee {
        on: bool,
    },
    SpeakToChat {
        on: bool,
    },
    AdaptiveVolume {
        on: bool,
    },
    AutoPowerOff {
        value: String,
    },
    Connect {
        id: String,
    },
    Retry,
    /// Allows or blocks the Device's own mic in Windows.
    HeadsetMic {
        on: bool,
    },
    Meeting {
        meeting: MeetingView,
    },
    #[serde(rename_all = "camelCase")]
    Preferences {
        language: String,
        theme: String,
        start_with_windows: bool,
        close_to_tray: bool,
        auto_connect: bool,
        low_battery_alert: bool,
        send_model_on_error: bool,
    },
    FinishWelcome {
        meeting: Option<bool>,
        /// Whether to show the Widget, from Welcome's last step.
        widget: Option<bool>,
    },
    Widget {
        widget: WidgetView,
    },
    /// Shows the main window, from the Widget.
    OpenWindow,
    /// `bluetooth` or `sound`: opens that page of Windows Settings.
    OpenWindowsSettings {
        page: String,
    },
}

/// What the app must do after an [`Action`].
#[derive(Debug, Default, PartialEq)]
pub struct Effects {
    pub cmd: Option<Cmd>,
    pub save: bool,
    pub start_with_windows: Option<bool>,
    pub open_uri: Option<&'static str>,
    pub language: Option<Language>,
    pub headset_mic: Option<bool>,
    /// The Widget's settings changed: show, hide or move it.
    pub widget: bool,
    pub show_window: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BadAction(pub String);

impl std::fmt::Display for BadAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unknown value: {}", self.0)
    }
}

impl std::error::Error for BadAction {}

pub fn snapshot(shared: &Shared, settings: &Settings) -> Snapshot {
    let suggested = suggest_meeting_mic(&shared.mics).map(|m| m.id.clone());
    Snapshot {
        status: match shared.status {
            Status::Searching => "searching",
            Status::Connecting(_) => "connecting",
            Status::Connected => "connected",
            Status::NotFound => "notFound",
        },
        connecting_to: match &shared.status {
            Status::Connecting(name) => Some(name.clone()),
            _ => None,
        },
        device: shared.device.as_ref().map(device_view),
        paired: shared.paired.iter().map(|p| PairedView { id: p.id.clone(), name: p.name.clone(), connected: p.connected }).collect(),
        mics: shared
            .mics
            .iter()
            .map(|m| MicView {
                id: m.id.clone(),
                name: m.name.clone(),
                is_headset: m.is_headset,
                suggested: Some(&m.id) == suggested.as_ref(),
            })
            .collect(),
        headset_mic: shared.headset_mic,
        meeting_active: shared.meeting_active,
        last_error: shared.last_error.clone(),
        widget_form: widget::form(&settings.widget, shared.device.is_some(), shared.taskbar_available).map(|f| match f {
            Form::Full => "full",
            Form::Compact => "compact",
            Form::Taskbar => "taskbar",
        }),
        settings: settings_view(settings),
    }
}

fn device_view(d: &Connected) -> DeviceView {
    let (name, s, profile) = (d.name.as_str(), &d.state, d.profile);
    let level = |l: Option<Level>| l.map(|l| LevelView { percent: l.percent, charging: l.charging });
    let earbuds =
        s.battery.is_earbuds() || profile.map_or_else(|| profile::guess_form_factor(name), |p| p.form_factor) == FormFactor::Earbuds;
    DeviceView {
        name: name.to_owned(),
        image: profile.map_or(if earbuds { "wf-c700n.png" } else { "wh-1000xm5.png" }, |p| p.image),
        verified: profile.is_some_and(|p| p.verified),
        earbuds,
        battery: BatteryView {
            single: level(s.battery.single),
            left: level(s.battery.left),
            right: level(s.battery.right),
            case: level(s.battery.case),
        },
        sound_mode: s.sound_mode.map(|m| match m {
            SoundMode::NoiseCancelling => SoundModeView::NoiseCancelling,
            SoundMode::Ambient { level, voice } => SoundModeView::Ambient { level, voice },
            SoundMode::Off => SoundModeView::Off,
        }),
        eq: s.equalizer.as_ref().map(|e| EqView {
            preset: e.preset.map(preset_id),
            bands: e.bands.map(|b| [b.clear_bass, b.bands[0], b.bands[1], b.bands[2], b.bands[3], b.bands[4]]),
        }),
        dsee: s.dsee,
        speak_to_chat: s.speak_to_chat,
        adaptive_volume: s.adaptive_volume,
        auto_power_off: s.auto_power_off.map(power_off_id),
        firmware: s.firmware.clone(),
        codec: s.codec.map(Codec::name),
        protocol: match s.version {
            ProtocolVersion::V1 => "v1",
            ProtocolVersion::V2 => "v2",
        },
    }
}

fn settings_view(s: &Settings) -> SettingsView {
    let m: &MeetingSettings = &s.meeting;
    SettingsView {
        language: match s.language {
            Language::Vietnamese => "vi",
            Language::English => "en",
        },
        theme: match s.theme {
            Theme::FollowWindows => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        },
        start_with_windows: s.start_with_windows,
        close_to_tray: s.close_to_tray,
        auto_connect: s.auto_connect,
        low_battery_alert: s.low_battery_alert,
        send_model_on_error: s.send_model_on_error,
        welcomed: s.welcomed,
        meeting: MeetingView { enabled: m.enabled, automatic: m.automatic, keep_volume: m.keep_volume, meeting_mic: m.meeting_mic.clone() },
        widget: widget_view(&s.widget),
    }
}

fn widget_view(w: &WidgetSettings) -> WidgetView {
    WidgetView {
        enabled: w.enabled,
        placement: match w.placement {
            Placement::Desktop => "desktop",
            Placement::Taskbar => "taskbar",
        }
        .to_owned(),
        compact: w.compact,
        on_top: w.keep_on_top,
    }
}

const PRESETS: [(EqPreset, &str); 10] = [
    (EqPreset::Off, "off"),
    (EqPreset::Bright, "bright"),
    (EqPreset::Excited, "excited"),
    (EqPreset::Mellow, "mellow"),
    (EqPreset::Relaxed, "relaxed"),
    (EqPreset::Vocal, "vocal"),
    (EqPreset::TrebleBoost, "trebleBoost"),
    (EqPreset::BassBoost, "bassBoost"),
    (EqPreset::Speech, "speech"),
    (EqPreset::Manual, "manual"),
];

const POWER_OFF: [(AutoPowerOff, &str); 6] = [
    (AutoPowerOff::Never, "never"),
    (AutoPowerOff::After5Min, "5min"),
    (AutoPowerOff::After30Min, "30min"),
    (AutoPowerOff::After1Hour, "1h"),
    (AutoPowerOff::After3Hours, "3h"),
    (AutoPowerOff::WhenTakenOff, "takenOff"),
];

fn preset_id(p: EqPreset) -> &'static str {
    PRESETS.iter().find(|(x, _)| *x == p).map_or("unknown", |(_, id)| id)
}

fn power_off_id(a: AutoPowerOff) -> &'static str {
    POWER_OFF.iter().find(|(x, _)| *x == a).map_or("never", |(_, id)| id)
}

fn lookup<T: Copy>(table: &[(T, &str)], id: &str) -> Result<T, BadAction> {
    table.iter().find(|(_, x)| *x == id).map(|(v, _)| *v).ok_or_else(|| BadAction(id.to_owned()))
}

/// Applies an [`Action`] to the settings and says what else must happen.
pub fn apply(action: Action, settings: &mut Settings) -> Result<Effects, BadAction> {
    let change = |c: Change| Effects { cmd: Some(Cmd::Change(c)), ..Effects::default() };
    Ok(match action {
        Action::SoundMode { mode } => change(Change::SoundMode(match mode {
            SoundModeView::NoiseCancelling => SoundMode::NoiseCancelling,
            // The protocol clamps per Protocol Version (v1 allows 0).
            SoundModeView::Ambient { level, voice } => SoundMode::Ambient { level: level.min(20), voice },
            SoundModeView::Off => SoundMode::Off,
        })),
        Action::EqPreset { preset } => change(Change::EqPreset(lookup(&PRESETS, &preset)?)),
        Action::EqBands { bands } => {
            let b = bands.map(|v| v.clamp(-10, 10));
            change(Change::EqManual(EqBands { clear_bass: b[0], bands: [b[1], b[2], b[3], b[4], b[5]] }))
        }
        Action::Dsee { on } => change(Change::Dsee(on)),
        Action::SpeakToChat { on } => change(Change::SpeakToChat(on)),
        Action::AdaptiveVolume { on } => change(Change::AdaptiveVolume(on)),
        Action::AutoPowerOff { value } => change(Change::AutoPowerOff(lookup(&POWER_OFF, &value)?)),
        Action::Connect { id } => Effects { cmd: Some(Cmd::Connect(id)), ..Effects::default() },
        Action::Retry => Effects { cmd: Some(Cmd::Retry), ..Effects::default() },
        Action::HeadsetMic { on } => Effects { headset_mic: Some(on), ..Effects::default() },
        Action::Meeting { meeting: m } => {
            settings.meeting =
                MeetingSettings { enabled: m.enabled, automatic: m.automatic, keep_volume: m.keep_volume, meeting_mic: m.meeting_mic };
            Effects { save: true, ..Effects::default() }
        }
        Action::Preferences {
            language,
            theme,
            start_with_windows,
            close_to_tray,
            auto_connect,
            low_battery_alert,
            send_model_on_error,
        } => {
            let language = match language.as_str() {
                "vi" => Language::Vietnamese,
                "en" => Language::English,
                other => return Err(BadAction(other.to_owned())),
            };
            let theme = match theme.as_str() {
                "system" => Theme::FollowWindows,
                "light" => Theme::Light,
                "dark" => Theme::Dark,
                other => return Err(BadAction(other.to_owned())),
            };
            let mut fx = Effects { save: true, ..Effects::default() };
            if settings.start_with_windows != start_with_windows {
                fx.start_with_windows = Some(start_with_windows);
            }
            if settings.language != language {
                fx.language = Some(language);
            }
            settings.language = language;
            settings.theme = theme;
            settings.start_with_windows = start_with_windows;
            settings.close_to_tray = close_to_tray;
            settings.auto_connect = auto_connect;
            settings.low_battery_alert = low_battery_alert;
            settings.send_model_on_error = send_model_on_error;
            fx
        }
        Action::FinishWelcome { meeting, widget } => {
            settings.welcomed = true;
            if let Some(on) = meeting {
                settings.meeting.enabled = on;
            }
            if let Some(on) = widget {
                settings.widget.enabled = on;
            }
            Effects { save: true, start_with_windows: Some(settings.start_with_windows), widget: true, ..Effects::default() }
        }
        Action::Widget { widget: w } => {
            settings.widget.placement = match w.placement.as_str() {
                "desktop" => Placement::Desktop,
                "taskbar" => Placement::Taskbar,
                other => return Err(BadAction(other.to_owned())),
            };
            settings.widget.enabled = w.enabled;
            settings.widget.compact = w.compact;
            settings.widget.keep_on_top = w.on_top;
            Effects { save: true, widget: true, ..Effects::default() }
        }
        Action::OpenWindow => Effects { show_window: true, ..Effects::default() },
        Action::OpenWindowsSettings { page } => Effects {
            open_uri: Some(match page.as_str() {
                "bluetooth" => "ms-settings:bluetooth",
                "sound" => "ms-settings:sound",
                other => return Err(BadAction(other.to_owned())),
            }),
            ..Effects::default()
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::PairedDevice;
    use earmate_core::device::DeviceState;
    use earmate_core::meeting::Mic;
    use earmate_core::protocol::Codec;
    use serde_json::json;

    fn shared() -> Shared {
        Shared {
            status: Status::Searching,
            device: None,
            paired: Vec::new(),
            mics: Vec::new(),
            headset_mic: None,
            meeting_active: false,
            last_error: None,
            taskbar_available: true,
        }
    }

    fn action(v: serde_json::Value) -> Action {
        serde_json::from_value(v).expect("valid action")
    }

    #[test]
    fn a_connected_device_is_shown_with_its_profile_and_state() {
        let mut state = DeviceState::new("WF-C710N", ProtocolVersion::V2);
        state.battery.left = Some(Level { percent: Some(80), charging: false });
        state.battery.case = Some(Level { percent: Some(40), charging: true });
        state.sound_mode = Some(SoundMode::Ambient { level: 9, voice: true });
        state.equalizer = Some(earmate_core::device::Equalizer {
            preset: Some(EqPreset::BassBoost),
            bands: Some(EqBands { clear_bass: 7, bands: [5, 1, 0, 0, -2] }),
        });
        state.auto_power_off = Some(AutoPowerOff::After30Min);
        state.codec = Some(Codec::Aac);
        let mut sh = shared();
        sh.status = Status::Connected;
        sh.device = Some(Connected { name: "WF-C710N".into(), profile: profile::lookup("WF-C710N"), state });

        let v = serde_json::to_value(snapshot(&sh, &Settings::default())).unwrap();

        assert_eq!(v["status"], "connected");
        let d = &v["device"];
        assert_eq!(d["image"], "wf-c700n.png");
        assert_eq!(d["verified"], true);
        assert_eq!(d["earbuds"], true);
        assert_eq!(d["battery"]["left"], json!({"percent": 80, "charging": false}));
        assert_eq!(d["battery"]["case"]["charging"], true);
        assert_eq!(d["soundMode"], json!({"kind": "ambient", "level": 9, "voice": true}));
        assert_eq!(d["eq"], json!({"preset": "bassBoost", "bands": [7, 5, 1, 0, 0, -2]}));
        assert_eq!(d["autoPowerOff"], "30min");
        assert_eq!(d["codec"], "AAC");
        assert_eq!(d["protocol"], "v2");
    }

    #[test]
    fn an_unknown_model_is_unverified_and_borrows_a_picture_of_its_shape() {
        let mut sh = shared();
        sh.device = Some(Connected { name: "WH-9999".into(), profile: None, state: DeviceState::new("WH-9999", ProtocolVersion::V1) });
        let v = serde_json::to_value(snapshot(&sh, &Settings::default())).unwrap();
        assert_eq!(v["device"]["verified"], false);
        assert_eq!(v["device"]["image"], "wh-1000xm5.png");
        assert_eq!(v["device"]["earbuds"], false);
        assert_eq!(v["device"]["protocol"], "v1");
    }

    #[test]
    fn searching_state_lists_paired_devices_and_suggests_a_meeting_mic() {
        let mut sh = shared();
        sh.status = Status::Connecting("WH-1000XM5".into());
        sh.paired = vec![PairedDevice { id: "a".into(), name: "WH-1000XM5".into(), connected: false }];
        sh.mics = vec![
            Mic { id: "bt".into(), name: "Headset".into(), is_headset: true },
            Mic { id: "laptop".into(), name: "Laptop mic".into(), is_headset: false },
        ];
        let v = serde_json::to_value(snapshot(&sh, &Settings::default())).unwrap();
        assert_eq!(v["status"], "connecting");
        assert_eq!(v["connectingTo"], "WH-1000XM5");
        assert_eq!(v["paired"][0]["name"], "WH-1000XM5");
        assert_eq!(v["mics"][0]["suggested"], false);
        assert_eq!(v["mics"][1]["suggested"], true);
        assert_eq!(v["settings"]["language"], "vi");
        assert_eq!(v["settings"]["theme"], "system");
        assert_eq!(v["settings"]["meeting"]["keepVolume"], true);
    }

    #[test]
    fn device_actions_become_device_changes() {
        let mut s = Settings::default();
        let fx = apply(action(json!({"type": "soundMode", "mode": {"kind": "ambient", "level": 30, "voice": false}})), &mut s);
        assert_eq!(fx.unwrap().cmd, Some(Cmd::Change(Change::SoundMode(SoundMode::Ambient { level: 20, voice: false }))));
        // Older (v1) models go down to 0.
        let fx = apply(action(json!({"type": "soundMode", "mode": {"kind": "ambient", "level": 0, "voice": true}})), &mut s);
        assert_eq!(fx.unwrap().cmd, Some(Cmd::Change(Change::SoundMode(SoundMode::Ambient { level: 0, voice: true }))));

        let fx = apply(action(json!({"type": "eqPreset", "preset": "trebleBoost"})), &mut s).unwrap();
        assert_eq!(fx.cmd, Some(Cmd::Change(Change::EqPreset(EqPreset::TrebleBoost))));
        assert!(!fx.save);

        let fx = apply(action(json!({"type": "eqBands", "bands": [12, 1, 2, 3, 4, -11]})), &mut s).unwrap();
        assert_eq!(fx.cmd, Some(Cmd::Change(Change::EqManual(EqBands { clear_bass: 10, bands: [1, 2, 3, 4, -10] }))));

        let fx = apply(action(json!({"type": "autoPowerOff", "value": "takenOff"})), &mut s).unwrap();
        assert_eq!(fx.cmd, Some(Cmd::Change(Change::AutoPowerOff(AutoPowerOff::WhenTakenOff))));

        let fx = apply(action(json!({"type": "dsee", "on": false})), &mut s).unwrap();
        assert_eq!(fx.cmd, Some(Cmd::Change(Change::Dsee(false))));

        assert_eq!(apply(action(json!({"type": "eqPreset", "preset": "loud"})), &mut s), Err(BadAction("loud".into())));
        assert_eq!(s, Settings::default());
    }

    #[test]
    fn meeting_and_preference_actions_change_settings() {
        let mut s = Settings::default();
        let fx = apply(
            action(
                json!({"type": "meeting", "meeting": {"enabled": false, "automatic": true, "keepVolume": false, "meetingMic": "laptop"}}),
            ),
            &mut s,
        )
        .unwrap();
        assert!(fx.save && fx.cmd.is_none());
        assert!(!s.meeting.enabled && !s.meeting.keep_volume);
        assert_eq!(s.meeting.meeting_mic.as_deref(), Some("laptop"));

        let fx = apply(
            action(json!({"type": "preferences", "language": "en", "theme": "dark", "startWithWindows": false,
                "closeToTray": true, "autoConnect": true, "lowBatteryAlert": false, "sendModelOnError": true})),
            &mut s,
        )
        .unwrap();
        assert_eq!(fx.language, Some(Language::English));
        assert_eq!(fx.start_with_windows, Some(false));
        assert_eq!((s.theme, s.low_battery_alert, s.send_model_on_error), (Theme::Dark, false, true));

        // Saving the same preferences again changes nothing outside the settings file.
        let same = json!({"type": "preferences", "language": "en", "theme": "dark", "startWithWindows": false,
            "closeToTray": true, "autoConnect": true, "lowBatteryAlert": false, "sendModelOnError": true});
        let fx = apply(action(same), &mut s).unwrap();
        assert_eq!((fx.language, fx.start_with_windows), (None, None));
    }

    #[test]
    fn finishing_welcome_records_the_meeting_choice_and_registers_startup() {
        let mut s = Settings::default();
        let fx = apply(action(json!({"type": "finishWelcome", "meeting": false})), &mut s).unwrap();
        assert!(s.welcomed && !s.meeting.enabled);
        assert_eq!(fx.start_with_windows, Some(true));
        assert!(fx.save);

        let fx = apply(action(json!({"type": "openWindowsSettings", "page": "bluetooth"})), &mut s).unwrap();
        assert_eq!(fx.open_uri, Some("ms-settings:bluetooth"));
        assert!(apply(action(json!({"type": "connect", "id": "x"})), &mut s).unwrap().cmd == Some(Cmd::Connect("x".into())));
    }

    #[test]
    fn the_widget_shows_only_when_turned_on_and_connected() {
        let mut s = Settings::default();
        let mut sh = shared();
        assert_eq!(snapshot(&sh, &s).widget_form, None, "off for new users");

        let fx = apply(action(json!({"type": "finishWelcome", "meeting": null, "widget": true})), &mut s).unwrap();
        assert!(s.widget.enabled && fx.widget && fx.save);
        assert_eq!(snapshot(&sh, &s).widget_form, None, "hidden while no Device is connected");

        sh.device =
            Some(Connected { name: "WH-1000XM5".into(), profile: None, state: DeviceState::new("WH-1000XM5", ProtocolVersion::V2) });
        let v = serde_json::to_value(snapshot(&sh, &s)).unwrap();
        assert_eq!(v["widgetForm"], "full");
        assert_eq!(v["settings"]["widget"], json!({"enabled": true, "placement": "desktop", "compact": false, "onTop": false}));

        let fx = apply(
            action(json!({"type": "widget", "widget": {"enabled": true, "placement": "taskbar", "compact": true, "onTop": false}})),
            &mut s,
        )
        .unwrap();
        assert_eq!(fx, Effects { save: true, widget: true, ..Effects::default() });
        assert_eq!((s.widget.placement, s.widget.compact, s.widget.keep_on_top), (Placement::Taskbar, true, false));
        assert_eq!(snapshot(&sh, &s).widget_form, Some("taskbar"));
        sh.taskbar_available = false;
        assert_eq!(snapshot(&sh, &s).widget_form, Some("compact"), "falls back to the Desktop Widget");

        let bad = json!({"type": "widget", "widget": {"enabled": true, "placement": "wall", "compact": false, "onTop": true}});
        assert_eq!(apply(action(bad), &mut s), Err(BadAction("wall".into())));
        assert_eq!(apply(action(json!({"type": "openWindow"})), &mut s).unwrap(), Effects { show_window: true, ..Effects::default() });
    }

    #[test]
    fn the_headset_mic_switch_changes_windows_not_settings() {
        let mut s = Settings::default();
        let fx = apply(action(json!({"type": "headsetMic", "on": false})), &mut s).unwrap();
        assert_eq!(fx, Effects { headset_mic: Some(false), ..Effects::default() });
        assert_eq!(s, Settings::default());
    }
}
