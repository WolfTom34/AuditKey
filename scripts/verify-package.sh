#!/usr/bin/env bash
# AAK — static packaging checks. Does not build; verifies the packaging inputs.
set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
config="$repo/src-tauri/tauri.conf.json"
icons="$repo/src-tauri/icons"
failures=0

fail() {
  echo "FAIL: $1"
  failures=$((failures + 1))
}

[ -f "$config" ] || { echo "FAIL: missing $config"; exit 1; }

python3 - "$config" <<'PY' || { echo "packaging=FAILED (config)"; exit 1; }
import json, sys
config = json.load(open(sys.argv[1], encoding="utf-8"))
errors = []
for key in ("productName", "version", "identifier"):
    if not config.get(key):
        errors.append(f"config.{key} missing")
bundle = config.get("bundle") or {}
if not bundle.get("active"):
    errors.append("bundle.active is not true")
if not bundle.get("icon"):
    errors.append("bundle.icon is empty")
csp = ((config.get("app") or {}).get("security") or {}).get("csp")
if not csp or "default-src 'self'" not in csp:
    errors.append("app.security.csp missing or too permissive")
for error in errors:
    print(f"FAIL: {error}")
sys.exit(1 if errors else 0)
PY

for icon in 32x32.png 128x128.png 128x128@2x.png icon.icns icon.ico; do
  if [ ! -s "$icons/$icon" ]; then
    fail "icon missing or empty: icons/$icon"
  fi
done

for pattern in ".env" "*.pem" "*.key" "*.p12" "*.pfx"; do
  while IFS= read -r found; do
    [ -z "$found" ] || fail "secret-like file in packaging tree: $found"
  done < <(find "$repo/src-tauri" "$repo/src-ui/dist" -name "$pattern" -type f 2>/dev/null || true)
done

if [ "$failures" -ne 0 ]; then
  echo "packaging=FAILED ($failures)"
  exit 1
fi
echo "packaging=OK"
