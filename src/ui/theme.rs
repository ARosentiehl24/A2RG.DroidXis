use eframe::egui::{self, Color32};

pub const BG_MAIN: Color32 = Color32::from_rgb(11, 13, 18);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(15, 18, 26);
pub const BG_CARD: Color32 = Color32::from_rgb(20, 24, 35);
pub const BG_CARD_ALT: Color32 = Color32::from_rgb(24, 30, 44);
pub const BG_INPUT: Color32 = Color32::from_rgb(16, 20, 30);
pub const BG_PILL: Color32 = Color32::from_rgb(28, 34, 50);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(40, 48, 68);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248);
pub const ACCENT_GREEN: Color32 = Color32::from_rgb(16, 185, 129);
pub const ACCENT_RED: Color32 = Color32::from_rgb(239, 68, 68);
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);

/// Applies the dark theme palette and Phosphor icon fonts to the egui context.
pub fn apply_theme(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_MAIN;
    visuals.window_fill = BG_CARD;
    visuals.widgets.inactive.bg_fill = BG_PILL;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 50, 72);
    visuals.widgets.active.bg_fill = Color32::from_rgb(52, 62, 88);
    visuals.selection.bg_fill = ACCENT_CYAN.gamma_multiply(0.32);
    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.spacing.button_padding = egui::Vec2::new(12.0, 6.0);
        style.spacing.item_spacing = egui::Vec2::new(10.0, 8.0);
    });
}
