#!/usr/bin/env bash
# C1 readiness preflight — read-only, fail-closed, no secret access.
# Usage: ./scripts/c1-preflight.sh [--fail-on-blocked]
# Writes reports/v1/acceptance/c1-preflight/c1-readiness.json and prints a summary.
set -euo pipefail
cd "$(dirname "$0")/.."

fail_on_blocked=0
if [[ "${1:-}" == "--fail-on-blocked" ]]; then
  fail_on_blocked=1
fi

out="reports/generated/c1-preflight"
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

def add(check_id, ok, detail):
    checks.append({"id": check_id, "status": "PASS" if ok else "BLOCKED", "detail": detail})

def run(*cmd):
    try:
        return subprocess.run(cmd, capture_output=True, text=True, timeout=20)
    except Exception as error:  # noqa: BLE001 - preflight must report, never crash
        return None

def file_present(path):
    p = Path(path)
    return p.is_file() and p.stat().st_size > 0

add("repo.clean", subprocess.run(["git", "diff", "--quiet"], capture_output=True).returncode == 0
    and subprocess.run(["git", "diff", "--cached", "--quiet"], capture_output=True).returncode == 0,
    "worktree has no uncommitted tracked changes")

head = run("git", "rev-parse", "HEAD")
branch = run("git", "rev-parse", "--abbrev-ref", "HEAD")
add("repo.head", head is not None and head.returncode == 0, (head.stdout.strip() if head else "unknown"))
add("repo.branch", branch is not None and branch.returncode == 0, (branch.stdout.strip() if branch else "unknown"))

if platform.system() == "Darwin":
    version = run("sw_vers", "-productVersion")
    build = run("sw_vers", "-buildVersion")
    model = run("sysctl", "-n", "hw.model")
    arch = run("uname", "-m")
    version_s = version.stdout.strip() if version else ""
    build_s = build.stdout.strip() if build else ""
    model_s = model.stdout.strip() if model else ""
    arch_s = arch.stdout.strip() if arch else ""
    add("macos.version", version_s == "27.2.1", version_s or "unreadable")
    add("macos.build", build_s == "26B131", build_s or "unreadable")
    add("macos.model", model_s == "Mac15,6", model_s or "unreadable")
    add("macos.arch", arch_s == "arm64", arch_s or "unreadable")
    os_info = {"family": "macOS", "version": version_s, "build": build_s, "model": model_s, "arch": arch_s}
else:
    add("windows.build", file_present("inputs/acceptance/windows-26h2.json"),
        "Windows build proof absent or unreadable from this host")
    os_info = {"family": platform.system(), "version": platform.release(), "build": "unknown", "model": "unknown", "arch": platform.machine()}

for path in [
    "artifacts/release/manifest.json",
    "artifacts/release/SHA256SUMS",
    "artifacts/release/bundles/manifest.json",
    "artifacts/sbom/rust/aak-release.cdx.json",
    "artifacts/sbom/npm/aak-ui.cdx.json",
    "artifacts/sbom/SHA256SUMS",
]:
    add(f"artifact.{path}", file_present(path), "present and non-empty" if file_present(path) else "missing")

for path in [
    "inputs/acceptance/macos-27.2.1.json",
    "inputs/acceptance/windows-26h2.json",
    "inputs/acceptance/certificates.json",
    "inputs/acceptance/signature-proof.json",
    "inputs/acceptance/ci-proof.json",
]:
    add(f"acceptance.{path}", file_present(path), "present and non-empty" if file_present(path) else "missing")

qualification = os.environ.get("AAK_EC_QUALIFICATION_FILE", "")
if qualification:
    add("ec.qualification", file_present(qualification), qualification)
else:
    add("ec.qualification", False, "AAK_EC_QUALIFICATION_FILE is not set")

gate = run("./scripts/check-production.sh", "--release")
blocked = gate is None or gate.returncode != 0
add("gate.check_production_release", not blocked, "RELEASE_OK" if not blocked else "RELEASE_BLOCKED (expected until external proofs)")

report = {
    "generatedAtUtcS": int(time.time()),
    "os": os_info,
    "checks": checks,
    "overall": "READY" if all(c["status"] == "PASS" for c in checks) else "BLOCKED",
}
(out / "c1-readiness.json").write_text(json.dumps(report, indent=2) + "\n")

for check in checks:
    print(f"[{check['status']}] {check['id']}: {check['detail']}")
print(f"c1-preflight={report['overall']} ({out / 'c1-readiness.json'})")
if fail_on_blocked and report["overall"] != "READY":
    sys.exit(1)
PY
