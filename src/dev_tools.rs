use crate::error::DroidXisError;
use crate::platform;

/// Represents an active `adb reverse` port forwarding rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReverseRule {
    pub device_spec: String,
    pub local_spec: String,
}

/// Lists third-party user-installed Android package names sorted alphabetically.
pub fn list_user_packages(serial: &str) -> Result<Vec<String>, DroidXisError> {
    let out = platform::adb_command()
        .args(["-s", serial, "shell", "pm", "list", "packages", "-3"])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if !out.status.success() {
        return Err(DroidXisError::CommandFailed {
            cmd: "pm list packages",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        });
    }
    Ok(parse_packages(&String::from_utf8_lossy(&out.stdout)))
}

fn parse_packages(stdout: &str) -> Vec<String> {
    let mut pkgs: Vec<String> = stdout
        .lines()
        .filter_map(|line| line.trim().strip_prefix("package:"))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    pkgs.sort();
    pkgs
}

/// Launches an app's default launcher activity via `monkey`.
pub fn launch_app(serial: &str, package: &str) -> Result<String, DroidXisError> {
    let out = platform::adb_command()
        .args([
            "-s",
            serial,
            "shell",
            "monkey",
            "-p",
            package,
            "-c",
            "android.intent.category.LAUNCHER",
            "1",
        ])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if out.status.success() {
        Ok(format!("Launched {package}"))
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "monkey launch",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

/// Force-stops a running app package.
pub fn force_stop_app(serial: &str, package: &str) -> Result<String, DroidXisError> {
    run_adb_shell(serial, &["am", "force-stop", package], "am force-stop")
        .map(|()| format!("Force-stopped {package}"))
}

/// Clears all data and cache for an app package (`pm clear`).
pub fn clear_app_data(serial: &str, package: &str) -> Result<String, DroidXisError> {
    run_adb_shell(serial, &["pm", "clear", package], "pm clear")
        .map(|()| format!("Cleared data for {package}"))
}

/// Uninstalls an app package from the device.
pub fn uninstall_app(serial: &str, package: &str) -> Result<String, DroidXisError> {
    let out = platform::adb_command()
        .args(["-s", serial, "uninstall", package])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if out.status.success() && stdout.contains("Success") {
        Ok(format!("Uninstalled {package}"))
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "adb uninstall",
            detail: if stdout.is_empty() {
                String::from_utf8_lossy(&out.stderr).trim().to_string()
            } else {
                stdout
            },
        })
    }
}

/// Lists active `adb reverse` port mappings on `serial`.
pub fn list_reverse_ports(serial: &str) -> Result<Vec<ReverseRule>, DroidXisError> {
    let out = platform::adb_command()
        .args(["-s", serial, "reverse", "--list"])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if !out.status.success() {
        return Err(DroidXisError::CommandFailed {
            cmd: "adb reverse --list",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        });
    }
    Ok(parse_reverse_list(&String::from_utf8_lossy(&out.stdout)))
}

fn parse_reverse_list(stdout: &str) -> Vec<ReverseRule> {
    stdout
        .lines()
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let _host_prefix = parts.next()?;
            let device_spec = parts.next()?.to_string();
            let local_spec = parts.next()?.to_string();
            Some(ReverseRule {
                device_spec,
                local_spec,
            })
        })
        .collect()
}

/// Forwards `tcp:<device_port>` on the phone to `tcp:<local_port>` on the PC.
pub fn add_reverse_port(
    serial: &str,
    device_port: u16,
    local_port: u16,
) -> Result<String, DroidXisError> {
    let dev = format!("tcp:{device_port}");
    let loc = format!("tcp:{local_port}");
    let out = platform::adb_command()
        .args(["-s", serial, "reverse", &dev, &loc])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if out.status.success() {
        Ok(format!("Reverse active: phone {dev} -> PC {loc}"))
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "adb reverse",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

/// Removes a `tcp:<device_port>` reverse rule from `serial`.
pub fn remove_reverse_port(serial: &str, device_spec: &str) -> Result<String, DroidXisError> {
    let out = platform::adb_command()
        .args(["-s", serial, "reverse", "--remove", device_spec])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if out.status.success() {
        Ok(format!("Removed reverse rule {device_spec}"))
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: "adb reverse --remove",
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

/// Toggles "Show taps" developer overlay on the device.
pub fn set_show_taps(serial: &str, enabled: bool) -> Result<String, DroidXisError> {
    let val = if enabled { "1" } else { "0" };
    run_adb_shell(
        serial,
        &["settings", "put", "system", "show_touches", val],
        "settings show_touches",
    )
    .map(|()| format!("Show taps {}", if enabled { "ON" } else { "OFF" }))
}

/// Toggles Android UI layout bounds debugging (`debug.layout`).
pub fn set_layout_bounds(serial: &str, enabled: bool) -> Result<String, DroidXisError> {
    let val = if enabled { "true" } else { "false" };
    run_adb_shell(
        serial,
        &["setprop", "debug.layout", val],
        "setprop debug.layout",
    )?;
    // Poke surfaceflinger/systemui refresh
    let _ = run_adb_shell(
        serial,
        &["service", "call", "activity", "1599295570"],
        "sysprops_changed",
    );
    Ok(format!(
        "Layout bounds {}",
        if enabled { "ON" } else { "OFF" }
    ))
}

/// Switches device UI between Night (dark) and Day (light) mode.
pub fn set_dark_mode(serial: &str, dark: bool) -> Result<String, DroidXisError> {
    let mode = if dark { "yes" } else { "no" };
    run_adb_shell(serial, &["cmd", "uimode", "night", mode], "cmd uimode")
        .map(|()| format!("Dark mode {}", if dark { "enabled" } else { "disabled" }))
}

fn run_adb_shell(serial: &str, args: &[&str], cmd_name: &'static str) -> Result<(), DroidXisError> {
    let mut cmd = platform::adb_command();
    cmd.args(["-s", serial, "shell"]).args(args);
    let out = cmd
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    if out.status.success() {
        Ok(())
    } else {
        Err(DroidXisError::CommandFailed {
            cmd: cmd_name,
            detail: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sorted_user_packages() {
        let raw = "package:com.z.app\npackage:com.a.app\n\npackage:org.demo\n";
        assert_eq!(
            parse_packages(raw),
            vec!["com.a.app", "com.z.app", "org.demo"]
        );
    }

    #[test]
    fn parses_reverse_rules() {
        let raw = "UsbFfs tcp:3000 tcp:3000\nUsbFfs tcp:8081 tcp:8081\n";
        let rules = parse_reverse_list(raw);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].device_spec, "tcp:3000");
        assert_eq!(rules[1].local_spec, "tcp:8081");
    }
}
