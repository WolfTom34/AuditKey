#!/usr/bin/env bash
# Copies a public trust anchor out of an export package into the release evidence set.
# The package-local anchor is never trusted by the reader; this script only distributes it.
set -euo pipefail
cd "$(dirname "$0")/.."

package_dir="${1:?usage: pin-release-anchor.sh <package-dir> [output-dir]}"
out="${2:-artifacts/release}"
source="$package_dir/trust-anchor.json"
if [[ ! -f "$source" ]]; then
  echo "MISSING: $source" >&2
  exit 1
fi
mkdir -p "$out"
python3 - "$source" "$out" <<'PY'
import hashlib, json, pathlib, shutil, sys
source, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
data = json.loads(source.read_text())
authorities = data.get("authorities")
if not isinstance(authorities, list) or not authorities:
    raise SystemExit("anchor has no authorities")
if data.get("status") != "ACTIVE":
    raise SystemExit("anchor is not ACTIVE")
target = out / "anchor.json"
shutil.copyfile(source, target)
digest = hashlib.sha256(target.read_bytes()).hexdigest()
(out / "anchor.sha256").write_text(f"{digest}  anchor.json\n")
print(f"anchor={target} sha256={digest}")
PY
