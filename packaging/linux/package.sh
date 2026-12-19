#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/../.."
binary=${1:?Provide the release binary path}
version=${2:?Provide the application version}
mkdir -p dist
output="$(pwd)/dist"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

appdir="$work/DroidXis.AppDir"
mkdir -p "$appdir/usr/bin" "$appdir/usr/share/doc/droidxis"
install -m 755 "$binary" "$appdir/usr/bin/droidxis"
install -m 644 packaging/linux/droidxis.desktop "$appdir/droidxis.desktop"
install -m 644 assets/droidxis.svg "$appdir/droidxis.svg"
install -m 644 LICENSE "$appdir/usr/share/doc/droidxis/LICENSE"
ln -s usr/bin/droidxis "$appdir/AppRun"

# Pin and verify the official AppImage tools before execution.
tool="$work/appimagetool"
runtime="$work/runtime"
curl --fail --location --retry 3 -o "$tool" \
    https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
curl --fail --location --retry 3 -o "$runtime" \
    https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
printf '%s  %s\n' ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0 "$tool" | sha256sum --check
printf '%s  %s\n' 2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d "$runtime" | sha256sum --check
chmod +x "$tool"
ARCH=x86_64 "$tool" --appimage-extract-and-run --runtime-file "$runtime" "$appdir" \
    "$output/DroidXis-${version}-linux-x64.AppImage"

# Also provide a plain executable and desktop entry for distributions without FUSE.
tar -czf "$output/DroidXis-${version}-linux-x64.tar.gz" -C "$appdir" usr droidxis.desktop droidxis.svg
