#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

out_dir="reports/v1/acceptance"
mkdir -p "$out_dir"

python3 - "$out_dir" <<'PY'
import hashlib
import sys
from datetime import datetime, timezone
from pathlib import Path

out_dir = Path(sys.argv[1])
roots = [
    "Cargo.toml",
    "Cargo.lock",
    "crates",
    "src-tauri",
    "src-ui/src",
    "src-ui/index.html",
    "src-ui/package.json",
    "scripts",
    "docs",
    "inputs",
    "rules",
    "capabilities",
]
excluded_dirs = {"target", "node_modules", "dist", ".git"}
excluded_paths = ("src-tauri/gen/",)
excluded_names = {".DS_Store"}
excluded_prefixes = (
    "reports/v1/acceptance/baseline-",
    "reports/v1/acceptance/verification-",
)
files = []
for root in roots:
    path = Path(root)
    if path.is_file():
        files.append(path)
        continue
    if not path.exists():
        continue
    for candidate in path.rglob("*"):
        if not candidate.is_file():
            continue
        text = candidate.as_posix()
        if text.startswith(excluded_paths):
            continue
        parts = set(candidate.parts)
        if parts & excluded_dirs or candidate.name in excluded_names:
            continue
        if text.startswith(excluded_prefixes):
            continue
        files.append(candidate)

digest_lines = []
for path in sorted(set(files), key=lambda item: item.as_posix()):
    data = path.read_bytes()
    digest_lines.append(f"{hashlib.sha256(data).hexdigest()}  {path.as_posix()}")

now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
header = [
    "# AAK V1 limitée — baseline source",
    f"# generated_at_utc={now}",
    f"# files={len(digest_lines)}",
    "# algorithm=sha256",
    "",
]
(out_dir / "baseline-v1-limitee.sha256").write_text(
    "\n".join(header + digest_lines) + "\n", encoding="utf-8"
)
(out_dir / "baseline-v1-limitee.txt").write_text(
    "\n".join(
        [
            "AAK V1 limitée — baseline",
            f"generated_at_utc={now}",
            f"files={len(digest_lines)}",
            "scope=crates, src-tauri, src-ui/src, scripts, docs, rules, capabilities",
            "excluded=target, node_modules, dist, src-tauri/gen, generated acceptance files",
            "reference=reports/v1/acceptance/baseline-v1-limitee.sha256",
        ]
    )
    + "\n",
    encoding="utf-8",
)
print(f"baseline: {len(digest_lines)} files -> {out_dir}/baseline-v1-limitee.sha256")
PY
