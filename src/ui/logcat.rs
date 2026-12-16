use super::theme::{
    ACCENT_AMBER, ACCENT_GREEN, ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY, ThemePalette,
};
use super::widgets::{
    card_frame, pill_choice, primary_btn, pulsing_badge, section_title, subtle_btn,
};
use crate::BgJob;
use crate::logcat::{self, LogLevel, LogcatManager};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke};
use egui_phosphor::regular::{COPY, CROSSHAIR, FLOPPY_DISK, PLAY, STOP, TRASH};

pub struct LogcatTabCtx<'a> {
    pub selected_serial: Option<&'a str>,
    pub logcat: &'a mut LogcatManager,
    pub package_filter: &'a mut String,
    pub search_filter: &'a mut String,
    pub min_level: &'a mut LogLevel,
    pub auto_scroll: &'a mut bool,
    pub pal: ThemePalette,
    pub on_status: &'a mut dyn FnMut(String, bool),
    pub on_bg: &'a mut dyn FnMut(BgJob),
}

pub fn render(ui: &mut egui::Ui, ctx: &mut LogcatTabCtx<'_>) {
    render_header(ui, ctx);
    ui.add_space(8.0);
    render_filters_card(ui, ctx);
    ui.add_space(10.0);
    render_console(ui, ctx);
}

fn render_header(ui: &mut egui::Ui, ctx: &mut LogcatTabCtx<'_>) {
    ui.horizontal(|ui| {
        section_title(ui, "ADB LOGCAT CONSOLE");
        if let Some(ref pid) = ctx.logcat.active_pid {
            pulsing_badge(ui, &format!("PID {pid}"), ACCENT_GREEN);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if ctx.logcat.is_streaming() {
                if primary_btn(ui, &format!("{STOP}  Stop"), ACCENT_RED, Color32::WHITE).clicked() {
                    ctx.logcat.stop();
                    (ctx.on_status)("Logcat stopped".to_string(), false);
                }
            } else {
                let enabled = ctx.selected_serial.is_some();
                ui.add_enabled_ui(enabled, |ui| {
                    if primary_btn(ui, &format!("{PLAY}  Start"), ACCENT_GREEN, Color32::BLACK)
                        .clicked()
                        && let Some(ser) = ctx.selected_serial
                    {
                        match ctx.logcat.start(ser, ctx.package_filter) {
                            Ok(msg) => (ctx.on_status)(msg, false),
                            Err(err) => (ctx.on_status)(err.to_string(), true),
                        }
                    }
                });
            }

            if subtle_btn(ui, &format!("{TRASH} Clear"), ctx.pal).clicked() {
                ctx.logcat.clear();
            }

            if subtle_btn(ui, &format!("{COPY} Copy"), ctx.pal).clicked() {
                let filtered = visible_entries(ctx);
                let count = filtered.len();
                let joined = filtered
                    .into_iter()
                    .map(|e| e.raw.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                ui.ctx().copy_text(joined);
                (ctx.on_status)(format!("Copied {count} log lines"), false);
            }

            if subtle_btn(ui, &format!("{FLOPPY_DISK} Save"), ctx.pal).clicked() {
                let dump: Vec<String> = visible_entries(ctx)
                    .into_iter()
                    .map(|e| e.raw.clone())
                    .collect();
                let pkg = ctx.package_filter.clone();
                (ctx.on_bg)(Box::new(move || {
                    logcat::export_logs(&dump, &pkg).map(|p| format!("Saved log: {}", p.display()))
                }));
            }

            if let Some(ser) = ctx.selected_serial
                && subtle_btn(ui, &format!("{CROSSHAIR} Foreground App"), ctx.pal).clicked()
            {
                let serial = ser.to_string();
                (ctx.on_status)("Detecting foreground package...".to_string(), false);
                (ctx.on_bg)(Box::new(move || {
                    logcat::detect_foreground_package(&serial).map(|pkg| format!("PKG:{pkg}"))
                }));
            }
        });
    });
}

fn render_filters_card(ui: &mut egui::Ui, ctx: &mut LogcatTabCtx<'_>) {
    card_frame(false, ctx.pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        let half_w = ((ui.available_width() - 12.0) / 2.0).max(160.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            input_box(
                ui,
                ctx.package_filter,
                half_w,
                "Package (e.g. com.a2rg.myapp)",
                ctx.pal,
            );
            input_box(
                ui,
                ctx.search_filter,
                half_w,
                "Search tag or message...",
                ctx.pal,
            );
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(RichText::new("Level:").size(12.0).color(TEXT_MUTED));
            for level in [
                LogLevel::Verbose,
                LogLevel::Debug,
                LogLevel::Info,
                LogLevel::Warn,
                LogLevel::Error,
            ] {
                pill_choice(ui, ctx.min_level, level, level.label(), ctx.pal);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(
                    ctx.auto_scroll,
                    RichText::new("Auto-scroll").size(12.0).color(TEXT_MUTED),
                );
            });
        });
    });
}

fn visible_entries<'a>(ctx: &'a LogcatTabCtx<'_>) -> Vec<&'a logcat::LogEntry> {
    let pkg = ctx.package_filter.trim().to_lowercase();
    let needle = ctx.search_filter.trim().to_lowercase();
    let no_pid_filter = ctx.logcat.active_pid.is_none();

    ctx.logcat
        .entries
        .iter()
        .filter(|entry| {
            if entry.level < *ctx.min_level {
                return false;
            }
            if no_pid_filter && !pkg.is_empty() && !entry.raw.to_lowercase().contains(&pkg) {
                return false;
            }
            if !needle.is_empty() && !entry.raw.to_lowercase().contains(&needle) {
                return false;
            }
            true
        })
        .collect()
}

fn render_console(ui: &mut egui::Ui, ctx: &LogcatTabCtx<'_>) {
    let filtered = visible_entries(ctx);

    egui::Frame::new()
        .fill(ctx.pal.bg_input)
        .stroke(Stroke::new(1.0_f32, ctx.pal.border_subtle))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let console_h = (ui.available_height() - 12.0).max(220.0);

            egui::ScrollArea::both()
                .max_height(console_h)
                .stick_to_bottom(*ctx.auto_scroll)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    for entry in &filtered {
                        let color = level_color(entry.level, ctx.pal.accent);
                        ui.label(
                            RichText::new(&entry.raw)
                                .monospace()
                                .size(11.5)
                                .color(color),
                        );
                    }

                    if filtered.is_empty() {
                        let msg = if ctx.logcat.is_streaming() {
                            "Waiting for matching log lines..."
                        } else {
                            "Select a device, enter a package (or click Foreground App), and press Start."
                        };
                        ui.label(RichText::new(msg).size(12.0).color(TEXT_MUTED));
                    }
                });
        });
}

fn input_box(ui: &mut egui::Ui, text: &mut String, width: f32, hint: &str, pal: ThemePalette) {
    egui::Frame::new()
        .fill(pal.bg_input)
        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width((width - 22.0).max(120.0));
            ui.add(
                egui::TextEdit::singleline(text)
                    .frame(false)
                    .desired_width(ui.available_width())
                    .hint_text(hint),
            );
        });
}

const fn level_color(level: LogLevel, debug_accent: Color32) -> Color32 {
    match level {
        LogLevel::Error => ACCENT_RED,
        LogLevel::Warn => ACCENT_AMBER,
        LogLevel::Info => ACCENT_GREEN,
        LogLevel::Debug => debug_accent,
        LogLevel::Verbose => TEXT_PRIMARY,
    }
}
