#!/usr/bin/env bash
# rust-verify.sh — Standard post-implementation Rust verification.
# Usage: scripts/rust-verify.sh (at the crate/workspace root)
set -euo pipefail
echo "== cargo fmt --check =="
cargo fmt --check
echo "== cargo clippy (production, -D warnings) =="
cargo clippy --workspace -- -D warnings
echo "== cargo clippy (test-harness, -D warnings) =="
cargo clippy --workspace --all-targets --features test-harness -- -D warnings
echo "== cargo test =="
cargo test --workspace --features test-harness
echo "== cargo doc (no-deps) =="
cargo doc --workspace --no-deps
echo "VERIFY OK."
