#!/usr/bin/env bash
# R6 pilot readiness preflight — read-only, no secret access.
# Usage: ./scripts/r6-preflight.sh [--fail-on-blocked]
set -euo pipefail
cd "$(dirname "$0")/.."

fail_on_blocked=0
if [[ "${1:-}" == "--fail-on-blocked" ]]; then
  fail_on_blocked=1
fi

out="reports/generated/r6-preflight"
mkdir -p "$out"

python3 - "$out" "$fail_on_blocked" <<'PY'
import json
import os
import platform
import subprocess
import sys
import time
from pathlib import Path

out = Path(sys.argv[1])
fail_on_blocked = sys.argv[2] == "1"
checks = []

def add(check_id, status, detail):
    checks.append({"id": check_id, "status": status, "detail": detail})

def run(*cmd):
    try:
        return subprocess.run(cmd, capture_output=True, text=True, timeout=20)
    except Exception:
        return None

def present(path):
    p = Path(path)
    return p.is_file() and p.stat().st_size > 0

clean = subprocess.run(["git", "diff", "--quiet"], capture_output=True).returncode == 0 \
    and subprocess.run(["git", "diff", "--cached", "--quiet"], capture_output=True).returncode == 0
add("repo.clean", "PASS" if clean else "BLOCKED", "no uncommitted tracked changes" if clean else "worktree has uncommitted changes")
head = run("git", "rev-parse", "HEAD")
branch = run("git", "rev-parse", "--abbrev-ref", "HEAD")
add("repo.head", "PASS", head.stdout.strip() if head else "unknown")
add("repo.branch", "PASS", branch.stdout.strip() if branch else "unknown")

if platform.system() == "Darwin":
    version = run("sw_vers", "-productVersion")
    build = run("sw_vers", "-buildVersion")
    model = run("sysctl", "-n", "hw.model")
    v = version.stdout.strip() if version else ""
    b = build.stdout.strip() if build else ""
    m = model.stdout.strip() if model else ""
    add("macos.version", "PASS" if v == "27.2.1" else "BLOCKED", v or "unreadable")
    add("macos.build", "PASS" if b == "26B131" else "BLOCKED", b or "unreadable")
    add("macos.model", "PASS" if m == "Mac15,6" else "BLOCKED", m or "unreadable")
else:
    add("macos.build", "MANUAL", f"not running on macOS ({platform.system()})")

for path in [
    "inputs/acceptance/macos-27.2.1.json",
    "inputs/acceptance/windows-26h2.json",
    "inputs/acceptance/certificates.json",
    "inputs/acceptance/signature-proof.json",
]:
    add(f"c1.{path}", "PASS" if present(path) else "BLOCKED", "present" if present(path) else "missing")

order_keys = Path("src-tauri/src/order_keys.rs")
text = order_keys.read_text() if order_keys.is_file() else ""
provisioned = "PRODUCTION_ORDER_KEYS: &[PinnedOrderKey] = &[]" not in text and "PRODUCTION_ORDER_KEYS" in text
add("order.production_key", "PASS" if provisioned else "BLOCKED",
    "production Alliance key provisioned" if provisioned else "production Alliance key empty")

add("manual.lan_isolation", "MANUAL", "confirm isolated LAN, no WAN, VLAN R20 if used")
add("manual.hosts", "MANUAL", "confirm 3 hosts: asset_id, hostname, hardware id, H26")
add("manual.order_data", "MANUAL", "confirm real signed order, no TEST data")
add("manual.accessibility", "MANUAL", "confirm VoiceOver/NVDA, keyboard, zoom 200/400%, contrast")
add("manual.operators", "MANUAL", "confirm named Director/Auditor operators and evidence owner")

blocked = any(check["status"] == "BLOCKED" for check in checks)
manual = any(check["status"] == "MANUAL" for check in checks)
overall = "BLOCKED" if blocked else ("MANUAL_REVIEW" if manual else "READY")
report = {
    "generatedAtUtcS": int(time.time()),
    "overall": overall,
    "checks": checks,
}
(out / "r6-readiness.json").write_text(json.dumps(report, indent=2) + "\n")
for check in checks:
    print(f"[{check['status']}] {check['id']}: {check['detail']}")
print(f"r6-preflight={overall} ({out / 'r6-readiness.json'})")
if fail_on_blocked and overall == "BLOCKED":
    sys.exit(1)
PY
