use super::theme::{ACCENT_AMBER, ACCENT_CYAN, ACCENT_GREEN, ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY};
use super::widgets::{
    action_chip, badge, battery_bar, card_frame, primary_btn, section_title, styled_input_row,
    subtle_btn,
};
use crate::BgJob;
use crate::adb::{self, DeviceInfo};
use crate::config::MirrorConfig;
use crate::scrcpy_mgr::ScrcpyManager;
use eframe::egui::{self, Color32, CornerRadius, RichText, Vec2};
use egui_phosphor::regular::{
    ARROW_CLOCKWISE, ARROW_LEFT, CAMERA, CLIPBOARD_TEXT, DEVICE_MOBILE, HOUSE, PLAY, POWER,
    SPEAKER_HIGH, SPEAKER_LOW, SQUARES_FOUR, STOP, SUN, WIFI_HIGH,
};

/// Context passed into the Devices tab for dispatching background ADB actions.
pub struct DevicesTabCtx<'a> {
    pub cfg: &'a mut MirrorConfig,
    pub devices: &'a [DeviceInfo],
    pub selected_serial: &'a mut Option<String>,
    pub scrcpy: &'a mut ScrcpyManager,
    pub scrcpy_ok: bool,
    pub text_input: &'a mut String,
    pub url_input: &'a mut String,
    pub on_refresh: &'a mut dyn FnMut(),
    pub on_status: &'a mut dyn FnMut(String, bool),
    pub on_bg: &'a mut dyn FnMut(BgJob),
}

pub fn render(ui: &mut egui::Ui, ctx: &mut DevicesTabCtx<'_>) {
    ui.horizontal(|ui| {
        section_title(ui, "CONNECTED DEVICES");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if subtle_btn(ui, &format!("{ARROW_CLOCKWISE} Scan")).clicked() {
                (ctx.on_refresh)();
            }
            if subtle_btn(ui, &format!("{ARROW_CLOCKWISE} Restart ADB")).clicked() {
                (ctx.on_status)("Restarting ADB server...".to_string(), false);
                (ctx.on_bg)(Box::new(adb::restart_server));
            }
            ui.checkbox(
                &mut ctx.cfg.show_emulators,
                RichText::new("Emulators").size(11.5).color(TEXT_MUTED),
            );
        });
    });
    ui.add_space(8.0);

    if ctx.devices.is_empty() {
        render_empty_state(ui);
    } else {
        for dev in ctx.devices {
            render_device_card(ui, dev, ctx);
            ui.add_space(8.0);
        }
    }

    if let Some(serial) = ctx.selected_serial.clone() {
        render_quick_controls(ui, &serial, ctx);
    }
}

fn render_empty_state(ui: &mut egui::Ui) {
    card_frame(false).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.vertical_centered(|ui| {
            ui.add_space(22.0);
            ui.label(
                RichText::new("No Android devices detected")
                    .size(15.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("Connect via USB with USB Debugging enabled, or use Wi-Fi ADB.")
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
            ui.add_space(14.0);
        });
    });
}

fn render_device_card(ui: &mut egui::Ui, dev: &DeviceInfo, ctx: &mut DevicesTabCtx<'_>) {
    let is_selected = ctx.selected_serial.as_deref() == Some(dev.serial.as_str());
    let is_running = ctx.scrcpy.is_running(&dev.serial);
    let online = dev.state == "device";

    card_frame(is_selected).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let (tile_bg, glyph_color) = if is_running {
                (ACCENT_GREEN.gamma_multiply(0.18), ACCENT_GREEN)
            } else if online {
                (ACCENT_CYAN.gamma_multiply(0.14), ACCENT_CYAN)
            } else {
                (ACCENT_AMBER.gamma_multiply(0.14), ACCENT_AMBER)
            };
            egui::Frame::new()
                .fill(tile_bg)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(11, 9))
                .show(ui, |ui| {
                    ui.label(RichText::new(DEVICE_MOBILE).size(20.0).color(glyph_color));
                });

            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            is_selected,
                            RichText::new(dev.display_name())
                                .size(15.5)
                                .strong()
                                .color(TEXT_PRIMARY),
                        )
                        .clicked()
                    {
                        *ctx.selected_serial = Some(dev.serial.clone());
                    }
                    badge(
                        ui,
                        if dev.is_wireless { "Wi-Fi" } else { "USB" },
                        if dev.is_wireless {
                            ACCENT_CYAN
                        } else {
                            ACCENT_GREEN
                        },
                    );
                    if is_running {
                        badge(ui, "LIVE", ACCENT_GREEN);
                    } else if !online {
                        badge(ui, &dev.state, ACCENT_AMBER);
                    }
                });

                let mut details = vec![dev.serial.clone()];
                if !dev.android_version.is_empty() {
                    details.push(format!("Android {}", dev.android_version));
                }
                if !dev.is_wireless
                    && let Some(ip) = &dev.wifi_ip
                {
                    details.push(ip.clone());
                }
                ui.label(
                    RichText::new(details.join("  •  "))
                        .size(11.5)
                        .color(TEXT_MUTED),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                render_device_actions(ui, dev, is_running, online, ctx);
            });
        });

        if let Some(bat) = dev.battery_pct {
            ui.add_space(10.0);
            battery_bar(ui, bat);
        }
    });
}

fn render_device_actions(
    ui: &mut egui::Ui,
    dev: &DeviceInfo,
    is_running: bool,
    online: bool,
    ctx: &mut DevicesTabCtx<'_>,
) {
    if is_running {
        if primary_btn(ui, &format!("{STOP}  Stop"), ACCENT_RED, Color32::WHITE).clicked() {
            ctx.scrcpy.stop(&dev.serial);
            (ctx.on_status)(format!("Stopped mirroring {}", dev.display_name()), false);
        }
    } else {
        ui.add_enabled_ui(online && ctx.scrcpy_ok, |ui| {
            if primary_btn(ui, &format!("{PLAY}  Mirror"), ACCENT_GREEN, Color32::BLACK).clicked() {
                *ctx.selected_serial = Some(dev.serial.clone());
                match ctx.scrcpy.start(&dev.serial, &dev.display_name(), ctx.cfg) {
                    Ok(m) => (ctx.on_status)(m, false),
                    Err(e) => (ctx.on_status)(e.to_string(), true),
                }
            }
        });
    }

    if dev.is_wireless {
        if subtle_btn(ui, "Disconnect").clicked() {
            let ser = dev.serial.clone();
            ctx.scrcpy.stop(&ser);
            (ctx.on_bg)(Box::new(move || adb::disconnect_wireless(&ser)));
        }
    } else if online
        && let Some(ip) = dev.wifi_ip.clone()
        && subtle_btn(ui, &format!("{WIFI_HIGH} Wi-Fi")).clicked()
    {
        let ser = dev.serial.clone();
        (ctx.on_status)(format!("Enabling Wi-Fi ADB on {ip}:5555..."), false);
        (ctx.on_bg)(Box::new(move || adb::connect_wireless(&ser, &ip)));
    }
}

fn render_quick_controls(ui: &mut egui::Ui, serial: &str, ctx: &mut DevicesTabCtx<'_>) {
    ui.add_space(6.0);
    section_title(ui, "QUICK CONTROLS");
    ui.add_space(8.0);
    card_frame(false).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            for (label, code) in [
                (format!("{ARROW_LEFT} Back"), "4"),
                (format!("{HOUSE} Home"), "3"),
                (format!("{SQUARES_FOUR} Recents"), "187"),
                (format!("{POWER} Power"), "26"),
                (format!("{SUN} Wake"), "224"),
                (format!("{SPEAKER_LOW} Vol -"), "25"),
                (format!("{SPEAKER_HIGH} Vol +"), "24"),
            ] {
                if action_chip(ui, &label).clicked() {
                    let ser = serial.to_string();
                    let kc = code.to_string();
                    (ctx.on_bg)(Box::new(move || {
                        adb::send_keyevent(&ser, &kc).map(|()| format!("Sent {label}"))
                    }));
                }
            }

            if action_chip(ui, &format!("{CAMERA} Screenshot")).clicked() {
                let ser = serial.to_string();
                (ctx.on_status)("Capturing screenshot...".to_string(), false);
                (ctx.on_bg)(Box::new(move || {
                    adb::take_screenshot(&ser).map(|p| format!("Saved: {}", p.display()))
                }));
            }

            if action_chip(ui, &format!("{CLIPBOARD_TEXT} Paste PC")).clicked() {
                let ser = serial.to_string();
                (ctx.on_status)("Pasting PC clipboard to phone...".to_string(), false);
                (ctx.on_bg)(Box::new(move || {
                    let clip = adb::read_pc_clipboard()?;
                    adb::send_text(&ser, &clip).map(|()| "Clipboard sent to device".to_string())
                }));
            }
        });

        ui.add_space(12.0);
        if styled_input_row(
            ui,
            ctx.text_input,
            "Type text to send directly to phone...",
            "Send Text",
        ) && !ctx.text_input.trim().is_empty()
        {
            let txt = ctx.text_input.clone();
            ctx.text_input.clear();
            let ser = serial.to_string();
            (ctx.on_bg)(Box::new(move || {
                adb::send_text(&ser, &txt).map(|()| "Text sent to device".to_string())
            }));
        }

        ui.add_space(8.0);
        if styled_input_row(
            ui,
            ctx.url_input,
            "https://... or myapp://... — open URL / Deep Link",
            "Open URI",
        ) && !ctx.url_input.trim().is_empty()
        {
            let url = ctx.url_input.clone();
            ctx.url_input.clear();
            let ser = serial.to_string();
            (ctx.on_bg)(Box::new(move || adb::open_url(&ser, &url)));
        }
    });
}
