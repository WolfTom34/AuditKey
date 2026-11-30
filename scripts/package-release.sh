#!/usr/bin/env bash
# Builds Tauri bundles (DMG on macOS, MSI/NSIS on Windows) and hashes them.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! cargo tauri --version >/dev/null 2>&1; then
  echo "MISSING: cargo tauri (install with: cargo install tauri-cli --locked)" >&2
  exit 2
fi

out="${1:-artifacts/release/bundles}"
rm -rf "$out"
mkdir -p "$out"

cargo tauri build

python3 - "$out" <<'PY'
import hashlib, json, pathlib, shutil, sys
out = pathlib.Path(sys.argv[1])
roots = [
    pathlib.Path("target/release/bundle/dmg"),
    pathlib.Path("target/release/bundle/macos"),
    pathlib.Path("target/release/bundle/msi"),
    pathlib.Path("target/release/bundle/nsis"),
]
files = []
for root in roots:
    if not root.exists():
        continue
    for path in sorted(root.rglob("*")):
        if not path.is_file() or path.suffix.lower() not in {".dmg", ".msi", ".exe"}:
            continue
        target = out / path.name
        if target.exists():
            continue
        shutil.copy2(path, target)
        files.append({
            "name": target.name,
            "sha256": hashlib.sha256(target.read_bytes()).hexdigest(),
            "sizeBytes": target.stat().st_size,
        })
if not files:
    raise SystemExit("no Tauri bundle found")
(out / "manifest.json").write_text(json.dumps({"schema": "AAK-RELEASE-BUNDLES-V1", "files": files}, indent=2) + "\n")
print(f"bundles={len(files)} dir={out}")
PY
