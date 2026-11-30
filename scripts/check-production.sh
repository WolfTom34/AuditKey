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
assert manifest.get("manifestVersion") == 2, "manifestVersion must be 2"
assert manifest.get("schemaVersion") == 1, "runtime schemaVersion must stay 1"
assert manifest.get("builds"), "manifest builds metadata missing"
assert manifest.get("families"), "manifest families metadata missing"
assert len(manifest.get("entries", [])) == 136, "manifest entry count changed"
print("check-production: manifest v2 metadata OK")
PY

grep -q '16/22' docs/ACCEPTANCE-PRODUCTION.md
grep -q '18/25' docs/ACCEPTANCE-PRODUCTION.md
grep -q 'No-Go' docs/ACCEPTANCE-PRODUCTION.md
grep -q 'G-08 est retiré' docs/ACCEPTANCE-PRODUCTION.md

if [[ "$mode" == "--release" ]]; then
  need artifacts/sbom/rust/aak-ports.cdx.json
  need artifacts/sbom/rust/src-tauri.cdx.json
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
import json
from pathlib import Path

def load(path):
    data = json.loads(Path(path).read_text())
    assert isinstance(data, dict) and data, f"{path} must be a non-empty object"
    return data

mac = load("inputs/acceptance/macos-27.2.1.json")
win = load("inputs/acceptance/windows-26h2.json")
certs = load("inputs/acceptance/certificates.json")
ci = load("inputs/acceptance/ci-proof.json")
signatures = load("inputs/acceptance/signature-proof.json")
release = load("artifacts/release/manifest.json")
for label, data, keys in [
    ("macos", mac, ("build", "acceptedAtUtcS", "evidenceSha256")),
    ("windows", win, ("build", "acceptedAtUtcS", "evidenceSha256")),
    ("certificates", certs, ("apple", "windows")),
    ("ci", ci, ("runUrls",)),
    ("signatures", signatures, ("macos", "windows")),
    ("release", release, ("files",)),
]:
    for key in keys:
        assert data.get(key), f"{label}: missing {key}"
assert win["build"].startswith("26300.9974"), "Windows build must be 26300.9974"
for provider in ("apple", "windows"):
    assert certs[provider].get("fingerprintSha256"), f"{provider}: missing fingerprint"
    assert certs[provider].get("expiresAtUtcS"), f"{provider}: missing expiry"
assert ci["runUrls"], "CI proof must list run URLs"
for platform in ("macos", "windows"):
    assert signatures[platform].get("fingerprintSha256"), f"signatures.{platform} missing fingerprint"
    assert signatures[platform].get("verified") is True, f"signatures.{platform} not verified"
assert release["files"], "release manifest has no files"
print("check-production: acceptance evidence OK")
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
