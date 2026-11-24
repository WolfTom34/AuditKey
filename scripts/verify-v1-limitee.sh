#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

out_dir="reports/v1/acceptance"
mkdir -p "$out_dir"
log="$out_dir/verification-v1-limitee.txt"

{
  echo "# AAK V1 limitée — vérification"
  date -u +"generated_at_utc=%Y-%m-%dT%H:%M:%SZ"
  echo

  echo "## cargo fmt"
  cargo fmt --all -- --check
  echo "OK"
  echo

  echo "## cargo clippy"
  cargo clippy --workspace --all-targets -- -D warnings
  echo

  echo "## cargo test"
  cargo test --workspace -- --test-threads=4
  echo

  echo "## cargo doc"
  cargo doc --workspace --no-deps
  echo

  echo "## vitest"
  npm --prefix src-ui test -- --run
  echo

  echo "## ui build"
  npm --prefix src-ui run build
  echo

  echo "## scan-secrets"
  ./scripts/scan-secrets.sh
  echo

  echo "## rule-literals"
  ./scripts/check-rule-literals.sh
  echo

  echo "## capabilities"
  ./scripts/check-capabilities.sh
  echo

  echo "## G-07"
  cargo test -p aak-core --test g07_requirement_links
  echo

  echo "## F2 incident matrix"
  cargo test -p aak-tauri --test f2_incident_matrix
  echo

  echo "verification=OK"
} 2>&1 | sed -E "s|$PWD|<repo>|g" | tee "$log"
