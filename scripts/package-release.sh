#!/usr/bin/env bash
# Builds Tauri bundles (DMG on macOS, MSI/NSIS on Windows) and hashes them.
set -euo pipefail
cd "$(dirname "$0")/.."

# D16: a packaged candidate must embed the E5 qualification manifest.
export AAK_REQUIRE_EC_QUALIFICATION=1

case "$(uname -s)" in
  Darwin) qual_os="macos" ;;
  MINGW*|MSYS*|CYGWIN*) qual_os="windows" ;;
  *) qual_os="" ;;
esac
if [[ -z "$qual_os" ]]; then
  echo "FAIL: packaging host is neither macOS nor Windows" >&2
  exit 1
fi
./scripts/check-ec-qualification.sh "qualification/$qual_os.json"

install_local=false
install_system=false
out=""
for arg in "$@"; do
  case "$arg" in
    --install-local) install_local=true ;;
    --install-system) install_system=true ;;
    --*) echo "usage: package-release.sh [output-dir] [--install-local|--install-system]" >&2; exit 2 ;;
    *) out="$arg" ;;
  esac
done
out="${out:-artifacts/release/bundles}"

if ! cargo tauri --version >/dev/null 2>&1; then
  echo "MISSING: cargo tauri (install with: cargo install tauri-cli --locked)" >&2
  exit 2
fi

rm -rf "$out"
mkdir -p "$out"

# Tauri sidecar: the helper is macOS-only and bundled next to the application binary.
tauri_build="build"
if [[ "$(uname -s)" == "Darwin" ]]; then
  target_triple="$(rustc -vV | awk '/^host:/ {print $2}')"
  mkdir -p src-tauri/binaries
  cargo build --release -p aak-tauri --bin aak-ec-helper --no-default-features
  cp target/release/aak-ec-helper "src-tauri/binaries/aak-ec-helper-$target_triple"
  tauri_build="build --config src-tauri/tauri.release.conf.json"
fi

cargo tauri $tauri_build

if [[ "$(uname -s)" == "Darwin" ]]; then
  app="$(find target/release/bundle/macos -maxdepth 1 -name '*.app' -type d 2>/dev/null | head -1)"
  if [[ -z "$app" || ! -f "$app/Contents/MacOS/aak-ec-helper" ]]; then
    echo "FAIL: aak-ec-helper is missing from the macOS bundle" >&2
    exit 1
  fi
fi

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

if $install_local || $install_system; then
  flags=()
  if $install_system; then
    flags+=(--system)
  fi
  ./scripts/install-local-app.sh ${flags[@]+"${flags[@]}"}
fi
