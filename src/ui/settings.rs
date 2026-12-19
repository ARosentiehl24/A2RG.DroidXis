use super::theme::{TEXT_MUTED, ThemePalette};
use super::widgets::{card_frame, pill_choice, section_title, toggle_row};
use crate::config::{AppTheme, MirrorConfig};
use crate::platform;
use eframe::egui::{self, RichText, Vec2};

pub fn render(ui: &mut egui::Ui, cfg: &mut MirrorConfig, pal: ThemePalette) {
    section_title(ui, "APPEARANCE & THEME");
    ui.add_space(8.0);
    card_frame(false, pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            for theme in AppTheme::ALL {
                pill_choice(ui, &mut cfg.theme, theme, theme.label(), pal);
            }
        });
    });

    ui.add_space(14.0);
    section_title(ui, "GENERAL");
    ui.add_space(8.0);
    card_frame(false, pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        toggle_row(
            ui,
            "Show Android emulators in Devices",
            &mut cfg.show_emulators,
        );
        ui.add_space(8.0);
        ui.label(
            RichText::new(platform::config_path().map_or_else(
                || "Preferences directory unavailable".to_string(),
                |path| format!("Preferences: {}", path.display()),
            ))
            .size(11.5)
            .color(TEXT_MUTED),
        );
    });
}
