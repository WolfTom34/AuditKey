#!/usr/bin/env bash
# AAK — single quality gate. Fails on the first broken invariant.
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n== %s\n' "$1"; }

step "format"
cargo fmt --all -- --check

step "clippy"
cargo clippy --workspace --all-targets --features test-harness -- -D warnings

step "rust tests"
cargo test --workspace --features test-harness

step "ui typecheck"
npm --prefix src-ui run typecheck

step "ui tests"
npm --prefix src-ui test

step "helper ui tests"
npm --prefix crates/aak-order-helper/ui-tests test

step "npm audit (production)"
npm --prefix src-ui audit --omit=dev

step "packaging inputs"
./scripts/verify-package.sh

step "capability manifest"
./scripts/check-capabilities.sh

step "tauri permissions"
./scripts/check-tauri-permissions.sh

step "rule literals"
./scripts/check-rule-literals.sh

step "secret scan"
./scripts/scan-secrets.sh

step "dependency audit"
cargo audit

printf '\ncheck-all=OK\n'
