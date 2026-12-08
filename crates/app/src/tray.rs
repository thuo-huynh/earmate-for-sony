//! The notification-area icon. Menu clicks are handled on the event-loop thread right away,
//! because eframe stops calling `update` while the window is hidden.

use std::path::PathBuf;
use std::sync::mpsc::Sender;

use earmate_core::device::Change;
use earmate_core::protocol::SoundMode;
use earmate_core::settings::Language;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::i18n;
use crate::worker::{self, Cmd, Connected, SettingsRef, SharedRef};

pub const WINDOW_TITLE: &str = crate::TITLE;

pub struct Tray {
    icon: TrayIcon,
    items: Items,
    tooltip: std::cell::RefCell<String>,
}

struct Items {
    open: MenuItem,
    nc: MenuItem,
    ambient: MenuItem,
    off: MenuItem,
    meeting: CheckMenuItem,
    quit: MenuItem,
}

impl Tray {
    pub fn new(
        ctx: &eframe::egui::Context,
        settings: SettingsRef,
        settings_path: PathBuf,
        shared: SharedRef,
        cmd: Sender<Cmd>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let lang = settings.lock().unwrap().language;
        let t = i18n::get(lang);
        let items = Items {
            open: MenuItem::new(t.tray_open, true, None),
            nc: MenuItem::new(t.nc, true, None),
            ambient: MenuItem::new(t.ambient, true, None),
            off: MenuItem::new(t.off, true, None),
            meeting: CheckMenuItem::new(t.meeting, true, settings.lock().unwrap().meeting.enabled, None),
            quit: MenuItem::new(t.tray_quit, true, None),
        };
        let menu = Menu::new();
        menu.append_items(&[
            &items.open,
            &PredefinedMenuItem::separator(),
            &items.nc,
            &items.ambient,
            &items.off,
            &PredefinedMenuItem::separator(),
            &items.meeting,
            &PredefinedMenuItem::separator(),
            &items.quit,
        ])?;
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip(WINDOW_TITLE)
            .with_icon(tray_icon::Icon::from_rgba(crate::icon::rgba(32), 32, 32)?)
            .build()?;

        let ids = Ids {
            open: items.open.id().clone(),
            nc: items.nc.id().clone(),
            ambient: items.ambient.id().clone(),
            off: items.off.id().clone(),
            meeting: items.meeting.id().clone(),
            quit: items.quit.id().clone(),
        };
        let menu_ctx = ctx.clone();
        let menu_settings = settings.clone();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
            let id = e.id;
            if id == ids.open {
                show_window(&menu_ctx);
            } else if id == ids.quit {
                worker::end_meeting(&menu_settings, &settings_path);
                std::process::exit(0);
            } else if id == ids.meeting {
                let mut s = menu_settings.lock().unwrap();
                s.meeting.enabled = !s.meeting.enabled;
                let _ = s.save(&settings_path);
                drop(s);
                menu_ctx.request_repaint();
            } else {
                let current = shared.lock().unwrap().device.as_ref().and_then(|d| d.state.sound_mode);
                let mode = if id == ids.nc {
                    SoundMode::NoiseCancelling
                } else if id == ids.off {
                    SoundMode::Off
                } else if id == ids.ambient {
                    match current {
                        Some(m @ SoundMode::Ambient { .. }) => m,
                        _ => SoundMode::Ambient { level: 10, voice: false },
                    }
                } else {
                    return;
                };
                let _ = cmd.send(Cmd::Change(Change::SoundMode(mode)));
            }
        })));
        let click_ctx = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            if let TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } | TrayIconEvent::Click { button: MouseButton::Left, .. } = e
            {
                show_window(&click_ctx);
            }
        }));
        Ok(Self { icon, items, tooltip: std::cell::RefCell::new(WINDOW_TITLE.to_owned()) })
    }

    pub fn set_language(&self, lang: Language) {
        let t = i18n::get(lang);
        self.items.open.set_text(t.tray_open);
        self.items.nc.set_text(t.nc);
        self.items.ambient.set_text(t.ambient);
        self.items.off.set_text(t.off);
        self.items.meeting.set_text(t.meeting);
        self.items.quit.set_text(t.tray_quit);
    }

    /// Keeps the Meeting Mode tick in step with the window and Welcome.
    pub fn set_meeting(&self, on: bool) {
        if self.items.meeting.is_checked() != on {
            self.items.meeting.set_checked(on);
        }
    }

    /// Shows the device name and battery on hover.
    pub fn update_tooltip(&self, device: Option<&Connected>) {
        let text = match device {
            None => WINDOW_TITLE.to_owned(),
            Some(d) => match d.state.battery.lowest() {
                Some(p) => format!("{} · {p}%", d.name),
                None => d.name.clone(),
            },
        };
        if *self.tooltip.borrow() != text {
            let _ = self.icon.set_tooltip(Some(text.as_str()));
            *self.tooltip.borrow_mut() = text;
        }
    }
}

struct Ids {
    open: MenuId,
    nc: MenuId,
    ambient: MenuId,
    off: MenuId,
    meeting: MenuId,
    quit: MenuId,
}

/// Brings the window back. Uses Win32 directly because a hidden eframe window gets no frames
/// to process viewport commands in.
fn show_window(ctx: &eframe::egui::Context) {
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW};
    unsafe {
        if let Ok(hwnd) = FindWindowW(None, &HSTRING::from(WINDOW_TITLE)) {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
    ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Visible(true));
    ctx.request_repaint();
}
