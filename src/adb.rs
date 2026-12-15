use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Metadata for a connected Android device discovered via ADB.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    pub serial: String,
    pub state: String,
    pub model: String,
    pub manufacturer: String,
    pub android_version: String,
    pub battery_pct: Option<u8>,
    pub wifi_ip: Option<String>,
    pub is_wireless: bool,
    pub is_emulator: bool,
}

impl DeviceInfo {
    /// Human-friendly display title for the device card.
    pub fn display_name(&self) -> String {
        if self.model.is_empty() {
            self.serial.clone()
        } else if !self.manufacturer.is_empty()
            && !self
                .model
                .to_lowercase()
                .starts_with(&self.manufacturer.to_lowercase())
        {
            format!("{} {}", self.manufacturer, self.model)
        } else {
            self.model.clone()
        }
    }
}

/// Checks if `adb` and `scrcpy` binaries are available in PATH.
pub fn check_binaries() -> (bool, bool) {
    let adb_ok = Command::new("adb").arg("version").output().is_ok();
    let scrcpy_ok = Command::new("scrcpy").arg("--version").output().is_ok();
    (adb_ok, scrcpy_ok)
}

/// Queries all connected ADB devices and enriches online devices with metadata.
pub fn list_devices() -> Result<Vec<DeviceInfo>, String> {
    let out = Command::new("adb")
        .args(["devices", "-l"])
        .output()
        .map_err(|e| format!("Failed to run adb: {e}"))?;

    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut devices = Vec::new();

    for line in stdout.lines().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(serial) = parts.next() else { continue };
        let Some(state) = parts.next() else { continue };

        let mut model_from_line = String::new();
        for token in parts {
            if let Some(m) = token.strip_prefix("model:") {
                model_from_line = m.replace('_', " ");
            }
        }

        let is_wireless = serial.contains(':');
        let is_emulator = serial.starts_with("emulator-");

        if state != "device" {
            devices.push(DeviceInfo {
                serial: serial.to_string(),
                state: state.to_string(),
                model: model_from_line,
                manufacturer: String::new(),
                android_version: String::new(),
                battery_pct: None,
                wifi_ip: None,
                is_wireless,
                is_emulator,
            });
            continue;
        }

        let manufacturer = getprop(serial, "ro.product.manufacturer");
        let model_prop = getprop(serial, "ro.product.model");
        let android_version = getprop(serial, "ro.build.version.release");
        let battery_pct = get_battery_level(serial);
        let wifi_ip = if is_wireless {
            serial.split(':').next().map(str::to_string)
        } else {
            get_wifi_ip(serial)
        };

        devices.push(DeviceInfo {
            serial: serial.to_string(),
            state: state.to_string(),
            model: if model_prop.is_empty() {
                model_from_line
            } else {
                model_prop
            },
            manufacturer: capitalize_first(&manufacturer),
            android_version,
            battery_pct,
            wifi_ip,
            is_wireless,
            is_emulator,
        });
    }

    Ok(devices)
}

fn getprop(serial: &str, key: &str) -> String {
    Command::new("adb")
        .args(["-s", serial, "shell", "getprop", key])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

fn get_battery_level(serial: &str) -> Option<u8> {
    let out = Command::new("adb")
        .args(["-s", serial, "shell", "dumpsys", "battery"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix("level:") {
            if let Ok(pct) = val.trim().parse::<u8>() {
                return Some(pct);
            }
        }
    }
    None
}

fn get_wifi_ip(serial: &str) -> Option<String> {
    let out = Command::new("adb")
        .args(["-s", serial, "shell", "ip", "-f", "inet", "addr", "show", "wlan0"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("inet ") {
            if let Some(ip) = rest.split('/').next() {
                return Some(ip.trim().to_string());
            }
        }
    }
    None
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Switches a USB-connected device to TCP/IP mode (port 5555) and connects wirelessly.
pub fn connect_wireless(serial: &str, ip: &str) -> Result<String, String> {
    let tcpip = Command::new("adb")
        .args(["-s", serial, "tcpip", "5555"])
        .output()
        .map_err(|e| format!("adb tcpip failed: {e}"))?;
    if !tcpip.status.success() {
        return Err(String::from_utf8_lossy(&tcpip.stderr).trim().to_string());
    }

    std::thread::sleep(std::time::Duration::from_millis(800));
    let target = format!("{ip}:5555");
    let conn = Command::new("adb")
        .args(["connect", &target])
        .output()
        .map_err(|e| format!("adb connect failed: {e}"))?;
    let msg = String::from_utf8_lossy(&conn.stdout).trim().to_string();
    if msg.to_lowercase().contains("connected") {
        Ok(msg)
    } else {
        Err(if msg.is_empty() {
            String::from_utf8_lossy(&conn.stderr).trim().to_string()
        } else {
            msg
        })
    }
}

/// Disconnects a wireless ADB target (`ip:port`).
pub fn disconnect_wireless(serial: &str) -> Result<String, String> {
    let out = Command::new("adb")
        .args(["disconnect", serial])
        .output()
        .map_err(|e| format!("adb disconnect failed: {e}"))?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Sends an Android hardware/navigation keyevent to the device.
pub fn send_keyevent(serial: &str, keycode: &str) -> Result<(), String> {
    let out = Command::new("adb")
        .args(["-s", serial, "shell", "input", "keyevent", keycode])
        .output()
        .map_err(|e| format!("keyevent failed: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Sends text input to the currently focused Android field.
pub fn send_text(serial: &str, text: &str) -> Result<(), String> {
    let escaped = text.replace(' ', "%s");
    let out = Command::new("adb")
        .args(["-s", serial, "shell", "input", "text", &escaped])
        .output()
        .map_err(|e| format!("input text failed: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Captures a PNG screenshot from the device into `~/Pictures/`.
pub fn take_screenshot(serial: &str) -> Result<PathBuf, String> {
    let pictures = std::env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Pictures"))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    let _ = std::fs::create_dir_all(&pictures);

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dest = pictures.join(format!("DroidXis_{ts}.png"));

    let out = Command::new("adb")
        .args(["-s", serial, "exec-out", "screencap", "-p"])
        .output()
        .map_err(|e| format!("screencap failed: {e}"))?;
    if !out.status.success() || out.stdout.is_empty() {
        return Err("Could not capture screen (or FLAG_SECURE active)".to_string());
    }
    std::fs::write(&dest, &out.stdout).map_err(|e| format!("Failed writing PNG: {e}"))?;
    Ok(dest)
}

/// Installs an `.apk` file onto the device (`adb install -r`).
pub fn install_apk(serial: &str, apk_path: &Path) -> Result<String, String> {
    let out = Command::new("adb")
        .args(["-s", serial, "install", "-r"])
        .arg(apk_path)
        .output()
        .map_err(|e| format!("adb install failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && stdout.contains("Success") {
        Ok("APK installed successfully".to_string())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}
