mod adb;
mod config;
mod scrcpy_mgr;

use adb::DeviceInfo;
use config::MirrorConfig;
use eframe::egui::{self, Color32, CornerRadius, Rect, RichText, Sense, Stroke, Vec2};
use scrcpy_mgr::ScrcpyManager;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

const BG_MAIN: Color32 = Color32::from_rgb(11, 13, 18);
const BG_SIDEBAR: Color32 = Color32::from_rgb(15, 18, 26);
const BG_CARD: Color32 = Color32::from_rgb(20, 24, 35);
const BG_CARD_ALT: Color32 = Color32::from_rgb(24, 30, 44);
const BG_INPUT: Color32 = Color32::from_rgb(16, 20, 30);
const BG_PILL: Color32 = Color32::from_rgb(28, 34, 50);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(40, 48, 68);
const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248);
const ACCENT_GREEN: Color32 = Color32::from_rgb(16, 185, 129);
const ACCENT_RED: Color32 = Color32::from_rgb(239, 68, 68);
const ACCENT_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavTab {
    Devices,
    Stream,
    Wireless,
}

enum BgResult {
    Devices(Result<Vec<DeviceInfo>, String>),
    ActionStatus(Result<String, String>),
}

struct DroidXisApp {
    tab: NavTab,
    cfg: MirrorConfig,
    devices: Vec<DeviceInfo>,
    selected_serial: Option<String>,
    scrcpy: ScrcpyManager,
    adb_ok: bool,
    scrcpy_ok: bool,
    status_msg: String,
    status_is_error: bool,
    text_input: String,
    manual_ip: String,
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
            tab: NavTab::Devices,
            cfg: MirrorConfig::load(),
            devices: Vec::new(),
            selected_serial: None,
            scrcpy: ScrcpyManager::default(),
            adb_ok,
            scrcpy_ok,
            status_msg: if adb_ok && scrcpy_ok {
                "Ready • Connect an Android phone via USB or Wi-Fi".to_string()
            } else {
                "Missing dependency: ensure `adb` and `scrcpy` are installed".to_string()
            },
            status_is_error: !(adb_ok && scrcpy_ok),
            text_input: String::new(),
            manual_ip: String::new(),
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

    fn render_devices_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            section_title(ui, "CONNECTED DEVICES");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if subtle_btn(ui, "↻ Scan").clicked() {
                    self.trigger_device_refresh();
                }
                ui.add_space(6.0);
                ui.checkbox(
                    &mut self.cfg.show_emulators,
                    RichText::new("Show emulators").size(11.5).color(TEXT_MUTED),
                );
            });
        });
        ui.add_space(8.0);

        let visible = self.visible_devices();
        if visible.is_empty() {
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
                    ui.add_space(12.0);
                });
            });
        } else {
            for dev in &visible {
                let is_selected = self.selected_serial.as_deref() == Some(dev.serial.as_str());
                let is_running = self.scrcpy.is_running(&dev.serial);
                let online = dev.state == "device";

                let resp = card_frame(is_selected).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let icon_bg = if is_running {
                            ACCENT_GREEN.gamma_multiply(0.18)
                        } else if online {
                            ACCENT_CYAN.gamma_multiply(0.14)
                        } else {
                            ACCENT_AMBER.gamma_multiply(0.14)
                        };
                        let icon_fg = if is_running {
                            ACCENT_GREEN
                        } else if online {
                            ACCENT_CYAN
                        } else {
                            ACCENT_AMBER
                        };
                        egui::Frame::new()
                            .fill(icon_bg)
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(11, 9))
                            .show(ui, |ui| {
                                ui.label(RichText::new("📱").size(18.0).color(icon_fg));
                            });

                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(dev.display_name())
                                        .size(15.5)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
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
                            if !dev.is_wireless {
                                if let Some(ip) = &dev.wifi_ip {
                                    details.push(ip.clone());
                                }
                            }
                            ui.label(
                                RichText::new(details.join("  •  "))
                                    .size(11.5)
                                    .color(TEXT_MUTED),
                            );
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if is_running {
                                if primary_btn(ui, "■  Stop", ACCENT_RED, Color32::WHITE).clicked() {
                                    self.scrcpy.stop(&dev.serial);
                                    self.set_status(
                                        format!("Stopped mirroring {}", dev.display_name()),
                                        false,
                                    );
                                }
                            } else {
                                ui.add_enabled_ui(online && self.scrcpy_ok, |ui| {
                                    if primary_btn(ui, "▶  Mirror", ACCENT_GREEN, Color32::BLACK)
                                        .clicked()
                                    {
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
                                });
                            }

                            if dev.is_wireless {
                                if subtle_btn(ui, "Disconnect").clicked() {
                                    let ser = dev.serial.clone();
                                    self.scrcpy.stop(&ser);
                                    self.run_bg_action(move || adb::disconnect_wireless(&ser));
                                }
                            } else if online {
                                if let Some(ip) = dev.wifi_ip.clone() {
                                    if subtle_btn(ui, "📶 Wi-Fi").clicked() {
                                        let ser = dev.serial.clone();
                                        self.set_status(
                                            format!("Enabling Wi-Fi ADB on {ip}:5555..."),
                                            false,
                                        );
                                        self.run_bg_action(move || adb::connect_wireless(&ser, &ip));
                                    }
                                }
                            }
                        });
                    });

                    if let Some(bat) = dev.battery_pct {
                        ui.add_space(10.0);
                        battery_bar(ui, bat);
                    }
                });

                if resp.response.interact(Sense::click()).clicked() {
                    self.selected_serial = Some(dev.serial.clone());
                }
                ui.add_space(8.0);
            }
        }

        if let Some(serial) = self.selected_serial.clone() {
            ui.add_space(6.0);
            section_title(ui, "QUICK CONTROLS");
            ui.add_space(8.0);
            card_frame(false).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for (label, code) in [
                        ("◀ Back", "4"),
                        ("● Home", "3"),
                        ("▢ Recents", "187"),
                        ("⏻ Power", "26"),
                        ("☀ Wake", "224"),
                        ("🔉 Vol -", "25"),
                        ("🔊 Vol +", "24"),
                    ] {
                        if action_chip(ui, label).clicked() {
                            let ser = serial.clone();
                            let kc = code.to_string();
                            self.run_bg_action(move || {
                                adb::send_keyevent(&ser, &kc).map(|()| format!("Sent {label}"))
                            });
                        }
                    }

                    if action_chip(ui, "📷 Screenshot").clicked() {
                        let ser = serial.clone();
                        self.set_status("Capturing screenshot...", false);
                        self.run_bg_action(move || {
                            adb::take_screenshot(&ser)
                                .map(|p| format!("Saved: {}", p.display()))
                        });
                    }
                });

                ui.add_space(12.0);
                let send_triggered = styled_input_row(
                    ui,
                    &mut self.text_input,
                    "Type text to send directly to phone...",
                    "Send Text",
                );
                if send_triggered && !self.text_input.trim().is_empty() {
                    let txt = self.text_input.clone();
                    self.text_input.clear();
                    let ser = serial.clone();
                    self.run_bg_action(move || {
                        adb::send_text(&ser, &txt).map(|()| "Text sent to device".to_string())
                    });
                }
            });
        }
    }

    fn render_stream_tab(&mut self, ui: &mut egui::Ui) {
        section_title(ui, "BEHAVIOR & WINDOW");
        ui.add_space(8.0);
        card_frame(false).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let col_w = (ui.available_width() - 20.0) / 2.0;
            egui::Grid::new("toggles_grid")
                .num_columns(2)
                .min_col_width(col_w)
                .max_col_width(col_w)
                .spacing([20.0, 12.0])
                .show(ui, |ui| {
                    toggle_row(ui, "Always on top", &mut self.cfg.always_on_top);
                    toggle_row(ui, "Stay awake while plugged", &mut self.cfg.stay_awake);
                    ui.end_row();

                    toggle_row(ui, "Turn phone screen off", &mut self.cfg.turn_screen_off);
                    toggle_row(ui, "Forward device audio", &mut self.cfg.enable_audio);
                    ui.end_row();

                    toggle_row(ui, "Wayland / NVIDIA X11 fix", &mut self.cfg.wayland_x11_fix);
                    toggle_row(ui, "Record MP4 to ~/Videos", &mut self.cfg.record_on_mirror);
                    ui.end_row();
                });
        });

        ui.add_space(14.0);
        section_title(ui, "VIDEO QUALITY");
        ui.add_space(8.0);
        card_frame(false).show(ui, |ui| {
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
                    pill_choice(ui, &mut self.cfg.max_size, val, label);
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
                    pill_choice(ui, &mut self.cfg.max_fps, val, label);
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
                    pill_choice(ui, &mut self.cfg.bitrate_mbps, val, label);
                }
            });
        });
    }

    fn render_wireless_tab(&mut self, ui: &mut egui::Ui) {
        section_title(ui, "CONNECT VIA IP ADDRESS");
        ui.add_space(8.0);
        card_frame(false).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(
                    "Connect directly to an Android device already listening on TCP/IP (e.g. 192.168.1.50 or 192.168.1.50:5555).",
                )
                .size(12.0)
                .color(TEXT_MUTED),
            );
            ui.add_space(10.0);
            let triggered = styled_input_row(
                ui,
                &mut self.manual_ip,
                "192.168.80.45:5555",
                "Connect",
            );
            if triggered && !self.manual_ip.trim().is_empty() {
                let raw = self.manual_ip.trim().to_string();
                let target = if raw.contains(':') {
                    raw
                } else {
                    format!("{raw}:5555")
                };
                self.set_status(format!("Connecting to {target}..."), false);
                self.run_bg_action(move || {
                    let out = std::process::Command::new("adb")
                        .args(["connect", &target])
                        .output()
                        .map_err(|e| format!("adb connect failed: {e}"))?;
                    let msg = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if msg.to_lowercase().contains("connected") {
                        Ok(msg)
                    } else {
                        Err(if msg.is_empty() {
                            String::from_utf8_lossy(&out.stderr).trim().to_string()
                        } else {
                            msg
                        })
                    }
                });
            }
        });

        ui.add_space(14.0);
        section_title(ui, "HOW 1-CLICK WI-FI WORKS");
        ui.add_space(8.0);
        card_frame(false).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(
                    "1. Plug in your phone via USB once.\n2. In the Devices tab, click \"📶 Wi-Fi\" on your phone card.\n3. Unplug the USB cable — your phone stays connected over Wi-Fi.",
                )
                .size(12.5)
                .color(TEXT_PRIMARY),
            );
        });
    }
}

impl eframe::App for DroidXisApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        for (serial, code) in self.scrcpy.poll_exited() {
            let msg = match code {
                Some(0) | None => format!("Mirroring closed ({serial})"),
                Some(c) => format!("scrcpy exited with code {c} ({serial})"),
            };
            self.set_status(msg, code.is_some_and(|c| c != 0));
        }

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

        if self.last_poll.elapsed() >= Duration::from_secs(3) {
            self.trigger_device_refresh();
        }
        ctx.request_repaint_after(Duration::from_millis(350));

        self.handle_dropped_apks(ctx);

        let cfg_before = self.cfg.clone();

        // Left Sidebar
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(184.0)
            .frame(
                egui::Frame::new()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("DroidXis")
                            .size(20.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    badge(ui, "v0.1", ACCENT_CYAN);
                });
                ui.label(
                    RichText::new("Android Studio & Mirror")
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                ui.add_space(18.0);

                nav_item(ui, &mut self.tab, NavTab::Devices, "📱  Devices");
                ui.add_space(4.0);
                nav_item(ui, &mut self.tab, NavTab::Stream, "🎛  Stream");
                ui.add_space(4.0);
                nav_item(ui, &mut self.tab, NavTab::Wireless, "📶  Wi-Fi ADB");

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        status_pill(ui, "adb", self.adb_ok);
                        status_pill(ui, "scrcpy", self.scrcpy_ok);
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Drop .apk to install")
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                });
            });

        // Bottom Status Bar
        egui::TopBottomPanel::bottom("statusbar")
            .frame(
                egui::Frame::new()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(18, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let dot_color = if self.status_is_error {
                        ACCENT_RED
                    } else {
                        ACCENT_GREEN
                    };
                    ui.colored_label(dot_color, "●");
                    ui.label(
                        RichText::new(&self.status_msg)
                            .size(12.0)
                            .color(TEXT_PRIMARY),
                    );
                });
            });

        // Main Content Area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG_MAIN)
                    .inner_margin(egui::Margin::same(20)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match self.tab {
                        NavTab::Devices => self.render_devices_tab(ui),
                        NavTab::Stream => self.render_stream_tab(ui),
                        NavTab::Wireless => self.render_wireless_tab(ui),
                    }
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

fn nav_item(ui: &mut egui::Ui, current: &mut NavTab, target: NavTab, label: &str) {
    let selected = *current == target;
    let fill = if selected {
        ACCENT_CYAN.gamma_multiply(0.16)
    } else {
        Color32::TRANSPARENT
    };
    let text_color = if selected { ACCENT_CYAN } else { TEXT_MUTED };
    let stroke = if selected {
        Stroke::new(1.0_f32, ACCENT_CYAN.gamma_multiply(0.4))
    } else {
        Stroke::NONE
    };
    let btn = egui::Button::new(RichText::new(label).size(13.5).strong().color(text_color))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(ui.available_width(), 34.0));
    if ui.add(btn).clicked() {
        *current = target;
    }
}

fn styled_input_row(
    ui: &mut egui::Ui,
    text: &mut String,
    hint: &str,
    btn_label: &str,
) -> bool {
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
                ui.set_width(input_w - 22.0);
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

        let btn = egui::Button::new(RichText::new(btn_label).size(12.5).strong().color(Color32::BLACK))
            .fill(ACCENT_CYAN)
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(btn_w, 32.0));
        if ui.add(btn).clicked() {
            triggered = true;
        }
    });
    triggered
}

fn section_title(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(11.0)
            .strong()
            .color(TEXT_MUTED),
    );
}

fn card_frame(active: bool) -> egui::Frame {
    egui::Frame::new()
        .fill(if active { BG_CARD_ALT } else { BG_CARD })
        .stroke(Stroke::new(
            1.0_f32,
            if active { ACCENT_CYAN } else { BORDER_SUBTLE },
        ))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
}

fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(color.gamma_multiply(0.16))
        .stroke(Stroke::new(1.0_f32, color.gamma_multiply(0.45)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).strong().color(color));
        });
}

fn status_pill(ui: &mut egui::Ui, name: &str, ok: bool) {
    let color = if ok { ACCENT_GREEN } else { ACCENT_RED };
    badge(
        ui,
        &format!("{name}: {}", if ok { "OK" } else { "ERR" }),
        color,
    );
}

fn primary_btn(ui: &mut egui::Ui, label: &str, bg: Color32, fg: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(13.0).strong().color(fg))
            .fill(bg)
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(104.0, 32.0)),
    )
}

fn subtle_btn(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(TEXT_PRIMARY))
            .fill(BG_PILL)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 28.0)),
    )
}

fn action_chip(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(12.0).color(TEXT_PRIMARY))
            .fill(BG_PILL)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

fn pill_choice<T: PartialEq + Copy>(ui: &mut egui::Ui, current: &mut T, value: T, label: &str) {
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

fn toggle_row(ui: &mut egui::Ui, label: &str, on: &mut bool) {
    ui.horizontal(|ui| {
        toggle_switch(ui, on);
        ui.label(RichText::new(label).size(12.5).color(TEXT_PRIMARY));
    });
}

fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired_size = Vec2::new(36.0, 20.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let bg = Color32::from_rgb(
            egui::lerp(42.0..=16.0, how_on) as u8,
            egui::lerp(49.0..=185.0, how_on) as u8,
            egui::lerp(68.0..=129.0, how_on) as u8,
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

fn battery_bar(ui: &mut egui::Ui, pct: u8) {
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
        let fill_w = rect.width() * (pct.min(100) as f32 / 100.0);
        let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w, rect.height()));
        ui.painter().rect_filled(fill_rect, 3.0, color);
        ui.label(RichText::new(format!("{pct}%")).size(11.0).strong().color(color));
    });
}

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_MAIN;
    visuals.window_fill = BG_CARD;
    visuals.widgets.inactive.bg_fill = BG_PILL;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 50, 72);
    visuals.widgets.active.bg_fill = Color32::from_rgb(52, 62, 88);
    visuals.selection.bg_fill = ACCENT_CYAN.gamma_multiply(0.32);
    ctx.set_visuals(visuals);
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([780.0, 520.0])
            .with_min_inner_size([680.0, 440.0])
            .with_title("DroidXis"),
        ..Default::default()
    };
    eframe::run_native(
        "DroidXis",
        options,
        Box::new(|cc| Ok(Box::new(DroidXisApp::new(cc)))),
    )
}
