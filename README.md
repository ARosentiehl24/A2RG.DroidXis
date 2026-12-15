# DroidXis

Modern, lightweight **Rust** desktop controller & launcher for **Android mirroring and ADB control** powered by `scrcpy` and `adb`, built with `eframe` / `egui`.

## Features

- **Live Device Discovery:** Automatically detects USB & Wi-Fi Android devices with model name, Android version, battery level, and IP address (with optional emulator filtering).
- **One-Click Mirroring (`scrcpy`):**
  - Always on top (`--always-on-top`)
  - Stay awake (`--stay-awake`) & turn phone screen off (`--turn-screen-off`)
  - Audio forwarding toggle
  - Resolution (`Native`, `1920p`, `1280p`, `1080p`, `720p`), FPS (`30/60/90/120`), and Bitrate (`4–24 Mbps`)
  - Built-in **Wayland / NVIDIA X11 fix** (`SDL_VIDEODRIVER=x11`)
  - Optional MP4 screen recording to `~/Videos`
- **Wireless ADB in 1 Click:** Switch a USB-connected phone to `adb tcpip 5555` and connect over Wi-Fi automatically.
- **Quick Controls:** Back, Home, Recents, Power, Wake, Volume, PNG Screenshot (`~/Pictures`), text input to phone, and **Drag & Drop `.apk`** installation.
- **Persistent Preferences:** Saved automatically in `~/.config/droidxis/config.json`.

## Requirements

- Linux (Wayland or X11)
- `adb` (`android-tools`)
- `scrcpy`
- Rust toolchain (`cargo`) to build from source

## Build & Install

```bash
git clone https://github.com/ARosentiehl24/A2RG.DroidXis.git
cd A2RG.DroidXis
./install.sh
```

Or run directly:

```bash
cargo run --release
```

## License

[MIT](LICENSE)
