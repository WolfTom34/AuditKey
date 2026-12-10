#!/usr/bin/env bash
# Fail-closed gate for the AAK Order Helper release artifacts.
#
# `--prepare` checks the unsigned development bundles, their hashes and the helper SBOM.
# `--release` additionally requires a signed manifest and signature proof; it cannot pass
# without real Apple/Windows certificates and acceptance evidence.
set -euo pipefail
cd "$(dirname "$0")/.."

mode="${1:---prepare}"
case "$mode" in
  --prepare|--release) ;;
  *)
    echo "usage: check-order-helper-release.sh [--prepare|--release]" >&2
    exit 2
    ;;
esac

dir="${AAK_ORDER_HELPER_ARTIFACTS:-artifacts/order-helper}"
manifest="$dir/manifest.json"
sums="$dir/SHA256SUMS"

fail=0
need() {
  if [[ ! -s "$1" ]]; then
    echo "MISSING: $1" >&2
    fail=1
  fi
}
need "$manifest"
need "$sums"

if [[ "$fail" -eq 0 ]]; then
  python3 - "$manifest" "$sums" "$dir" <<'PY'
import hashlib, json, pathlib, sys
manifest_path, sums_path, dir_path = map(pathlib.Path, sys.argv[1:4])
manifest = json.loads(manifest_path.read_text())
files = manifest.get("files")
if manifest.get("schema") != "AAK-ORDER-HELPER-RELEASE-MANIFEST-V1":
    raise SystemExit("invalid order-helper manifest schema")
if manifest.get("distribution") != "site-only":
    raise SystemExit("order-helper distribution must be site-only")
if not isinstance(files, list) or not files:
    raise SystemExit("order-helper manifest has no files")
expected = {}
for item in files:
    name = item.get("name")
    if not name or "/" in name or name in {".", ".."}:
        raise SystemExit("invalid order-helper file name")
    path = dir_path / name
    if not path.is_file():
        raise SystemExit(f"missing artifact: {name}")
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if digest != item.get("sha256") or path.stat().st_size != item.get("sizeBytes"):
        raise SystemExit(f"artifact hash/size mismatch: {name}")
    expected[name] = digest
for line in sums_path.read_text().splitlines():
    if not line.strip():
        continue
    digest, name = line.split("  ", 1)
    if expected.get(name) != digest:
        raise SystemExit(f"SHA256SUMS mismatch: {name}")
platform = manifest.get("os")
if platform == "macos":
    if not any(name.endswith(".dmg") for name in expected):
        raise SystemExit("macOS release requires a DMG")
elif platform == "windows":
    if not any(name.lower().endswith(".msi") for name in expected):
        raise SystemExit("Windows release requires an MSI")
    if not any(name.lower().endswith(".exe") for name in expected):
        raise SystemExit("Windows release requires the NSIS setup executable")
else:
    raise SystemExit(f"unsupported manifest platform: {platform}")
if manifest.get("signed") is not True and manifest.get("signed") is not False:
    raise SystemExit("manifest.signed must be boolean")
print(f"order-helper-artifacts=OK ({len(expected)} file(s), signed={manifest.get('signed')})")
PY
fi

for sbom in \
  artifacts/sbom/rust/aak-order-helper.cdx.json \
  artifacts/sbom/rust/aak-order-keygen.cdx.json; do
  need "$sbom"
done

if find "$dir" -name 'recovery.json' -o -name 'order-identity.age' | grep -q .; then
  echo "FORBIDDEN: a recovery kit is present in release artifacts" >&2
  fail=1
fi

if [[ "$mode" == "--release" ]]; then
  python3 - "$manifest" <<'PY'
import json, pathlib, sys
manifest = json.loads(pathlib.Path(sys.argv[1]).read_text())
if manifest.get("signed") is not True:
    raise SystemExit("release gate requires a signed manifest")
proof = pathlib.Path("inputs/acceptance/signature-proof.json")
if not proof.is_file():
    raise SystemExit("missing inputs/acceptance/signature-proof.json")
data = json.loads(proof.read_text())
platform = manifest.get("os")
key = "macos" if platform == "macos" else "windows"
entry = data.get(key)
if not entry or entry.get("verified") is not True or not entry.get("fingerprintSha256"):
    raise SystemExit(f"missing verified {key} signature proof")
PY
fi

if [[ "$fail" -ne 0 ]]; then
  echo "order-helper-release=BLOCKED" >&2
  exit 1
fi

if [[ "$mode" == "--release" ]]; then
  echo "order-helper-release=RELEASE_OK"
else
  echo "order-helper-release=PREPARED_UNSIGNED"
fi
