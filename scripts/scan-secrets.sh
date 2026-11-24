#!/usr/bin/env bash
# Fail when a high-confidence secret pattern is found in source, docs, or configuration.
# Local-only .env files are intentionally excluded; they must never be copied into the repo.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

EXCLUDES=(
  --exclude-dir=target
  --exclude-dir=node_modules
  --exclude-dir=.git
  --exclude-dir=dist
  --exclude-dir=build
  --exclude-dir=.venv
  --exclude=scan-secrets.sh
  --exclude='.env'
  --exclude='.env.local'
  --exclude='.env.*.local'
  --exclude='*.lock'
)

HIGH_CONFIDENCE='-----BEGIN (RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----|AKIA[0-9A-Z]{16}|ASIA[0-9A-Z]{16}|gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|xox[baprs]-[A-Za-z0-9-]{10,}|sk-[A-Za-z0-9]{20,}|AIza[0-9A-Za-z_-]{35}'
ASSIGNMENT='(api[_-]?key|secret[_-]?key|access[_-]?token|refresh[_-]?token|client[_-]?secret|password|passwd|pwd)[[:space:]]*[:=][[:space:]]*["'"'][^"'"']{12,}["'"']'

status=0
run_scan() {
  local rc=0
  grep "$@" || rc=$?
  if [[ "$rc" -eq 2 ]]; then
    echo "scan-secrets: grep failure (rc=2); scan aborted." >&2
    exit 2
  fi
  if [[ "$rc" -eq 0 ]]; then
    status=1
  fi
}

run_scan -RInE -I "${EXCLUDES[@]}" -e "$HIGH_CONFIDENCE" .
run_scan -RIniE -I "${EXCLUDES[@]}" -e "$ASSIGNMENT" .

if find . \( -path './target' -o -path './src-ui/node_modules' -o -path './.git' \) -prune -o \
  -type f -name '.env*' -print -quit | grep -q .; then
  echo "scan-secrets: warning: local .env file present and excluded from the scan." >&2
fi

if [[ "$status" -ne 0 ]]; then
  echo "scan-secrets: potential secret material found; review the matches above." >&2
  exit 1
fi

echo "scan-secrets: OK (no high-confidence secret pattern found)."
