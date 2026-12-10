//! The Widget: a small view of battery, sound mode and Meeting Mode outside the main window.
//! This module decides where it shows; the app draws and places it.

use serde::{Deserialize, Serialize};

/// Where the user wants the Widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Placement {
    #[default]
    Desktop,
    Taskbar,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetSettings {
    /// Off until the user turns it on, in Welcome or in Settings.
    pub enabled: bool,
    pub placement: Placement,
    /// The Desktop Widget's small size: left and right battery only.
    pub compact: bool,
    /// Whether the Desktop Widget stays above other windows; otherwise it sits below them, on the
    /// desktop. (Renamed from `on_top`, which was on by default in 0.4.0.)
    pub keep_on_top: bool,
    /// The Desktop Widget's top-left corner in physical pixels, once the user has moved it.
    pub position: Option<(i32, i32)>,
    /// How far left of its usual place, in physical pixels, the user dragged the Taskbar Widget,
    /// say to make room for another app's meter.
    pub taskbar_offset: i32,
}

impl Default for WidgetSettings {
    fn default() -> Self {
        Self { enabled: false, placement: Placement::Desktop, compact: false, keep_on_top: false, position: None, taskbar_offset: 0 }
    }
}

/// How the Widget is shown right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Full,
    Compact,
    Taskbar,
}

/// What to show, if anything. The Widget hides while no Device is connected, and the Taskbar
/// Widget falls back to the Desktop Widget when the taskbar can't be placed against.
pub fn form(settings: &WidgetSettings, connected: bool, taskbar_available: bool) -> Option<Form> {
    if !settings.enabled || !connected {
        return None;
    }
    Some(match settings.placement {
        Placement::Taskbar if taskbar_available => Form::Taskbar,
        _ if settings.compact => Form::Compact,
        _ => Form::Full,
    })
}

/// A screen rectangle in physical pixels, as Windows reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }
    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
}

/// Where the Taskbar Widget goes: the taskbar's full height, `width` wide, ending `gap` plus
/// `offset` left of the tray. `None` for a taskbar on the left or right edge. The offset is held
/// back so the Widget never reaches into the middle of the taskbar, where the app buttons are.
pub fn taskbar_slot(taskbar: Rect, tray: Rect, width: i32, gap: i32, offset: i32) -> Option<Rect> {
    if taskbar.width() < taskbar.height() * 2 || tray.left < taskbar.left || tray.left > taskbar.right {
        return None;
    }
    let furthest = tray.left - gap - width - (taskbar.left + taskbar.width() / 2);
    if furthest < 0 {
        return None;
    }
    let right = tray.left - gap - offset.clamp(0, furthest);
    Some(Rect { left: right - width, top: taskbar.top, right, bottom: taskbar.bottom })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_taskbar_widget_sits_left_of_the_tray() {
        let taskbar = Rect { left: 0, top: 1032, right: 1920, bottom: 1080 };
        let tray = Rect { left: 1700, top: 1032, right: 1920, bottom: 1080 };
        assert_eq!(taskbar_slot(taskbar, tray, 200, 4, 0), Some(Rect { left: 1496, top: 1032, right: 1696, bottom: 1080 }));
        // Dragged left to make room for another meter, but never into the middle.
        assert_eq!(taskbar_slot(taskbar, tray, 200, 4, 150).map(|r| r.left), Some(1346));
        assert_eq!(taskbar_slot(taskbar, tray, 200, 4, 5000).map(|r| r.left), Some(960));
        assert_eq!(taskbar_slot(taskbar, tray, 200, 4, -40).map(|r| r.left), Some(1496));
        // Too wide: it would cover the app buttons in the middle.
        assert_eq!(taskbar_slot(taskbar, tray, 800, 4, 0), None);
        // A taskbar on the side.
        let side = Rect { left: 0, top: 0, right: 62, bottom: 1080 };
        assert_eq!(taskbar_slot(side, Rect { left: 0, top: 900, right: 62, bottom: 1080 }, 200, 4, 0), None);
    }

    fn on(placement: Placement, compact: bool) -> WidgetSettings {
        WidgetSettings { enabled: true, placement, compact, ..WidgetSettings::default() }
    }

    #[test]
    fn hidden_when_off_or_disconnected() {
        assert_eq!(form(&WidgetSettings::default(), true, true), None);
        assert_eq!(form(&on(Placement::Desktop, false), false, true), None);
    }

    #[test]
    fn desktop_shows_full_or_compact() {
        assert_eq!(form(&on(Placement::Desktop, false), true, true), Some(Form::Full));
        assert_eq!(form(&on(Placement::Desktop, true), true, true), Some(Form::Compact));
    }

    #[test]
    fn taskbar_falls_back_to_the_desktop() {
        assert_eq!(form(&on(Placement::Taskbar, true), true, true), Some(Form::Taskbar));
        assert_eq!(form(&on(Placement::Taskbar, false), true, false), Some(Form::Full));
        assert_eq!(form(&on(Placement::Taskbar, true), true, false), Some(Form::Compact));
    }

    #[test]
    fn new_users_start_without_a_widget_and_it_sits_below_windows() {
        let s = WidgetSettings::default();
        assert!(!s.enabled && !s.keep_on_top && s.placement == Placement::Desktop && s.position.is_none());
        // 0.4.0 saved `on_top: true` for everyone; that no longer keeps the Widget on top.
        let old: WidgetSettings = serde_json::from_str(r#"{"enabled":true,"on_top":true}"#).unwrap();
        assert!(old.enabled && !old.keep_on_top);
    }
}
