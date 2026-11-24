#!/usr/bin/env bash
# AAK — build a clean source export without build artifacts or local noise.
#
# Usage: ./scripts/export-source.sh [destination]
# Default destination: $AAK_EXPORT_DIR, or $HOME/aak-export (outside the repository).
set -euo pipefail
cd "$(dirname "$0")/.."

destination="${1:-${AAK_EXPORT_DIR:-$HOME/aak-export}}"

case "$destination" in
  /*) ;;
  *) destination="$PWD/$destination" ;;
esac

if [ "$destination" = "$PWD" ]; then
  echo "export=REFUSED (destination is the repository root)"
  exit 1
fi

rm -rf "$destination"
mkdir -p "$destination"

rsync -a \
  --exclude 'target/' \
  --exclude 'node_modules/' \
  --exclude 'dist/' \
  --exclude '.git/' \
  --exclude '.DS_Store' \
  --exclude '__pycache__/' \
  --exclude '.ruff_cache/' \
  --exclude '.opencode/' \
  --exclude 'verification-v1-limitee.txt' \
  ./ "$destination"/

for forbidden in '.env' '.env.local' '.env.production'; do
  if [ -e "$destination/$forbidden" ]; then
    echo "export=REFUSED (forbidden file: $forbidden)"
    exit 1
  fi
done

if find "$destination" -type f \( -name '*.pem' -o -name '*.key' -o -name '*.p12' -o -name '*.pfx' \) | grep -q .; then
  echo "export=REFUSED (secret-like file present)"
  exit 1
fi

if command -v shasum >/dev/null 2>&1; then
  digest_command='shasum -a 256'
else
  digest_command='sha256sum'
fi

(
  cd "$destination"
  find . -type f ! -name 'EXPORT-MANIFEST.sha256' ! -name 'EXPORT-REPORT.txt' -print0 \
    | sort -z \
    | xargs -0 $digest_command > EXPORT-MANIFEST.sha256
)

file_count=$(find "$destination" -type f | wc -l | tr -d ' ')
size=$(du -sh "$destination" | cut -f1)

{
  echo "schema=AAK-EXPORT-REPORT-V1"
  echo "generated_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "files=$file_count"
  echo "size=$size"
  echo "excluded=target,node_modules,dist,.git,.DS_Store,__pycache__,.ruff_cache,.opencode,verification-v1-limitee.txt"
} > "$destination/EXPORT-REPORT.txt"

echo "export=OK $file_count files, $size -> $destination"
