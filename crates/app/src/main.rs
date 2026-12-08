//! Earmate for Sony: set up Sony headphones on Windows.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod demo;
mod i18n;
mod icon;
mod platform;
#[cfg(windows)]
mod tray;
mod ui;
mod worker;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use earmate_core::settings::Settings;

const TITLE: &str = "Earmate for Sony";

fn settings_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Earmate").join("settings.json")
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let demo = args.iter().any(|a| a == "--demo");
    let minimized = args.iter().any(|a| a == "--minimized") || platform::launched_at_startup();

    let path = settings_path();
    let settings = Arc::new(Mutex::new(Settings::load(&path)));
    // A crash during a meeting leaves Windows changed; put it back before anything else.
    worker::end_meeting(&settings, &path);

    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size([1100.0, 720.0])
        .with_min_inner_size([860.0, 600.0])
        .with_icon(eframe::egui::IconData { rgba: icon::rgba(64), width: 64, height: 64 });
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(ui::App::new(cc, settings, path, demo, minimized)))),
    )
}
