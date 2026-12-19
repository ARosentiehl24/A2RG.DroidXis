# DroidXis

Modern, lightweight **Rust** desktop controller & launcher for **Android mirroring and ADB control** powered by `scrcpy` and `adb`, built with `eframe` / `egui`.

## Features

- **Live Device Discovery:** Automatically detects USB & Wi-Fi Android devices with model name, Android version, battery bar, and IP address, plus **1-click Restart ADB**.
- **One-Click Mirroring (`scrcpy`):**
  - **Stream Presets:** `Low Latency` (720p · 120fps), `Balanced` (1280p · 60fps), `High Quality` (Native · 24M)
  - Always on top, Stay awake, Turn phone screen off, Audio forwarding
  - Built-in **Wayland / NVIDIA X11 fix** (`SDL_VIDEODRIVER=x11`)
  - Optional MP4 screen recording to the system's Videos or Movies folder
- **Wireless ADB in 1 Click:** Switch a USB-connected phone to `adb tcpip 5555` and connect over Wi-Fi automatically, or connect directly by IP.
- **Quick Controls:** Back, Home, Recents, Power, Wake, Volume, PNG Screenshot (Pictures folder), text input to phone, **Open URL** in phone browser, and **Universal Drag & Drop** (install `.apk` or push any file to `/sdcard/Download/`).
- **Persistent Preferences:** Saved automatically in the operating system's configuration directory.

## Requirements

- Linux (Wayland or X11, x64), Windows (x64 or ARM64), or macOS (Intel or Apple Silicon).
- Android phone with USB debugging enabled, or an existing wireless ADB connection.
- `adb` and `scrcpy` installed on the desktop. DroidXis launches these tools for device control and mirroring.
- Rust toolchain (`cargo`) when building from source.

## Install

Download the package for your operating system and architecture from [GitHub Releases](https://github.com/ARosentiehl24/A2RG.DroidXis/releases). GitHub Actions also builds and packages each desktop target in the same repository, with development builds available in the workflow's **Artifacts** section.

| Platform | Artifact | Dependencies |
| --- | --- | --- |
| Linux (x64) | `.AppImage` or `.tar.gz` | Install `scrcpy` and `adb` using your distribution's package manager. |
| Windows (x64) | `.msi` or portable `.zip` | `winget install --exact Genymobile.scrcpy` |
| Windows (ARM64) | Portable `.zip` | Install the Windows ARM64 scrcpy release and its ADB tools. |
| macOS (Intel or Apple Silicon) | `.dmg` or `.app.zip` | `brew install scrcpy` and `brew install --cask android-platform-tools` |

On Linux, make the AppImage executable (`chmod +x DroidXis-*.AppImage`) before launching it. The archive includes the binary under `usr/bin` and the desktop launcher and icon. On Windows, install the MSI or extract the ZIP and launch `droidxis.exe`. If USB is unavailable, install the phone manufacturer's [ADB driver](https://developer.android.com/studio/run/oem-usb). On macOS, open the DMG and drag DroidXis into Applications. The generated Windows and macOS packages are not publisher-signed or notarized yet.

For the official tool downloads and instructions, consult [scrcpy for Windows](https://github.com/Genymobile/scrcpy/blob/master/doc/windows.md), [scrcpy for macOS](https://github.com/Genymobile/scrcpy/blob/master/doc/macos.md) or [Android Platform Tools](https://developer.android.com/tools/releases/platform-tools).

### Tool discovery

DroidXis looks for `adb` and `scrcpy` beside its executable, in an adjacent `tools` directory, on `PATH`, in standard Android SDK folders, and in common Homebrew/MacPorts locations on macOS. On Windows, ADB can also be found alongside the installed scrcpy executable. For a custom installation, set `DROIDXIS_ADB` and/or `DROIDXIS_SCRCPY` to the absolute paths of the corresponding executables before launching DroidXis. The dependencies must be executable and scrcpy's companion files must stay together. Restart the application after installing tools or changing the environment.

### Local files

| Platform | Preferences | Screenshots | Recordings | Exported logs |
| --- | --- | --- | --- | --- |
| Linux | `~/.config/droidxis/config.json` (or XDG equivalent) | Pictures | Videos | Documents |
| Windows | `%APPDATA%/droidxis/config.json` | Pictures | Videos | Documents |
| macOS | `~/Library/Application Support/droidxis/config.json` | Pictures | Movies | Documents |

The actual media directories follow system-defined user folders. Existing Linux preferences and captures remain accessible. The Wayland/NVIDIA X11 compatibility switch is displayed on Linux.

## Build from source

Install a stable Rust toolchain and platform build prerequisites (Visual Studio C++ Build Tools on Windows, Xcode Command Line Tools on macOS, native GUI development libraries on Linux).

```bash
git clone https://github.com/ARosentiehl24/A2RG.DroidXis.git
cd A2RG.DroidXis
cargo run --locked --release
```

On Linux, desktop integration can be installed locally with the provided script:

```bash
./install.sh
```

## Development

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The CI matrix compiles and tests all five targets, builds release binaries and produces platform packages. Before publishing a release, verify on physical Windows and macOS systems with an Android phone: USB and Wi-Fi discovery, mirroring and recording, screenshots and gallery opening, clipboard input, APK installation and file transfer, logcat export, and preference persistence.

## License

[MIT](LICENSE)
