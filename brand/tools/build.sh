#!/bin/bash
# Rebuilds the whole brand kit from build.py: SVGs, tokens, PNGs, ICNS and ICO. macOS only (AppKit).
set -euo pipefail
TOOLS="$(cd "$(dirname "$0")" && pwd)"; BRAND="$(dirname "$TOOLS")"
python3 "$TOOLS/build.py" "$BRAND"
BIN="$(mktemp -d)/rasterize"; swiftc -O -o "$BIN" "$TOOLS/rasterize.swift" 2>/dev/null
raster() { "$BIN" "$@"; }

for px in 16 32 64 128 256 512 1024; do raster "$BRAND/icons/dialtone-app-icon.svg" "$BRAND/icons/dialtone-app-$px.png" "$px"; done
for set in light dark; do for f in "$BRAND"/glyphs/$set/*.svg; do
  for px in 16 20 24 32 40 48; do raster "$f" "${f%.svg}-$px.png" "$px"; done
done; done
for f in "$BRAND"/glyphs/template/*.svg; do
  for px in 16 18 22 24 32 36 48 54; do raster "$f" "${f%.svg}-$px.png" "$px"; done
done
raster "$BRAND/preview/dialtone-brand-board.svg" "$BRAND/preview/dialtone-brand-board.png" 1440 1180

SET="$(mktemp -d)/dialtone.iconset"; mkdir -p "$SET"
for px in 16 32 128 256 512; do
  raster "$BRAND/icons/dialtone-app-icon.svg" "$SET/icon_${px}x${px}.png" "$px"
  raster "$BRAND/icons/dialtone-app-icon.svg" "$SET/icon_${px}x${px}@2x.png" "$((px * 2))"
done
iconutil -c icns -o "$BRAND/icons/dialtone.icns" "$SET"
python3 "$TOOLS/ico.py" "$BRAND/icons/dialtone.ico" "$BIN" "$BRAND/icons/dialtone-app-icon.svg"
echo "brand kit rebuilt in $BRAND"
