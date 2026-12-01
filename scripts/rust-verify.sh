#!/usr/bin/env bash
# rust-verify.sh — Standard post-implementation Rust verification.
# Usage: scripts/rust-verify.sh (at the crate/workspace root)
set -euo pipefail
echo "== cargo fmt --check =="
cargo fmt --check
echo "== cargo clippy (-D warnings) =="
cargo clippy --all-targets -- -D warnings
echo "== cargo test =="
cargo test
echo "== cargo doc (no-deps) =="
cargo doc --no-deps
echo "VERIFY OK."
