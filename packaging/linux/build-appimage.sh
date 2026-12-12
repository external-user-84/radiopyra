#!/usr/bin/env bash
# RadioPyra AppImage: one file that runs on most Linux distributions.
#
#   packaging/linux/build-appimage.sh
#
# Needs the minimal FFmpeg (tools/ffmpeg-min/build.sh, or FFMPEG_DIR) and
# appimagetool (APPIMAGETOOL=path, default: appimagetool on PATH). Build on
# the oldest distribution you want to support (glibc is not bundled); the
# release workflow uses Ubuntu 22.04. Output: target/dist/RadioPyra-<version>-x86_64.AppImage
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
export FFMPEG_DIR="${FFMPEG_DIR:-$ROOT/tools/ffmpeg-min/out}"
APPIMAGETOOL="${APPIMAGETOOL:-appimagetool}"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
ARCH="$(uname -m)"
ID=com.radiopyra.RadioPyra

# The FFmpeg libraries travel in usr/lib next to usr/bin; an RPATH (not
# LD_LIBRARY_PATH, which would leak into programs RadioPyra starts, such as
# the web browser) points the executable at them.
RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-Wl,-rpath,\$ORIGIN/../lib -C link-arg=-Wl,--disable-new-dtags" \
    cargo build --release --locked -p radiopyra

APPDIR="$ROOT/target/appimage/RadioPyra.AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/lib" "$APPDIR/usr/share/applications" \
    "$APPDIR/usr/share/metainfo" "$APPDIR/usr/share/icons/hicolor/512x512/apps" \
    "$APPDIR/usr/share/doc/radiopyra"

install -m755 target/release/radiopyra "$APPDIR/usr/bin/radiopyra"
for lib in avcodec avformat avutil swresample; do
    cp -a "$FFMPEG_DIR"/lib/lib$lib.so* "$APPDIR/usr/lib/"
done
install -m644 packaging/linux/$ID.desktop "$APPDIR/usr/share/applications/"
install -m644 packaging/linux/$ID.metainfo.xml "$APPDIR/usr/share/metainfo/$ID.appdata.xml"
install -m644 packaging/linux/$ID.png "$APPDIR/usr/share/icons/hicolor/512x512/apps/"
install -m644 LICENSE "$APPDIR/usr/share/doc/radiopyra/LICENSE.txt"
install -m644 packaging/windows/THIRD-PARTY.txt "$APPDIR/usr/share/doc/radiopyra/"
cp "$FFMPEG_DIR"/COPYING.LGPLv2.1 "$APPDIR/usr/share/doc/radiopyra/FFmpeg-COPYING.LGPLv2.1" 2>/dev/null || true
cp packaging/licenses/LAME-LGPL-2.txt "$APPDIR/usr/share/doc/radiopyra/"

# AppImage root: desktop file, icon and the start script
cp packaging/linux/$ID.desktop packaging/linux/$ID.png "$APPDIR/"
ln -s $ID.png "$APPDIR/.DirIcon"
cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/radiopyra" "$@"
EOF
chmod 755 "$APPDIR/AppRun"

echo "libraries the system must provide:"
readelf -d "$APPDIR/usr/bin/radiopyra" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/  \1/p'

mkdir -p target/dist
OUT="target/dist/RadioPyra-$VERSION-$ARCH.AppImage"
# APPIMAGE_RUNTIME: a pinned runtime file instead of the latest download
RUNTIME=()
[ -n "${APPIMAGE_RUNTIME:-}" ] && RUNTIME=(--runtime-file "$APPIMAGE_RUNTIME")
ARCH="$ARCH" "$APPIMAGETOOL" --no-appstream "${RUNTIME[@]}" "$APPDIR" "$OUT"
echo "done: $OUT"
