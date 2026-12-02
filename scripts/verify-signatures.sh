#!/usr/bin/env bash
# Verifies that release binaries are signed/notarized and optionally writes signature proof.
# Fails closed without certificates.
set -euo pipefail
cd "$(dirname "$0")/.."

bin_dir="artifacts/release/bin"
bundle_dir="artifacts/release/bundles"
proof_path=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --proof)
      proof_path="${2:?--proof requires a path}"
      shift 2
      ;;
    --proof=*)
      proof_path="${1#--proof=}"
      shift
      ;;
    --*)
      echo "usage: verify-signatures.sh [bin-dir] [bundle-dir] [--proof path]" >&2
      exit 2
      ;;
    *)
      if [[ "$bin_dir" == "artifacts/release/bin" ]]; then
        bin_dir="$1"
      else
        bundle_dir="$1"
      fi
      shift
      ;;
  esac
done

if [[ ! -d "$bin_dir" ]]; then
  echo "MISSING: $bin_dir (run build-release.sh first)" >&2
  exit 1
fi

case "$(uname -s)" in
  Darwin)
    fingerprint=""
    for bin in "$bin_dir"/*; do
      codesign --verify --deep --strict --verbose=2 "$bin"
      spctl -a -vv "$bin" 2>&1 | grep -q 'accepted' || {
        echo "NOT_NOTARIZED: $bin" >&2
        exit 1
      }
      cert_dir="$(mktemp -d)"
      if codesign -d --extract-certificates "$cert_dir/cert" "$bin" >/dev/null 2>&1 && [[ -f "$cert_dir/cert0" ]]; then
        fingerprint="$(openssl x509 -inform DER -in "$cert_dir/cert0" -noout -fingerprint -sha256 | sed 's/.*=//; s/://g' | tr 'A-F' 'a-f')"
      fi
      rm -rf "$cert_dir"
    done
    if [[ -d "$bundle_dir" ]]; then
      for bundle in "$bundle_dir"/*.dmg; do
        [[ -e "$bundle" ]] || continue
        codesign --verify --verbose=2 "$bundle"
        spctl -a -vv "$bundle" 2>&1 | grep -q 'accepted' || {
          echo "NOT_NOTARIZED: $bundle" >&2
          exit 1
        }
      done
    fi
    [[ -n "$fingerprint" ]] || { echo "NO_SIGNING_CERTIFICATE" >&2; exit 1; }
    if [[ -n "$proof_path" ]]; then
      mkdir -p "$(dirname "$proof_path")"
      python3 - "$proof_path" macos "$fingerprint" <<'PY'
import json, sys
path, platform, fingerprint = sys.argv[1], sys.argv[2], sys.argv[3]
try:
    data = json.load(open(path))
except Exception:
    data = {}
data[platform] = {"fingerprintSha256": fingerprint, "verified": True}
open(path, "w").write(json.dumps(data, indent=2) + "\n")
PY
    fi
    ;;
  MINGW*|MSYS*|CYGWIN*)
    for bin in "$bin_dir"/*.exe; do
      signtool verify /pa "$bin"
    done
    if [[ -d "$bundle_dir" ]]; then
      for bundle in "$bundle_dir"/*.msi "$bundle_dir"/*.exe; do
        [[ -e "$bundle" ]] || continue
        signtool verify /pa "$bundle"
      done
    fi
    if [[ -n "$proof_path" ]]; then
      first="$(find "$bin_dir" -name '*.exe' | head -1)"
      fingerprint="$(powershell -NoProfile -Command "\$s=Get-AuthenticodeSignature '$first'; if (\$null -eq \$s.SignerCertificate) { exit 2 }; \$h=[System.Security.Cryptography.SHA256]::Create().ComputeHash(\$s.SignerCertificate.RawData); (\$h | ForEach-Object { \$_.ToString('x2') }) -join ''")"
      mkdir -p "$(dirname "$proof_path")"
      python3 - "$proof_path" windows "$fingerprint" <<'PY'
import json, sys
path, platform, fingerprint = sys.argv[1], sys.argv[2], sys.argv[3]
try:
    data = json.load(open(path))
except Exception:
    data = {}
data[platform] = {"fingerprintSha256": fingerprint, "verified": True}
open(path, "w").write(json.dumps(data, indent=2) + "\n")
PY
    fi
    ;;
  *)
    echo "unsupported signing host: $(uname -s)" >&2
    exit 2
    ;;
esac
echo "signatures=VERIFIED"
