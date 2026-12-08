//! Colours, fonts and the small custom widgets the design uses.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Response, Sense, Stroke,
    Ui, Vec2, WidgetInfo, Role,
};

pub const ACCENT: Color32 = Color32::from_rgb(0x4A, 0x5B, 0xD9);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(0x7B, 0x8C, 0xFF);
pub const GOOD: Color32 = Color32::from_rgb(0x3F, 0xBF, 0x74);
pub const WARN: Color32 = Color32::from_rgb(0xE8, 0xA2, 0x3A);

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub border: Color32,
    pub text: Color32,
    pub sub: Color32,
    pub muted: Color32,
    pub track: Color32,
    pub ok: Color32,
    pub meet_bg: Color32,
    pub meet_border: Color32,
    pub off: Color32,
    pub plate: Color32,
}

impl Palette {
    pub fn for_dark(dark: bool) -> Self {
        let c = Color32::from_rgb;
        if dark {
            Self {
                bg: c(0x0E, 0x0F, 0x13),
                panel: c(0x12, 0x13, 0x19),
                card: c(0x1A, 0x1C, 0x24),
                border: c(0x2A, 0x2D, 0x3A),
                text: c(0xF4, 0xF5, 0xF8),
                sub: c(0xB4, 0xB8, 0xC7),
                muted: c(0x9A, 0x9E, 0xB0),
                track: c(0x2E, 0x31, 0x40),
                ok: c(0x7F, 0xE0, 0xA4),
                meet_bg: c(0x1B, 0x21, 0x50),
                meet_border: c(0x3A, 0x43, 0xA0),
                off: c(0x4A, 0x4D, 0x5C),
                plate: c(0xE2, 0xE6, 0xF5),
            }
        } else {
            Self {
                bg: c(0xF5, 0xF6, 0xF9),
                panel: c(0xFF, 0xFF, 0xFF),
                card: c(0xFF, 0xFF, 0xFF),
                border: c(0xDF, 0xE2, 0xEA),
                text: c(0x14, 0x15, 0x1A),
                sub: c(0x4A, 0x4F, 0x5F),
                muted: c(0x5F, 0x64, 0x74),
                track: c(0xE3, 0xE5, 0xEE),
                ok: c(0x1D, 0x7A, 0x43),
                meet_bg: c(0xEE, 0xF0, 0xFF),
                meet_border: c(0xC5, 0xCB, 0xFF),
                off: c(0xB7, 0xBB, 0xC8),
                plate: c(0xEE, 0xF0, 0xF8),
            }
        }
    }
}

/// Uses Segoe UI when Windows has it (it covers Vietnamese), keeping egui's fonts as fallback.
pub fn install_fonts(ctx: &egui::Context, system_font: Option<Vec<u8>>) {
    let mut fonts = FontDefinitions::default();
    if let Some(bytes) = system_font {
        fonts.font_data.insert("system".into(), FontData::from_owned(bytes).into());
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "system".into());
    }
    ctx.set_fonts(fonts);
}

pub fn apply_visuals(ctx: &egui::Context, p: &Palette, dark: bool) {
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.card;
    v.override_text_color = Some(p.text);
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.widgets.inactive.corner_radius = CornerRadius::same(10);
    v.widgets.hovered.corner_radius = CornerRadius::same(10);
    v.widgets.active.corner_radius = CornerRadius::same(10);
    v.widgets.inactive.weak_bg_fill = p.card;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.hovered.bg_stroke = Stroke::new(1.5, ACCENT_SOFT);
    // A clear keyboard focus ring.
    v.widgets.hovered.expansion = 1.0;
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(10.0, 10.0);
        s.spacing.button_padding = Vec2::new(16.0, 10.0);
        s.spacing.interact_size.y = 40.0;
        s.text_styles.insert(egui::TextStyle::Body, FontId::proportional(15.0));
        s.text_styles.insert(egui::TextStyle::Button, FontId::proportional(15.0));
        s.text_styles.insert(egui::TextStyle::Small, FontId::proportional(12.5));
        s.text_styles.insert(egui::TextStyle::Heading, FontId::proportional(22.0));
    });
}

pub fn card(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(egui::Margin::symmetric(20, 16))
}

/// An on/off switch that always shows the word "On" or "Off" next to it, so state is not colour-only.
pub fn switch(ui: &mut Ui, p: &Palette, on: &mut bool, label: &str, on_word: &str, off_word: &str) -> Response {
    let size = Vec2::new(52.0 + 44.0, 30.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let state = *on;
    resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), state, label));
    let track = egui::Rect::from_min_size(rect.min, Vec2::new(52.0, 30.0));
    let painter = ui.painter();
    painter.rect_filled(track, CornerRadius::same(15), if state { ACCENT } else { p.off });
    let x = if state { track.right() - 15.0 } else { track.left() + 15.0 };
    painter.circle_filled(egui::pos2(x, track.center().y), 12.0, Color32::WHITE);
    if resp.has_focus() {
        painter.rect_stroke(track.expand(3.0), CornerRadius::same(18), Stroke::new(2.0, ACCENT_SOFT), egui::StrokeKind::Outside);
    }
    painter.text(
        egui::pos2(track.right() + 10.0, track.center().y),
        Align2::LEFT_CENTER,
        if state { on_word } else { off_word },
        FontId::proportional(14.0),
        p.text,
    );
    resp
}

/// A row with a title, a short explanation (or the technical name) and a switch on the right.
pub fn switch_row(ui: &mut Ui, p: &Palette, on: &mut bool, title: &str, desc: &str, on_word: &str, off_word: &str) -> bool {
    let mut changed = false;
    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - 110.0).max(120.0));
            ui.label(egui::RichText::new(title).strong());
            if !desc.is_empty() {
                ui.label(egui::RichText::new(desc).small().color(p.muted));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            changed = switch(ui, p, on, title, on_word, off_word).changed();
        });
    });
    changed
}

/// A large selectable card: title, description, technical name and a state line.
#[allow(clippy::too_many_arguments)]
pub fn choice_card(
    ui: &mut Ui,
    p: &Palette,
    selected: bool,
    size: Vec2,
    title: &str,
    desc: &str,
    tech: &str,
    state: &str,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, ui.is_enabled(), selected, title));
    let painter = ui.painter();
    let (fill, fg, stroke) = if selected {
        (ACCENT, Color32::WHITE, ACCENT)
    } else {
        (p.card, p.text, if resp.hovered() { ACCENT_SOFT } else { p.border })
    };
    painter.rect(rect, CornerRadius::same(16), fill, Stroke::new(2.0, stroke), egui::StrokeKind::Inside);
    if resp.has_focus() {
        painter.rect_stroke(rect.expand(3.0), CornerRadius::same(19), Stroke::new(2.0, ACCENT_SOFT), egui::StrokeKind::Outside);
    }
    let inner = rect.shrink(18.0);
    let wrap = inner.width();
    let mut y = inner.top();
    for (text, font, color) in [
        (title, FontId::proportional(17.0), fg),
        (desc, FontId::proportional(13.5), fg.gamma_multiply(0.85)),
        (tech, FontId::proportional(11.5), fg.gamma_multiply(0.7)),
    ] {
        let galley = painter.layout(text.to_owned(), font, color, wrap);
        let h = galley.size().y;
        painter.galley(egui::pos2(inner.left(), y), galley, color);
        y += h + 6.0;
    }
    painter.text(
        egui::pos2(inner.left(), inner.bottom()),
        Align2::LEFT_BOTTOM,
        state,
        FontId::proportional(13.0),
        if selected { Color32::WHITE } else { p.sub },
    );
    resp
}

/// A pill-shaped selectable chip.
pub fn chip(ui: &mut Ui, p: &Palette, selected: bool, text: &str) -> Response {
    let (fill, fg, stroke) = if selected { (ACCENT, Color32::WHITE, ACCENT) } else { (Color32::TRANSPARENT, p.sub, p.border) };
    let resp = ui.add(
        egui::Button::new(egui::RichText::new(text).color(fg).size(13.5))
            .fill(fill)
            .stroke(Stroke::new(1.0, stroke))
            .corner_radius(CornerRadius::same(16))
            .min_size(Vec2::new(0.0, 34.0)),
    );
    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, selected, text));
    resp
}

/// A thick battery bar with the percentage, coloured by level and always labelled.
pub fn battery_row(ui: &mut Ui, p: &Palette, label: &str, percent: Option<u8>, charging: bool, charging_word: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(percent.map_or_else(|| "—".to_owned(), |v| format!("{v}%"))).strong());
            if charging {
                ui.label(egui::RichText::new(charging_word).small().color(p.sub));
            }
        });
    });
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), p.track);
    if let Some(v) = percent {
        let mut fill = rect;
        fill.set_width(rect.width() * v as f32 / 100.0);
        ui.painter().rect_filled(fill, CornerRadius::same(4), if v < 50 { WARN } else { GOOD });
    }
    ui.add_space(6.0);
}

/// Draws the EQ curve through six points (values -10..=10) with a soft fill.
pub fn eq_curve(ui: &mut Ui, p: &Palette, values: &[i8; 6], height: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter_at(rect);
    let mid = rect.center().y;
    painter.hline(rect.x_range(), mid, Stroke::new(1.0, p.track));
    let step = rect.width() / 6.0;
    let pts: Vec<egui::Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| egui::pos2(rect.left() + step * (i as f32 + 0.5), mid - *v as f32 / 10.0 * (height / 2.0 - 10.0)))
        .collect();
    // Smooth the line with cubic segments sampled into a polyline.
    let mut line = Vec::new();
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let mx = (a.x + b.x) / 2.0;
        for s in 0..=16 {
            let t = s as f32 / 16.0;
            let u = 1.0 - t;
            let x = u * u * u * a.x + 3.0 * u * u * t * mx + 3.0 * u * t * t * mx + t * t * t * b.x;
            let y = u * u * u * a.y + 3.0 * u * u * t * a.y + 3.0 * u * t * t * b.y + t * t * t * b.y;
            line.push(egui::pos2(x, y));
        }
    }
    let soft = Color32::from_rgba_unmultiplied(0x7B, 0x8C, 0xFF, 40);
    for seg in line.windows(2) {
        let quad = vec![seg[0], seg[1], egui::pos2(seg[1].x, rect.bottom()), egui::pos2(seg[0].x, rect.bottom())];
        painter.add(egui::Shape::convex_polygon(quad, soft, Stroke::NONE));
    }
    painter.add(egui::Shape::line(line, Stroke::new(3.0, ACCENT_SOFT)));
    for pt in pts {
        painter.circle(pt, 6.0, p.card, Stroke::new(2.5, ACCENT_SOFT));
    }
}
