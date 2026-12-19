#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"
cargo build --release --locked

mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/scalable/apps"
install -m 755 target/release/droidxis "$HOME/.local/bin/droidxis"
install -m 644 assets/droidxis.svg "$HOME/.local/share/icons/hicolor/scalable/apps/droidxis.svg"

desktop_exec="$HOME/.local/bin/droidxis"
desktop_exec=${desktop_exec//\\/\\\\}
desktop_exec=${desktop_exec//\"/\\\"}
desktop_exec=${desktop_exec//%/%%}
while IFS= read -r line; do
    if [[ "$line" == Exec=* ]]; then
        printf 'Exec="%s"\n' "$desktop_exec"
    else
        printf '%s\n' "$line"
    fi
done < packaging/linux/droidxis.desktop > "$HOME/.local/share/applications/droidxis.desktop"

update-desktop-database "$HOME/.local/share/applications" 2>/dev/null || true
echo "DroidXis installed to $HOME/.local/bin/droidxis"
