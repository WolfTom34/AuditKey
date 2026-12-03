#!/usr/bin/env bash
# Hashes acceptance evidence files without creating an acceptance claim.
# Usage: scripts/hash-acceptance-evidence.sh <out.json> <file>...
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ $# -lt 2 ]]; then
  echo "usage: hash-acceptance-evidence.sh <out.json> <file>..." >&2
  exit 2
fi

out="$1"
shift
python3 - "$out" "$@" <<'PY'
import hashlib, json, pathlib, sys, datetime
out = pathlib.Path(sys.argv[1])
files = []
for raw in sys.argv[2:]:
    path = pathlib.Path(raw)
    if not path.is_file():
        raise SystemExit(f"missing evidence file: {raw}")
    data = path.read_bytes()
    files.append({
        "path": str(path),
        "sha256": hashlib.sha256(data).hexdigest(),
        "sizeBytes": len(data),
    })
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(json.dumps({
    "schema": "AAK-ACCEPTANCE-EVIDENCE-HASHES-V1",
    "generatedAtUtc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    "files": files,
}, indent=2) + "\n")
print(f"evidence-hashes={out} ({len(files)} files)")
PY
