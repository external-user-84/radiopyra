#!/usr/bin/env bash
# RadioPyra for macOS: RadioPyra.app in a disk image.
#
#   packaging/macos/build-dmg.sh
#
# Needs the minimal FFmpeg (tools/ffmpeg-min/build.sh, or FFMPEG_DIR), built
# with the same MACOSX_DEPLOYMENT_TARGET (default here: 11.0). Without an
# Apple Developer ID the app is only signed ad hoc: macOS asks for
# confirmation on first start (right click → Open, or System Settings →
# Privacy & Security → Open Anyway).
# Output: target/dist/RadioPyra-<version>-macos-<arch>.dmg
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
export FFMPEG_DIR="${FFMPEG_DIR:-$ROOT/tools/ffmpeg-min/out}"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
# Info.plist takes numbers only; "1.0.0-beta.1" stays in the file name
# and in the program's own "About" window
NUMERIC_VERSION="${VERSION%%-*}"
ARCH="$(uname -m)"

cargo build --release --locked -p radiopyra

STAGE="$ROOT/target/dmg"
APP="$STAGE/RadioPyra.app"
rm -rf "$STAGE"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Frameworks" "$APP/Contents/Resources"
install -m755 target/release/radiopyra "$APP/Contents/MacOS/radiopyra"

# FFmpeg libraries into Frameworks, referenced through @rpath instead of
# the absolute paths of the build folder
LIBS=()
for name in avcodec avformat avutil swresample; do
    real="$(ls "$FFMPEG_DIR"/lib/lib$name.*.dylib | grep -E "lib$name\.[0-9]+\.dylib$" | head -1)"
    cp "$real" "$APP/Contents/Frameworks/"
    LIBS+=("$(basename "$real")")
done
relink() { # file: point every FFmpeg reference at @rpath
    local file="$1" dep
    for dep in $(otool -L "$file" | awk 'NR>1 {print $1}' | grep -E "/lib(avcodec|avformat|avutil|swresample)\.[0-9]+\.dylib$" || true); do
        install_name_tool -change "$dep" "@rpath/$(basename "$dep")" "$file"
    done
}
for lib in "${LIBS[@]}"; do
    f="$APP/Contents/Frameworks/$lib"
    chmod 644 "$f"
    install_name_tool -id "@rpath/$lib" "$f"
    install_name_tool -add_rpath "@loader_path" "$f" 2>/dev/null || true
    relink "$f"
done
relink "$APP/Contents/MacOS/radiopyra"
install_name_tool -add_rpath "@executable_path/../Frameworks" "$APP/Contents/MacOS/radiopyra"

# icon
ICONSET="$STAGE/RadioPyra.iconset"
mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
    sips -z $s $s packaging/macos/icon-1024.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
    d=$((s * 2))
    sips -z $d $d packaging/macos/icon-1024.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/RadioPyra.icns"
rm -rf "$ICONSET"

# CFBundleLocalizations: the languages of the program, so that the menus and
# dialogs that macOS adds follow them; the texts are inside the program, no
# .lproj folders are needed. To macOS "pt" alone is Brazilian: both are listed.
cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>com.radiopyra.RadioPyra</string>
    <key>CFBundleName</key><string>RadioPyra</string>
    <key>CFBundleDisplayName</key><string>RadioPyra</string>
    <key>CFBundleExecutable</key><string>radiopyra</string>
    <key>CFBundleIconFile</key><string>RadioPyra</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$NUMERIC_VERSION</string>
    <key>CFBundleVersion</key><string>$NUMERIC_VERSION</string>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleLocalizations</key>
    <array>
        <string>cs</string><string>da</string><string>de</string><string>en</string>
        <string>es</string><string>fr</string><string>it</string><string>nl</string>
        <string>nb</string><string>pl</string><string>pt</string><string>pt-PT</string>
        <string>sk</string><string>sv</string><string>ru</string><string>ja</string>
        <string>zh-Hans</string><string>ko</string>
    </array>
    <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.music</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSHumanReadableCopyright</key><string>© 2026 Jakub Górny i współtwórcy. GPL-3.0-or-later.</string>
</dict>
</plist>
EOF

mkdir -p "$APP/Contents/Resources/licenses"
cp LICENSE "$APP/Contents/Resources/licenses/LICENSE.txt"
cp packaging/windows/THIRD-PARTY.txt packaging/licenses/LAME-LGPL-2.txt "$APP/Contents/Resources/licenses/"
cp "$FFMPEG_DIR"/COPYING.LGPLv2.1 "$APP/Contents/Resources/licenses/FFmpeg-COPYING.LGPLv2.1" 2>/dev/null || true

# ad hoc signature (Apple Silicon refuses to run unsigned code); with a
# Developer ID in RADIOPYRA_SIGN_ID: a real signature with the hardened
# runtime that notarisation needs (ad hoc it would block the libraries)
if [ -n "${RADIOPYRA_SIGN_ID:-}" ]; then
    SIGN=(--sign "$RADIOPYRA_SIGN_ID" --options runtime --timestamp)
else
    SIGN=(--sign - --timestamp=none)
fi
codesign --force "${SIGN[@]}" "$APP"/Contents/Frameworks/*.dylib
codesign --force "${SIGN[@]}" "$APP"
codesign --verify --deep --strict "$APP"
echo "libraries:"
otool -L "$APP/Contents/MacOS/radiopyra" | sed -n '2,$p'

# disk image with a shortcut to Applications for drag-and-drop install
ln -s /Applications "$STAGE/Applications"
mkdir -p target/dist
OUT="target/dist/RadioPyra-$VERSION-macos-$ARCH.dmg"
rm -f "$OUT"
hdiutil create -volname "RadioPyra" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$OUT"
echo "done: $OUT"
