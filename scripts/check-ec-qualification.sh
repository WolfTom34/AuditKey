#!/usr/bin/env bash
# check-ec-qualification.sh — validates a per-action EC qualification manifest and its evidence.
# Usage: scripts/check-ec-qualification.sh <qualification.json>
set -euo pipefail
cd "$(dirname "$0")/.."
FILE="${1:-}"
if [[ -z "$FILE" ]]; then
  echo "usage: $0 <qualification.json>" >&2
  exit 2
fi
if [[ ! -f "$FILE" ]]; then
  echo "FAIL: qualification manifest missing: $FILE (D16 requires E5 evidence before release)" >&2
  exit 1
fi
python3 - "$FILE" <<'PY'
import hashlib
import json
import re
import sys
from pathlib import Path

EC_IDS = {
    "REM01", "REM02", "REM03", "REM04", "REM05", "REM06", "REM07", "REM09",
    "REM11", "REM12", "REM14", "REM16", "REM17", "REM19", "REM20", "REM21", "REM22",
}
BUILDS = {"macos": "26B131", "windows": "26300.9974"}

path = Path(sys.argv[1])
try:
    data = json.loads(path.read_text())
except (OSError, json.JSONDecodeError) as error:
    print(f"FAIL: unreadable qualification file: {error}", file=sys.stderr)
    sys.exit(1)

os_name = data.get("os")
if os_name not in BUILDS:
    print("FAIL: os must be macos or windows", file=sys.stderr)
    sys.exit(1)
if data.get("build") != BUILDS[os_name]:
    print(f"FAIL: build must be {BUILDS[os_name]}", file=sys.stderr)
    sys.exit(1)
actions = data.get("actions")
if not isinstance(actions, list) or not actions:
    print("FAIL: actions must be a non-empty array", file=sys.stderr)
    sys.exit(1)

root = Path.cwd()
seen = set()
passed = 0
for entry in actions:
    if not isinstance(entry, dict):
        print("FAIL: each action must be an object", file=sys.stderr)
        sys.exit(1)
    action_id = entry.get("id")
    if action_id not in EC_IDS:
        print(f"FAIL: unknown EC action: {action_id!r}", file=sys.stderr)
        sys.exit(1)
    if action_id in seen:
        print(f"FAIL: duplicate action: {action_id}", file=sys.stderr)
        sys.exit(1)
    seen.add(action_id)
    result = entry.get("result")
    if result == "PASS":
        digest = entry.get("evidenceSha256")
        if not isinstance(digest, str) or not re.fullmatch(r"[0-9a-fA-F]{64}", digest):
            print(f"FAIL: {action_id} has an invalid evidenceSha256", file=sys.stderr)
            sys.exit(1)
        artifact = entry.get("artifact")
        if (
            not isinstance(artifact, str)
            or not artifact
            or len(artifact) > 512
            or artifact.startswith("/")
            or ".." in artifact
        ):
            print(f"FAIL: {action_id} has an invalid artifact", file=sys.stderr)
            sys.exit(1)
        artifact_path = root / artifact
        if not artifact_path.is_file():
            print(f"FAIL: {action_id} artifact is missing: {artifact}", file=sys.stderr)
            sys.exit(1)
        actual = hashlib.sha256(artifact_path.read_bytes()).hexdigest()
        if actual.lower() != digest.lower():
            print(f"FAIL: {action_id} evidence digest does not match {artifact}", file=sys.stderr)
            sys.exit(1)
        passed += 1
    elif result in {"FAIL", "SKIP"}:
        if not isinstance(entry.get("reason"), str) or not entry["reason"].strip():
            print(f"FAIL: {action_id} {result} requires a reason", file=sys.stderr)
            sys.exit(1)
    else:
        print(f"FAIL: {action_id} has an invalid result: {result!r}", file=sys.stderr)
        sys.exit(1)

if passed == 0:
    print("FAIL: no PASS action", file=sys.stderr)
    sys.exit(1)

print(f"OK: {passed} qualified action(s) for {os_name} {data['build']}")
PY
