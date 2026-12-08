//! The main window: Essentials on the home screen, More Settings, Meeting Mode, Settings and Welcome.

mod style;

use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use earmate_core::device::Change;
use earmate_core::meeting::suggest_meeting_mic;
use earmate_core::profile::{self, FormFactor};
use earmate_core::protocol::{AutoPowerOff, EqBands, EqPreset, ProtocolVersion, SoundMode, MAX_AMBIENT_LEVEL};
use earmate_core::settings::{Language, Theme};

use crate::i18n::{self, Strings};
use crate::platform;
use crate::worker::{self, Cmd, Connected, Handles, SettingsRef, Status};
use style::{Palette, ACCENT};

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Home,
    More,
    Meeting,
    Settings,
}

pub struct App {
    settings: SettingsRef,
    settings_path: PathBuf,
    handles: Handles,
    view: View,
    welcome_step: u8,
    textures: HashMap<&'static str, egui::TextureHandle>,
    ambient_draft: Option<u8>,
    eq_draft: Option<[i8; 6]>,
    #[cfg(windows)]
    tray: Option<crate::tray::Tray>,
    start_hidden: bool,
}

const IMAGES: &[(&str, &[u8])] = &[
    ("wf-c700n.png", include_bytes!("../../assets/devices/wf-c700n.png")),
    ("wf-1000xm4.png", include_bytes!("../../assets/devices/wf-1000xm4.png")),
    ("wf-1000xm5.png", include_bytes!("../../assets/devices/wf-1000xm5.png")),
    ("linkbuds-s.png", include_bytes!("../../assets/devices/linkbuds-s.png")),
    ("wh-1000xm2.png", include_bytes!("../../assets/devices/wh-1000xm2.png")),
    ("wh-1000xm3.png", include_bytes!("../../assets/devices/wh-1000xm3.png")),
    ("wh-1000xm4.png", include_bytes!("../../assets/devices/wh-1000xm4.png")),
    ("wh-1000xm5.png", include_bytes!("../../assets/devices/wh-1000xm5.png")),
    ("wh-1000xm6.png", include_bytes!("../../assets/devices/wh-1000xm6.png")),
    ("wh-ch520.png", include_bytes!("../../assets/devices/wh-ch520.png")),
    ("wh-ch720n.png", include_bytes!("../../assets/devices/wh-ch720n.png")),
    ("wh-xb900n.png", include_bytes!("../../assets/devices/wh-xb900n.png")),
    ("wh-xb910n.png", include_bytes!("../../assets/devices/wh-xb910n.png")),
    ("mdr-xb950bt.png", include_bytes!("../../assets/devices/mdr-xb950bt.png")),
];

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, settings: SettingsRef, settings_path: PathBuf, demo: bool, start_hidden: bool) -> Self {
        style::install_fonts(&cc.egui_ctx, platform::system_font());
        let ctx = cc.egui_ctx.clone();
        let handles = worker::start(settings.clone(), settings_path.clone(), demo, move || ctx.request_repaint());
        #[cfg(windows)]
        let tray = crate::tray::Tray::new(&cc.egui_ctx, settings.clone(), settings_path.clone(), handles.shared.clone(), handles.cmd.clone())
            .map_err(|e| eprintln!("tray icon unavailable: {e}"))
            .ok();
        Self {
            settings,
            settings_path,
            handles,
            view: View::Home,
            welcome_step: 1,
            textures: HashMap::new(),
            ambient_draft: None,
            eq_draft: None,
            #[cfg(windows)]
            tray,
            start_hidden,
        }
    }

    fn save_settings(&self) {
        let _ = self.settings.lock().unwrap().save(&self.settings_path);
    }

    fn send(&self, change: Change) {
        let _ = self.handles.cmd.send(Cmd::Change(change));
    }

    fn texture(&mut self, ctx: &egui::Context, name: &'static str) -> Option<egui::TextureHandle> {
        if let Some(t) = self.textures.get(name) {
            return Some(t.clone());
        }
        let bytes = IMAGES.iter().find(|(n, _)| *n == name)?.1;
        let img = image::load_from_memory(bytes).ok()?.to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let tex = ctx.load_texture(name, color, egui::TextureOptions::LINEAR);
        self.textures.insert(name, tex.clone());
        Some(tex)
    }

    fn is_dark(&self, ctx: &egui::Context) -> bool {
        match self.settings.lock().unwrap().theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::FollowWindows => ctx.system_theme().is_none_or(|t| t == egui::Theme::Dark),
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        if self.start_hidden {
            self.start_hidden = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        #[cfg(windows)]
        if let Some(tray) = &self.tray {
            tray.update_tooltip(self.handles.shared.lock().unwrap().device.as_ref());
            tray.set_meeting(self.settings.lock().unwrap().meeting.enabled);
        }

        if ctx.input(|i| i.viewport().close_requested()) && self.settings.lock().unwrap().close_to_tray {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        let dark = self.is_dark(ctx);
        let p = Palette::for_dark(dark);
        style::apply_visuals(ctx, &p, dark);
        let lang = self.settings.lock().unwrap().language;
        let t = i18n::get(lang);

        let (device, status, paired) = {
            let s = self.handles.shared.lock().unwrap();
            (s.device.clone(), s.status.clone(), s.paired.clone())
        };

        if !self.settings.lock().unwrap().welcomed {
            self.welcome(root, &p, t, device.as_ref());
            return;
        }

        egui::Panel::top("header")
            .exact_size(60.0)
            .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin::symmetric(20, 10)).stroke(Stroke::new(1.0, p.border)))
            .show(root, |ui| {
                ui.horizontal_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(9), style::ACCENT_SOFT);
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "E", egui::FontId::proportional(17.0), Color32::WHITE);
                    ui.label(RichText::new("Earmate").size(18.0).strong());
                    ui.label(RichText::new("for Sony").size(18.0).color(p.sub));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(t.settings).corner_radius(CornerRadius::same(20))).clicked() {
                            self.view = View::Settings;
                        }
                    });
                });
            });

        egui::Panel::left("hero")
            .exact_size(340.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin::same(24)).stroke(Stroke::new(1.0, p.border)))
            .show(root, |ui| self.hero(ui, ctx, &p, t, device.as_ref(), &status));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(egui::Margin::symmetric(28, 24)))
            .show(root, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match (self.view, &device) {
                    (View::Settings, _) => self.settings_view(ui, &p, t),
                    (View::Meeting, _) => self.meeting_view(ui, &p, t),
                    (_, None) => self.no_device(ui, &p, t, &paired),
                    (View::Home, Some(d)) => self.home(ui, &p, t, d),
                    (View::More, Some(d)) => self.more(ui, &p, t, d),
                });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        worker::end_meeting(&self.settings, &self.settings_path);
    }
}

impl App {
    fn hero(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette, t: &Strings, device: Option<&Connected>, status: &Status) {
        let image = device
            .and_then(|d| d.profile.map(|pr| pr.image))
            .unwrap_or_else(|| match device.map(|d| profile::guess_form_factor(&d.name)) {
                Some(FormFactor::OverEar) => "wh-1000xm5.png",
                _ => "wf-c700n.png",
            });
        ui.vertical_centered(|ui| {
            ui.add_space(12.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(280.0, 220.0), egui::Sense::hover());
            ui.painter().circle_filled(rect.center(), 108.0, p.plate);
            if let Some(tex) = self.texture(ctx, image) {
                let size = tex.resolution_vec2();
                let scale = (250.0 / size.x).min(170.0 / size.y);
                let img_rect = egui::Rect::from_center_size(rect.center(), size * scale);
                let tint = if device.is_some() { Color32::WHITE } else { Color32::from_white_alpha(90) };
                ui.painter().image(tex.id(), img_rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), tint);
            }
            ui.add_space(8.0);
            let name = device.map(|d| d.name.as_str()).unwrap_or(t.headphones);
            ui.label(RichText::new(name).size(28.0).strong());
            let (text, color) = match (device, status) {
                (Some(_), _) => (format!("✓ {}", t.connected), p.ok),
                (None, Status::Connecting(n)) => (format!("{} {n}", t.connecting), p.sub),
                _ => (t.not_connected.to_owned(), p.sub),
            };
            ui.label(RichText::new(text).color(color));
            if let Some(d) = device {
                if !d.profile.is_some_and(|pr| pr.verified) {
                    ui.label(RichText::new(t.unverified).small().color(style::WARN));
                }
            }
        });
        if let Some(d) = device {
            ui.add_space(24.0);
            {
                style::card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(t.battery).color(p.sub).strong());
                    let b = d.state.battery;
                    if let Some(l) = b.single {
                        style::battery_row(ui, p, t.headphones, l.percent, l.charging, t.charging);
                    }
                    for (label, lvl) in [(t.left, b.left), (t.right, b.right), (t.case, b.case)] {
                        if let Some(l) = lvl {
                            style::battery_row(ui, p, label, l.percent, l.charging, t.charging);
                        }
                    }
                });
            }
        }
    }

    fn home(&mut self, ui: &mut egui::Ui, p: &Palette, t: &Strings, d: &Connected) {
        if let Some(mode) = d.state.sound_mode {
            ui.heading(t.how_listen);
            ui.add_space(4.0);
            let w = ((ui.available_width() - 24.0) / 3.0).max(150.0);
            let cur_level = match mode {
                SoundMode::Ambient { level, .. } => level,
                _ => 10,
            };
            let cur_voice = matches!(mode, SoundMode::Ambient { voice: true, .. });
            ui.horizontal(|ui| {
                let options = [
                    (SoundMode::NoiseCancelling, t.nc, t.nc_desc, "Noise Cancelling"),
                    (SoundMode::Ambient { level: cur_level, voice: cur_voice }, t.ambient, t.ambient_desc, "Ambient Sound"),
                    (SoundMode::Off, t.off, t.off_desc, "Off"),
                ];
                for (m, title, desc, tech) in options {
                    let selected = std::mem::discriminant(&m) == std::mem::discriminant(&mode);
                    let state = if selected { t.in_use } else { t.choose };
                    if style::choice_card(ui, p, selected, Vec2::new(w, 150.0), title, desc, tech, state).clicked() && !selected {
                        self.send(Change::SoundMode(m));
                    }
                }
            });
            if let SoundMode::Ambient { level, voice } = mode {
                style::card(p).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(t.ambient);
                        ui.label(RichText::new(t.less).color(p.sub));
                        let mut v = self.ambient_draft.unwrap_or(level);
                        let min = if d.state.version == ProtocolVersion::V2 { 1 } else { 0 };
                        ui.spacing_mut().slider_width = (ui.available_width() - 260.0).max(120.0);
                        let resp = ui.add(egui::Slider::new(&mut v, min..=MAX_AMBIENT_LEVEL).show_value(false).text(""));
                        let resp = resp.on_hover_text(v.to_string());
                        if resp.dragged() {
                            self.ambient_draft = Some(v);
                        }
                        if resp.drag_stopped() || (resp.changed() && !resp.dragged()) {
                            self.ambient_draft = None;
                            self.send(Change::SoundMode(SoundMode::Ambient { level: v, voice }));
                        }
                        ui.label(RichText::new(t.more_word).color(p.sub));
                        let mut vf = voice;
                        if ui.checkbox(&mut vf, t.voice_focus).changed() {
                            self.send(Change::SoundMode(SoundMode::Ambient { level, voice: vf }));
                        }
                    });
                });
            }
            ui.add_space(8.0);
        }

        self.meeting_card(ui, p, t);
        ui.add_space(8.0);
        let more = egui::Button::new(
            RichText::new(format!("{}  ·  {}  ›", t.more_settings, t.more_settings_desc)).size(15.0),
        )
        .corner_radius(CornerRadius::same(24))
        .min_size(Vec2::new(0.0, 48.0));
        if ui.add(more).clicked() {
            self.view = View::More;
        }
    }

    fn meeting_card(&mut self, ui: &mut egui::Ui, p: &Palette, t: &Strings) {
        let active = self.handles.shared.lock().unwrap().meeting_active;
        let frame = egui::Frame::new()
            .fill(p.meet_bg)
            .stroke(Stroke::new(1.0, p.meet_border))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(egui::Margin::symmetric(22, 18));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - 230.0).max(200.0));
                    ui.label(RichText::new(t.meeting).size(17.0).strong());
                    ui.label(RichText::new(t.meeting_desc).color(p.sub));
                    let enabled = self.settings.lock().unwrap().meeting.enabled;
                    let status = if !enabled {
                        t.meeting_off
                    } else if active {
                        t.meeting_active
                    } else {
                        t.meeting_waiting
                    };
                    ui.label(RichText::new(status).color(p.ok).strong());
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(t.customize).corner_radius(CornerRadius::same(20))).clicked() {
                        self.view = View::Meeting;
                    }
                    let mut on = self.settings.lock().unwrap().meeting.enabled;
                    if style::switch(ui, p, &mut on, t.meeting, t.on_word, t.off_word).changed() {
                        self.settings.lock().unwrap().meeting.enabled = on;
                        self.save_settings();
                    }
                });
            });
        });
    }

    fn back(&mut self, ui: &mut egui::Ui, t: &Strings) {
        if ui.add(egui::Button::new(format!("‹  {}", t.back)).frame(false)).clicked() {
            self.view = View::Home;
        }
        ui.add_space(4.0);
    }

    fn more(&mut self, ui: &mut egui::Ui, p: &Palette, t: &Strings, d: &Connected) {
        self.back(ui, t);
        let s = &d.state;
        if let Some(eq) = &s.equalizer {
            style::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t.eq).size(16.0).strong());
                        ui.label(RichText::new(t.eq_tech).small().color(p.muted));
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    for (preset, name) in [
                        (EqPreset::Off, t.eq_off),
                        (EqPreset::Bright, t.eq_bright),
                        (EqPreset::BassBoost, t.eq_bass),
                        (EqPreset::Vocal, t.eq_vocal),
                        (EqPreset::Mellow, t.eq_mellow),
                        (EqPreset::Relaxed, t.eq_relaxed),
                        (EqPreset::Excited, t.eq_excited),
                        (EqPreset::TrebleBoost, t.eq_treble),
                        (EqPreset::Speech, t.eq_speech),
                        (EqPreset::Manual, t.eq_manual),
                    ] {
                        if style::chip(ui, p, eq.preset == Some(preset), name).clicked() {
                            self.eq_draft = None;
                            self.send(Change::EqPreset(preset));
                        }
                    }
                });
                let bands = eq.bands.unwrap_or_default();
                let mut values = self.eq_draft.unwrap_or([
                    bands.clear_bass,
                    bands.bands[0],
                    bands.bands[1],
                    bands.bands[2],
                    bands.bands[3],
                    bands.bands[4],
                ]);
                style::eq_curve(ui, p, &values, 120.0);
                let names: Vec<&str> = t.band_names.split('|').collect();
                if eq.preset == Some(EqPreset::Manual) {
                    let w = ui.available_width() / 6.0 - 10.0;
                    let mut released = false;
                    let mut dragging = false;
                    ui.horizontal(|ui| {
                        for (i, v) in values.iter_mut().enumerate() {
                            ui.vertical(|ui| {
                                ui.set_width(w);
                                let r = ui.add(egui::Slider::new(v, -10..=10).vertical().text("")).on_hover_text(names[i]);
                                dragging |= r.dragged();
                                released |= r.drag_stopped() || (r.changed() && !r.dragged());
                                ui.label(RichText::new(names[i]).small().color(p.muted));
                            });
                        }
                    });
                    if released {
                        self.eq_draft = None;
                        self.send(Change::EqManual(EqBands {
                            clear_bass: values[0],
                            bands: [values[1], values[2], values[3], values[4], values[5]],
                        }));
                    } else if dragging {
                        self.eq_draft = Some(values);
                    }
                } else {
                    ui.columns(6, |cols| {
                        for (i, c) in cols.iter_mut().enumerate() {
                            c.vertical_centered(|ui| ui.label(RichText::new(names[i]).small().color(p.muted)));
                        }
                    });
                }
            });
        }

        type Toggle<'a> = (Option<bool>, &'a str, &'a str, fn(bool) -> Change);
        let toggles: [Toggle; 3] = [
            (s.dsee, t.dsee, "DSEE", Change::Dsee),
            (s.speak_to_chat, t.stc, "Speak-to-Chat", Change::SpeakToChat),
            (s.adaptive_volume, t.adaptive, "Adaptive Volume", Change::AdaptiveVolume),
        ];
        for (value, title, tech, make) in toggles {
            if let Some(mut on) = value {
                style::card(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if style::switch_row(ui, p, &mut on, title, tech, t.on_word, t.off_word) {
                        self.send(make(on));
                    }
                });
            }
        }
        if let Some(apo) = s.auto_power_off {
            style::card(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t.apo).strong());
                        ui.label(RichText::new("Auto power off").small().color(p.muted));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let label = |a: AutoPowerOff| match a {
                            AutoPowerOff::Never => t.apo_never,
                            AutoPowerOff::After5Min => t.apo_5,
                            AutoPowerOff::After30Min => t.apo_30,
                            AutoPowerOff::After1Hour => t.apo_60,
                            AutoPowerOff::After3Hours => t.apo_180,
                            AutoPowerOff::WhenTakenOff => t.apo_off_ear,
                        };
                        egui::ComboBox::from_id_salt("apo").selected_text(label(apo)).width(200.0).show_ui(ui, |ui| {
                            for a in AutoPowerOff::ALL {
                                if ui.selectable_label(a == apo, label(a)).clicked() && a != apo {
                                    self.send(Change::AutoPowerOff(a));
                                }
                            }
                        });
                    });
                });
            });
        }
        let mut info = Vec::new();
        if let Some(c) = s.codec {
            info.push(format!("{} {}", t.codec, c.name()));
        }
        if let Some(f) = &s.firmware {
            info.push(format!("{} {f}", t.firmware));
        }
        info.push(format!("{} {}", t.protocol, if s.version == ProtocolVersion::V2 { "v2" } else { "v1" }));
        ui.label(RichText::new(format!("{}: {}", t.device_info, info.join(" · "))).small().color(p.muted));
    }

    fn meeting_view(&mut self, ui: &mut egui::Ui, p: &Palette, t: &Strings) {
        self.back(ui, t);
        let mics = self.handles.shared.lock().unwrap().mics.clone();
        let mut m = self.settings.lock().unwrap().meeting.clone();
        let before = m.clone();
        egui::Frame::new()
            .fill(p.meet_bg)
            .stroke(Stroke::new(1.0, p.meet_border))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(egui::Margin::symmetric(22, 18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width((ui.available_width() - 120.0).max(200.0));
                        ui.label(RichText::new(t.meeting).size(22.0).strong());
                        ui.label(RichText::new(t.meeting_long).color(p.sub));
                    });
                    style::switch(ui, p, &mut m.enabled, t.meeting, t.on_word, t.off_word);
                });
            });
        style::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            style::switch_row(ui, p, &mut m.automatic, t.auto_on, t.auto_on_desc, t.on_word, t.off_word);
            ui.separator();
            style::switch_row(ui, p, &mut m.keep_volume, t.keep_volume, t.keep_volume_desc, t.on_word, t.off_word);
            ui.separator();
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - 280.0).max(160.0));
                    ui.label(RichText::new(t.meeting_mic).strong());
                    ui.label(RichText::new(t.meeting_mic_desc).small().color(p.muted));
                });
                let name_of = |id: &Option<String>| match id {
                    None => t.mic_unchanged.to_owned(),
                    Some(id) => mics.iter().find(|x| &x.id == id).map_or_else(|| id.clone(), |x| x.name.clone()),
                };
                egui::ComboBox::from_id_salt("meeting-mic").selected_text(name_of(&m.meeting_mic)).width(260.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut m.meeting_mic, None, t.mic_unchanged);
                    let suggested = suggest_meeting_mic(&mics).map(|x| x.id.clone());
                    for mic in &mics {
                        let mut label = mic.name.clone();
                        if mic.is_headset {
                            label = format!("{label} {}", t.headset_mic_warn);
                        } else if Some(&mic.id) == suggested.as_ref() {
                            label = format!("{label} ★");
                        }
                        ui.selectable_value(&mut m.meeting_mic, Some(mic.id.clone()), label);
                    }
                });
            });
        });
        ui.label(RichText::new(t.meeting_apps).small().color(p.muted));
        if ui.link(t.sound_settings_fallback).clicked() {
            platform::open_uri("ms-settings:sound");
        }
        if m != before {
            self.settings.lock().unwrap().meeting = m;
            self.save_settings();
        }
    }

    fn settings_view(&mut self, ui: &mut egui::Ui, p: &Palette, t: &Strings) {
        self.back(ui, t);
        let mut s = self.settings.lock().unwrap().clone();
        let before = s.clone();
        style::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("settings").num_columns(2).spacing([24.0, 16.0]).show(ui, |ui| {
                ui.label(RichText::new(t.language).strong());
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut s.language, Language::Vietnamese, "Tiếng Việt");
                    ui.selectable_value(&mut s.language, Language::English, "English");
                });
                ui.end_row();
                ui.label(RichText::new(t.appearance).strong());
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut s.theme, Theme::FollowWindows, t.follow_windows);
                    ui.selectable_value(&mut s.theme, Theme::Light, t.light);
                    ui.selectable_value(&mut s.theme, Theme::Dark, t.dark);
                });
                ui.end_row();
            });
        });
        style::card(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let rows: [(&mut bool, &str); 4] = [
                (&mut s.start_with_windows, t.start_with_windows),
                (&mut s.close_to_tray, t.close_to_tray),
                (&mut s.auto_connect, t.auto_connect),
                (&mut s.low_battery_alert, t.low_battery),
            ];
            for (i, (value, label)) in rows.into_iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                style::switch_row(ui, p, value, label, "", t.on_word, t.off_word);
            }
        });
        ui.label(RichText::new(format!("Earmate {} · {}", env!("CARGO_PKG_VERSION"), t.about)).small().color(p.muted));
        if s != before {
            if s.start_with_windows != before.start_with_windows {
                set_start_with_windows_later(s.start_with_windows);
            }
            #[cfg(windows)]
            if s.language != before.language {
                if let Some(tray) = &self.tray {
                    tray.set_language(s.language);
                }
            }
            {
                // Only the fields this screen edits: the workers write others at the same time.
                let mut cur = self.settings.lock().unwrap();
                cur.language = s.language;
                cur.theme = s.theme;
                cur.start_with_windows = s.start_with_windows;
                cur.close_to_tray = s.close_to_tray;
                cur.auto_connect = s.auto_connect;
                cur.low_battery_alert = s.low_battery_alert;
            }
            self.save_settings();
        }
    }

    fn no_device(&mut self, ui: &mut egui::Ui, p: &Palette, t: &Strings, paired: &[platform::PairedDevice]) {
        ui.add_space(30.0);
        ui.label(RichText::new(t.no_device_title).size(28.0).strong());
        ui.add_space(6.0);
        for (i, line) in [t.no_device_1, t.no_device_2, t.no_device_3].iter().enumerate() {
            ui.label(RichText::new(format!("{}.  {line}", i + 1)).size(16.0).color(p.sub));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let open = egui::Button::new(RichText::new(t.open_bluetooth).color(Color32::WHITE).strong())
                .fill(ACCENT)
                .corner_radius(CornerRadius::same(24))
                .min_size(Vec2::new(0.0, 48.0));
            if ui.add(open).clicked() {
                platform::open_uri("ms-settings:bluetooth");
            }
            if ui.add(egui::Button::new(t.retry).corner_radius(CornerRadius::same(24)).min_size(Vec2::new(0.0, 48.0))).clicked() {
                let _ = self.handles.cmd.send(Cmd::Retry);
            }
        });
        if !paired.is_empty() {
            ui.add_space(12.0);
            ui.label(RichText::new(t.choose_device).strong());
            for d in paired {
                if ui.button(&d.name).clicked() {
                    let _ = self.handles.cmd.send(Cmd::Connect(d.id.clone()));
                }
            }
        }
        ui.add_space(8.0);
        ui.label(RichText::new(t.no_device_note).small().color(p.muted));
        if let Some(err) = self.handles.shared.lock().unwrap().last_error.clone() {
            ui.label(RichText::new(err).small().color(style::WARN));
        }
    }

    fn welcome(&mut self, root: &mut egui::Ui, p: &Palette, t: &Strings, device: Option<&Connected>) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(egui::Margin::symmetric(60, 40)))
            .show(root, |ui| {
                ui.set_max_width(720.0);
                ui.horizontal(|ui| {
                    for i in 1..=3u8 {
                        let w = if i == self.welcome_step { 28.0 } else { 8.0 };
                        let (r, _) = ui.allocate_exact_size(Vec2::new(w, 8.0), egui::Sense::hover());
                        ui.painter().rect_filled(r, CornerRadius::same(4), if i == self.welcome_step { style::ACCENT_SOFT } else { p.off });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(t.welcome_skip).frame(false)).clicked() {
                            self.finish_welcome(None);
                        }
                    });
                });
                ui.add_space(20.0);
                ui.label(RichText::new(format!("{} {} / 3", t.step, self.welcome_step)).color(style::ACCENT_SOFT).strong());
                match self.welcome_step {
                    1 => {
                        ui.label(RichText::new(t.welcome1_title).size(32.0).strong());
                        ui.label(RichText::new(t.welcome1_body).size(16.0).color(p.sub));
                        ui.label(RichText::new(t.welcome1_hint).color(p.muted));
                        if ui.link(t.open_bluetooth).clicked() {
                            platform::open_uri("ms-settings:bluetooth");
                        }
                    }
                    2 => {
                        let title = if device.is_some() { t.welcome2_found } else { t.welcome2_searching };
                        ui.label(RichText::new(title).size(32.0).strong());
                        if let Some(d) = device {
                            style::card(p).stroke(Stroke::new(2.0, ACCENT)).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(&d.name).size(18.0).strong());
                                ui.label(RichText::new(format!("✓ {}", t.connected)).color(p.ok));
                            });
                            ui.label(RichText::new(t.welcome2_body).color(p.muted));
                        } else {
                            ui.spinner();
                        }
                    }
                    _ => {
                        ui.label(RichText::new(t.welcome3_title).size(32.0).strong());
                        ui.label(RichText::new(t.meeting_long).size(16.0).color(p.sub));
                        let w = (ui.available_width() - 12.0) / 2.0;
                        ui.horizontal(|ui| {
                            let on = self.settings.lock().unwrap().meeting.enabled;
                            if style::choice_card(ui, p, on, Vec2::new(w, 110.0), t.welcome3_yes, t.welcome3_yes_sub, "", "").clicked() {
                                self.settings.lock().unwrap().meeting.enabled = true;
                            }
                            if style::choice_card(ui, p, !on, Vec2::new(w, 110.0), t.welcome3_no, t.welcome3_no_sub, "", "").clicked() {
                                self.settings.lock().unwrap().meeting.enabled = false;
                            }
                        });
                    }
                }
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    if self.welcome_step > 1 && ui.add(egui::Button::new(t.back).corner_radius(CornerRadius::same(24)).min_size(Vec2::new(0.0, 48.0))).clicked() {
                        self.welcome_step -= 1;
                    }
                    let label = if self.welcome_step == 3 { t.welcome_start } else { t.welcome_continue };
                    let next = egui::Button::new(RichText::new(label).color(Color32::WHITE).strong())
                        .fill(ACCENT)
                        .corner_radius(CornerRadius::same(24))
                        .min_size(Vec2::new(140.0, 48.0));
                    if ui.add(next).clicked() {
                        if self.welcome_step == 3 {
                            let enabled = self.settings.lock().unwrap().meeting.enabled;
                            self.finish_welcome(Some(enabled));
                        } else {
                            self.welcome_step += 1;
                        }
                    }
                });
            });
    }

    fn finish_welcome(&mut self, meeting: Option<bool>) {
        {
            let mut s = self.settings.lock().unwrap();
            s.welcomed = true;
            if let Some(m) = meeting {
                s.meeting.enabled = m;
            }
        }
        let start = self.settings.lock().unwrap().start_with_windows;
        set_start_with_windows_later(start);
        self.save_settings();
    }
}

/// Off the UI thread: enabling the Store StartupTask can wait on a Windows consent prompt.
fn set_start_with_windows_later(on: bool) {
    std::thread::spawn(move || {
        let _ = platform::set_start_with_windows(on);
    });
}
