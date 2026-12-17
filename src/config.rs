use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// Selectable visual themes for `DroidXis`.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum AppTheme {
    #[default]
    Midnight,
    OneUiDark,
    CyberEmerald,
    Vercel,
    GitHubDark,
    GoogleMaterial,
    Dracula,
    CatppuccinMocha,
    TokyoNight,
    Nord,
    GruvboxDark,
    Linear,
}

impl AppTheme {
    pub const ALL: [Self; 12] = [
        Self::Midnight,
        Self::OneUiDark,
        Self::CyberEmerald,
        Self::Vercel,
        Self::GitHubDark,
        Self::GoogleMaterial,
        Self::Dracula,
        Self::CatppuccinMocha,
        Self::TokyoNight,
        Self::Nord,
        Self::GruvboxDark,
        Self::Linear,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Midnight => "Midnight",
            Self::OneUiDark => "One UI Dark",
            Self::CyberEmerald => "Cyber Emerald",
            Self::Vercel => "Vercel",
            Self::GitHubDark => "GitHub",
            Self::GoogleMaterial => "Google Material",
            Self::Dracula => "Dracula",
            Self::CatppuccinMocha => "Catppuccin",
            Self::TokyoNight => "Tokyo Night",
            Self::Nord => "Nord",
            Self::GruvboxDark => "Gruvbox",
            Self::Linear => "Linear",
        }
    }
}

/// Quick-select presets for mirroring quality vs. latency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamPreset {
    LowLatency,
    Balanced,
    HighQuality,
}

impl StreamPreset {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::LowLatency => "Low Latency",
            Self::Balanced => "Balanced",
            Self::HighQuality => "High Quality",
        }
    }
}

/// Per-device video settings saved by ADB serial.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceProfile {
    pub max_size: u32,
    pub max_fps: u32,
    pub bitrate_mbps: u32,
}

/// Persistent user preferences for mirroring and UI options.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct MirrorConfig {
    pub theme: AppTheme,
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
    pub device_profiles: BTreeMap<String, DeviceProfile>,
}

impl Default for MirrorConfig {
    fn default() -> Self {
        Self {
            theme: AppTheme::Midnight,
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
            device_profiles: BTreeMap::new(),
        }
    }
}

impl MirrorConfig {
    /// Applies a streaming preset while preserving window/audio/fix toggles.
    pub fn apply_preset(&mut self, preset: StreamPreset) {
        match preset {
            StreamPreset::LowLatency => {
                self.max_size = 720;
                self.max_fps = 120;
                self.bitrate_mbps = 6;
            }
            StreamPreset::Balanced => {
                self.max_size = 1280;
                self.max_fps = 60;
                self.bitrate_mbps = 12;
            }
            StreamPreset::HighQuality => {
                self.max_size = 0;
                self.max_fps = 60;
                self.bitrate_mbps = 24;
            }
        }
    }

    /// Saves the current video settings as the profile for `serial`.
    pub fn save_device_profile(&mut self, serial: &str) {
        self.device_profiles.insert(
            serial.to_string(),
            DeviceProfile {
                max_size: self.max_size,
                max_fps: self.max_fps,
                bitrate_mbps: self.bitrate_mbps,
            },
        );
    }

    /// Applies the saved profile for `serial` if one exists. Returns `true` if applied.
    pub fn apply_device_profile(&mut self, serial: &str) -> bool {
        if let Some(prof) = self.device_profiles.get(serial) {
            self.max_size = prof.max_size;
            self.max_fps = prof.max_fps;
            self.bitrate_mbps = prof.bitrate_mbps;
            true
        } else {
            false
        }
    }

    fn config_path() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join(".config")
                .join("droidxis")
                .join("config.json")
        })
    }

    /// Loads config from `~/.config/droidxis/config.json`, falling back to defaults.
    #[must_use]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_update_video_fields() {
        let mut cfg = MirrorConfig::default();
        cfg.apply_preset(StreamPreset::LowLatency);
        assert_eq!((cfg.max_size, cfg.max_fps, cfg.bitrate_mbps), (720, 120, 6));

        cfg.apply_preset(StreamPreset::HighQuality);
        assert_eq!((cfg.max_size, cfg.max_fps, cfg.bitrate_mbps), (0, 60, 24));
    }

    #[test]
    fn per_device_profiles_roundtrip() {
        let mut cfg = MirrorConfig::default();
        cfg.apply_preset(StreamPreset::HighQuality);
        cfg.save_device_profile("R5CX14V14JD");

        cfg.apply_preset(StreamPreset::LowLatency);
        assert!(cfg.apply_device_profile("R5CX14V14JD"));
        assert_eq!((cfg.max_size, cfg.max_fps, cfg.bitrate_mbps), (0, 60, 24));
        assert!(!cfg.apply_device_profile("UNKNOWN"));
    }

    #[test]
    fn roundtrip_json_preserves_fields() {
        let cfg = MirrorConfig {
            theme: AppTheme::OneUiDark,
            turn_screen_off: true,
            bitrate_mbps: 16,
            ..Default::default()
        };
        let json = serde_json::to_string(&cfg).expect("serialize");
        let parsed: MirrorConfig = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(cfg, parsed);
    }
}
