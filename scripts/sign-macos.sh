#!/usr/bin/env bash
# Signs and notarizes the macOS release artifacts.
# Requires a Developer ID identity and a configured notarytool keychain profile.
#
# Usage:
#   APPLE_SIGN_IDENTITY="Developer ID Application: ..." \
#   NOTARY_PROFILE="aak-notary" \
#   ./scripts/sign-macos.sh
set -euo pipefail
cd "$(dirname "$0")/.."

: "${APPLE_SIGN_IDENTITY:?set APPLE_SIGN_IDENTITY}"
: "${NOTARY_PROFILE:?set NOTARY_PROFILE}"

bin_dir="artifacts/release/bin"
bundle_dir="artifacts/release/bundles"

if [[ ! -d "$bin_dir" ]]; then
  echo "missing $bin_dir; run build-release.sh first" >&2
  exit 1
fi

for bin in "$bin_dir"/*; do
  [[ -f "$bin" ]] || continue
  codesign --force --options runtime --timestamp --sign "$APPLE_SIGN_IDENTITY" "$bin"
  codesign --verify --strict --verbose=2 "$bin"
done

for app in target/release/bundle/macos/*.app; do
  [[ -d "$app" ]] || continue
  codesign --force --deep --options runtime --timestamp --sign "$APPLE_SIGN_IDENTITY" "$app"
  codesign --verify --deep --strict --verbose=2 "$app"
done

shopt -s nullglob
for dmg in "$bundle_dir"/*.dmg; do
  codesign --force --timestamp --sign "$APPLE_SIGN_IDENTITY" "$dmg"
  xcrun notarytool submit "$dmg" --keychain-profile "$NOTARY_PROFILE" --wait
  xcrun stapler staple "$dmg"
  spctl -a -vv "$dmg"
done

echo "macos-signing=OK"
