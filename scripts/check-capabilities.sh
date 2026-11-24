#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

cargo test -p aak-ports --test capability_manifest_complete >/dev/null

python3 - <<'PY'
import json
from pathlib import Path

manifest = json.loads(Path("capabilities/v1/manifest.json").read_text())
entries = manifest["entries"]
assert entries, "empty capability manifest"
seen = set()
for entry in entries:
    key = (entry["function"], entry["os"], entry["osVersion"], entry["arch"])
    assert key not in seen, f"duplicate capability entry: {key}"
    seen.add(key)
    assert entry["status"], f"missing status: {key}"
    if entry["status"] == "AVAILABLE_VERIFIED":
        assert entry.get("evidence"), f"AVAILABLE_VERIFIED without evidence: {key}"
print(f"check-capabilities: OK ({len(entries)} entries, no unproven AVAILABLE_VERIFIED)")
PY
