#!/usr/bin/env bash
# AAK — production gate.
# `--dry-run` validates the PR0 artefacts; `--release` is the fail-closed release gate.
set -euo pipefail
cd "$(dirname "$0")/.."

mode="${1:---dry-run}"
case "$mode" in
  --dry-run|--release) ;;
  *) echo "usage: check-production.sh [--dry-run|--release]" >&2; exit 2 ;;
esac

fail=0
need() {
  if [[ ! -f "$1" ]]; then
    echo "MISSING: $1" >&2
    fail=1
  fi
}

need docs/PRODUCTION-PLAN.md
need docs/PRODUCTION-SCOPE.md
need docs/ACCEPTANCE-PRODUCTION.md
need docs/DECISIONS.md
need capabilities/v1/manifest.json
need inputs/v1-complete/od3-builds.toml
need scripts/check-all.sh

if [[ -e docs/QUALIFICATION-STATUS.md ]]; then
  echo "LEGACY: docs/QUALIFICATION-STATUS.md must be retired in PR0" >&2
  fail=1
fi

python3 - <<'PY'
import json
from pathlib import Path

manifest = json.loads(Path("capabilities/v1/manifest.json").read_text())
assert manifest.get("manifestVersion", 0) >= 2, "manifestVersion must be >= 2"
assert manifest.get("schemaVersion") == 1, "runtime schemaVersion must stay 1"
assert manifest.get("builds"), "manifest builds metadata missing"
assert manifest.get("families"), "manifest families metadata missing"
entries = manifest.get("entries", [])
assert len(entries) >= 136, "manifest entry count regressed"
print(f"check-production: manifest v2 metadata OK ({len(entries)} entries)")
PY

grep -q '16/22' docs/ACCEPTANCE-PRODUCTION.md
grep -q '18/25' docs/ACCEPTANCE-PRODUCTION.md
grep -q 'No-Go' docs/ACCEPTANCE-PRODUCTION.md
grep -q 'G-08 est retiré' docs/ACCEPTANCE-PRODUCTION.md

if [[ "$mode" == "--release" ]]; then
  need artifacts/sbom/rust/aak-release.cdx.json
  need artifacts/sbom/npm/aak-ui.cdx.json
  need artifacts/sbom/SHA256SUMS
  need artifacts/release/manifest.json
  need artifacts/release/SHA256SUMS
  need artifacts/release/bundles/manifest.json
  need inputs/acceptance/macos-27.2.1.json
  need inputs/acceptance/windows-26h2.json
  need inputs/acceptance/certificates.json
  need inputs/acceptance/ci-proof.json
  need inputs/acceptance/signature-proof.json
  if [[ "$fail" -eq 0 ]]; then
    python3 - <<'PY'
import hashlib
import json
import re
import time
from pathlib import Path

HEX = re.compile(r"^[0-9a-f]{64}$")

def load(path):
    data = json.loads(Path(path).read_text())
    assert isinstance(data, dict) and data, f"{path} must be a non-empty object"
    return data

def require_hex(value, label):
    assert isinstance(value, str) and HEX.match(value), f"{label}: expected 64 lowercase hex"

def sha256_file(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()

def verify_sums(sums_path, root):
    for line in Path(sums_path).read_text().splitlines():
        if not line.strip():
            continue
        digest, relative = line.split(maxsplit=1)
        require_hex(digest, sums_path)
        path = Path(root) / relative
        assert path.is_file(), f"{sums_path}: missing {relative}"
        assert sha256_file(path) == digest, f"{sums_path}: hash mismatch {relative}"

mac = load("inputs/acceptance/macos-27.2.1.json")
win = load("inputs/acceptance/windows-26h2.json")
certs = load("inputs/acceptance/certificates.json")
ci = load("inputs/acceptance/ci-proof.json")
signatures = load("inputs/acceptance/signature-proof.json")
release = load("artifacts/release/manifest.json")

assert "27.2.1" in mac["build"] and "26B131" in mac["build"], "macOS build must be 27.2.1 (26B131)"
assert "26300.9974" in win["build"], "Windows build must be 26300.9974"
now = int(time.time())
for label, document in (("macos", mac), ("windows", win)):
    assert isinstance(document["acceptedAtUtcS"], int) and document["acceptedAtUtcS"] > 0, f"{label}: invalid acceptedAtUtcS"
    require_hex(document["evidenceSha256"], f"{label}.evidenceSha256")
for provider in ("apple", "windows"):
    require_hex(certs[provider].get("fingerprintSha256"), f"certificates.{provider}.fingerprintSha256")
    assert isinstance(certs[provider].get("expiresAtUtcS"), int), f"certificates.{provider}.expiresAtUtcS"
    assert certs[provider]["expiresAtUtcS"] > now, f"certificates.{provider} expired"
for platform in ("macos", "windows"):
    require_hex(signatures[platform].get("fingerprintSha256"), f"signatures.{platform}.fingerprintSha256")
    assert signatures[platform].get("verified") is True, f"signatures.{platform} not verified"
assert isinstance(ci["runUrls"], list) and ci["runUrls"], "CI proof must list run URLs"
assert all(str(url).startswith(("http://", "https://")) for url in ci["runUrls"]), "CI proof URLs must be http(s)"

verify_sums("artifacts/release/SHA256SUMS", "artifacts/release")
verify_sums("artifacts/sbom/SHA256SUMS", "artifacts/sbom")
assert release["files"], "release manifest has no files"
for entry in release["files"]:
    name = entry["name"]
    require_hex(entry["sha256"], f"release.{name}.sha256")
    path = Path("artifacts/release/bin") / name
    assert path.is_file(), f"release manifest: missing binary {name}"
    assert path.stat().st_size == entry["sizeBytes"], f"release manifest: size mismatch {name}"
    assert sha256_file(path) == entry["sha256"], f"release manifest: hash mismatch {name}"
print("check-production: acceptance evidence and hashes OK")
PY
  fi
  if [[ "$fail" -ne 0 ]]; then
    echo "check-production=RELEASE_BLOCKED" >&2
    echo "Required evidence: SBOM, macOS/Windows acceptance, certificates, CI proof." >&2
    exit 1
  fi
  ./scripts/check-all.sh
  ./scripts/check-release.sh
  echo "check-production=RELEASE_OK"
  exit 0
fi

if [[ "$fail" -ne 0 ]]; then
  echo "check-production=FAILED" >&2
  exit 1
fi

echo "check-production=SKELETON_OK"
echo "note: check-all remains the active gate until PR8"
