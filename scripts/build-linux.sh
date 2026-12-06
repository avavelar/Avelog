#!/usr/bin/env bash
# Gera um AppImage portátil em release/.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
# `AVELOG_NATIVE_CPU=1` compila só para este processador (`-C target-cpu=native`),
# com os SIMD da máquina; o binário deixa de abrir em processadores mais antigos.
if [ -n "${AVELOG_NATIVE_CPU:-}" ]; then
  export RUSTFLAGS="${RUSTFLAGS:-} -C target-cpu=native"
fi
cargo build --release
APPDIR="release/Avelog.AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/256x256/apps"
cp "$TARGET_DIR/release/avelog" "$APPDIR/usr/bin/avelog"
if [ -f build/icon.png ]; then cp build/icon.png "$APPDIR/avelog.png"; cp build/icon.png "$APPDIR/usr/share/icons/hicolor/256x256/apps/avelog.png"; fi
cat > "$APPDIR/avelog.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Avelog
Comment=Terminal SSH e Telnet portátil
Exec=avelog
Icon=avelog
Categories=Network;TerminalEmulator;
Terminal=false
DESKTOP
cp "$APPDIR/avelog.desktop" "$APPDIR/usr/share/applications/avelog.desktop"
ln -sf usr/bin/avelog "$APPDIR/AppRun"
chmod +x "$APPDIR/AppRun"
APPIMAGE="release/Avelog-$VERSION-$(uname -m).AppImage"
if command -v appimagetool >/dev/null 2>&1; then
  ARCH=$(uname -m) appimagetool --appimage-extract-and-run "$APPDIR" "$APPIMAGE"
  echo "Pronto: $APPIMAGE ($(du -h "$APPIMAGE" | cut -f1 | tr -d ' '))"
else
  echo "appimagetool não encontrado; a pasta $APPDIR está pronta para empacotar."
  echo "Instale em https://github.com/AppImage/appimagetool (ou baixe o AppRun) e rode de novo."
fi
