#!/usr/bin/env bash
# AAK — production gate skeleton (PR0).
# This script is intentionally a dry-run skeleton: check-all remains the active gate
# until PR8. It validates the PR0 production artefacts without touching the build.
set -euo pipefail
cd "$(dirname "$0")/.."

mode="${1:---dry-run}"
if [[ "$mode" != "--dry-run" ]]; then
  echo "check-production: only --dry-run is implemented in PR0" >&2
  exit 2
fi

fail=0
need() {
  if [[ ! -f "$1" ]]; then
    echo "MISSING: $1" >&2
    fail=1
  fi
}

need docs/PRODUCTION-PLAN.md
need docs/PRODUCTION-SCOPE.md
need docs/ACCEPTANCE-PRODUCTION.md
need docs/DECISIONS.md
need capabilities/v1/manifest.json
need inputs/v1-complete/od3-builds.toml
need scripts/check-all.sh

if [[ -e docs/QUALIFICATION-STATUS.md ]]; then
  echo "LEGACY: docs/QUALIFICATION-STATUS.md must be retired in PR0" >&2
  fail=1
fi

python3 - <<'PY'
import json
from pathlib import Path

manifest = json.loads(Path("capabilities/v1/manifest.json").read_text())
assert manifest.get("manifestVersion") == 2, "manifestVersion must be 2"
assert manifest.get("schemaVersion") == 1, "runtime schemaVersion must stay 1 in PR0"
assert manifest.get("builds"), "manifest builds metadata missing"
assert manifest.get("families"), "manifest families metadata missing"
assert len(manifest.get("entries", [])) == 136, "manifest entry count changed in PR0"
print("check-production: manifest v2 metadata OK")
PY

grep -q '16/22' docs/ACCEPTANCE-PRODUCTION.md
grep -q '18/25' docs/ACCEPTANCE-PRODUCTION.md
grep -q 'No-Go' docs/ACCEPTANCE-PRODUCTION.md
grep -q 'G-08 est retiré' docs/ACCEPTANCE-PRODUCTION.md

if [[ "$fail" -ne 0 ]]; then
  echo "check-production=FAILED" >&2
  exit 1
fi

echo "check-production=SKELETON_OK"
echo "note: check-all remains the active gate until PR8"
