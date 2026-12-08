#!/usr/bin/env bash
# Builds the release binaries and writes a hash manifest. Signing/notarization is separate.
set -euo pipefail
cd "$(dirname "$0")/.."

# D16: a release candidate must embed the E5 qualification manifest.
export AAK_REQUIRE_EC_QUALIFICATION=1

case "$(uname -s)" in
  Darwin) qual_os="macos" ;;
  MINGW*|MSYS*|CYGWIN*) qual_os="windows" ;;
  *) qual_os="" ;;
esac
if [[ -z "$qual_os" ]]; then
  echo "FAIL: release host is neither macOS nor Windows" >&2
  exit 1
fi
./scripts/check-ec-qualification.sh "qualification/$qual_os.json"

out="${1:-artifacts/release}"
rm -rf "$out/bin"
mkdir -p "$out/bin"

cargo build --release -p aak-tauri --no-default-features
cargo build --release -p aak-export --bin aak-verify --no-default-features

binaries="aak-tauri aak-verify"
if [[ "$(uname -s)" == "Darwin" ]]; then
  cargo build --release -p aak-tauri --bin aak-ec-helper --no-default-features
  binaries="aak-tauri aak-ec-helper aak-verify"
fi

host_os="$(uname -s | tr '[:upper:]' '[:lower:]')"
host_arch="$(uname -m)"
for name in $binaries; do
  src="target/release/$name"
  if [[ ! -f "$src" ]]; then
    src="target/release/$name.exe"
  fi
  if [[ ! -f "$src" ]]; then
    echo "MISSING release binary: $name" >&2
    exit 1
  fi
  cp "$src" "$out/bin/"
done

python3 - "$out" "$host_os" "$host_arch" <<'PY'
import hashlib, json, pathlib, sys
out = pathlib.Path(sys.argv[1])
files = []
for path in sorted((out / "bin").iterdir()):
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    files.append({"name": path.name, "sha256": digest, "sizeBytes": path.stat().st_size})
manifest = {
    "schema": "AAK-RELEASE-MANIFEST-V1",
    "os": sys.argv[2],
    "arch": sys.argv[3],
    "files": files,
}
qual_os = {"darwin": "macos", "windows": "windows"}.get(sys.argv[2])
if qual_os is not None:
    qual = pathlib.Path("qualification") / f"{qual_os}.json"
    if qual.is_file():
        manifest["qualificationEvidenceSha256"] = hashlib.sha256(qual.read_bytes()).hexdigest()
(out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
sums = "".join(f"{item['sha256']}  bin/{item['name']}\n" for item in files)
(out / "SHA256SUMS").write_text(sums)
print(f"release-manifest={out / 'manifest.json'}")
PY
