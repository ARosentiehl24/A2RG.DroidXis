mod adb;
mod config;
mod scrcpy_mgr;

use adb::DeviceInfo;
use config::MirrorConfig;
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use scrcpy_mgr::ScrcpyManager;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

const BG_MAIN: Color32 = Color32::from_rgb(15, 17, 23);
const BG_CARD: Color32 = Color32::from_rgb(24, 27, 36);
const BG_CARD_ACTIVE: Color32 = Color32::from_rgb(28, 35, 49);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(44, 50, 66);
const ACCENT_BLUE: Color32 = Color32::from_rgb(56, 189, 248);
const ACCENT_GREEN: Color32 = Color32::from_rgb(16, 185, 129);
const ACCENT_RED: Color32 = Color32::from_rgb(239, 68, 68);
const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);

enum BgResult {
    Devices(Result<Vec<DeviceInfo>, String>),
    ActionStatus(Result<String, String>),
}

struct DroidXisApp {
    cfg: MirrorConfig,
    devices: Vec<DeviceInfo>,
    selected_serial: Option<String>,
    scrcpy: ScrcpyManager,
    adb_ok: bool,
    scrcpy_ok: bool,
    status_msg: String,
    status_is_error: bool,
    text_input: String,
    rx: Receiver<BgResult>,
    tx: mpsc::Sender<BgResult>,
    last_poll: Instant,
    is_polling: bool,
}

impl DroidXisApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_theme(&cc.egui_ctx);
        let (adb_ok, scrcpy_ok) = adb::check_binaries();
        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            cfg: MirrorConfig::load(),
            devices: Vec::new(),
            selected_serial: None,
            scrcpy: ScrcpyManager::default(),
            adb_ok,
            scrcpy_ok,
            status_msg: if adb_ok && scrcpy_ok {
                "Ready • Connect an Android phone via USB or Wi-Fi".to_string()
            } else {
                "Missing dependency: ensure both `adb` and `scrcpy` are installed".to_string()
            },
            status_is_error: !(adb_ok && scrcpy_ok),
            text_input: String::new(),
            rx,
            tx,
            last_poll: Instant::now() - Duration::from_secs(10),
            is_polling: false,
        };
        app.trigger_device_refresh();
        app
    }

    fn set_status(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_msg = msg.into();
        self.status_is_error = is_error;
    }

    fn trigger_device_refresh(&mut self) {
        if self.is_polling || !self.adb_ok {
            return;
        }
        self.is_polling = true;
        self.last_poll = Instant::now();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let res = adb::list_devices();
            let _ = tx.send(BgResult::Devices(res));
        });
    }

    fn run_bg_action<F>(&self, f: F)
    where
        F: FnOnce() -> Result<String, String> + Send + 'static,
    {
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(BgResult::ActionStatus(f()));
        });
    }

    fn visible_devices(&self) -> Vec<DeviceInfo> {
        self.devices
            .iter()
            .filter(|d| self.cfg.show_emulators || !d.is_emulator)
            .cloned()
            .collect()
    }

    fn ensure_selection(&mut self) {
        let visible = self.visible_devices();
        if visible.is_empty() {
            self.selected_serial = None;
            return;
        }
        let still_present = self
            .selected_serial
            .as_ref()
            .is_some_and(|s| visible.iter().any(|d| &d.serial == s));
        if !still_present {
            self.selected_serial = visible
                .iter()
                .find(|d| d.state == "device")
                .or_else(|| visible.first())
                .map(|d| d.serial.clone());
        }
    }

    fn handle_dropped_apks(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let Some(serial) = self.selected_serial.clone() else {
            self.set_status("Select an online device before dropping an APK", true);
            return;
        };
        for file in dropped {
            if let Some(path) = file.path {
                if path.extension().and_then(|e| e.to_str()) == Some("apk") {
                    self.set_status(format!("Installing {}...", path.display()), false);
                    let ser = serial.clone();
                    self.run_bg_action(move || adb::install_apk(&ser, &path));
                } else {
                    self.set_status("Only .apk files can be installed via drop", true);
                }
            }
        }
    }
}

impl eframe::App for DroidXisApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll exited scrcpy processes
        for (serial, code) in self.scrcpy.poll_exited() {
            let msg = match code {
                Some(0) | None => format!("Mirroring closed ({serial})"),
                Some(c) => format!("scrcpy exited with code {c} ({serial})"),
            };
            self.set_status(msg, code.is_some_and(|c| c != 0));
        }

        // Drain background results
        while let Ok(item) = self.rx.try_recv() {
            match item {
                BgResult::Devices(res) => {
                    self.is_polling = false;
                    match res {
                        Ok(list) => {
                            self.devices = list;
                            self.ensure_selection();
                        }
                        Err(err) => self.set_status(err, true),
                    }
                }
                BgResult::ActionStatus(res) => match res {
                    Ok(msg) => {
                        self.set_status(msg, false);
                        self.trigger_device_refresh();
                    }
                    Err(err) => self.set_status(err, true),
                },
            }
        }

        // Auto-poll every 3 seconds
        if self.last_poll.elapsed() >= Duration::from_secs(3) {
            self.trigger_device_refresh();
        }
        ctx.request_repaint_after(Duration::from_millis(400));

        self.handle_dropped_apks(ctx);

        let cfg_before = self.cfg.clone();

        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(BG_MAIN)
                    .inner_margin(egui::Margin::symmetric(18, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("DroidXis")
                            .size(22.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    ui.label(
                        RichText::new("Android Mirror & Control")
                            .size(13.0)
                            .color(TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("↻ Refresh").clicked() {
                            self.trigger_device_refresh();
                        }
                        ui.checkbox(&mut self.cfg.show_emulators, "Show emulators");
                        status_pill(ui, "scrcpy", self.scrcpy_ok);
                        status_pill(ui, "adb", self.adb_ok);
                    });
                });
            });

        egui::TopBottomPanel::bottom("statusbar")
            .frame(
                egui::Frame::new()
                    .fill(BG_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let dot_color = if self.status_is_error {
                        ACCENT_RED
                    } else {
                        ACCENT_GREEN
                    };
                    ui.colored_label(dot_color, "●");
                    ui.label(RichText::new(&self.status_msg).size(12.5).color(Color32::LIGHT_GRAY));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("Drop .apk anywhere to install")
                                .size(11.5)
                                .color(TEXT_MUTED),
                        );
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG_MAIN)
                    .inner_margin(egui::Margin::symmetric(18, 8)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 12.0);

                    // 1. Connected Devices Section
                    ui.label(
                        RichText::new("DEVICES")
                            .size(11.5)
                            .strong()
                            .color(TEXT_MUTED),
                    );

                    let visible = self.visible_devices();
                    if visible.is_empty() {
                        card_frame(false).show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new("No Android devices detected")
                                        .size(15.0)
                                        .color(Color32::WHITE),
                                );
                                ui.label(
                                    RichText::new(
                                        "Enable USB Debugging on your phone and connect via USB cable.",
                                    )
                                    .size(12.5)
                                    .color(TEXT_MUTED),
                                );
                                ui.add_space(10.0);
                            });
                        });
                    } else {
                        for dev in &visible {
                            let is_selected =
                                self.selected_serial.as_deref() == Some(dev.serial.as_str());
                            let is_running = self.scrcpy.is_running(&dev.serial);
                            let online = dev.state == "device";

                            card_frame(is_selected).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    // Left info column
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            if ui
                                                .selectable_label(
                                                    is_selected,
                                                    RichText::new(dev.display_name())
                                                        .size(16.0)
                                                        .strong()
                                                        .color(Color32::WHITE),
                                                )
                                                .clicked()
                                            {
                                                self.selected_serial = Some(dev.serial.clone());
                                            }
                                            badge(
                                                ui,
                                                if dev.is_wireless { "Wi-Fi" } else { "USB" },
                                                if dev.is_wireless {
                                                    ACCENT_BLUE
                                                } else {
                                                    ACCENT_GREEN
                                                },
                                            );
                                            if !online {
                                                badge(ui, &dev.state, ACCENT_AMBER);
                                            }
                                            if is_running {
                                                badge(ui, "MIRRORING", ACCENT_GREEN);
                                            }
                                        });

                                        let mut meta = vec![format!("ID: {}", dev.serial)];
                                        if !dev.android_version.is_empty() {
                                            meta.push(format!("Android {}", dev.android_version));
                                        }
                                        if let Some(bat) = dev.battery_pct {
                                            meta.push(format!("Battery {bat}%"));
                                        }
                                        if let Some(ip) = &dev.wifi_ip {
                                            meta.push(format!("IP {ip}"));
                                        }
                                        ui.label(
                                            RichText::new(meta.join("  •  "))
                                                .size(12.0)
                                                .color(TEXT_MUTED),
                                        );
                                    });

                                    // Right action buttons
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if is_running {
                                                if danger_btn(ui, "■ Stop").clicked() {
                                                    self.scrcpy.stop(&dev.serial);
                                                    self.set_status(
                                                        format!("Stopped mirroring {}", dev.display_name()),
                                                        false,
                                                    );
                                                }
                                            } else {
                                                let btn = egui::Button::new(
                                                    RichText::new("▶ Mirror")
                                                        .strong()
                                                        .color(Color32::BLACK),
                                                )
                                                .fill(ACCENT_GREEN)
                                                .corner_radius(CornerRadius::same(8))
                                                .min_size(Vec2::new(92.0, 32.0));
                                                if ui.add_enabled(online && self.scrcpy_ok, btn).clicked() {
                                                    self.selected_serial = Some(dev.serial.clone());
                                                    match self.scrcpy.start(
                                                        &dev.serial,
                                                        &dev.display_name(),
                                                        &self.cfg,
                                                    ) {
                                                        Ok(m) => self.set_status(m, false),
                                                        Err(e) => self.set_status(e, true),
                                                    }
                                                }
                                            }

                                            if dev.is_wireless {
                                                if ui.button("Disconnect Wi-Fi").clicked() {
                                                    let ser = dev.serial.clone();
                                                    self.scrcpy.stop(&ser);
                                                    self.run_bg_action(move || {
                                                        adb::disconnect_wireless(&ser)
                                                    });
                                                }
                                            } else if online {
                                                if let Some(ip) = dev.wifi_ip.clone() {
                                                    if ui.button("📶 Go Wireless").clicked() {
                                                        let ser = dev.serial.clone();
                                                        self.set_status(
                                                            format!("Enabling Wi-Fi ADB on {ip}:5555..."),
                                                            false,
                                                        );
                                                        self.run_bg_action(move || {
                                                            adb::connect_wireless(&ser, &ip)
                                                        });
                                                    }
                                                }
                                            }
                                        },
                                    );
                                });
                            });
                        }
                    }

                    // 2. Quick Controls for Selected Device
                    if let Some(serial) = self.selected_serial.clone() {
                        ui.label(
                            RichText::new("QUICK CONTROLS")
                                .size(11.5)
                                .strong()
                                .color(TEXT_MUTED),
                        );
                        card_frame(false).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for (label, code) in [
                                    ("◀ Back", "4"),
                                    ("● Home", "3"),
                                    ("▢ Recents", "187"),
                                    ("⏻ Power", "26"),
                                    ("☀ Wake", "224"),
                                    ("🔉 Vol -", "25"),
                                    ("🔊 Vol +", "24"),
                                ] {
                                    if ui.button(label).clicked() {
                                        let ser = serial.clone();
                                        let kc = code.to_string();
                                        self.run_bg_action(move || {
                                            adb::send_keyevent(&ser, &kc)
                                                .map(|()| format!("Sent {label}"))
                                        });
                                    }
                                }

                                if ui.button("📷 Screenshot").clicked() {
                                    let ser = serial.clone();
                                    self.set_status("Capturing screenshot...", false);
                                    self.run_bg_action(move || {
                                        adb::take_screenshot(&ser)
                                            .map(|p| format!("Saved screenshot: {}", p.display()))
                                    });
                                }
                            });

                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Send text:").color(TEXT_MUTED));
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut self.text_input)
                                        .desired_width(280.0)
                                        .hint_text("Type text to send to phone..."),
                                );
                                let enter =
                                    resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                if (ui.button("Send").clicked() || enter)
                                    && !self.text_input.trim().is_empty()
                                {
                                    let txt = self.text_input.clone();
                                    self.text_input.clear();
                                    let ser = serial.clone();
                                    self.run_bg_action(move || {
                                        adb::send_text(&ser, &txt)
                                            .map(|()| "Text sent to device".to_string())
                                    });
                                }
                            });
                        });
                    }

                    // 3. Mirror Settings
                    ui.label(
                        RichText::new("MIRROR SETTINGS")
                            .size(11.5)
                            .strong()
                            .color(TEXT_MUTED),
                    );
                    card_frame(false).show(ui, |ui| {
                        egui::Grid::new("settings_grid")
                            .num_columns(3)
                            .spacing([24.0, 8.0])
                            .show(ui, |ui| {
                                ui.checkbox(&mut self.cfg.always_on_top, "Always on top");
                                ui.checkbox(&mut self.cfg.stay_awake, "Stay awake");
                                ui.checkbox(&mut self.cfg.turn_screen_off, "Turn phone screen off");
                                ui.end_row();

                                ui.checkbox(&mut self.cfg.enable_audio, "Forward audio");
                                ui.checkbox(
                                    &mut self.cfg.wayland_x11_fix,
                                    "Wayland/NVIDIA X11 fix",
                                );
                                ui.checkbox(&mut self.cfg.record_on_mirror, "Record MP4 to ~/Videos");
                                ui.end_row();
                            });

                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Resolution:").color(TEXT_MUTED));
                            egui::ComboBox::from_id_salt("res_combo")
                                .selected_text(if self.cfg.max_size == 0 {
                                    "Native".to_string()
                                } else {
                                    format!("{}p", self.cfg.max_size)
                                })
                                .show_ui(ui, |ui| {
                                    for (val, label) in [
                                        (0, "Native"),
                                        (1920, "1920p"),
                                        (1280, "1280p (Fast)"),
                                        (1080, "1080p"),
                                        (720, "720p"),
                                    ] {
                                        ui.selectable_value(&mut self.cfg.max_size, val, label);
                                    }
                                });

                            ui.add_space(12.0);
                            ui.label(RichText::new("FPS:").color(TEXT_MUTED));
                            egui::ComboBox::from_id_salt("fps_combo")
                                .selected_text(if self.cfg.max_fps == 0 {
                                    "Default".to_string()
                                } else {
                                    format!("{} fps", self.cfg.max_fps)
                                })
                                .show_ui(ui, |ui| {
                                    for val in [0, 30, 60, 90, 120] {
                                        let label = if val == 0 {
                                            "Default".to_string()
                                        } else {
                                            format!("{val} fps")
                                        };
                                        ui.selectable_value(&mut self.cfg.max_fps, val, label);
                                    }
                                });

                            ui.add_space(12.0);
                            ui.label(RichText::new("Bitrate:").color(TEXT_MUTED));
                            egui::ComboBox::from_id_salt("bitrate_combo")
                                .selected_text(format!("{} Mbps", self.cfg.bitrate_mbps))
                                .show_ui(ui, |ui| {
                                    for val in [4, 8, 12, 16, 24] {
                                        ui.selectable_value(
                                            &mut self.cfg.bitrate_mbps,
                                            val,
                                            format!("{val} Mbps"),
                                        );
                                    }
                                });
                        });
                    });
                });
            });

        if self.cfg != cfg_before {
            self.cfg.save();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.scrcpy.stop_all();
    }
}

fn card_frame(active: bool) -> egui::Frame {
    egui::Frame::new()
        .fill(if active { BG_CARD_ACTIVE } else { BG_CARD })
        .stroke(Stroke::new(
            1.0_f32,
            if active { ACCENT_BLUE } else { BORDER_SUBTLE },
        ))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(14))
}

fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.16))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.5)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(color));
        });
}

fn status_pill(ui: &mut egui::Ui, name: &str, ok: bool) {
    let color = if ok { ACCENT_GREEN } else { ACCENT_RED };
    badge(ui, &format!("{name}: {}", if ok { "OK" } else { "MISSING" }), color);
}

fn danger_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let btn = egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
        .fill(ACCENT_RED)
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(88.0, 32.0));
    ui.add(btn)
}

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_MAIN;
    visuals.window_fill = BG_CARD;
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(35, 40, 54);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(47, 54, 72);
    visuals.widgets.active.bg_fill = Color32::from_rgb(56, 65, 86);
    visuals.selection.bg_fill = ACCENT_BLUE.gamma_multiply(0.35);
    ctx.set_visuals(visuals);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([740.0, 620.0])
            .with_min_inner_size([560.0, 460.0])
            .with_title("DroidXis"),
        ..Default::default()
    };
    eframe::run_native(
        "DroidXis",
        options,
        Box::new(|cc| Ok(Box::new(DroidXisApp::new(cc)))),
    )
}
