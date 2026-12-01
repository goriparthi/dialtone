#!/usr/bin/env bash
# Wraps a signed dialtonectl in a signed, notarized, stapled DMG with the Dialtone volume icon.
# Usage: scripts/package-dmg.sh <dist dir holding signed dialtonectl> <version tag> <signing identity>
set -euo pipefail
cd "$(dirname "$0")/.."

DIST="$1"; TAG="$2"; IDENTITY="$3"
PROFILE="${NOTARY_PROFILE:-redline}"
DMG="$DIST/Dialtone-$TAG-macos-arm64.dmg"
STAGE="$(mktemp -d)"; RW="$(mktemp -d)/rw.dmg"; MNT="$(mktemp -d)"
trap 'hdiutil detach -quiet "$MNT" 2>/dev/null || true; rm -rf "$STAGE" "$(dirname "$RW")" "$MNT"' EXIT

codesign --verify --strict "$DIST/dialtonectl"
cp "$DIST/dialtonectl" "$STAGE/"
cp brand/icons/dialtone.icns "$STAGE/.VolumeIcon.icns"
cat > "$STAGE/Read me.txt" <<EOF
Dialtone $TAG: know before you hit send.

Install (Terminal):
  mkdir -p ~/.local/bin && cp /Volumes/Dialtone/dialtonectl ~/.local/bin/

Use:
  dialtonectl status    one reading; exit 0 Clear, 1 Strained, 2 Poor, 3 Offline
  dialtonectl watch     keep measuring, paced by power source

https://github.com/goriparthi/dialtone
EOF

hdiutil create -quiet -volname Dialtone -srcfolder "$STAGE" -fs HFS+ -format UDRW -ov "$RW"
hdiutil attach -quiet -nobrowse -noautoopen -mountpoint "$MNT" "$RW"
SetFile -a C "$MNT"
SetFile -a V "$MNT/.VolumeIcon.icns"
hdiutil detach -quiet "$MNT"
rm -f "$DMG"
hdiutil convert -quiet "$RW" -format UDZO -imagekey zlib-level=9 -o "$DMG"

codesign --force --timestamp --sign "$IDENTITY" "$DMG"
xcrun notarytool submit "$DMG" --keychain-profile "$PROFILE" --wait
xcrun stapler staple "$DMG"
spctl -a -t open --context context:primary-signature -v "$DMG"
(cd "$DIST" && shasum -a 256 "$(basename "$DMG")" > "$(basename "$DMG").sha256")
