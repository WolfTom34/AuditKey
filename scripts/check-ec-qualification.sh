#!/usr/bin/env bash
# check-ec-qualification.sh — validates a per-action EC qualification file.
# Usage: scripts/check-ec-qualification.sh <qualification.json>
set -euo pipefail
FILE="${1:-}"
if [[ ! -f "$FILE" ]]; then
  echo "usage: $0 <qualification.json>" >&2
  exit 1
fi
python3 - "$FILE" <<'PY'
import json
import re
import sys

path = sys.argv[1]
try:
    with open(path, encoding="utf-8") as handle:
        data = json.load(handle)
except (OSError, json.JSONDecodeError) as error:
    print(f"FAIL: unreadable qualification file: {error}", file=sys.stderr)
    sys.exit(1)

if data.get("os") not in {"macos", "windows"}:
    print("FAIL: os must be macos or windows", file=sys.stderr)
    sys.exit(1)
if not isinstance(data.get("build"), str) or not data["build"].strip():
    print("FAIL: build must be a non-empty string", file=sys.stderr)
    sys.exit(1)
actions = data.get("actions")
if not isinstance(actions, list) or not actions:
    print("FAIL: actions must be a non-empty array", file=sys.stderr)
    sys.exit(1)

seen = set()
for entry in actions:
    if not isinstance(entry, dict):
        print("FAIL: each action must be an object", file=sys.stderr)
        sys.exit(1)
    action_id = entry.get("id")
    if not isinstance(action_id, str) or not re.fullmatch(r"REM\d{2}", action_id):
        print(f"FAIL: invalid action id: {action_id!r}", file=sys.stderr)
        sys.exit(1)
    if action_id in seen:
        print(f"FAIL: duplicate action: {action_id}", file=sys.stderr)
        sys.exit(1)
    if entry.get("result") != "PASS":
        print(f"FAIL: {action_id} is not PASS", file=sys.stderr)
        sys.exit(1)
    digest = entry.get("evidenceSha256")
    if not isinstance(digest, str) or not re.fullmatch(r"[0-9a-fA-F]{64}", digest):
        print(f"FAIL: {action_id} has an invalid evidenceSha256", file=sys.stderr)
        sys.exit(1)
    seen.add(action_id)

print(f"OK: {len(seen)} qualified action(s) for {data['os']} {data['build']}")
PY
