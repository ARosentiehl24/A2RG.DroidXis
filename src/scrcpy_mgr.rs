use crate::config::MirrorConfig;
use crate::error::DroidXisError;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// Tracks active `scrcpy` child processes keyed by ADB device serial.
#[derive(Default)]
pub struct ScrcpyManager {
    active: HashMap<String, Child>,
}

impl ScrcpyManager {
    /// Returns `true` if a `scrcpy` session is currently running for `serial`.
    #[must_use]
    pub fn is_running(&self, serial: &str) -> bool {
        self.active.contains_key(serial)
    }

    /// Polls all tracked `scrcpy` processes and removes any that have exited.
    pub fn poll_exited(&mut self) -> Vec<(String, Option<i32>)> {
        let mut ended = Vec::new();
        let keys: Vec<String> = self.active.keys().cloned().collect();
        for key in keys {
            if let Some(child) = self.active.get_mut(&key)
                && let Ok(Some(status)) = child.try_wait()
            {
                ended.push((key.clone(), status.code()));
                self.active.remove(&key);
            }
        }
        ended
    }

    /// Launches `scrcpy` for `serial` with the user's configured options.
    pub fn start(
        &mut self,
        serial: &str,
        title: &str,
        cfg: &MirrorConfig,
    ) -> Result<String, DroidXisError> {
        if self.is_running(serial) {
            return Ok("Already mirroring".to_string());
        }

        let mut cmd = Command::new("scrcpy");
        cmd.args([
            "-s",
            serial,
            "--window-title",
            &format!("DroidXis • {title}"),
        ]);

        if cfg.always_on_top {
            cmd.arg("--always-on-top");
        }
        if cfg.stay_awake {
            cmd.arg("--stay-awake");
        }
        if cfg.turn_screen_off {
            cmd.arg("--turn-screen-off");
        }
        if !cfg.enable_audio {
            cmd.arg("--no-audio");
        }
        if cfg.max_size > 0 {
            cmd.arg(format!("--max-size={}", cfg.max_size));
        }
        if cfg.max_fps > 0 {
            cmd.arg(format!("--max-fps={}", cfg.max_fps));
        }
        if cfg.bitrate_mbps > 0 {
            cmd.arg(format!("--video-bit-rate={}M", cfg.bitrate_mbps));
        }

        let mut record_note = String::new();
        if cfg.record_on_mirror {
            let videos = std::env::var_os("HOME").map_or_else(
                || PathBuf::from("/tmp"),
                |h| PathBuf::from(h).join("Videos"),
            );
            let _ = std::fs::create_dir_all(&videos);
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs());
            let rec_path = videos.join(format!("DroidXis_{ts}.mp4"));
            cmd.arg("--record").arg(&rec_path);
            record_note = format!(" (recording to {})", rec_path.display());
        }

        if cfg.wayland_x11_fix {
            cmd.env("SDL_VIDEODRIVER", "x11");
        }

        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        let child = cmd.spawn().map_err(|source| DroidXisError::CommandIo {
            cmd: "scrcpy",
            source,
        })?;
        self.active.insert(serial.to_string(), child);
        Ok(format!("Mirroring started for {title}{record_note}"))
    }

    /// Terminates an active `scrcpy` session for `serial`.
    pub fn stop(&mut self, serial: &str) {
        if let Some(mut child) = self.active.remove(serial) {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// Terminates all active `scrcpy` sessions.
    pub fn stop_all(&mut self) {
        let keys: Vec<String> = self.active.keys().cloned().collect();
        for k in keys {
            self.stop(&k);
        }
    }
}

impl Drop for ScrcpyManager {
    fn drop(&mut self) {
        self.stop_all();
    }
}
