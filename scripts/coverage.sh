#!/usr/bin/env bash
# AAK — coverage report (no threshold; measurement only).
set -euo pipefail
cd "$(dirname "$0")/.."

# Homebrew's cargo may not ship llvm-tools; prefer the rustup toolchain's binaries.
if [[ -z "${LLVM_PROFDATA:-}" ]] && command -v rustup >/dev/null 2>&1; then
  host="$(rustc -vV | sed -n 's/^host: //p')"
  rustup_bin="$(dirname "$(rustup which cargo)")"
  llvm_dir="$rustup_bin/../lib/rustlib/$host/bin"
  if [[ -x "$llvm_dir/llvm-profdata" ]]; then
    export LLVM_COV="$llvm_dir/llvm-cov"
    export LLVM_PROFDATA="$llvm_dir/llvm-profdata"
  fi
fi

cargo llvm-cov --workspace --features test-harness --summary-only "$@"
