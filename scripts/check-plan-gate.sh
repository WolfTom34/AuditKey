#!/usr/bin/env bash
# check-plan-gate.sh — Gate "no production code without a validated plan".
# Usage: scripts/check-plan-gate.sh [path-to-PLAN.md]
# Exit 0 if docs/PLAN.md contains "Status: Validated", else 1 + message.
set -euo pipefail
PLAN_FILE="${1:-./docs/PLAN.md}"
if [[ ! -f "$PLAN_FILE" ]]; then
  echo "GATE FAIL: $PLAN_FILE not found. Run /rust-plan first." >&2
  exit 1
fi
status="$(grep -m1 '^Status:' "$PLAN_FILE" | sed 's/^Status:[[:space:]]*//; s/\*\*//g' || true)"
if [[ "$status" == "Validated" ]]; then
  echo "GATE OK: $PLAN_FILE validated."
  exit 0
fi
echo "GATE FAIL: $PLAN_FILE top status is '${status:-missing}', not 'Validated'. User validation required before /rust-impl." >&2
exit 1
