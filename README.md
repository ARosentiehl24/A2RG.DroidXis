# DroidXis

Modern, lightweight **Rust** desktop controller & launcher for **Android mirroring and ADB control** powered by `scrcpy` and `adb`, built with `eframe` / `egui`.

## Features

- **Live Device Discovery:** Automatically detects USB & Wi-Fi Android devices with model name, Android version, battery bar, and IP address, plus **1-click Restart ADB**.
- **One-Click Mirroring (`scrcpy`):**
  - **Stream Presets:** `Low Latency` (720p · 120fps), `Balanced` (1280p · 60fps), `High Quality` (Native · 24M)
  - Always on top, Stay awake, Turn phone screen off, Audio forwarding
  - Built-in **Wayland / NVIDIA X11 fix** (`SDL_VIDEODRIVER=x11`)
  - Optional MP4 screen recording to `~/Videos`
- **Wireless ADB in 1 Click:** Switch a USB-connected phone to `adb tcpip 5555` and connect over Wi-Fi automatically, or connect directly by IP.
- **Quick Controls:** Back, Home, Recents, Power, Wake, Volume, PNG Screenshot (`~/Pictures`), text input to phone, **Open URL** in phone browser, and **Universal Drag & Drop** (install `.apk` or push any file to `/sdcard/Download/`).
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

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

[MIT](LICENSE)
