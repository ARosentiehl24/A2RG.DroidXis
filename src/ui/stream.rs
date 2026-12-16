use super::theme::{TEXT_MUTED, ThemePalette};
use super::widgets::{card_frame, pill_choice, section_title, subtle_btn, toggle_row};
use crate::config::{AppTheme, MirrorConfig, StreamPreset};
use eframe::egui::{self, RichText, Vec2};
use egui_phosphor::regular::FLOPPY_DISK;

pub fn render(
    ui: &mut egui::Ui,
    cfg: &mut MirrorConfig,
    selected_serial: Option<&str>,
    pal: ThemePalette,
    on_status: &mut dyn FnMut(String, bool),
) {
    // Theme Selector
    ui.horizontal(|ui| {
        section_title(ui, "APPEARANCE & THEME");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for theme in [
                AppTheme::CyberEmerald,
                AppTheme::OneUiDark,
                AppTheme::Midnight,
            ] {
                pill_choice(ui, &mut cfg.theme, theme, theme.label(), pal);
            }
        });
    });

    ui.add_space(12.0);
    ui.horizontal(|ui| {
        section_title(ui, "QUICK PRESETS");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if let Some(serial) = selected_serial
                && subtle_btn(ui, &format!("{FLOPPY_DISK} Save for Device"), pal).clicked()
            {
                cfg.save_device_profile(serial);
                on_status(format!("Saved video profile for {serial}"), false);
            }
            for preset in [
                StreamPreset::HighQuality,
                StreamPreset::Balanced,
                StreamPreset::LowLatency,
            ] {
                if subtle_btn(ui, preset.label(), pal).clicked() {
                    cfg.apply_preset(preset);
                }
            }
        });
    });

    ui.add_space(10.0);
    section_title(ui, "BEHAVIOR & WINDOW");
    ui.add_space(8.0);
    card_frame(false, pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        let col_w = (ui.available_width() - 20.0) / 2.0;
        egui::Grid::new("toggles_grid")
            .num_columns(2)
            .min_col_width(col_w)
            .max_col_width(col_w)
            .spacing([20.0, 12.0])
            .show(ui, |ui| {
                toggle_row(ui, "Always on top", &mut cfg.always_on_top);
                toggle_row(ui, "Stay awake while plugged", &mut cfg.stay_awake);
                ui.end_row();

                toggle_row(ui, "Turn phone screen off", &mut cfg.turn_screen_off);
                toggle_row(ui, "Forward device audio", &mut cfg.enable_audio);
                ui.end_row();

                toggle_row(ui, "Wayland / NVIDIA X11 fix", &mut cfg.wayland_x11_fix);
                toggle_row(ui, "Record MP4 to ~/Videos", &mut cfg.record_on_mirror);
                ui.end_row();
            });
    });

    ui.add_space(14.0);
    render_video_quality(ui, cfg, pal);
}

fn render_video_quality(ui: &mut egui::Ui, cfg: &mut MirrorConfig, pal: ThemePalette) {
    section_title(ui, "VIDEO QUALITY");
    ui.add_space(8.0);
    card_frame(false, pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());

        ui.label(RichText::new("Max Resolution").size(12.0).color(TEXT_MUTED));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
            for (val, label) in [
                (0, "Native"),
                (1920, "1920p"),
                (1280, "1280p"),
                (1080, "1080p"),
                (720, "720p"),
            ] {
                pill_choice(ui, &mut cfg.max_size, val, label, pal);
            }
        });

        ui.add_space(12.0);
        ui.label(RichText::new("Frame Rate").size(12.0).color(TEXT_MUTED));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
            for (val, label) in [
                (0, "Auto"),
                (30, "30 fps"),
                (60, "60 fps"),
                (90, "90 fps"),
                (120, "120 fps"),
            ] {
                pill_choice(ui, &mut cfg.max_fps, val, label, pal);
            }
        });

        ui.add_space(12.0);
        ui.label(RichText::new("Video Bitrate").size(12.0).color(TEXT_MUTED));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
            for (val, label) in [
                (4, "4 Mbps"),
                (8, "8 Mbps"),
                (12, "12 Mbps"),
                (16, "16 Mbps"),
                (24, "24 Mbps"),
            ] {
                pill_choice(ui, &mut cfg.bitrate_mbps, val, label, pal);
            }
        });
    });
}
