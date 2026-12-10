//! Earmate for Sony: set up Sony headphones on Windows.
//!
//! The window is a Tauri web view running the React UI in `ui/`. This file wires it to the
//! background workers: the UI calls the `state` and `act` commands and listens for `state` events.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bridge;
mod demo;
mod i18n;
mod icon;
mod platform;
mod tray;
mod worker;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use earmate_core::settings::Settings;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};

use bridge::{Action, Snapshot};
use worker::{Handles, SettingsRef};

const TITLE: &str = "Earmate for Sony";

pub struct App {
    settings: SettingsRef,
    settings_path: PathBuf,
    /// Set once the workers have started, in `setup`.
    handles: OnceLock<Handles>,
}

impl App {
    fn snapshot(&self) -> Option<Snapshot> {
        let handles = self.handles.get()?;
        let shared = handles.shared.lock().unwrap();
        let settings = self.settings.lock().unwrap();
        Some(bridge::snapshot(&shared, &settings))
    }
}

fn settings_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Earmate").join("settings.json")
}

#[tauri::command]
fn state(app: State<'_, App>) -> Result<Snapshot, String> {
    app.snapshot().ok_or_else(|| "starting".to_owned())
}

#[tauri::command]
fn act(action: Action, handle: AppHandle) -> Result<(), String> {
    apply(&handle, action)
}

/// Carries out an [`Action`] from the window or the tray.
pub fn apply(handle: &AppHandle, action: Action) -> Result<(), String> {
    let app = handle.state::<App>();
    let effects = {
        let mut settings = app.settings.lock().unwrap();
        let fx = bridge::apply(action, &mut settings).map_err(|e| e.to_string())?;
        if fx.save {
            settings.save(&app.settings_path).map_err(|e| e.to_string())?;
        }
        fx
    };
    if let (Some(cmd), Some(h)) = (effects.cmd, app.handles.get()) {
        let _ = h.cmd.send(cmd);
    }
    if let Some(on) = effects.start_with_windows {
        // Off the UI thread: enabling the Store StartupTask can wait on a Windows consent prompt.
        std::thread::spawn(move || {
            let _ = platform::set_start_with_windows(on);
        });
    }
    if let Some(uri) = effects.open_uri {
        platform::open_uri(uri);
    }
    if let Some(on) = effects.headset_mic {
        let result = platform::set_headset_mic(on);
        if let Some(h) = app.handles.get() {
            let mut s = h.shared.lock().unwrap();
            s.headset_mic = platform::headset_mic_on();
            if let Err(e) = result {
                s.last_error = Some(e.to_string());
            }
        }
    }
    if let Some(on) = effects.hold_to_talk {
        set_hold_to_talk(handle, on);
    }
    if let Some(lang) = effects.language {
        tray::set_language(handle, lang);
    }
    publish(handle);
    Ok(())
}

/// Opens one of the app's own web pages (source code, privacy policy) in the browser.
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/thuo-huynh/") {
        return Err("not an Earmate link".to_owned());
    }
    platform::open_uri(&url);
    Ok(())
}

/// Sends the current state to the window and the tray.
fn publish(handle: &AppHandle) {
    let app = handle.state::<App>();
    let Some(snapshot) = app.snapshot() else { return };
    tray::update(handle, &snapshot);
    let _ = handle.emit("state", snapshot);
}

pub fn show_window(handle: &AppHandle) {
    if let Some(w) = handle.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// The Hold-to-talk key. shortcut: fixed key, make it a setting if anyone asks for another.
const TALK_KEY: &str = "Ctrl+Backquote";

/// Turns Hold-to-talk on or off: the key is registered and the Device's mic is off between presses.
fn set_hold_to_talk(handle: &AppHandle, on: bool) {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    let shortcuts = handle.global_shortcut();
    let registered = if on { shortcuts.register(TALK_KEY) } else { shortcuts.unregister(TALK_KEY) };
    if let Err(e) = registered {
        eprintln!("hold-to-talk key: {e}");
    }
    let _ = platform::set_headset_mic(!on);
    if let Some(h) = handle.state::<App>().handles.get() {
        h.shared.lock().unwrap().headset_mic = platform::headset_mic_on();
    }
}

pub fn quit(handle: &AppHandle) {
    let app = handle.state::<App>();
    worker::end_meeting(&app.settings, &app.settings_path);
    // Never leave the Device's mic blocked once Earmate is gone.
    if app.settings.lock().unwrap().hold_to_talk {
        let _ = platform::set_headset_mic(true);
    }
    handle.exit(0);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let demo = args.iter().any(|a| a == "--demo");
    let minimized = args.iter().any(|a| a == "--minimized") || platform::launched_at_startup();

    let path = settings_path();
    let settings = Arc::new(Mutex::new(Settings::load(&path)));
    // A crash during a meeting leaves Windows changed; put it back before anything else.
    worker::end_meeting(&settings, &path);

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|handle, _shortcut, event| {
                    let pressed = event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed;
                    let _ = platform::set_headset_mic(pressed);
                    if let Some(h) = handle.state::<App>().handles.get() {
                        h.shared.lock().unwrap().headset_mic = Some(pressed);
                    }
                    publish(handle);
                })
                .build(),
        )
        .manage(App { settings, settings_path: path, handles: OnceLock::new() })
        .invoke_handler(tauri::generate_handler![state, act, open_url])
        .setup(move |tauri_app| {
            let handle = tauri_app.handle().clone();
            let app = handle.state::<App>();
            let repaint_handle = handle.clone();
            let handles = worker::start(app.settings.clone(), app.settings_path.clone(), demo, move || publish(&repaint_handle));
            let _ = app.handles.set(handles);
            let lang = app.settings.lock().unwrap().language;
            if let Err(e) = tray::create(&handle, lang) {
                eprintln!("tray icon unavailable: {e}");
            }
            if app.settings.lock().unwrap().hold_to_talk {
                set_hold_to_talk(&handle, true);
            }
            if !minimized {
                show_window(&handle);
            }
            publish(&handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.state::<App>();
                if app.settings.lock().unwrap().close_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    quit(window.app_handle());
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Earmate");
}
