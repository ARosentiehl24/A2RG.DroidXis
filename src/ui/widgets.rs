use super::theme::{
    ACCENT_AMBER, ACCENT_CYAN, ACCENT_GREEN, ACCENT_RED, BG_CARD, BG_CARD_ALT, BG_INPUT, BG_PILL,
    BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
};
use eframe::egui::{self, Color32, CornerRadius, Rect, RichText, Sense, Stroke, Vec2};

pub fn card_frame(active: bool) -> egui::Frame {
    egui::Frame::new()
        .fill(if active { BG_CARD_ALT } else { BG_CARD })
        .stroke(Stroke::new(
            1.0_f32,
            if active { ACCENT_CYAN } else { BORDER_SUBTLE },
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
}

pub fn section_title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(11.0).strong().color(TEXT_MUTED));
}

pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.16))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.45)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(color));
        });
}

pub fn status_pill(ui: &mut egui::Ui, name: &str, ok: bool) {
    let color = if ok { ACCENT_GREEN } else { ACCENT_RED };
    badge(
        ui,
        &format!("{name}: {}", if ok { "OK" } else { "ERR" }),
        color,
    );
}

pub fn primary_btn(ui: &mut egui::Ui, label: &str, bg: Color32, fg: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(13.0).strong().color(fg))
            .fill(bg)
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(104.0, 32.0)),
    )
}

pub fn subtle_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(TEXT_PRIMARY))
            .fill(BG_PILL)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn action_chip(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(TEXT_PRIMARY))
            .fill(BG_PILL)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

pub fn pill_choice<T: PartialEq + Copy>(ui: &mut egui::Ui, current: &mut T, value: T, label: &str) {
    let selected = *current == value;
    let fill = if selected {
        ACCENT_CYAN.gamma_multiply(0.22)
    } else {
        BG_PILL
    };
    let stroke = if selected { ACCENT_CYAN } else { BORDER_SUBTLE };
    let text_color = if selected { ACCENT_CYAN } else { TEXT_MUTED };
    let btn = egui::Button::new(RichText::new(label).size(12.0).strong().color(text_color))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, stroke))
        .corner_radius(CornerRadius::same(7))
        .min_size(Vec2::new(0.0, 28.0));
    if ui.add(btn).clicked() {
        *current = value;
    }
}

pub fn toggle_row(ui: &mut egui::Ui, label: &str, on: &mut bool) {
    ui.horizontal(|ui| {
        toggle_switch(ui, on);
        ui.label(RichText::new(label).size(12.5).color(TEXT_PRIMARY));
    });
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn lerp_channel(a: f32, b: f32, t: f32) -> u8 {
    egui::lerp(a..=b, t).round().clamp(0.0, 255.0) as u8
}

pub fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired_size = Vec2::new(36.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let bg = Color32::from_rgb(
            lerp_channel(42.0, 16.0, how_on),
            lerp_channel(49.0, 185.0, how_on),
            lerp_channel(68.0, 129.0, how_on),
        );
        let radius = rect.height() * 0.5;
        ui.painter().rect_filled(rect, radius, bg);
        let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        ui.painter().circle_filled(
            egui::pos2(circle_x, rect.center().y),
            radius - 2.5,
            Color32::WHITE,
        );
    }
    response
}

pub fn battery_bar(ui: &mut egui::Ui, pct: u8) {
    let color = if pct > 50 {
        ACCENT_GREEN
    } else if pct > 20 {
        ACCENT_AMBER
    } else {
        ACCENT_RED
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new("Battery").size(11.0).color(TEXT_MUTED));
        let desired = Vec2::new((ui.available_width() - 42.0).max(80.0), 6.0);
        let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
        ui.painter().rect_filled(rect, 3.0, BG_PILL);
        let fill_w = rect.width() * (f32::from(pct.min(100)) / 100.0);
        let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w, rect.height()));
        ui.painter().rect_filled(fill_rect, 3.0, color);
        ui.label(
            RichText::new(format!("{pct}%"))
                .size(11.0)
                .strong()
                .color(color),
        );
    });
}

pub fn styled_input_row(ui: &mut egui::Ui, text: &mut String, hint: &str, btn_label: &str) -> bool {
    let mut triggered = false;
    let total_w = ui.available_width();
    let btn_w = 92.0_f32;
    let gap = 8.0_f32;
    let input_w = (total_w - btn_w - gap).max(160.0);

    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(BG_INPUT)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.set_width((input_w - 22.0).max(120.0));
                let resp = ui.add(
                    egui::TextEdit::singleline(text)
                        .frame(false)
                        .desired_width(ui.available_width())
                        .hint_text(hint),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    triggered = true;
                }
            });

        let btn = egui::Button::new(
            RichText::new(btn_label)
                .size(12.5)
                .strong()
                .color(Color32::BLACK),
        )
        .fill(ACCENT_CYAN)
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(btn_w, 32.0));
        if ui.add(btn).clicked() {
            triggered = true;
        }
    });
    triggered
}
