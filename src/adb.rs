use crate::error::DroidXisError;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Metadata for a connected Android device discovered via ADB.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    #[must_use]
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

/// Checks if `adb` and `scrcpy` binaries are available in `PATH`.
#[must_use]
pub fn check_binaries() -> (bool, bool) {
    let adb_ok = Command::new("adb").arg("version").output().is_ok();
    let scrcpy_ok = Command::new("scrcpy").arg("--version").output().is_ok();
    (adb_ok, scrcpy_ok)
}

/// Parses the raw output of `adb devices -l` into `(serial, state, model)` tuples.
fn parse_devices_lines(stdout: &str) -> Vec<(String, String, String)> {
    let mut rows = Vec::new();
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
        rows.push((serial.to_string(), state.to_string(), model_from_line));
    }
    rows
}

/// Queries all connected ADB devices and enriches online devices with metadata.
pub fn list_devices() -> Result<Vec<DeviceInfo>, DroidXisError> {
    let out = Command::new("adb")
        .args(["devices", "-l"])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;

    if !out.status.success() {
        return Err(DroidXisError::CommandFailed {
            cmd: "adb devices",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        });
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut devices = Vec::new();

    for (serial, state, model_from_line) in parse_devices_lines(&stdout) {
        let is_wireless = serial.contains(':');
        let is_emulator = serial.starts_with("emulator-");

        if state != "device" {
            devices.push(DeviceInfo {
                serial,
                state,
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

        let manufacturer = getprop(&serial, "ro.product.manufacturer");
        let model_prop = getprop(&serial, "ro.product.model");
        let android_version = getprop(&serial, "ro.build.version.release");
        let battery_pct = get_battery_level(&serial);
        let wifi_ip = if is_wireless {
            serial.split(':').next().map(str::to_string)
        } else {
            get_wifi_ip(&serial)
        };

        devices.push(DeviceInfo {
            serial,
            state,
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
        .map_or_default(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn parse_battery_level(text: &str) -> Option<u8> {
    for line in text.lines() {
        if let Some(val) = line.trim().strip_prefix("level:")
            && let Ok(pct) = val.trim().parse::<u8>()
        {
            return Some(pct);
        }
    }
    None
}

fn get_battery_level(serial: &str) -> Option<u8> {
    let out = Command::new("adb")
        .args(["-s", serial, "shell", "dumpsys", "battery"])
        .output()
        .ok()?;
    parse_battery_level(&String::from_utf8_lossy(&out.stdout))
}

fn parse_wlan_ip(text: &str) -> Option<String> {
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("inet ")
            && let Some(ip) = rest.split('/').next()
        {
            return Some(ip.trim().to_string());
        }
    }
    None
}

fn get_wifi_ip(serial: &str) -> Option<String> {
    let out = Command::new("adb")
        .args([
            "-s", serial, "shell", "ip", "-f", "inet", "addr", "show", "wlan0",
        ])
        .output()
        .ok()?;
    parse_wlan_ip(&String::from_utf8_lossy(&out.stdout))
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Switches a USB-connected device to TCP/IP mode (port 5555) and connects wirelessly.
pub fn connect_wireless(serial: &str, ip: &str) -> Result<String, DroidXisError> {
    let tcpip = Command::new("adb")
        .args(["-s", serial, "tcpip", "5555"])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if !tcpip.status.success() {
        return Err(DroidXisError::CommandFailed {
            cmd: "adb tcpip",
            detail: String::from_utf8_lossy(&tcpip.stderr).trim().to_string(),
        });
    }

    std::thread::sleep(std::time::Duration::from_millis(800));
    connect_ip(&format!("{ip}:5555"))
}

/// Connects to a wireless ADB target (`ip` or `ip:port`).
pub fn connect_ip(raw_target: &str) -> Result<String, DroidXisError> {
    let trimmed = raw_target.trim();
    if trimmed.is_empty() {
        return Err(DroidXisError::InvalidInput("empty IP address".to_string()));
    }
    let target = if trimmed.contains(':') {
        trimmed.to_string()
    } else {
        format!("{trimmed}:5555")
    };
    let conn = Command::new("adb")
        .args(["connect", &target])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    let msg = String::from_utf8_lossy(&conn.stdout).trim().to_string();
    if msg.to_lowercase().contains("connected") {
        Ok(msg)
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "adb connect",
            detail: if msg.is_empty() {
                String::from_utf8_lossy(&conn.stderr).trim().to_string()
            } else {
                msg
            },
        })
    }
}

/// Disconnects a wireless ADB target (`ip:port`).
pub fn disconnect_wireless(serial: &str) -> Result<String, DroidXisError> {
    let out = Command::new("adb")
        .args(["disconnect", serial])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Restarts the local ADB daemon (`adb kill-server && adb start-server`).
pub fn restart_server() -> Result<String, DroidXisError> {
    let _ = Command::new("adb").arg("kill-server").output();
    let out = Command::new("adb")
        .arg("start-server")
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if out.status.success() {
        Ok("ADB server restarted".to_string())
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "adb start-server",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

/// Sends an Android hardware/navigation keyevent to the device.
pub fn send_keyevent(serial: &str, keycode: &str) -> Result<(), DroidXisError> {
    let out = Command::new("adb")
        .args(["-s", serial, "shell", "input", "keyevent", keycode])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if out.status.success() {
        Ok(())
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "adb keyevent",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

/// Sends text input to the currently focused Android field.
pub fn send_text(serial: &str, text: &str) -> Result<(), DroidXisError> {
    let escaped = text.replace(' ', "%s");
    let out = Command::new("adb")
        .args(["-s", serial, "shell", "input", "text", &escaped])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if out.status.success() {
        Ok(())
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "adb input text",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

/// Reads plain text from the desktop clipboard (`wl-paste` on Wayland, `xclip` on X11).
pub fn read_pc_clipboard() -> Result<String, DroidXisError> {
    if let Ok(out) = Command::new("wl-paste").arg("--no-newline").output()
        && out.status.success()
    {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    if let Ok(out) = Command::new("xclip")
        .args(["-o", "-selection", "clipboard"])
        .output()
        && out.status.success()
    {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    Err(DroidXisError::CommandFailed {
        cmd: "clipboard",
        detail: "install wl-clipboard or xclip to paste from PC".to_string(),
    })
}

/// Opens a URL or Android Deep Link (e.g. `https://...` or `myapp://...`) on the device.
pub fn open_url(serial: &str, url: &str) -> Result<String, DroidXisError> {
    let trimmed = url.trim();
    if !trimmed.contains("://") {
        return Err(DroidXisError::InvalidInput(
            "URI must include a scheme (e.g. https:// or myapp://)".to_string(),
        ));
    }
    let out = Command::new("adb")
        .args([
            "-s",
            serial,
            "shell",
            "am",
            "start",
            "-a",
            "android.intent.action.VIEW",
            "-d",
            trimmed,
        ])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if out.status.success() {
        Ok(format!("Opened URL on device: {trimmed}"))
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "adb am start",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

/// Captures a PNG screenshot from the device into `~/Pictures/`.
pub fn take_screenshot(serial: &str) -> Result<PathBuf, DroidXisError> {
    let pictures = std::env::var_os("HOME").map_or_else(
        || PathBuf::from("/tmp"),
        |h| PathBuf::from(h).join("Pictures"),
    );
    let _ = std::fs::create_dir_all(&pictures);

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let dest = pictures.join(format!("DroidXis_{ts}.png"));

    let out = Command::new("adb")
        .args(["-s", serial, "exec-out", "screencap", "-p"])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if !out.status.success() || out.stdout.is_empty() {
        return Err(DroidXisError::ScreenCaptureBlocked);
    }
    std::fs::write(&dest, &out.stdout).map_err(|source| DroidXisError::FileWrite {
        path: dest.display().to_string(),
        source,
    })?;
    Ok(dest)
}

/// Installs an `.apk` file onto the device (`adb install -r`).
pub fn install_apk(serial: &str, apk_path: &Path) -> Result<String, DroidXisError> {
    let out = Command::new("adb")
        .args(["-s", serial, "install", "-r"])
        .arg(apk_path)
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && stdout.contains("Success") {
        Ok(format!(
            "Installed {}",
            apk_path
                .file_name()
                .map_or_else(|| "APK".to_string(), |n| n.to_string_lossy().into_owned())
        ))
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(DroidXisError::CommandFailed {
            cmd: "adb install",
            detail: if stderr.is_empty() { stdout } else { stderr },
        })
    }
}

/// Pushes any file to `/sdcard/Download/` on the Android device.
pub fn push_file(serial: &str, file_path: &Path) -> Result<String, DroidXisError> {
    let fname = file_path
        .file_name()
        .map_or_else(|| "file".to_string(), |n| n.to_string_lossy().into_owned());
    let remote = format!("/sdcard/Download/{fname}");
    let out = Command::new("adb")
        .args(["-s", serial, "push"])
        .arg(file_path)
        .arg(&remote)
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if out.status.success() {
        Ok(format!("Pushed to {remote}"))
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "adb push",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_adb_devices_output() {
        let sample = "\
List of devices attached
RF8N327VP4A            device usb:1-2 product:r7qxx model:SM_N770F device:r7q transport_id:1
emulator-5556          device product:sdk_gphone64_x86_64 model:sdk_gphone64_x86_64
192.168.80.45:5555     offline
";
        let rows = parse_devices_lines(sample);
        assert_eq!(rows.len(), 3);
        assert_eq!(
            rows[0],
            ("RF8N327VP4A".into(), "device".into(), "SM N770F".into())
        );
        assert_eq!(
            rows[2],
            ("192.168.80.45:5555".into(), "offline".into(), String::new())
        );
    }

    #[test]
    fn parses_battery_and_wlan_ip() {
        let bat =
            "Current Battery Service state:\n  AC powered: false\n  level: 87\n  scale: 100\n";
        assert_eq!(parse_battery_level(bat), Some(87));

        let ip_out = "34: wlan0: <BROADCAST,MULTICAST,UP>\n    inet 192.168.80.45/24 brd 192.168.80.255 scope global wlan0\n";
        assert_eq!(parse_wlan_ip(ip_out).as_deref(), Some("192.168.80.45"));
    }

    #[test]
    fn display_name_avoids_duplicate_manufacturer() {
        let dev = DeviceInfo {
            serial: "123".into(),
            state: "device".into(),
            model: "Samsung SM-N770F".into(),
            manufacturer: "Samsung".into(),
            android_version: "13".into(),
            battery_pct: Some(90),
            wifi_ip: None,
            is_wireless: false,
            is_emulator: false,
        };
        assert_eq!(dev.display_name(), "Samsung SM-N770F");
    }
}
