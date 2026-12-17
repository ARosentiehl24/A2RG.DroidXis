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
    pub accent_fg: Color32,
}

impl ThemePalette {
    #[must_use]
    #[allow(clippy::too_many_lines)]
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
                accent_fg: Color32::BLACK,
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
                accent_fg: Color32::WHITE,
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
                accent_fg: Color32::BLACK,
            },
            AppTheme::Vercel => Self {
                bg_main: Color32::from_rgb(0, 0, 0),
                bg_sidebar: Color32::from_rgb(10, 10, 10),
                bg_card: Color32::from_rgb(17, 17, 17),
                bg_card_alt: Color32::from_rgb(24, 24, 27),
                bg_input: Color32::from_rgb(12, 12, 12),
                bg_pill: Color32::from_rgb(30, 30, 30),
                border_subtle: Color32::from_rgb(46, 46, 46),
                accent: Color32::from_rgb(0, 112, 243),
                accent_fg: Color32::WHITE,
            },
            AppTheme::GitHubDark => Self {
                bg_main: Color32::from_rgb(13, 17, 23),
                bg_sidebar: Color32::from_rgb(1, 4, 9),
                bg_card: Color32::from_rgb(22, 27, 34),
                bg_card_alt: Color32::from_rgb(28, 33, 40),
                bg_input: Color32::from_rgb(13, 17, 23),
                bg_pill: Color32::from_rgb(33, 38, 45),
                border_subtle: Color32::from_rgb(48, 54, 61),
                accent: Color32::from_rgb(88, 166, 255),
                accent_fg: Color32::BLACK,
            },
            AppTheme::GoogleMaterial => Self {
                bg_main: Color32::from_rgb(17, 19, 24),
                bg_sidebar: Color32::from_rgb(20, 22, 28),
                bg_card: Color32::from_rgb(29, 32, 38),
                bg_card_alt: Color32::from_rgb(36, 40, 48),
                bg_input: Color32::from_rgb(22, 25, 31),
                bg_pill: Color32::from_rgb(44, 48, 58),
                border_subtle: Color32::from_rgb(60, 65, 78),
                accent: Color32::from_rgb(138, 180, 248),
                accent_fg: Color32::BLACK,
            },
            AppTheme::Dracula => Self {
                bg_main: Color32::from_rgb(33, 34, 44),
                bg_sidebar: Color32::from_rgb(25, 26, 33),
                bg_card: Color32::from_rgb(40, 42, 54),
                bg_card_alt: Color32::from_rgb(50, 53, 68),
                bg_input: Color32::from_rgb(30, 31, 41),
                bg_pill: Color32::from_rgb(68, 71, 90),
                border_subtle: Color32::from_rgb(82, 86, 110),
                accent: Color32::from_rgb(189, 147, 249),
                accent_fg: Color32::BLACK,
            },
            AppTheme::CatppuccinMocha => Self {
                bg_main: Color32::from_rgb(24, 24, 37),
                bg_sidebar: Color32::from_rgb(17, 17, 27),
                bg_card: Color32::from_rgb(30, 30, 46),
                bg_card_alt: Color32::from_rgb(41, 41, 61),
                bg_input: Color32::from_rgb(24, 24, 37),
                bg_pill: Color32::from_rgb(49, 50, 68),
                border_subtle: Color32::from_rgb(69, 71, 90),
                accent: Color32::from_rgb(203, 166, 247),
                accent_fg: Color32::BLACK,
            },
            AppTheme::TokyoNight => Self {
                bg_main: Color32::from_rgb(22, 22, 30),
                bg_sidebar: Color32::from_rgb(16, 16, 22),
                bg_card: Color32::from_rgb(26, 27, 38),
                bg_card_alt: Color32::from_rgb(36, 40, 59),
                bg_input: Color32::from_rgb(20, 21, 30),
                bg_pill: Color32::from_rgb(41, 46, 66),
                border_subtle: Color32::from_rgb(59, 66, 97),
                accent: Color32::from_rgb(122, 162, 247),
                accent_fg: Color32::BLACK,
            },
            AppTheme::Nord => Self {
                bg_main: Color32::from_rgb(36, 41, 51),
                bg_sidebar: Color32::from_rgb(28, 32, 40),
                bg_card: Color32::from_rgb(46, 52, 64),
                bg_card_alt: Color32::from_rgb(59, 66, 82),
                bg_input: Color32::from_rgb(38, 43, 54),
                bg_pill: Color32::from_rgb(67, 76, 94),
                border_subtle: Color32::from_rgb(76, 86, 106),
                accent: Color32::from_rgb(136, 192, 208),
                accent_fg: Color32::BLACK,
            },
            AppTheme::GruvboxDark => Self {
                bg_main: Color32::from_rgb(29, 32, 33),
                bg_sidebar: Color32::from_rgb(20, 22, 23),
                bg_card: Color32::from_rgb(40, 40, 40),
                bg_card_alt: Color32::from_rgb(50, 48, 47),
                bg_input: Color32::from_rgb(29, 32, 33),
                bg_pill: Color32::from_rgb(60, 56, 54),
                border_subtle: Color32::from_rgb(80, 73, 69),
                accent: Color32::from_rgb(254, 128, 25),
                accent_fg: Color32::BLACK,
            },
            AppTheme::Linear => Self {
                bg_main: Color32::from_rgb(10, 10, 13),
                bg_sidebar: Color32::from_rgb(13, 13, 17),
                bg_card: Color32::from_rgb(18, 18, 23),
                bg_card_alt: Color32::from_rgb(25, 25, 34),
                bg_input: Color32::from_rgb(14, 14, 19),
                bg_pill: Color32::from_rgb(31, 31, 41),
                border_subtle: Color32::from_rgb(46, 46, 62),
                accent: Color32::from_rgb(94, 106, 210),
                accent_fg: Color32::WHITE,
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
