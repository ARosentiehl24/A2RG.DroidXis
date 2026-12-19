#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/../.."
binary=${1:?Provide the release binary path}
version=${2:?Provide the application version}
arch=${3:?Provide the architecture (arm64 or x64)}
mkdir -p dist
output="$(pwd)/dist"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

app="$work/DroidXis.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$work/droidxis.iconset"
install -m 755 "$binary" "$app/Contents/MacOS/droidxis"
install -m 644 LICENSE "$app/Contents/Resources/LICENSE"
sed "s/VERSION/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

for size in 16 32 128 256 512; do
    sips -z "$size" "$size" assets/droidxis.png --out "$work/droidxis.iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" assets/droidxis.png --out "$work/droidxis.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$work/droidxis.iconset" -o "$app/Contents/Resources/droidxis.icns"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --strict "$app"

ditto -c -k --keepParent "$app" "$output/DroidXis-${version}-macos-${arch}.app.zip"
mkdir -p "$work/disk"
mv "$app" "$work/disk/"
ln -s /Applications "$work/disk/Applications"
hdiutil create -volname DroidXis -srcfolder "$work/disk" -format UDZO \
    "$output/DroidXis-${version}-macos-${arch}.dmg"
