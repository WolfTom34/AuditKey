#!/usr/bin/env bash
# Fail when a Tauri command lacks its explicit capability permission, or when a stale
# application permission remains in the default capability.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 - <<'PY'
import json
import re
import sys
from pathlib import Path

commands_source = Path("src-tauri/src/commands.rs").read_text(encoding="utf-8")
commands = re.findall(r"#\[command\]\s*pub fn (\w+)", commands_source)
capability = json.loads(
    Path("src-tauri/capabilities/default.json").read_text(encoding="utf-8")
)
permissions = set(capability.get("permissions", []))
expected = {f"allow-{command.replace('_', '-')}" for command in commands}

missing = sorted(expected - permissions)
stale = sorted(permission for permission in permissions if permission.startswith("allow-") and permission not in expected)

if missing:
    print("tauri-permissions: missing permissions:", ", ".join(missing), file=sys.stderr)
if stale:
    print("tauri-permissions: stale permissions:", ", ".join(stale), file=sys.stderr)
if missing or stale:
    sys.exit(1)

print(f"tauri-permissions: OK ({len(commands)} commands)")
PY
