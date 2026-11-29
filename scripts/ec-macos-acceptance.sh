#!/usr/bin/env bash
# Manual EC macOS acceptance kit. Run only on the disposable reference Mac.
# `pre-state` is read-only. `apply` modifies firewall/guest/screen-sharing and rolls back.
set -euo pipefail
cd "$(dirname "$0")/.."

mode="${1:-pre-state}"
case "$mode" in
  pre-state)
    cargo run -q -p aak-collectors-real --example ec_macos_acceptance -- pre-state
    ;;
  apply)
    if [[ "${AAK_EC_ACCEPTANCE_CONFIRM:-}" != "I_UNDERSTAND" ]]; then
      echo "Refusing apply: set AAK_EC_ACCEPTANCE_CONFIRM=I_UNDERSTAND on the disposable Mac." >&2
      exit 2
    fi
    out="${2:-inputs/acceptance/ec-macos-raw.jsonl}"
    mkdir -p "$(dirname "$out")"
    cargo run -q -p aak-collectors-real --example ec_macos_acceptance -- apply | tee "$out"
    echo "raw evidence: $out" >&2
    ;;
  *)
    echo "usage: scripts/ec-macos-acceptance.sh [pre-state|apply [output]]" >&2
    exit 2
    ;;
esac
