#!/usr/bin/env bash
# Builds the AAK Order Helper release bundles for the current platform.
#
# The output is intentionally unsigned: signing/notarization is a separate, credential-gated
# H4 step. The script only packages what Tauri produced and records exact hashes.
set -euo pipefail
cd "$(dirname "$0")/.."

out="${1:-artifacts/order-helper}"
helper_dir="crates/aak-order-helper"
manifest_path="$helper_dir/tauri.conf.json"

version="$(python3 - "$manifest_path" <<'PY'
import json, sys
print(json.load(open(sys.argv[1]))["version"])
PY
)"
host="$(uname -s)"
arch="$(uname -m)"
case "$host" in
  Darwin)
    platform="macos"
    bundles="app,dmg"
    ;;
  MINGW*|MSYS*|CYGWIN*)
    platform="windows"
    bundles="msi,nsis"
    ;;
  *)
    echo "unsupported order-helper host: $host" >&2
    exit 2
    ;;
esac

case "$arch" in
  arm64|aarch64) arch="aarch64" ;;
  x86_64|amd64|AMD64) arch="x86_64" ;;
esac

echo "== build $platform/$arch $(basename "$helper_dir") $version"
(cd "$helper_dir" && cargo tauri build --bundles "$bundles")

rm -rf "$out"
mkdir -p "$out"

case "$platform" in
  macos)
    shopt -s nullglob
    files=(target/release/bundle/dmg/*.dmg)
    ;;
  windows)
    shopt -s nullglob
    files=(target/release/bundle/msi/*.msi target/release/bundle/nsis/*.exe)
    ;;
esac
if [[ ${#files[@]} -eq 0 ]]; then
  echo "no release bundle produced for $platform" >&2
  exit 1
fi
for file in "${files[@]}"; do
  cp "$file" "$out/"
done

python3 - "$out" "$platform" "$arch" "$version" <<'PY'
import hashlib, json, pathlib, sys
out = pathlib.Path(sys.argv[1])
platform, arch, version = sys.argv[2], sys.argv[3], sys.argv[4]
files = []
for path in sorted(out.iterdir()):
    if not path.is_file():
        continue
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    files.append({"name": path.name, "sha256": digest, "sizeBytes": path.stat().st_size})
manifest = {
    "schema": "AAK-ORDER-HELPER-RELEASE-MANIFEST-V1",
    "product": "AAK Order Helper",
    "version": version,
    "os": platform,
    "arch": arch,
    "distribution": "site-only",
    "signed": False,
    "files": files,
}
(out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
(out / "SHA256SUMS").write_text(
    "".join(f"{item['sha256']}  {item['name']}\n" for item in files)
)
print(f"order-helper-bundles={out} ({len(files)} file(s), UNSIGNED_DEV)")
PY
