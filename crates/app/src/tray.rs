//! The notification-area icon: quick sound modes, Meeting Mode, open and quit. It keeps working
//! while the window is hidden.

use earmate_core::device::Change;
use earmate_core::protocol::SoundMode;
use earmate_core::settings::Language;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::bridge::{Action, MeetingView, Snapshot, SoundModeView};
use crate::{i18n, worker::Cmd, App, TITLE};

const TRAY: &str = "main";

struct Items {
    open: MenuItem<Wry>,
    nc: MenuItem<Wry>,
    ambient: MenuItem<Wry>,
    off: MenuItem<Wry>,
    meeting: CheckMenuItem<Wry>,
    quit: MenuItem<Wry>,
}

pub fn create(handle: &AppHandle, lang: Language) -> tauri::Result<()> {
    let t = i18n::get(lang);
    let meeting_on = handle.state::<App>().settings.lock().unwrap().meeting.enabled;
    let items = Items {
        open: MenuItem::with_id(handle, "open", t.tray_open, true, None::<&str>)?,
        nc: MenuItem::with_id(handle, "nc", t.nc, true, None::<&str>)?,
        ambient: MenuItem::with_id(handle, "ambient", t.ambient, true, None::<&str>)?,
        off: MenuItem::with_id(handle, "off", t.off, true, None::<&str>)?,
        meeting: CheckMenuItem::with_id(handle, "meeting", t.meeting, true, meeting_on, None::<&str>)?,
        quit: MenuItem::with_id(handle, "quit", t.tray_quit, true, None::<&str>)?,
    };
    let menu = Menu::with_items(
        handle,
        &[
            &items.open,
            &PredefinedMenuItem::separator(handle)?,
            &items.nc,
            &items.ambient,
            &items.off,
            &PredefinedMenuItem::separator(handle)?,
            &items.meeting,
            &PredefinedMenuItem::separator(handle)?,
            &items.quit,
        ],
    )?;
    TrayIconBuilder::with_id(TRAY)
        .icon(Image::new_owned(crate::icon::rgba(32), 32, 32))
        .tooltip(TITLE)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|handle, event| on_menu(handle, event.id().as_ref()))
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                crate::show_window(tray.app_handle());
            }
        })
        .build(handle)?;
    handle.manage(items);
    Ok(())
}

fn on_menu(handle: &AppHandle, id: &str) {
    let app = handle.state::<App>();
    let current = app.snapshot().and_then(|s| s.device.and_then(|d| d.sound_mode));
    let mode = match id {
        "open" => return crate::show_window(handle),
        "quit" => return crate::quit(handle),
        "meeting" => {
            let Some(s) = app.snapshot() else { return };
            let meeting = MeetingView { enabled: !s.settings.meeting.enabled, ..s.settings.meeting };
            let _ = crate::apply(handle, Action::Meeting { meeting });
            return;
        }
        "nc" => SoundMode::NoiseCancelling,
        "off" => SoundMode::Off,
        "ambient" => match current {
            Some(SoundModeView::Ambient { level, voice }) => SoundMode::Ambient { level, voice },
            _ => SoundMode::Ambient { level: 10, voice: false },
        },
        _ => return,
    };
    if let Some(h) = app.handles.get() {
        let _ = h.cmd.send(Cmd::Change(Change::SoundMode(mode)));
    }
}

pub fn set_language(handle: &AppHandle, lang: Language) {
    let Some(items) = handle.try_state::<Items>() else { return };
    let t = i18n::get(lang);
    let _ = items.open.set_text(t.tray_open);
    let _ = items.nc.set_text(t.nc);
    let _ = items.ambient.set_text(t.ambient);
    let _ = items.off.set_text(t.off);
    let _ = items.meeting.set_text(t.meeting);
    let _ = items.quit.set_text(t.tray_quit);
}

/// Keeps the Meeting Mode tick and the hover text (device and lowest battery) up to date.
pub fn update(handle: &AppHandle, s: &Snapshot) {
    if let Some(items) = handle.try_state::<Items>() {
        if items.meeting.is_checked().ok() != Some(s.settings.meeting.enabled) {
            let _ = items.meeting.set_checked(s.settings.meeting.enabled);
        }
    }
    if let Some(tray) = handle.tray_by_id(TRAY) {
        let _ = tray.set_tooltip(Some(tooltip(s)));
    }
}

fn tooltip(s: &Snapshot) -> String {
    let Some(d) = &s.device else { return TITLE.to_owned() };
    let b = &d.battery;
    let lowest = [b.single, b.left, b.right].into_iter().flatten().filter_map(|l| l.percent).min();
    match lowest {
        Some(p) => format!("{} · {p}%", d.name),
        None => d.name.clone(),
    }
}
