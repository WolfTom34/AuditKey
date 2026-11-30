#!/usr/bin/env bash
# Verifies that release binaries are signed/notarized. Fails closed without certificates.
set -euo pipefail
cd "$(dirname "$0")/.."

bin_dir="${1:-artifacts/release/bin}"
if [[ ! -d "$bin_dir" ]]; then
  echo "MISSING: $bin_dir (run build-release.sh first)" >&2
  exit 1
fi

case "$(uname -s)" in
  Darwin)
    for bin in "$bin_dir"/*; do
      codesign --verify --deep --strict --verbose=2 "$bin"
      spctl -a -vv "$bin" 2>&1 | grep -q 'accepted' || {
        echo "NOT_NOTARIZED: $bin" >&2
        exit 1
      }
    done
    ;;
  MINGW*|MSYS*|CYGWIN*)
    for bin in "$bin_dir"/*.exe; do
      signtool verify /pa "$bin"
    done
    ;;
  *)
    echo "unsupported signing host: $(uname -s)" >&2
    exit 2
    ;;
esac
echo "signatures=VERIFIED"
