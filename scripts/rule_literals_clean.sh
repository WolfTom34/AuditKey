#!/usr/bin/env bash
# D4 alias: no business rule/control literals outside rules/v1.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
exec "$ROOT/check-rule-literals.sh" "$@"
