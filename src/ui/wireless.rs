use super::theme::{TEXT_MUTED, TEXT_PRIMARY, ThemePalette};
use super::widgets::{card_frame, section_title, styled_input_row};
use crate::BgJob;
use crate::adb;
use eframe::egui::{self, RichText};

pub fn render(
    ui: &mut egui::Ui,
    manual_ip: &mut String,
    pal: ThemePalette,
    on_status: &mut dyn FnMut(String, bool),
    on_bg: &mut dyn FnMut(BgJob),
) {
    section_title(ui, "CONNECT VIA IP ADDRESS");
    ui.add_space(8.0);
    card_frame(false, pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(
                "Connect directly to an Android device listening on TCP/IP (e.g. 192.168.1.50 or 192.168.1.50:5555).",
            )
            .size(12.0)
            .color(TEXT_MUTED),
        );
        ui.add_space(10.0);
        if styled_input_row(ui, manual_ip, "192.168.80.45:5555", "Connect", pal)
            && !manual_ip.trim().is_empty()
        {
            let target = manual_ip.trim().to_string();
            on_status(format!("Connecting to {target}..."), false);
            on_bg(Box::new(move || adb::connect_ip(&target)));
        }
    });

    ui.add_space(14.0);
    section_title(ui, "HOW 1-CLICK WI-FI WORKS");
    ui.add_space(8.0);
    card_frame(false, pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(
            RichText::new(
                "1. Plug in your phone via USB once.\n2. In the Devices tab, click \"Wi-Fi\" on your phone card.\n3. Unplug the USB cable — your phone stays connected over Wi-Fi.",
            )
            .size(12.5)
            .color(TEXT_PRIMARY),
        );
    });
}
