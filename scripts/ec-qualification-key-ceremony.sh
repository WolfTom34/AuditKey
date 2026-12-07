#!/usr/bin/env bash
# EC qualification key ceremony — offline Ed25519 key generation, signing, verification.
#
# Usage:
#   scripts/ec-qualification-key-ceremony.sh generate <key_id> <environment> <private_key.pem>
#   scripts/ec-qualification-key-ceremony.sh sign <key_id> <private_key.pem> <os> <qualification.json>
#   scripts/ec-qualification-key-ceremony.sh verify <public_key.pem> <os>
#
# The private key must stay offline. `generate` appends the public key to
# docs/ALIGNMENT-V3/qualification-keys.toml and prints the provisioning command.
set -euo pipefail
cd "$(dirname "$0")/.."

mode="${1:-}"
case "$mode" in
  generate)
    key_id="${2:-}"; environment="${3:-}"; private_key="${4:-}"
    [[ "$key_id" =~ ^[A-Za-z0-9._-]{1,64}$ ]] || { echo "invalid key_id" >&2; exit 2; }
    [[ "$environment" == "TEST" || "$environment" == "PRODUCTION" ]] || { echo "environment must be TEST or PRODUCTION" >&2; exit 2; }
    [[ -n "$private_key" ]] || { echo "private key path required" >&2; exit 2; }
    [[ ! -e "$private_key" ]] || { echo "refusing to overwrite $private_key" >&2; exit 2; }
    openssl genpkey -algorithm ED25519 -out "$private_key"
    chmod 600 "$private_key"
    public_hex="$(openssl pkey -in "$private_key" -pubout -outform DER | tail -c 32 | xxd -p -c 64)"
    printf '\n[[keys]]\nkey_id = "%s"\nalgorithm = "ED25519"\nenvironment = "%s"\npublic_key_hex = "%s"\nstatus = "ACTIVE"\n' \
      "$key_id" "$environment" "$public_hex" >> docs/ALIGNMENT-V3/qualification-keys.toml
    echo "generated $key_id ($environment)"
    echo "public key: $public_hex"
    echo "next: scripts/provision-ec-qualification-key.sh $key_id $public_hex"
    ;;
  sign)
    key_id="${2:-}"; private_key="${3:-}"; os="${4:-}"; json="${5:-}"
    [[ -n "$key_id" && -n "$private_key" && -n "$os" && -n "$json" ]] || { echo "sign requires key_id, private key, os, json" >&2; exit 2; }
    [[ "$os" == "macos" || "$os" == "windows" ]] || { echo "os must be macos or windows" >&2; exit 2; }
    [[ -f "$json" ]] || { echo "qualification JSON not found: $json" >&2; exit 2; }
    sha="$(shasum -a 256 "$json" | awk '{print $1}')"
    signature="$(openssl pkeyutl -sign -rawin -inkey "$private_key" -in "$json" | base64)"
    mkdir -p qualification
    cat > "qualification/$os.sig.json" <<EOF
{
  "keyId": "$key_id",
  "domain": "AAK-EC-QUALIFICATION-V1",
  "signature": "$signature",
  "sha256": "$sha"
}
EOF
    echo "signed qualification/$os.json -> qualification/$os.sig.json"
    ;;
  verify)
    public_key="${2:-}"; os="${3:-}"
    [[ -n "$public_key" && -n "$os" ]] || { echo "verify requires public key and os" >&2; exit 2; }
    [[ -f "qualification/$os.json" && -f "qualification/$os.sig.json" ]] || { echo "qualification files missing" >&2; exit 2; }
    openssl pkeyutl -verify -rawin -pubin -inkey "$public_key" -in "qualification/$os.json" \
      -sigfile <(base64 -d < <(python3 -c 'import json,sys; print(json.load(open("qualification/'"$os"'.sig.json"))["signature"])'))
    ;;
  *)
    echo "usage: $0 generate|sign|verify ..." >&2
    exit 2
    ;;
esac
