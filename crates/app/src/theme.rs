//! Palette and helpers: dark navy "dashboard" look.

use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};

// ---- accents and status colors ----
pub const ACCENT: Color32 = Color32::from_rgb(79, 140, 255);
/// fill of primary buttons (white text on it passes 4.5:1)
pub const PRIMARY: Color32 = Color32::from_rgb(50, 110, 235);
pub const GREEN: Color32 = Color32::from_rgb(82, 224, 161);
pub const ORANGE: Color32 = Color32::from_rgb(246, 183, 60);
pub const RED: Color32 = Color32::from_rgb(255, 118, 118);
pub const GRAY: Color32 = Color32::from_rgb(143, 160, 189);

// ---- surfaces ----
pub const PAGE_BG: Color32 = Color32::from_rgb(10, 17, 31);
pub const SIDEBAR_BG: Color32 = Color32::from_rgb(12, 20, 36);
pub const SIDEBAR_STROKE: Color32 = Color32::from_rgb(27, 40, 64);
pub const CARD: Color32 = Color32::from_rgb(17, 26, 46);
pub const CARD_STROKE: Color32 = Color32::from_rgb(30, 43, 70);
pub const GROUP_BG: Color32 = Color32::from_rgb(22, 34, 60);
/// background of the Allowed / Denied columns
pub const WELL: Color32 = Color32::from_rgb(13, 21, 38);

// ---- navigation ----
pub const NAV_ACTIVE: Color32 = Color32::from_rgb(27, 58, 122);
pub const NAV_HOVER: Color32 = Color32::from_rgb(22, 34, 60);
pub const NAV_TEXT: Color32 = Color32::from_rgb(180, 192, 214);

pub fn setup(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = PAGE_BG;
    v.window_fill = CARD;
    v.extreme_bg_color = WELL; // text fields
    v.faint_bg_color = Color32::from_rgb(16, 25, 44);
    v.selection.bg_fill = PRIMARY;
    // egui's default text in dark mode is a dim gray: make labels easier to read
    v.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(206, 215, 232);
    v.widgets.noninteractive.bg_stroke.color = CARD_STROKE;
    v.widgets.inactive.fg_stroke.color = Color32::from_rgb(224, 231, 244);

    let r = Rounding::same(8.0);
    v.widgets.noninteractive.rounding = r;
    v.widgets.inactive.rounding = r;
    v.widgets.hovered.rounding = r;
    v.widgets.active.rounding = r;
    v.widgets.open.rounding = r;
    v.widgets.inactive.bg_fill = Color32::from_rgb(27, 40, 68);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(27, 40, 68);
    v.widgets.hovered.bg_fill = Color32::from_rgb(38, 56, 95);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(38, 56, 95);
    v.widgets.active.bg_fill = Color32::from_rgb(50, 72, 120);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(50, 72, 120);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        // reserve space for the scrollbar instead of drawing it over the cards
        s.spacing.scroll = egui::style::ScrollStyle::solid();
    });
}

/// Card frame used for list rows.
pub fn card() -> egui::Frame {
    egui::Frame::none()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, CARD_STROKE))
        .rounding(14.0)
        .inner_margin(Margin::symmetric(14.0, 10.0))
}

/// Slimmer card for the compact list mode.
pub fn card_compact() -> egui::Frame {
    egui::Frame::none()
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, CARD_STROKE))
        .rounding(12.0)
        .inner_margin(Margin::symmetric(12.0, 6.0))
}

/// Small colored label with a tinted background. Drawn manually (not as a nested
/// frame) so that it wraps to the next row as a whole inside `horizontal_wrapped`.
pub fn chip(ui: &mut egui::Ui, text: impl Into<String>, color: Color32) {
    let font = egui::TextStyle::Small.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(text.into(), font, color);
    let pad = egui::vec2(8.0, 3.0);
    let size = galley.size() + pad * 2.0;
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, 99.0, color.gamma_multiply(0.18));
        ui.painter().galley(rect.min + pad, galley, color);
    }
}

pub fn primary(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_string()).color(Color32::WHITE)).fill(PRIMARY)
}

/// Titled card for settings-like pages.
pub fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    card().show(ui, |ui| {
        ui.set_width(ui.available_width() - 2.0);
        ui.label(RichText::new(title).strong().size(15.0));
        ui.add_space(4.0);
        add(ui);
    });
    ui.add_space(12.0);
}
