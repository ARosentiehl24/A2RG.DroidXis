use crate::config::AppTheme;
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily};

pub const ACCENT_GREEN: Color32 = Color32::from_rgb(16, 185, 129);
pub const ACCENT_RED: Color32 = Color32::from_rgb(239, 68, 68);
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);

/// Color tokens for the currently active theme.
#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub bg_main: Color32,
    pub bg_sidebar: Color32,
    pub bg_card: Color32,
    pub bg_card_alt: Color32,
    pub bg_input: Color32,
    pub bg_pill: Color32,
    pub border_subtle: Color32,
    pub accent: Color32,
}

impl ThemePalette {
    #[must_use]
    pub const fn for_theme(theme: AppTheme) -> Self {
        match theme {
            AppTheme::Midnight => Self {
                bg_main: Color32::from_rgb(11, 13, 18),
                bg_sidebar: Color32::from_rgb(15, 18, 26),
                bg_card: Color32::from_rgb(20, 24, 35),
                bg_card_alt: Color32::from_rgb(24, 30, 44),
                bg_input: Color32::from_rgb(16, 20, 30),
                bg_pill: Color32::from_rgb(28, 34, 50),
                border_subtle: Color32::from_rgb(40, 48, 68),
                accent: Color32::from_rgb(56, 189, 248),
            },
            AppTheme::OneUiDark => Self {
                bg_main: Color32::from_rgb(1, 1, 2),
                bg_sidebar: Color32::from_rgb(12, 12, 15),
                bg_card: Color32::from_rgb(23, 23, 26),
                bg_card_alt: Color32::from_rgb(31, 31, 36),
                bg_input: Color32::from_rgb(16, 16, 19),
                bg_pill: Color32::from_rgb(42, 42, 46),
                border_subtle: Color32::from_rgb(50, 50, 56),
                accent: Color32::from_rgb(56, 122, 255),
            },
            AppTheme::CyberEmerald => Self {
                bg_main: Color32::from_rgb(7, 11, 14),
                bg_sidebar: Color32::from_rgb(10, 16, 20),
                bg_card: Color32::from_rgb(14, 22, 27),
                bg_card_alt: Color32::from_rgb(18, 30, 35),
                bg_input: Color32::from_rgb(11, 18, 22),
                bg_pill: Color32::from_rgb(22, 36, 42),
                border_subtle: Color32::from_rgb(34, 56, 62),
                accent: Color32::from_rgb(16, 217, 160),
            },
        }
    }
}

/// Loads clean system sans font (when available) + Phosphor vector icon font.
pub fn init_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    for path in [
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/TTF/Inter-Regular.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("system_sans".to_owned(), FontData::from_owned(bytes).into());
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
                fam.insert(0, "system_sans".to_owned());
            }
            break;
        }
    }

    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    ctx.set_fonts(fonts);
}

/// Applies the selected `ThemePalette` and consistent button/spacing metrics.
pub fn apply_palette(ctx: &egui::Context, palette: ThemePalette) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = palette.bg_main;
    visuals.window_fill = palette.bg_card;
    visuals.widgets.inactive.bg_fill = palette.bg_pill;
    visuals.widgets.hovered.bg_fill = palette.bg_card_alt;
    visuals.widgets.active.bg_fill = palette.border_subtle;
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.32);
    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.spacing.button_padding = egui::Vec2::new(12.0, 6.0);
        style.spacing.item_spacing = egui::Vec2::new(10.0, 8.0);
    });
}
