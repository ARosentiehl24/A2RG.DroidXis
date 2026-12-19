//! Desktop integration shared by the Android control modules and UI.

use crate::error::DroidXisError;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn config_path() -> Option<PathBuf> {
    let standard = dirs::config_dir()?.join("droidxis/config.json");
    // Preserve existing Linux installations if their XDG configuration was customized.
    #[cfg(target_os = "linux")]
    if !standard.exists()
        && let Some(legacy) = dirs::home_dir().map(|home| home.join(".config/droidxis/config.json"))
        && legacy.is_file()
    {
        return Some(legacy);
    }
    Some(standard)
}

fn media_dir(standard: Option<PathBuf>, fallback: &str) -> PathBuf {
    standard
        .unwrap_or_else(|| dirs::home_dir().map_or_else(env::temp_dir, |home| home.join(fallback)))
}

pub(crate) fn pictures_dir() -> PathBuf {
    media_dir(dirs::picture_dir(), "Pictures")
}

pub(crate) fn videos_dir() -> PathBuf {
    let fallback = if cfg!(target_os = "macos") {
        "Movies"
    } else {
        "Videos"
    };
    media_dir(dirs::video_dir(), fallback)
}

pub(crate) fn documents_dir() -> PathBuf {
    media_dir(dirs::document_dir(), "Documents")
}

/// Directories for current captures and any captures from earlier Linux versions.
pub(crate) fn capture_dirs() -> Vec<(PathBuf, bool)> {
    let dirs = vec![(pictures_dir(), false), (videos_dir(), true)];
    #[cfg(target_os = "linux")]
    let dirs = {
        let mut dirs = dirs;
        if let Some(home) = dirs::home_dir() {
            for entry in [(home.join("Pictures"), false), (home.join("Videos"), true)] {
                if !dirs.contains(&entry) {
                    dirs.push(entry);
                }
            }
        }
        dirs
    };
    dirs
}

pub(crate) fn ensure_dir(path: &Path) -> Result<(), DroidXisError> {
    std::fs::create_dir_all(path).map_err(|source| DroidXisError::FileWrite {
        path: path.display().to_string(),
        source,
    })
}

pub(crate) fn open_path(path: &Path) -> std::io::Result<()> {
    open::that_detached(path)
}

pub(crate) fn read_clipboard() -> Result<String, DroidXisError> {
    // Preserve the existing Wayland/X11 clipboard integration on Linux.
    #[cfg(target_os = "linux")]
    for (program, args) in [
        ("wl-paste", &["--no-newline"][..]),
        ("xclip", &["-o", "-selection", "clipboard"][..]),
    ] {
        if let Ok(output) = Command::new(program).args(args).output()
            && output.status.success()
        {
            return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
        }
    }

    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.get_text())
        .map_err(|err| DroidXisError::CommandFailed {
            cmd: "clipboard",
            detail: err.to_string(),
        })
}

pub(crate) fn adb_command() -> Command {
    tool_command(tool_path("adb", "DROIDXIS_ADB"))
}

pub(crate) fn scrcpy_command() -> Command {
    let mut command = tool_command(tool_path("scrcpy", "DROIDXIS_SCRCPY"));
    // scrcpy must use the same adb client as DroidXis to avoid server conflicts.
    command.env("ADB", tool_path("adb", "DROIDXIS_ADB"));
    command
}

fn tool_command(path: PathBuf) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut command = Command::new(path);
        command.creation_flags(CREATE_NO_WINDOW);
        command
    }
    #[cfg(not(windows))]
    Command::new(path)
}

fn tool_path(name: &str, override_var: &str) -> PathBuf {
    if let Some(path) = env::var_os(override_var).filter(|value| !value.is_empty()) {
        return PathBuf::from(path);
    }

    let executable = format!("{name}{}", env::consts::EXE_SUFFIX);
    let mut search_dirs = Vec::new();
    if let Ok(current) = env::current_exe()
        && let Some(parent) = current.parent()
    {
        search_dirs.push(parent.join("tools"));
        search_dirs.push(parent.to_path_buf());
    }
    if let Some(path) = env::var_os("PATH") {
        search_dirs.extend(env::split_paths(&path));
    }
    #[cfg(target_os = "macos")]
    search_dirs
        .extend(["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"].map(PathBuf::from));

    if name == "adb" {
        // Windows portable scrcpy releases also contain adb in the same folder.
        #[cfg(windows)]
        if let Ok(scrcpy) = tool_path("scrcpy", "DROIDXIS_SCRCPY").canonicalize()
            && let Some(parent) = scrcpy.parent()
        {
            search_dirs.push(parent.to_path_buf());
        }
        for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
            if let Some(sdk) = env::var_os(var) {
                search_dirs.push(PathBuf::from(sdk).join("platform-tools"));
            }
        }
        #[cfg(target_os = "linux")]
        if let Some(home) = dirs::home_dir() {
            search_dirs.push(home.join("Android/Sdk/platform-tools"));
        }
        #[cfg(target_os = "macos")]
        if let Some(home) = dirs::home_dir() {
            search_dirs.push(home.join("Library/Android/sdk/platform-tools"));
        }
        #[cfg(windows)]
        if let Some(local) = dirs::data_local_dir() {
            search_dirs.push(local.join("Android/Sdk/platform-tools"));
        }
    }

    search_dirs
        .into_iter()
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(&executable))
        .find(|path| is_executable(path))
        .unwrap_or_else(|| PathBuf::from(executable))
}

fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata()
            .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    path.is_file()
}

pub(crate) fn font_paths() -> Vec<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        [
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/TTF/Inter-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        ]
        .map(PathBuf::from)
        .to_vec()
    }

    #[cfg(target_os = "macos")]
    {
        vec![PathBuf::from(
            "/System/Library/Fonts/Supplemental/Arial.ttf",
        )]
    }

    #[cfg(windows)]
    {
        env::var_os("WINDIR")
            .map_or_default(|root| vec![PathBuf::from(root).join("Fonts/segoeui.ttf")])
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrcpy_uses_the_same_adb_as_device_commands() {
        let adb = adb_command();
        let scrcpy = scrcpy_command();
        assert_eq!(
            scrcpy
                .get_envs()
                .find(|(key, _)| *key == "ADB")
                .and_then(|(_, value)| value),
            Some(adb.get_program()),
        );
    }

    #[test]
    fn gallery_includes_both_capture_destinations() {
        let directories = capture_dirs();
        assert!(directories.contains(&(pictures_dir(), false)));
        assert!(directories.contains(&(videos_dir(), true)));
        assert!(directories.iter().all(|(path, _)| path.is_absolute()));
    }
}
