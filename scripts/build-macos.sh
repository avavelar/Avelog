#!/usr/bin/env bash
# Gera Avelog.app (portátil) em release/.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
# `AVELOG_NATIVE_CPU=1` compila só para este Mac (`-C target-cpu=native`): os
# SIMD da máquina (o AES-GCM do SSH, por exemplo) entram no lugar do genérico.
# O `.app` deixa de abrir em Macs mais antigos, então não use no release que
# vai ser distribuído. O resto das otimizações está em `[profile.release]`.
if [ -n "${AVELOG_NATIVE_CPU:-}" ]; then
  export RUSTFLAGS="${RUSTFLAGS:-} -C target-cpu=native"
fi
cargo build --release
APP="release/Avelog.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$TARGET_DIR/release/avelog" "$APP/Contents/MacOS/Avelog"
if [ -f build/icon.icns ]; then cp build/icon.icns "$APP/Contents/Resources/icon.icns"; fi
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Avelog</string>
  <key>CFBundleDisplayName</key><string>Avelog</string>
  <key>CFBundleIdentifier</key><string>app.avelog</string>
  <key>CFBundleExecutable</key><string>Avelog</string>
  <key>CFBundleIconFile</key><string>icon.icns</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || true
echo "Pronto: $APP ($(du -h "$APP/Contents/MacOS/Avelog" | cut -f1 | tr -d ' '))"
