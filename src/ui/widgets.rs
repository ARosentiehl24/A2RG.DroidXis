use super::theme::{
    ACCENT_AMBER, ACCENT_GREEN, ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY, ThemePalette,
};
use eframe::egui::{self, Color32, CornerRadius, Rect, RichText, Sense, Stroke, Vec2};

pub fn card_frame(active: bool, pal: ThemePalette) -> egui::Frame {
    egui::Frame::new()
        .fill(if active { pal.bg_card_alt } else { pal.bg_card })
        .stroke(Stroke::new(
            1.0_f32,
            if active {
                pal.accent
            } else {
                pal.border_subtle
            },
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

/// Animated pulsing badge used for active mirroring/logcat sessions.
pub fn pulsing_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let t = ui.input(|i| i.time);
    #[allow(clippy::cast_possible_truncation)]
    let pulse = ((t * 4.0).sin() as f32).mul_add(0.5, 0.5);
    let alpha = 0.45 + 0.55 * pulse;

    egui::Frame::new()
        .fill(color.gamma_multiply(0.18))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.55)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
                ui.painter()
                    .circle_filled(dot_rect.center(), 3.2, color.gamma_multiply(alpha));
                ui.label(RichText::new(text).size(10.5).strong().color(color));
            });
        });
    ui.ctx().request_repaint();
}

/// Vector phone silhouette showing live/online/offline state with subtle screen glow.
pub fn phone_silhouette(ui: &mut egui::Ui, online: bool, is_running: bool, pal: ThemePalette) {
    let size = Vec2::new(34.0, 48.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    let frame_color = if is_running {
        ACCENT_GREEN
    } else if online {
        pal.accent
    } else {
        ACCENT_AMBER
    };

    painter.rect(
        rect,
        CornerRadius::same(7),
        pal.bg_input,
        Stroke::new(1.5_f32, frame_color.gamma_multiply(0.8)),
        egui::StrokeKind::Middle,
    );

    let screen = rect.shrink2(Vec2::new(4.0, 6.0));
    let screen_fill = if is_running {
        let t = ui.input(|i| i.time);
        #[allow(clippy::cast_possible_truncation)]
        let glow = ((t * 2.5).sin() as f32).mul_add(0.12, 0.28);
        ACCENT_GREEN.gamma_multiply(glow)
    } else if online {
        pal.accent.gamma_multiply(0.15)
    } else {
        pal.bg_pill
    };
    painter.rect_filled(screen, CornerRadius::same(4), screen_fill);

    // Top camera dot
    painter.circle_filled(
        egui::pos2(rect.center().x, rect.top() + 3.2),
        1.3,
        frame_color.gamma_multiply(0.7),
    );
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

pub fn subtle_btn(ui: &mut egui::Ui, label: &str, pal: ThemePalette) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(TEXT_PRIMARY))
            .fill(pal.bg_pill)
            .stroke(Stroke::new(1.0_f32, pal.border_subtle))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

pub fn action_chip(ui: &mut egui::Ui, label: &str, pal: ThemePalette) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(TEXT_PRIMARY))
            .fill(pal.bg_pill)
            .stroke(Stroke::new(1.0_f32, pal.border_subtle))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

pub fn pill_choice<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    current: &mut T,
    value: T,
    label: &str,
    pal: ThemePalette,
) {
    let selected = *current == value;
    let fill = if selected {
        pal.accent.gamma_multiply(0.22)
    } else {
        pal.bg_pill
    };
    let stroke = if selected {
        pal.accent
    } else {
        pal.border_subtle
    };
    let text_color = if selected { pal.accent } else { TEXT_MUTED };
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

pub fn battery_bar(ui: &mut egui::Ui, pct: u8, pal: ThemePalette) {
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
        ui.painter().rect_filled(rect, 3.0, pal.bg_pill);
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

pub fn styled_input_row(
    ui: &mut egui::Ui,
    text: &mut String,
    hint: &str,
    btn_label: &str,
    pal: ThemePalette,
) -> bool {
    let mut triggered = false;
    let total_w = ui.available_width();
    let btn_w = 92.0_f32;
    let gap = 8.0_f32;
    let input_w = (total_w - btn_w - gap).max(160.0);

    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(pal.bg_input)
            .stroke(Stroke::new(1.0_f32, pal.border_subtle))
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
        .fill(pal.accent)
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(btn_w, 32.0));
        if ui.add(btn).clicked() {
            triggered = true;
        }
    });
    triggered
}
