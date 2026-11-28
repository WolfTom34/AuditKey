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
test_harness = set(
    re.findall(
        r'#\[cfg\(feature = "test-harness"\)\]\s*#\[command\]\s*pub fn (\w+)',
        commands_source,
    )
)
commands = [
    command
    for command in re.findall(r"#\[command\]\s*pub fn (\w+)", commands_source)
    if command not in test_harness
]
capabilities = [
    json.loads(path.read_text(encoding="utf-8"))
    for path in sorted(Path("src-tauri/capabilities").glob("*.json"))
]
permissions = {
    permission
    for capability in capabilities
    for permission in capability.get("permissions", [])
}
expected = {f"allow-{command.replace('_', '-')}" for command in commands}

missing = sorted(expected - permissions)
stale = sorted(permission for permission in permissions if permission.startswith("allow-") and permission not in expected)
default_permissions = set(
    json.loads(Path("src-tauri/capabilities/default.json").read_text(encoding="utf-8")).get(
        "permissions", []
    )
)
leaked_reads = sorted(
    permission
    for permission in default_permissions
    if permission
    in {
        "allow-read-handover-code",
        "allow-read-export-secret",
        "allow-submit-secret-ui",
    }
)
if leaked_reads:
    print(
        "tauri-permissions: secret reads must live in the dedicated window:",
        ", ".join(leaked_reads),
        file=sys.stderr,
    )
    sys.exit(1)

if missing:
    print("tauri-permissions: missing permissions:", ", ".join(missing), file=sys.stderr)
if stale:
    print("tauri-permissions: stale permissions:", ", ".join(stale), file=sys.stderr)
if missing or stale:
    sys.exit(1)

print(f"tauri-permissions: OK ({len(commands)} commands)")
PY
