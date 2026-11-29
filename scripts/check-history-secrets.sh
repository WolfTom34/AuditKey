#!/usr/bin/env bash
# Fails if the full Git history contains a secret not explicitly allowlisted.
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v gitleaks >/dev/null 2>&1; then
  echo "gitleaks is required (brew install gitleaks)" >&2
  exit 2
fi
report="$(mktemp)"
trap 'rm -f "$report"' EXIT
gitleaks detect --source . --redact --report-format json --report-path "$report" --no-banner >/dev/null
python3 - "$report" <<'PY'
import json, sys
findings = json.load(open(sys.argv[1]))
if findings:
    for finding in findings:
        print(f"SECRET_HISTORY: {finding.get('RuleID')} {finding.get('File')}:{finding.get('StartLine')}")
    raise SystemExit(1)
print("history-secrets=OK")
PY
