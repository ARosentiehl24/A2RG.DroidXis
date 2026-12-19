use super::theme::{ACCENT_RED, TEXT_MUTED, TEXT_PRIMARY, ThemePalette};
use super::widgets::{badge, card_frame, section_title, subtle_btn};
use crate::platform;
use eframe::egui::{self, RichText};
use egui_phosphor::regular::{ARROW_CLOCKWISE, COPY, FILM_STRIP, FOLDER_OPEN, IMAGE, TRASH};
use std::path::PathBuf;
use std::time::SystemTime;

/// Captured screenshot or video recording produced by `DroidXis`.
#[derive(Debug, Clone)]
pub struct MediaItem {
    pub path: PathBuf,
    pub name: String,
    pub is_video: bool,
    pub size_kb: u64,
    pub modified: SystemTime,
}

/// Scans native media folders for `DroidXis_*` captures, sorted newest first.
#[must_use]
pub fn scan_captures() -> Vec<MediaItem> {
    let mut items = Vec::new();
    for (dir, is_video) in platform::capture_dirs() {
        let ext = if is_video { "mp4" } else { "png" };
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with("DroidXis_")
                || path.extension().and_then(|e| e.to_str()) != Some(ext)
            {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            items.push(MediaItem {
                path,
                name,
                is_video,
                size_kb: meta.len() / 1024,
                modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            });
        }
    }

    items.sort_by_key(|a| std::cmp::Reverse(a.modified));
    items
}

pub fn render(
    ui: &mut egui::Ui,
    items: &mut Vec<MediaItem>,
    pal: ThemePalette,
    on_status: &mut dyn FnMut(String, bool),
) {
    ui.horizontal(|ui| {
        section_title(ui, &format!("CAPTURES & RECORDINGS ({})", items.len()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if subtle_btn(ui, &format!("{ARROW_CLOCKWISE} Refresh"), pal).clicked() {
                *items = scan_captures();
            }
            for (label, dir) in [
                ("Pictures", platform::pictures_dir()),
                ("Videos", platform::videos_dir()),
            ] {
                if subtle_btn(ui, &format!("{FOLDER_OPEN} {label}"), pal).clicked() {
                    let result = platform::ensure_dir(&dir).and_then(|()| {
                        platform::open_path(&dir).map_err(|source| {
                            crate::error::DroidXisError::CommandIo {
                                cmd: "open",
                                source,
                            }
                        })
                    });
                    if let Err(err) = result {
                        on_status(format!("Failed to open: {err}"), true);
                    }
                }
            }
        });
    });
    ui.add_space(8.0);

    if items.is_empty() {
        card_frame(false, pal).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(
                    "No DroidXis captures yet. Use Screenshot on Devices or Record MP4 in Stream.",
                )
                .size(12.5)
                .color(TEXT_MUTED),
            );
        });
        return;
    }

    let mut delete_idx: Option<usize> = None;
    card_frame(false, pal).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        egui::ScrollArea::vertical()
            .max_height(380.0)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                for (idx, item) in items.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let icon = if item.is_video { FILM_STRIP } else { IMAGE };
                        ui.label(RichText::new(icon).size(15.0).color(pal.accent));
                        ui.label(
                            RichText::new(&item.name)
                                .monospace()
                                .size(12.0)
                                .color(TEXT_PRIMARY),
                        );
                        badge(ui, &format!("{} KB", item.size_kb), TEXT_MUTED);

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if subtle_btn(ui, TRASH, pal).clicked() {
                                delete_idx = Some(idx);
                            }
                            if subtle_btn(ui, COPY, pal).clicked() {
                                let p = item.path.display().to_string();
                                ui.ctx().copy_text(p.clone());
                                on_status(format!("Copied path: {p}"), false);
                            }
                            if subtle_btn(ui, &format!("{FOLDER_OPEN} Open"), pal).clicked()
                                && let Err(e) = platform::open_path(&item.path)
                            {
                                on_status(format!("Failed to open: {e}"), true);
                            }
                        });
                    });
                    ui.add_space(4.0);
                }
            });
    });

    if let Some(idx) = delete_idx {
        let removed = items.remove(idx);
        if let Err(e) = std::fs::remove_file(&removed.path) {
            on_status(format!("Delete failed: {e}"), true);
            *items = scan_captures();
        } else {
            on_status(format!("Deleted {}", removed.name), false);
        }
    }
    let _ = ACCENT_RED;
}
