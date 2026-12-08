#!/usr/bin/env bash
# Generates CycloneDX SBOMs for the Rust workspace and the TypeScript UI.
# The release gate (`check-production.sh --release`) requires these artifacts.
set -euo pipefail
cd "$(dirname "$0")/.."

out="${1:-artifacts/sbom}"
rm -rf "$out"
mkdir -p "$out/rust" "$out/npm"
out_abs="$(cd "$out" && pwd)"

echo "== cargo cyclonedx"
cargo cyclonedx --format json --spec-version 1.5 --override-filename aak-rust.cdx.json -q
while IFS= read -r file; do
  crate="$(basename "$(dirname "$file")")"
  mv "$file" "$out/rust/${crate}.cdx.json"
done < <(find crates src-tauri -maxdepth 2 -name 'aak-rust.cdx.json.json' -print)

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

test -s "$out/rust/aak-ports.cdx.json"
test -s "$out/rust/src-tauri.cdx.json"
test -s "$out/rust/aak-order-helper.cdx.json"
test -s "$out/rust/aak-order-keygen.cdx.json"
test -s "$out/npm/aak-ui.cdx.json"
echo "generate-sbom=OK ($out)"
