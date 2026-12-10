#!/usr/bin/env bash
# Legacy O2 validator: pinned Rust PRODUCTION keys vs TOML registry.
# B1 is the production order path and does not use an Alliance signature key.
# Usage: ./scripts/check-order-keys.sh [--require-production]
set -euo pipefail
cd "$(dirname "$0")/.."

require=0
if [[ "${1:-}" == "--require-production" ]]; then
  require=1
fi

python3 - "$require" <<'PY'
import re
import sys
import tomllib
from pathlib import Path

require = sys.argv[1] == "1"
toml_path = Path("docs/ALIGNMENT-V3/order-keys.toml")
rust_path = Path("src-tauri/src/order_keys.rs")
hex_re = re.compile(r"^[0-9a-f]{64}$")

if not toml_path.is_file() or not rust_path.is_file():
    print("order-keys=FAIL missing registry file", file=sys.stderr)
    sys.exit(1)

registry = tomllib.loads(toml_path.read_text())
if registry.get("schema") != "AAK-ORDER-KEYS-V1":
    print("order-keys=FAIL unsupported schema", file=sys.stderr)
    sys.exit(1)

toml_prod = {}
toml_test = 0
for entry in registry.get("keys", []):
    key_id = entry.get("key_id", "")
    key_hex = entry.get("public_key_hex", "")
    environment = entry.get("environment", "")
    algorithm = entry.get("algorithm", "")
    if algorithm != "ED25519":
        print(f"order-keys=FAIL {key_id}: algorithm must be ED25519", file=sys.stderr)
        sys.exit(1)
    if not hex_re.match(key_hex.lower()) or key_hex != key_hex.lower():
        print(f"order-keys=FAIL {key_id}: public key must be 64 lowercase hex", file=sys.stderr)
        sys.exit(1)
    if environment == "PRODUCTION":
        if key_id in toml_prod:
            print(f"order-keys=FAIL duplicate PRODUCTION key {key_id}", file=sys.stderr)
            sys.exit(1)
        toml_prod[key_id] = key_hex
    elif environment == "TEST":
        toml_test += 1

rust_text = rust_path.read_text()
rust_prod = {}
for key_id, key_hex in re.findall(
    r'PinnedOrderKey\s*\{\s*key_id:\s*"([^"]+)",\s*public_key_hex:\s*"([^"]+)"\s*\}',
    rust_text,
    re.S,
):
    if key_id in rust_prod:
        print(f"order-keys=FAIL duplicate pinned key {key_id}", file=sys.stderr)
        sys.exit(1)
    if not hex_re.match(key_hex):
        print(f"order-keys=FAIL {key_id}: pinned key must be 64 lowercase hex", file=sys.stderr)
        sys.exit(1)
    rust_prod[key_id] = key_hex

if set(toml_prod) != set(rust_prod):
    print(
        "order-keys=MISMATCH toml_only=%s rust_only=%s"
        % (sorted(set(toml_prod) - set(rust_prod)), sorted(set(rust_prod) - set(toml_prod))),
        file=sys.stderr,
    )
    sys.exit(1)
for key_id, key_hex in toml_prod.items():
    if rust_prod[key_id] != key_hex:
        print(f"order-keys=MISMATCH {key_id}: public key differs", file=sys.stderr)
        sys.exit(1)

if not toml_prod:
    print(f"order-keys=EMPTY (test={toml_test})")
    if require:
        sys.exit(1)
    sys.exit(0)

print(f"order-keys=OK (production={len(toml_prod)}, test={toml_test})")
PY
