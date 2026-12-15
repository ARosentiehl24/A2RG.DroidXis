use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Persistent user preferences for mirroring and UI options.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MirrorConfig {
    pub always_on_top: bool,
    pub stay_awake: bool,
    pub turn_screen_off: bool,
    pub enable_audio: bool,
    pub wayland_x11_fix: bool,
    pub max_size: u32,
    pub max_fps: u32,
    pub bitrate_mbps: u32,
    pub show_emulators: bool,
    pub record_on_mirror: bool,
}

impl Default for MirrorConfig {
    fn default() -> Self {
        Self {
            always_on_top: true,
            stay_awake: true,
            turn_screen_off: false,
            enable_audio: true,
            wayland_x11_fix: true,
            max_size: 1280,
            max_fps: 60,
            bitrate_mbps: 12,
            show_emulators: false,
            record_on_mirror: false,
        }
    }
}

impl MirrorConfig {
    fn config_path() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join(".config")
                .join("droidxis")
                .join("config.json")
        })
    }

    /// Loads config from `~/.config/droidxis/config.json`, falling back to defaults.
    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    /// Saves config to `~/.config/droidxis/config.json`.
    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}
