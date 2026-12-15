#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"
cargo build --release

mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/scalable/apps"
install -m 755 target/release/droidxis "$HOME/.local/bin/droidxis"
install -m 644 assets/droidxis.svg "$HOME/.local/share/icons/hicolor/scalable/apps/droidxis.svg"

cat > "$HOME/.local/share/applications/droidxis.desktop" << 'EOF'
[Desktop Entry]
Type=Application
Name=DroidXis
Comment=Android Mirror & Control via scrcpy and ADB
Exec=/home/a2rg/.local/bin/droidxis
Icon=droidxis
Terminal=false
Categories=Utility;System;
StartupWMClass=DroidXis
EOF

update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
echo "DroidXis installed to $HOME/.local/bin/droidxis"
