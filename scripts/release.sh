#!/usr/bin/env bash
# Builds dialtonectl, signs and notarizes it as a zip and a DMG, and publishes a GitHub release.
# Usage: scripts/release.sh   (version comes from Cargo.toml; needs the "redline" notary profile)
set -euo pipefail
cd "$(dirname "$0")/.."

PROFILE="${NOTARY_PROFILE:-redline}"
TARGET="aarch64-apple-darwin"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
TAG="v$VERSION"
DIST="dist/$TAG"
ZIP="dialtonectl-$TAG-macos-arm64.zip"

[ -z "$(git status --porcelain)" ] || { echo "Working tree is dirty; commit first." >&2; exit 1; }
gh release view "$TAG" >/dev/null 2>&1 && { echo "$TAG is already released." >&2; exit 1; }

IDENTITY="$(security find-identity -v -p codesigning | sed -n 's/.*"\(Developer ID Application:[^"]*\)".*/\1/p' | head -1)"
[ -n "$IDENTITY" ] || { echo "No Developer ID Application certificate in the keychain." >&2; exit 1; }

scripts/ci.sh
cargo build --release --locked --target "$TARGET" -p dialtonectl

rm -rf "$DIST" && mkdir -p "$DIST"
cp "target/$TARGET/release/dialtonectl" "$DIST/"
codesign --force --options runtime --timestamp --sign "$IDENTITY" "$DIST/dialtonectl"
codesign --verify --strict --verbose=2 "$DIST/dialtonectl"

(cd "$DIST" && ditto -c -k dialtonectl "$ZIP")
xcrun notarytool submit "$DIST/$ZIP" --keychain-profile "$PROFILE" --wait
(cd "$DIST" && shasum -a 256 "$ZIP" > "$ZIP.sha256")
scripts/package-dmg.sh "$DIST" "$TAG" "$IDENTITY"
DMG="Dialtone-$TAG-macos-arm64.dmg"

git tag -a "$TAG" -m "Dialtone $TAG" && git push origin "$TAG"
gh release create "$TAG" "$DIST/$DMG" "$DIST/$DMG.sha256" "$DIST/$ZIP" "$DIST/$ZIP.sha256" --title "Dialtone $TAG" --notes-file - <<EOF
Command line preview for Apple silicon Macs, signed and notarized. The tray app comes next.

Open \`$DMG\` and copy \`dialtonectl\` to \`~/.local/bin\`, or from the zip:

\`\`\`sh
unzip $ZIP && mkdir -p ~/.local/bin && mv dialtonectl ~/.local/bin/
dialtonectl status
dialtonectl watch
\`\`\`
EOF
