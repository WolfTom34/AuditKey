#!/usr/bin/env bash
# Generates CycloneDX SBOMs for the Rust workspace and the TypeScript UI.
# The release gate (`check-production.sh --release`) requires these artifacts.
set -euo pipefail
cd "$(dirname "$0")/.."

out="${1:-artifacts/sbom}"
rm -rf "$out"
mkdir -p "$out/rust" "$out/npm"
out_abs="$(cd "$out" && pwd)"

echo "== cargo cyclonedx (release graph)"
find crates src-tauri -maxdepth 3 -name '*.cdx.json.json' -delete
cargo cyclonedx --manifest-path src-tauri/Cargo.toml --format json --spec-version 1.5 --override-filename aak-release.cdx.json -q
mv src-tauri/aak-release.cdx.json.json "$out/rust/aak-release.cdx.json"
find crates src-tauri -maxdepth 3 -name '*.cdx.json.json' -delete

echo "== npm cyclonedx"
(cd src-ui && npx --yes @cyclonedx/cyclonedx-npm --package-lock-only --output-format JSON -o "$out_abs/npm/aak-ui.cdx.json")

python3 - "$out" <<'PY'
import hashlib, pathlib, sys
out = pathlib.Path(sys.argv[1])
lines = []
for path in sorted(out.rglob("*.cdx.json")):
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    lines.append(f"{digest}  {path.relative_to(out)}")
(out / "SHA256SUMS").write_text("\n".join(lines) + "\n")
PY

test -s "$out/rust/aak-release.cdx.json"
test -s "$out/npm/aak-ui.cdx.json"
if grep -Eq 'aak-test-doubles|aak-testkit' "$out/rust/aak-release.cdx.json"; then
  echo "generate-sbom=FAIL: release SBOM contains test-only crates" >&2
  exit 1
fi
echo "generate-sbom=OK ($out)"
