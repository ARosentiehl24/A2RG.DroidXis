use super::theme::{
    ACCENT_AMBER, ACCENT_GREEN, ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY, ThemePalette,
};
use super::widgets::{action_chip, badge, card_frame, section_title, subtle_btn, toggle_row};
use crate::BgJob;
use crate::dev_tools::{self, ReverseRule};
use eframe::egui::{self, CornerRadius, RichText, Stroke};
use egui_phosphor::regular::{
    ARROW_CLOCKWISE, BROOM, BUG, LINK, MOON, PACKAGE, PLAY, PLUGS_CONNECTED, STOP, TRASH,
};

pub struct DevTabCtx<'a> {
    pub selected_serial: Option<&'a str>,
    pub packages: &'a [String],
    pub package_filter: &'a mut String,
    pub reverse_rules: &'a [ReverseRule],
    pub reverse_port_input: &'a mut String,
    pub show_taps: &'a mut bool,
    pub layout_bounds: &'a mut bool,
    pub dark_mode: &'a mut bool,
    pub pal: ThemePalette,
    pub on_refresh_dev: &'a mut dyn FnMut(),
    pub on_status: &'a mut dyn FnMut(String, bool),
    pub on_bg: &'a mut dyn FnMut(BgJob),
}

pub fn render(ui: &mut egui::Ui, ctx: &mut DevTabCtx<'_>) {
    let Some(serial) = ctx.selected_serial.map(str::to_string) else {
        card_frame(false, ctx.pal).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new("Select an online device to manage apps, ports, and dev toggles.")
                    .size(12.5)
                    .color(TEXT_MUTED),
            );
        });
        return;
    };

    render_dev_toggles(ui, &serial, ctx);
    ui.add_space(12.0);
    render_reverse_ports(ui, &serial, ctx);
    ui.add_space(12.0);
    render_app_manager(ui, &serial, ctx);
}

fn render_dev_toggles(ui: &mut egui::Ui, serial: &str, ctx: &mut DevTabCtx<'_>) {
    section_title(ui, "DEVELOPER TOGGLES");
    ui.add_space(8.0);
    card_frame(false, ctx.pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        let prev_taps = *ctx.show_taps;
        let prev_bounds = *ctx.layout_bounds;
        let prev_dark = *ctx.dark_mode;

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            toggle_row(ui, &format!("{BUG} Show Taps"), ctx.show_taps);
            toggle_row(ui, &format!("{PACKAGE} Layout Bounds"), ctx.layout_bounds);
            toggle_row(ui, &format!("{MOON} Dark Mode"), ctx.dark_mode);
        });

        if *ctx.show_taps != prev_taps {
            let val = *ctx.show_taps;
            let ser = serial.to_string();
            (ctx.on_bg)(Box::new(move || dev_tools::set_show_taps(&ser, val)));
        }
        if *ctx.layout_bounds != prev_bounds {
            let val = *ctx.layout_bounds;
            let ser = serial.to_string();
            (ctx.on_bg)(Box::new(move || dev_tools::set_layout_bounds(&ser, val)));
        }
        if *ctx.dark_mode != prev_dark {
            let val = *ctx.dark_mode;
            let ser = serial.to_string();
            (ctx.on_bg)(Box::new(move || dev_tools::set_dark_mode(&ser, val)));
        }
    });
}

fn render_reverse_ports(ui: &mut egui::Ui, serial: &str, ctx: &mut DevTabCtx<'_>) {
    ui.horizontal(|ui| {
        section_title(ui, "REVERSE PORT FORWARDING (PC -> PHONE)");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if subtle_btn(ui, &format!("{ARROW_CLOCKWISE} Refresh"), ctx.pal).clicked() {
                (ctx.on_refresh_dev)();
            }
        });
    });
    ui.add_space(8.0);

    card_frame(false, ctx.pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            input_box(
                ui,
                ctx.reverse_port_input,
                130.0,
                "Port (e.g. 3000)",
                ctx.pal,
            );
            if subtle_btn(ui, &format!("{PLUGS_CONNECTED} Forward"), ctx.pal).clicked() {
                let raw_port = ctx.reverse_port_input.clone();
                dispatch_reverse(serial, &raw_port, ctx);
            }
            for port in [3000_u16, 5173, 8080, 8188] {
                if action_chip(ui, &format!("{LINK} :{port}"), ctx.pal).clicked() {
                    let ser = serial.to_string();
                    (ctx.on_status)(format!("Forwarding localhost:{port} -> phone..."), false);
                    (ctx.on_bg)(Box::new(move || {
                        dev_tools::add_reverse_port(&ser, port, port)
                    }));
                }
            }
        });

        if !ctx.reverse_rules.is_empty() {
            ui.add_space(10.0);
            for rule in ctx.reverse_rules {
                ui.horizontal(|ui| {
                    badge(
                        ui,
                        &format!("{} -> {}", rule.device_spec, rule.local_spec),
                        ctx.pal.accent,
                    );
                    if subtle_btn(ui, &format!("{TRASH} Remove"), ctx.pal).clicked() {
                        let ser = serial.to_string();
                        let spec = rule.device_spec.clone();
                        (ctx.on_bg)(Box::new(move || {
                            dev_tools::remove_reverse_port(&ser, &spec)
                        }));
                    }
                });
            }
        }
    });
}

fn dispatch_reverse(serial: &str, raw_port: &str, ctx: &mut DevTabCtx<'_>) {
    if let Ok(port) = raw_port.trim().parse::<u16>() {
        let ser = serial.to_string();
        (ctx.on_status)(format!("Forwarding localhost:{port} -> phone..."), false);
        (ctx.on_bg)(Box::new(move || {
            dev_tools::add_reverse_port(&ser, port, port)
        }));
    } else {
        (ctx.on_status)("Enter a valid TCP port (1-65535)".to_string(), true);
    }
}

fn render_app_manager(ui: &mut egui::Ui, serial: &str, ctx: &mut DevTabCtx<'_>) {
    ui.horizontal(|ui| {
        section_title(ui, &format!("USER APPS ({})", ctx.packages.len()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            input_box(ui, ctx.package_filter, 220.0, "Filter packages...", ctx.pal);
        });
    });
    ui.add_space(8.0);

    card_frame(false, ctx.pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        let needle = ctx.package_filter.trim().to_lowercase();
        let filtered: Vec<&String> = ctx
            .packages
            .iter()
            .filter(|p| needle.is_empty() || p.to_lowercase().contains(&needle))
            .collect();

        if filtered.is_empty() {
            ui.label(
                RichText::new("No matching user packages (click Refresh to scan).")
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
            return;
        }

        egui::ScrollArea::vertical()
            .max_height(210.0)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                for pkg in filtered {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(pkg)
                                .monospace()
                                .size(12.0)
                                .color(TEXT_PRIMARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let p = pkg.clone();
                            if small_btn(ui, TRASH, ACCENT_RED, ctx.pal).clicked() {
                                let ser = serial.to_string();
                                (ctx.on_bg)(Box::new(move || dev_tools::uninstall_app(&ser, &p)));
                            }
                            let p = pkg.clone();
                            if small_btn(ui, BROOM, ACCENT_AMBER, ctx.pal).clicked() {
                                let ser = serial.to_string();
                                (ctx.on_bg)(Box::new(move || dev_tools::clear_app_data(&ser, &p)));
                            }
                            let p = pkg.clone();
                            if small_btn(ui, STOP, TEXT_MUTED, ctx.pal).clicked() {
                                let ser = serial.to_string();
                                (ctx.on_bg)(Box::new(move || dev_tools::force_stop_app(&ser, &p)));
                            }
                            let p = pkg.clone();
                            if small_btn(ui, PLAY, ACCENT_GREEN, ctx.pal).clicked() {
                                let ser = serial.to_string();
                                (ctx.on_bg)(Box::new(move || dev_tools::launch_app(&ser, &p)));
                            }
                        });
                    });
                    ui.add_space(4.0);
                }
            });
    });
}

fn small_btn(
    ui: &mut egui::Ui,
    icon: &str,
    color: egui::Color32,
    pal: ThemePalette,
) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(icon).size(12.0).color(color))
            .fill(pal.bg_input)
            .stroke(Stroke::new(1.0_f32, pal.border_subtle))
            .corner_radius(CornerRadius::same(6))
            .min_size(egui::Vec2::new(28.0, 24.0)),
    )
}

fn input_box(ui: &mut egui::Ui, text: &mut String, width: f32, hint: &str, pal: ThemePalette) {
    egui::Frame::new()
        .fill(pal.bg_input)
        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width((width - 20.0).max(90.0));
            ui.add(
                egui::TextEdit::singleline(text)
                    .frame(false)
                    .desired_width(ui.available_width())
                    .hint_text(hint),
            );
        });
}
