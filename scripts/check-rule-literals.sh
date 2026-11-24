#!/usr/bin/env bash
# Fail when a control identifier is hardcoded as a string in production Rust code.
# Rule data belongs in rules/v1/*.toml; tests may use explicit IDs.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

matches="$(
  grep -RInE '"(R|H)-[0-9]{2}"' crates src-tauri --include='*.rs' \
    | grep -v '/tests/' \
    | grep -v 'rules_registry.rs' \
    || true
)"
if [[ -n "$matches" ]]; then
  echo "check-rule-literals: control IDs must stay in rules/v1, not in production Rust:" >&2
  echo "$matches" >&2
  exit 1
fi
echo "check-rule-literals: OK (no hardcoded control IDs in production Rust)."
