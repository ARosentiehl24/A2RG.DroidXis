use crate::error::DroidXisError;
use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;

const MAX_LOG_LINES: usize = 2000;

/// Android logcat priority levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Verbose,
    Debug,
    Info,
    Warn,
    Error,
}

impl LogLevel {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Verbose => "V+",
            Self::Debug => "D+",
            Self::Info => "I+",
            Self::Warn => "W+",
            Self::Error => "E",
        }
    }

    #[must_use]
    pub const fn from_char(c: char) -> Self {
        match c {
            'E' | 'F' | 'A' => Self::Error,
            'W' => Self::Warn,
            'I' => Self::Info,
            'D' => Self::Debug,
            _ => Self::Verbose,
        }
    }
}

/// Parsed logcat line with level and raw text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub level: LogLevel,
    pub pid: String,
    pub raw: String,
}

impl LogEntry {
    /// Parses a line formatted with `logcat -v threadtime`.
    #[must_use]
    pub fn parse(line: &str) -> Self {
        // threadtime format: `MM-DD HH:MM:SS.mmm  PID  TID L TAG: message`
        let mut tokens = line.split_whitespace();
        let _date = tokens.next();
        let _time = tokens.next();
        let pid = tokens.next().unwrap_or_default().to_string();
        let _tid = tokens.next();
        let level_char = tokens.next().and_then(|s| s.chars().next()).unwrap_or('V');

        Self {
            level: LogLevel::from_char(level_char),
            pid,
            raw: line.to_string(),
        }
    }
}

/// Active background `adb logcat` stream for a selected device.
pub struct LogcatManager {
    child: Option<Child>,
    rx: Option<Receiver<LogEntry>>,
    pub entries: VecDeque<LogEntry>,
    pub active_pid: Option<String>,
    pub streaming_serial: Option<String>,
}

impl Default for LogcatManager {
    fn default() -> Self {
        Self {
            child: None,
            rx: None,
            entries: VecDeque::with_capacity(512),
            active_pid: None,
            streaming_serial: None,
        }
    }
}

impl LogcatManager {
    #[must_use]
    pub fn is_streaming(&self) -> bool {
        self.child.is_some()
    }

    /// Starts streaming `adb logcat` for `serial`, optionally scoped to `package`'s PID.
    pub fn start(&mut self, serial: &str, package: &str) -> Result<String, DroidXisError> {
        self.stop();
        self.entries.clear();

        let pkg = package.trim();
        let pid = if pkg.is_empty() {
            None
        } else {
            resolve_package_pid(serial, pkg)
        };
        self.active_pid.clone_from(&pid);

        let mut cmd = Command::new("adb");
        cmd.args(["-s", serial, "logcat", "-v", "threadtime", "-T", "150"]);
        if let Some(ref p) = pid {
            cmd.args(["--pid", p]);
        }
        cmd.stdout(Stdio::piped())
            .stderr(Stdio::null())
            .stdin(Stdio::null());

        let mut child = cmd
            .spawn()
            .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
        let stdout = child.stdout.take();
        let (tx, rx) = mpsc::channel();

        if let Some(out) = stdout {
            thread::spawn(move || {
                let reader = BufReader::new(out);
                for line in reader.lines().map_while(Result::ok) {
                    if tx.send(LogEntry::parse(&line)).is_err() {
                        break;
                    }
                }
            });
        }

        self.child = Some(child);
        self.rx = Some(rx);
        self.streaming_serial = Some(serial.to_string());

        let scope = match (pkg.is_empty(), &pid) {
            (true, _) => "all processes".to_string(),
            (false, Some(p)) => format!("{pkg} (PID {p})"),
            (false, None) => format!("{pkg} (not running — text filter active)"),
        };
        Ok(format!("Logcat started: {scope}"))
    }

    /// Drains newly arrived logcat lines into the bounded ring buffer.
    pub fn poll(&mut self) {
        if let Some(rx) = &self.rx {
            while let Ok(entry) = rx.try_recv() {
                if self.entries.len() >= MAX_LOG_LINES {
                    self.entries.pop_front();
                }
                self.entries.push_back(entry);
            }
        }
        if let Some(child) = &mut self.child
            && let Ok(Some(_)) = child.try_wait()
        {
            self.child = None;
            self.rx = None;
            self.streaming_serial = None;
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.rx = None;
        self.streaming_serial = None;
        self.active_pid = None;
    }
}

impl Drop for LogcatManager {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Exports formatted logcat lines to `~/Documents/DroidXis_<pkg>_<ts>.log`.
pub fn export_logs(lines: &[String], package: &str) -> Result<std::path::PathBuf, DroidXisError> {
    let docs = std::env::var_os("HOME").map_or_else(
        || std::path::PathBuf::from("/tmp"),
        |h| std::path::PathBuf::from(h).join("Documents"),
    );
    let _ = std::fs::create_dir_all(&docs);

    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let slug = if package.trim().is_empty() {
        "all".to_string()
    } else {
        package
            .trim()
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '.' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect()
    };
    let dest = docs.join(format!("DroidXis_{slug}_{ts}.log"));
    let body = lines.join("\n");
    std::fs::write(&dest, body).map_err(|source| DroidXisError::FileWrite {
        path: dest.display().to_string(),
        source,
    })?;
    Ok(dest)
}

/// Resolves the current PID of `package` via `adb shell pidof -s <package>`.
#[must_use]
pub fn resolve_package_pid(serial: &str, package: &str) -> Option<String> {
    let out = Command::new("adb")
        .args(["-s", serial, "shell", "pidof", "-s", package])
        .output()
        .ok()?;
    let pid = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if pid.is_empty() || !pid.chars().all(|c| c.is_ascii_digit()) {
        None
    } else {
        Some(pid)
    }
}

/// Detects the foreground app package name on `serial` via `dumpsys window`.
pub fn detect_foreground_package(serial: &str) -> Result<String, DroidXisError> {
    let out = Command::new("adb")
        .args(["-s", serial, "shell", "dumpsys", "window"])
        .output()
        .map_err(|source| DroidXisError::CommandIo { cmd: "adb", source })?;
    let text = String::from_utf8_lossy(&out.stdout);
    parse_foreground_package(&text).ok_or_else(|| DroidXisError::CommandFailed {
        cmd: "dumpsys window",
        detail: "could not detect foreground package".to_string(),
    })
}

fn parse_foreground_package(text: &str) -> Option<String> {
    for line in text.lines() {
        if (line.contains("mCurrentFocus=") || line.contains("mFocusedApp="))
            && let Some(slash_idx) = line.find('/')
        {
            let before = &line[..slash_idx];
            if let Some(pkg) = before.split_whitespace().last() {
                let clean = pkg.trim_start_matches('{');
                if clean.contains('.') {
                    return Some(clean.to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_threadtime_log_entry() {
        let line = "12-15 17:20:01.123  4812  4850 E AndroidRuntime: FATAL EXCEPTION: main";
        let entry = LogEntry::parse(line);
        assert_eq!(entry.level, LogLevel::Error);
        assert_eq!(entry.pid, "4812");
        assert_eq!(entry.raw, line);
    }

    #[test]
    fn extracts_foreground_package() {
        let sample = "  mCurrentFocus=Window{be9584 u0 com.a2rg.keepassxis/com.a2rg.keepassxis.MainActivity}\n";
        assert_eq!(
            parse_foreground_package(sample).as_deref(),
            Some("com.a2rg.keepassxis")
        );
    }
}
