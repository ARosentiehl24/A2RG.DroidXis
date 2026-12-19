#![warn(clippy::all, clippy::pedantic)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod adb;
mod config;
mod dev_tools;
mod error;
mod logcat;
mod platform;
mod scrcpy_mgr;
mod ui;

use adb::DeviceInfo;
use config::MirrorConfig;
use dev_tools::ReverseRule;
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2};
use egui_phosphor::regular::{
    DEVICE_MOBILE, GEAR, IMAGE, PACKAGE, SLIDERS, TERMINAL_WINDOW, WIFI_HIGH,
};
use error::DroidXisError;
use logcat::{LogLevel, LogcatManager};
use scrcpy_mgr::ScrcpyManager;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};
use ui::apps::DevTabCtx;
use ui::devices::DevicesTabCtx;
use ui::gallery::{self, MediaItem};
use ui::logcat::LogcatTabCtx;
use ui::theme::{
    ACCENT_GREEN, ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY, ThemePalette, apply_palette, init_fonts,
};
use ui::widgets::{badge, status_pill};

pub type BgJob = Box<dyn FnOnce() -> Result<String, DroidXisError> + Send>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavTab {
    Devices,
    DevTools,
    Logcat,
    Gallery,
    Stream,
    Wireless,
    Settings,
}

enum BgResult {
    Devices(Result<Vec<DeviceInfo>, DroidXisError>),
    DevData(Result<(Vec<String>, Vec<ReverseRule>), DroidXisError>),
    ActionStatus(Result<String, DroidXisError>),
}

#[allow(clippy::struct_excessive_bools)]
struct DroidXisApp {
    tab: NavTab,
    cfg: MirrorConfig,
    devices: Vec<DeviceInfo>,
    selected_serial: Option<String>,
    scrcpy: ScrcpyManager,
    logcat: LogcatManager,
    adb_ok: bool,
    scrcpy_ok: bool,
    status_msg: String,
    status_is_error: bool,
    text_input: String,
    url_input: String,
    manual_ip: String,
    log_package: String,
    log_search: String,
    log_level: LogLevel,
    log_auto_scroll: bool,
    user_packages: Vec<String>,
    app_filter: String,
    reverse_rules: Vec<ReverseRule>,
    reverse_port_input: String,
    dev_show_taps: bool,
    dev_layout_bounds: bool,
    dev_dark_mode: bool,
    gallery_items: Vec<MediaItem>,
    rx: Receiver<BgResult>,
    tx: mpsc::Sender<BgResult>,
    last_poll: Instant,
    is_polling: bool,
}

impl DroidXisApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let cfg = MirrorConfig::load();
        init_fonts(&cc.egui_ctx);
        apply_palette(&cc.egui_ctx, ThemePalette::for_theme(cfg.theme));

        let (adb_ok, scrcpy_ok) = adb::check_binaries();
        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            tab: NavTab::Devices,
            cfg,
            devices: Vec::new(),
            selected_serial: None,
            scrcpy: ScrcpyManager::default(),
            logcat: LogcatManager::default(),
            adb_ok,
            scrcpy_ok,
            status_msg: if adb_ok && scrcpy_ok {
                "Ready • Connect an Android phone via USB or Wi-Fi".to_string()
            } else {
                "Missing dependency: ensure `adb` and `scrcpy` are installed".to_string()
            },
            status_is_error: !(adb_ok && scrcpy_ok),
            text_input: String::new(),
            url_input: String::new(),
            manual_ip: String::new(),
            log_package: String::new(),
            log_search: String::new(),
            log_level: LogLevel::Debug,
            log_auto_scroll: true,
            user_packages: Vec::new(),
            app_filter: String::new(),
            reverse_rules: Vec::new(),
            reverse_port_input: "3000".to_string(),
            dev_show_taps: false,
            dev_layout_bounds: false,
            dev_dark_mode: true,
            gallery_items: gallery::scan_captures(),
            rx,
            tx,
            last_poll: Instant::now()
                .checked_sub(Duration::from_secs(10))
                .unwrap_or_else(Instant::now),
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
            let _ = tx.send(BgResult::Devices(adb::list_devices()));
        });
    }

    fn trigger_dev_refresh(&self) {
        let Some(serial) = self.selected_serial.clone() else {
            return;
        };
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let res = (|| {
                let pkgs = dev_tools::list_user_packages(&serial)?;
                let rules = dev_tools::list_reverse_ports(&serial)?;
                Ok((pkgs, rules))
            })();
            let _ = tx.send(BgResult::DevData(res));
        });
    }

    fn spawn_bg(tx: &mpsc::Sender<BgResult>, job: BgJob) {
        let sender = tx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(BgResult::ActionStatus(job()));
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

    fn drain_background(&mut self) {
        self.logcat.poll();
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
                            let prev = self.selected_serial.clone();
                            self.devices = list;
                            self.ensure_selection();
                            if self.selected_serial != prev {
                                if let Some(ref ser) = self.selected_serial {
                                    let _ = self.cfg.apply_device_profile(ser);
                                }
                                self.trigger_dev_refresh();
                            }
                        }
                        Err(err) => self.set_status(err.to_string(), true),
                    }
                }
                BgResult::DevData(res) => match res {
                    Ok((pkgs, rules)) => {
                        self.user_packages = pkgs;
                        self.reverse_rules = rules;
                    }
                    Err(err) => self.set_status(err.to_string(), true),
                },
                BgResult::ActionStatus(res) => match res {
                    Ok(msg) => {
                        if let Some(pkg) = msg.strip_prefix("PKG:") {
                            self.log_package = pkg.to_string();
                            self.set_status(format!("Detected foreground app: {pkg}"), false);
                        } else {
                            if msg.starts_with("Saved:") {
                                self.gallery_items = gallery::scan_captures();
                            }
                            self.set_status(msg, false);
                            self.trigger_device_refresh();
                            self.trigger_dev_refresh();
                        }
                    }
                    Err(err) => self.set_status(err.to_string(), true),
                },
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let Some(serial) = self.selected_serial.clone() else {
            self.set_status("Select an online device before dropping files", true);
            return;
        };
        for file in dropped {
            if let Some(path) = file.path {
                let is_apk = path.extension().and_then(|e| e.to_str()) == Some("apk");
                let verb = if is_apk { "Installing" } else { "Pushing" };
                self.set_status(format!("{verb} {}...", path.display()), false);
                let ser = serial.clone();
                Self::spawn_bg(
                    &self.tx,
                    Box::new(move || {
                        if is_apk {
                            adb::install_apk(&ser, &path)
                        } else {
                            adb::push_file(&ser, &path)
                        }
                    }),
                );
            }
        }
    }

    fn render_sidebar(&mut self, ctx: &egui::Context, pal: ThemePalette) {
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(188.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, pal.border_subtle))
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
                    badge(ui, "v0.3", pal.accent);
                });
                ui.label(
                    RichText::new("Android Studio & Mirror")
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                ui.add_space(18.0);

                for (tab, label) in [
                    (NavTab::Devices, format!("{DEVICE_MOBILE}  Devices")),
                    (NavTab::DevTools, format!("{PACKAGE}  Apps & Dev")),
                    (NavTab::Logcat, format!("{TERMINAL_WINDOW}  Logcat")),
                    (NavTab::Gallery, format!("{IMAGE}  Gallery")),
                    (NavTab::Stream, format!("{SLIDERS}  Stream")),
                    (NavTab::Wireless, format!("{WIFI_HIGH}  Wi-Fi ADB")),
                    (NavTab::Settings, format!("{GEAR}  Settings")),
                ] {
                    if nav_item(ui, self.tab == tab, &label, pal) {
                        self.tab = tab;
                        if tab == NavTab::Gallery {
                            self.gallery_items = gallery::scan_captures();
                        }
                    }
                    ui.add_space(4.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        status_pill(ui, "adb", self.adb_ok);
                        status_pill(ui, "scrcpy", self.scrcpy_ok);
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Drop .apk or files")
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                });
            });
    }

    fn render_statusbar(&self, ctx: &egui::Context, pal: ThemePalette) {
        egui::TopBottomPanel::bottom("statusbar")
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_sidebar)
                    .stroke(Stroke::new(1.0_f32, pal.border_subtle))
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
    }

    fn render_main_content(&mut self, ctx: &egui::Context, pal: ThemePalette) {
        let visible = self.visible_devices();
        let tx = self.tx.clone();
        let mut status_out: Option<(String, bool)> = None;
        let mut refresh_requested = false;
        let mut dev_refresh_requested = false;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_main)
                    .inner_margin(egui::Margin::same(20)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let mut on_status = |msg: String, err: bool| {
                        status_out = Some((msg, err));
                    };
                    let mut on_bg = |job: BgJob| {
                        Self::spawn_bg(&tx, job);
                    };

                    match self.tab {
                        NavTab::Devices => {
                            let mut on_refresh = || refresh_requested = true;
                            let mut dctx = DevicesTabCtx {
                                cfg: &mut self.cfg,
                                devices: &visible,
                                selected_serial: &mut self.selected_serial,
                                scrcpy: &mut self.scrcpy,
                                scrcpy_ok: self.scrcpy_ok,
                                text_input: &mut self.text_input,
                                url_input: &mut self.url_input,
                                pal,
                                on_refresh: &mut on_refresh,
                                on_status: &mut on_status,
                                on_bg: &mut on_bg,
                            };
                            ui::devices::render(ui, &mut dctx);
                        }
                        NavTab::DevTools => {
                            let mut on_refresh_dev = || dev_refresh_requested = true;
                            let mut actx = DevTabCtx {
                                selected_serial: self.selected_serial.as_deref(),
                                packages: &self.user_packages,
                                package_filter: &mut self.app_filter,
                                reverse_rules: &self.reverse_rules,
                                reverse_port_input: &mut self.reverse_port_input,
                                show_taps: &mut self.dev_show_taps,
                                layout_bounds: &mut self.dev_layout_bounds,
                                dark_mode: &mut self.dev_dark_mode,
                                pal,
                                on_refresh_dev: &mut on_refresh_dev,
                                on_status: &mut on_status,
                                on_bg: &mut on_bg,
                            };
                            ui::apps::render(ui, &mut actx);
                        }
                        NavTab::Logcat => {
                            let mut lctx = LogcatTabCtx {
                                selected_serial: self.selected_serial.as_deref(),
                                logcat: &mut self.logcat,
                                package_filter: &mut self.log_package,
                                search_filter: &mut self.log_search,
                                min_level: &mut self.log_level,
                                auto_scroll: &mut self.log_auto_scroll,
                                pal,
                                on_status: &mut on_status,
                                on_bg: &mut on_bg,
                            };
                            ui::logcat::render(ui, &mut lctx);
                        }
                        NavTab::Gallery => {
                            gallery::render(ui, &mut self.gallery_items, pal, &mut on_status);
                        }
                        NavTab::Stream => ui::stream::render(
                            ui,
                            &mut self.cfg,
                            self.selected_serial.as_deref(),
                            pal,
                            &mut on_status,
                        ),
                        NavTab::Wireless => ui::wireless::render(
                            ui,
                            &mut self.manual_ip,
                            pal,
                            &mut on_status,
                            &mut on_bg,
                        ),
                        NavTab::Settings => ui::settings::render(ui, &mut self.cfg, pal),
                    }
                });
            });

        if let Some((msg, err)) = status_out {
            self.set_status(msg, err);
        }
        if refresh_requested {
            self.trigger_device_refresh();
        }
        if dev_refresh_requested {
            self.trigger_dev_refresh();
        }
    }
}

impl eframe::App for DroidXisApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_background();

        if self.last_poll.elapsed() >= Duration::from_secs(3) {
            self.trigger_device_refresh();
        }
        ctx.request_repaint_after(Duration::from_millis(350));

        self.handle_dropped_files(ctx);

        let cfg_before = self.cfg.clone();
        let pal = ThemePalette::for_theme(self.cfg.theme);

        self.render_sidebar(ctx, pal);
        self.render_statusbar(ctx, pal);
        self.render_main_content(ctx, pal);

        if self.cfg.theme != cfg_before.theme {
            apply_palette(ctx, ThemePalette::for_theme(self.cfg.theme));
        }
        if self.cfg != cfg_before {
            self.cfg.save();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.logcat.stop();
        self.scrcpy.stop_all();
    }
}

fn nav_item(ui: &mut egui::Ui, selected: bool, label: &str, pal: ThemePalette) -> bool {
    let fill = if selected {
        pal.accent.gamma_multiply(0.16)
    } else {
        Color32::TRANSPARENT
    };
    let text_color = if selected { pal.accent } else { TEXT_MUTED };
    let stroke = if selected {
        Stroke::new(1.0_f32, pal.accent.gamma_multiply(0.4))
    } else {
        Stroke::NONE
    };
    let btn = egui::Button::new(RichText::new(label).size(13.5).strong().color(text_color))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(ui.available_width(), 34.0));
    ui.add(btn).clicked()
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 560.0])
            .with_min_inner_size([680.0, 460.0])
            .with_title("DroidXis"),
        ..Default::default()
    };
    eframe::run_native(
        "DroidXis",
        options,
        Box::new(|cc| Ok(Box::new(DroidXisApp::new(cc)))),
    )
}
