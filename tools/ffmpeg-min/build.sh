#!/usr/bin/env bash
# Minimal FFmpeg for RadioPyra: libavcodec, libavformat, libavutil and
# libswresample with only what internet radio needs (audio decoders, stream
# formats, HTTP(S)/HLS). A full FFmpeg build is ~150 MB, this one a few MB.
#
#   tools/ffmpeg-min/build.sh [output-dir]
#
# Windows: static libraries, which become a part of radiopyra.exe (cargo
# feature "ffmpeg-static"), so that one signature covers everything we ship.
# Run in an MSYS2 UCRT64 shell (nasm, make, diffutils); the compiler is
# Microsoft's, the same that Rust needs (Visual Studio Build Tools).
# Linux/macOS: shared libraries; needs a C compiler, nasm, make; TLS via
# GnuTLS/OpenSSL (Linux) or Secure Transport (macOS).
# Point FFMPEG_DIR at the output directory when building RadioPyra.
set -euo pipefail

VERSION=9.1
# SHA-256 of the release tarball from https://ffmpeg.org/releases (HTTPS)
SHA256="1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433"
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$(mkdir -p "${1:-$HERE/out}" && cd "${1:-$HERE/out}" && pwd)"
WORK="${WORK:-$HERE/work}"
mkdir -p "$WORK"
cd "$WORK"

TARBALL="ffmpeg-$VERSION.tar.xz"
if [ ! -f "$TARBALL" ]; then
    curl -fL --retry 3 -o "$TARBALL.part" "https://ffmpeg.org/releases/$TARBALL"
    mv "$TARBALL.part" "$TARBALL"
fi
if [ -n "$SHA256" ]; then
    echo "$SHA256  $TARBALL" | sha256sum -c -
fi
rm -rf "ffmpeg-$VERSION"
# no-same-owner: sandboxes (Flatpak) cannot restore the archive's owner
tar --no-same-owner -xf "$TARBALL"
cd "ffmpeg-$VERSION"

# Fix from FFmpeg's master, for the release after 9.1 (commit d7c5c6b82d3f,
# "avformat/hls: open the next segment after a read that stopped between
# segments"). Without it, leaving an HLS station while its next segment was
# being opened failed an assertion, which ends the whole program.
# Remove this, --extra-version and the note in THIRD-PARTY.txt with the update.
sed -i.orig '/^    if (c->http_persistent && v->input_read_done) {$/,/^    v->input_read_done = 0;$/d' libavformat/hls.c
if grep -q 'av_assert0(v->input);' libavformat/hls.c || \
   [ $(($(wc -l < libavformat/hls.c.orig) - $(wc -l < libavformat/hls.c))) -ne 8 ]; then
    echo "the HLS fix does not fit FFmpeg $VERSION" >&2
    exit 1
fi

# What a radio stream can be: MP3, AAC/HE-AAC (ADTS, LATM, MP4 segments),
# Ogg Vorbis/Opus, FLAC, WMA (ASF/MMS-over-HTTP), AC-3, PCM, and HLS
# playlists with MPEG-TS or fragmented MP4 segments.
DECODERS="mp1,mp1float,mp2,mp2float,mp3,mp3float,mp3adu,mp3adufloat,aac,aac_fixed,aac_latm,vorbis,opus,flac,wmav1,wmav2,wmapro,wmalossless,ac3,ac3_fixed,eac3,alac,pcm_s16le,pcm_s16be,pcm_u8,pcm_s24le,pcm_f32le,pcm_alaw,pcm_mulaw,adpcm_ima_wav"
DEMUXERS="mp3,aac,loas,ogg,flac,asf,asf_o,hls,mpegts,mov,wav,matroska,ac3,eac3,w64,pcm_s16le,data"
PARSERS="mpegaudio,aac,aac_latm,vorbis,opus,flac,ac3"
PROTOCOLS="file,pipe,http,https,httpproxy,tcp,tls,hls,crypto,data"

FLAGS=(
    --disable-everything --disable-autodetect
    --extra-version=radiopyra
    --disable-programs --disable-doc --disable-debug
    --disable-avdevice --disable-avfilter --disable-swscale
    --enable-avcodec --enable-avformat --enable-swresample
    --enable-small --enable-network
    --enable-decoder="$DECODERS"
    --enable-demuxer="$DEMUXERS"
    --enable-parser="$PARSERS"
    --enable-protocol="$PROTOCOLS"
    --prefix="$OUT"
)

case "$(uname -s)" in
    MINGW*|MSYS*)
        # Microsoft's compiler, wherever Visual Studio or its Build Tools are
        vswhere="$(cygpath -u "$(printenv 'ProgramFiles(x86)' || echo 'C:\Program Files (x86)')")/Microsoft Visual Studio/Installer/vswhere.exe"
        vs="$("$vswhere" -latest -products '*' -property installationPath \
            -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 | tr -d '\r')"
        [ -n "$vs" ] || { echo "no Visual Studio C++ tools found" >&2; exit 1; }
        printf '%s\r\n' "@call \"$vs\\VC\\Auxiliary\\Build\\vcvars64.bat\" >nul" \
            '@echo INCLUDE=%INCLUDE%' '@echo LIB=%LIB%' '@echo TOOLS=%VCToolsInstallDir%' > "$WORK/vc.bat"
        vars="$(MSYS2_ARG_CONV_EXCL='*' "$(cygpath -S)/cmd.exe" /d /c "$(cygpath -w "$WORK/vc.bat")" | tr -d '\r')"
        INCLUDE="$(sed -n 's/^INCLUDE=//p' <<<"$vars")"
        LIB="$(sed -n 's/^LIB=//p' <<<"$vars")"
        tools="$(cygpath -u "$(sed -n 's/^TOOLS=//p' <<<"$vars")")"
        # before /usr/bin, which has another "link"
        PATH="${tools%/}/bin/Hostx64/x64:$PATH"
        export INCLUDE LIB PATH VSLANG=1033 # messages in English
        # Windows TLS (schannel) and threads. -MT: the C runtime inside too,
        # like in the program (packaging/windows/build-release.ps1)
        FLAGS+=(--toolchain=msvc --arch=x86_64 --enable-static --disable-shared
                --extra-cflags=-MT --enable-schannel --enable-w32threads)
        ;;
    Darwin)
        FLAGS+=(--enable-shared --disable-static --enable-securetransport --enable-pthreads)
        ;;
    *)
        FLAGS+=(--enable-shared --disable-static --enable-pthreads)
        if pkg-config --exists gnutls; then FLAGS+=(--enable-gnutls)
        elif pkg-config --exists openssl; then FLAGS+=(--enable-openssl)
        else echo "warning: no TLS library, HLS over https will not work" >&2
        fi
        ;;
esac

# without nasm (e.g. in the Flatpak SDK) build plain C: the audio decoders
# barely use the x86 assembly
command -v nasm >/dev/null || FLAGS+=(--disable-x86asm)

./configure "${FLAGS[@]}"
make -j"$(nproc 2>/dev/null || sysctl -n hw.ncpu)"
make install

# Licence texts next to the libraries (LGPL-2.1+, see README).
cp COPYING.LGPLv2.1 LICENSE.md "$OUT/" 2>/dev/null || true
echo "done: $OUT"
