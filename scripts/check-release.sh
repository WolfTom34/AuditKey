#!/usr/bin/env bash
# AAK — release profile check: no test-harness feature and no lab command in the binary.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release -p aak-tauri --no-default-features
cargo build --release -p aak-export --bin aak-verify --no-default-features

if cargo tree -e features -p aak-tauri --no-default-features | grep -q 'test-harness'; then
  echo "check-release: FAILED (test-harness feature in release graph)" >&2
  exit 1
fi
if cargo tree -p aak-tauri --no-default-features | grep -q 'aak-test-doubles'; then
  echo "check-release: FAILED (aak-test-doubles in release graph)" >&2
  exit 1
fi

bin="target/release/aak-tauri"
if [[ ! -f "$bin" ]]; then
  bin="target/release/aak-tauri.exe"
fi
if [[ ! -f "$bin" ]]; then
  echo "check-release: FAILED (release binary not found)" >&2
  exit 1
fi
verify="target/release/aak-verify"
if [[ ! -f "$verify" ]]; then
  verify="target/release/aak-verify.exe"
fi
if [[ ! -f "$verify" ]]; then
  echo "check-release: FAILED (T1.1 reader not built)" >&2
  exit 1
fi

if grep -a -E 'run_f1_replay|F1_REPLAY|LAB_INCIDENTS_TEST_ONLY' "$bin"; then
  echo "check-release: FAILED (test-harness symbol in release binary)" >&2
  exit 1
fi

echo "check-release=OK"
