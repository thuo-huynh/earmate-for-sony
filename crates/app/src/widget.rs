//! The Widget's window: battery, sound mode and Meeting Mode outside the main window. It is made
//! when first needed, then shown, hidden, sized and placed from each Snapshot. The UI inside is the
//! same React bundle, which draws the Widget when its window's label is `widget`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::bridge::{Action, Snapshot, WidgetView};
use crate::{i18n, platform, App};

pub const LABEL: &str = "widget";

/// Logical sizes of the Desktop Widget, matching the UI's layout.
const FULL: (f64, f64) = (300.0, 186.0);
const COMPACT: (f64, f64) = (200.0, 58.0);
/// Logical width of the Taskbar Widget; its height is the taskbar's.
const TASKBAR_WIDTH: f64 = 216.0;
/// Space from the screen's edge for a Desktop Widget that has never been moved.
const MARGIN: f64 = 24.0;

/// The form shown now, so a move can tell the user's drag from our own placing on the taskbar.
static SHOWN: Mutex<Option<&'static str>> = Mutex::new(None);
static MOVES: AtomicU64 = AtomicU64::new(0);

/// Shows, hides and places the Widget to match the snapshot. Safe to call from any thread.
pub fn update(handle: &AppHandle, s: &Snapshot) {
    let (handle2, s) = (handle.clone(), s.clone());
    let _ = handle.run_on_main_thread(move || place(&handle2, &s));
}

fn place(handle: &AppHandle, s: &Snapshot) {
    let form = s.widget_form;
    *SHOWN.lock().unwrap() = form;
    let Some(form) = form else {
        if let Some(w) = handle.get_webview_window(LABEL) {
            let _ = w.hide();
        }
        return;
    };
    let Some(w) = window(handle, s) else { return };
    if form == "taskbar" {
        let scale = w.scale_factor().unwrap_or(1.0);
        match platform::taskbar_slot((TASKBAR_WIDTH * scale).round() as i32) {
            Some(r) => {
                let _ = w.set_always_on_top(true);
                let _ = w.set_size(PhysicalSize::new(r.width() as u32, r.height() as u32));
                let _ = w.set_position(PhysicalPosition::new(r.left, r.top));
                // The taskbar hides under full-screen games and videos; so does the Widget.
                if platform::fullscreen_app_running() {
                    let _ = w.hide();
                } else {
                    let _ = w.show();
                }
            }
            None => set_taskbar_available(handle, false),
        }
        return;
    }
    let (width, height) = if form == "compact" { COMPACT } else { FULL };
    let _ = w.set_always_on_top(s.settings.widget.on_top);
    let _ = w.set_size(LogicalSize::new(width, height));
    let saved = handle.state::<App>().settings.lock().unwrap().widget.position;
    let position = saved.map(|(x, y)| PhysicalPosition::new(x, y)).or_else(|| top_right(&w, width));
    if let Some(p) = position {
        let _ = w.set_position(p);
    }
    let _ = w.show();
}

/// The top-right corner of the main screen, for a Desktop Widget the user has not moved yet.
fn top_right(w: &WebviewWindow, width: f64) -> Option<PhysicalPosition<i32>> {
    let m = w.primary_monitor().ok()??;
    let (area, scale) = (m.work_area(), m.scale_factor());
    let x = area.position.x + area.size.width as i32 - ((width + MARGIN) * scale) as i32;
    Some(PhysicalPosition::new(x, area.position.y + (MARGIN * scale) as i32))
}

fn window(handle: &AppHandle, s: &Snapshot) -> Option<WebviewWindow> {
    if let Some(w) = handle.get_webview_window(LABEL) {
        return Some(w);
    }
    WebviewWindowBuilder::new(handle, LABEL, WebviewUrl::App("index.html".into()))
        .title("Earmate")
        .inner_size(FULL.0, FULL.1)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .skip_taskbar(true)
        .always_on_top(s.settings.widget.on_top)
        .focused(false)
        .visible(false)
        .on_menu_event(|w, event| on_menu(w.app_handle(), event.id().as_ref()))
        .build()
        .map_err(|e| eprintln!("widget window unavailable: {e}"))
        .ok()
}

/// Records whether the taskbar can be placed against, and repaints when that changes, so the
/// Widget falls back to the desktop (and back again) on its own.
fn set_taskbar_available(handle: &AppHandle, available: bool) {
    let app = handle.state::<App>();
    let Some(h) = app.handles.get() else { return };
    let changed = {
        let mut shared = h.shared.lock().unwrap();
        std::mem::replace(&mut shared.taskbar_available, available) != available
    };
    if changed {
        crate::publish(handle);
    }
}

/// Every two seconds while the Widget wants the taskbar: follow the taskbar if it moved or came
/// back, and stay above it after the user clicks it.
pub fn start_watch(handle: AppHandle) {
    std::thread::Builder::new()
        .name("widget".into())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_secs(2));
            let app = handle.state::<App>();
            let Some(s) = app.snapshot() else { continue };
            let w = &s.settings.widget;
            if w.enabled && w.placement == "taskbar" && s.device.is_some() {
                let h = handle.clone();
                let _ = handle.run_on_main_thread(move || {
                    let slot = platform::taskbar_slot(1);
                    set_taskbar_available(&h, slot.is_some());
                    if let Some(s) = h.state::<App>().snapshot() {
                        place(&h, &s);
                    }
                });
            }
        })
        .expect("spawn widget watcher");
}

/// Remembers where the user dragged the Desktop Widget, saving once the drag settles.
pub fn moved(handle: &AppHandle, x: i32, y: i32) {
    if !matches!(*SHOWN.lock().unwrap(), Some("full" | "compact")) {
        return;
    }
    let app = handle.state::<App>();
    {
        let mut settings = app.settings.lock().unwrap();
        if settings.widget.position == Some((x, y)) {
            return;
        }
        settings.widget.position = Some((x, y));
    }
    let n = MOVES.fetch_add(1, Ordering::SeqCst) + 1;
    let handle = handle.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(600));
        if MOVES.load(Ordering::SeqCst) == n {
            let app = handle.state::<App>();
            let settings = app.settings.lock().unwrap();
            let _ = settings.save(&app.settings_path);
        }
    });
}

/// The Widget's right-click menu.
#[tauri::command]
pub fn widget_menu(handle: AppHandle) -> Result<(), String> {
    let app = handle.state::<App>();
    let Some(s) = app.snapshot() else { return Ok(()) };
    let Some(w) = handle.get_webview_window(LABEL) else { return Ok(()) };
    let t = i18n::get(app.settings.lock().unwrap().language);
    let err = |e: tauri::Error| e.to_string();
    let menu = Menu::new(&handle).map_err(err)?;
    if s.widget_form != Some("taskbar") {
        let v = &s.settings.widget;
        menu.append(&CheckMenuItem::with_id(&handle, "widget-on-top", t.widget_on_top, true, v.on_top, None::<&str>).map_err(err)?)
            .map_err(err)?;
        menu.append(&CheckMenuItem::with_id(&handle, "widget-compact", t.widget_compact, true, v.compact, None::<&str>).map_err(err)?)
            .map_err(err)?;
        menu.append(&PredefinedMenuItem::separator(&handle).map_err(err)?).map_err(err)?;
    }
    menu.append(&MenuItem::with_id(&handle, "widget-open", t.tray_open, true, None::<&str>).map_err(err)?).map_err(err)?;
    menu.append(&MenuItem::with_id(&handle, "widget-hide", t.widget_hide, true, None::<&str>).map_err(err)?).map_err(err)?;
    w.popup_menu(&menu).map_err(err)
}

fn on_menu(handle: &AppHandle, id: &str) {
    let Some(s) = handle.state::<App>().snapshot() else { return };
    let v = s.settings.widget;
    let widget = match id {
        "widget-open" => return crate::show_window(handle),
        "widget-on-top" => WidgetView { on_top: !v.on_top, ..v },
        "widget-compact" => WidgetView { compact: !v.compact, ..v },
        "widget-hide" => WidgetView { enabled: false, ..v },
        _ => return,
    };
    let _ = crate::apply(handle, Action::Widget { widget });
}
