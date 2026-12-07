#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

BIN="target/release/universal-controller"
ICON="packaging/linux/universal-controller.png"
APPIMAGE_TOOL="appimagetool-x86_64.AppImage"

if [[ ! -x "$BIN" ]]; then
    echo "HATA: Önce 'cargo build --release' çalıştırın." >&2
    exit 1
fi
if ! command -v convert >/dev/null 2>&1; then
    echo "HATA: Simge üretimi için ImageMagick (convert) gerekli." >&2
    exit 1
fi
if [[ ! -f "$ICON" ]]; then
    mkdir -p "$(dirname "$ICON")"
    convert -size 256x256 xc:'#0b1220' -fill '#50d2eb' \
        -gravity center -pointsize 150 -font DejaVu-Sans-Bold \
        -annotate 0 'U' "$ICON"
fi

if [[ ! -f "$APPIMAGE_TOOL" ]]; then
    command -v wget >/dev/null 2>&1 || {
        echo "HATA: appimagetool indirmek için wget gerekli." >&2
        exit 1
    }
    wget -q -O "$APPIMAGE_TOOL" \
        https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
    chmod +x "$APPIMAGE_TOOL"
fi

APPDIR="AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin"
install -m 0755 "$BIN" "$APPDIR/usr/bin/universal-controller"
install -m 0755 packaging/linux/AppRun "$APPDIR/AppRun"
install -m 0644 packaging/linux/universal-controller.desktop "$APPDIR/universal-controller.desktop"
install -m 0644 "$ICON" "$APPDIR/universal-controller.png"

ARCH=x86_64 "$ROOT/$APPIMAGE_TOOL" --appimage-extract-and-run \
    "$APPDIR" "$ROOT/universal-monitor-x86_64.AppImage"
echo "Oluşturuldu: $ROOT/universal-monitor-x86_64.AppImage"
