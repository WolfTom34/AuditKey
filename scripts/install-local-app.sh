#!/usr/bin/env bash
# Installs the locally built macOS app for development use only.
# Never used by the release workflow: the bundle is ad-hoc signed and not notarized.
set -euo pipefail
cd "$(dirname "$0")/.."

system=false
source=""
for arg in "$@"; do
  case "$arg" in
    --system) system=true ;;
    --*) echo "usage: install-local-app.sh [--system] [app-bundle]" >&2; exit 2 ;;
    *) source="$arg" ;;
  esac
done

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "install-local-app: macOS only" >&2
  exit 2
fi

if [[ -z "$source" ]]; then
  source="target/release/bundle/macos/Alliance Audit Key.app"
fi
if [[ ! -d "$source" ]]; then
  echo "MISSING bundle: $source (run package-release.sh first)" >&2
  exit 1
fi

if pgrep -x aak-tauri >/dev/null 2>&1 || pgrep -f "Alliance Audit Key.app/Contents/MacOS" >/dev/null 2>&1; then
  echo "REFUSED: Alliance Audit Key is running; quit it before installing." >&2
  exit 1
fi

codesign --force --deep --sign - "$source"
codesign --verify --deep --strict "$source"

if $system; then
  destination_root="/Applications"
else
  destination_root="$HOME/Applications"
fi
destination="$destination_root/Alliance Audit Key (DEV).app"
mkdir -p "$destination_root"
if [[ ! -w "$destination_root" ]]; then
  echo "REFUSED: $destination_root is not writable" >&2
  exit 1
fi

stage="$(mktemp -d "$destination_root/.aak-install.XXXXXX")"
trap 'rm -rf "$stage"' EXIT
ditto "$source" "$stage/Alliance Audit Key (DEV).app"
rm -rf "$destination"
mv "$stage/Alliance Audit Key (DEV).app" "$destination"
codesign --verify --deep --strict "$destination"
echo "installed=$destination"
echo "note=ad-hoc signed, not notarized; development only"
