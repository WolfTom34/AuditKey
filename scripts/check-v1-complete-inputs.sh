#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

dir="inputs/v1-complete"
missing=0
blocked=0

need_file() {
  if [[ ! -f "$dir/$1" ]]; then
    echo "MISSING file: $dir/$1"
    missing=1
  fi
}

need_key() {
  local file="$1" key="$2"
  if [[ -f "$dir/$file" ]] && ! grep -Eq "^[[:space:]]*$key[[:space:]]*=" "$dir/$file"; then
    echo "MISSING key: $file :: $key"
    missing=1
  fi
}

need_value() {
  local file="$1" key="$2" expected="$3"
  if [[ -f "$dir/$file" ]] && ! grep -Eq "^[[:space:]]*$key[[:space:]]*=[[:space:]]*\"?$expected\"?[[:space:]]*$" "$dir/$file"; then
    echo "BLOCKED value: $file :: $key != $expected"
    blocked=1
  fi
}

need_file od3-builds.toml
need_file od4-lab.toml
need_file od2-support.toml
need_file od1-key-profile.toml
need_file retention.toml

for pair in \
  "od3-builds.toml:version" \
  "od3-builds.toml:build" \
  "od3-builds.toml:arch" \
  "od4-lab.toml:isolated" \
  "od4-lab.toml:internet_access" \
  "od4-lab.toml:subnets" \
  "od4-lab.toml:elevation_model" \
  "od2-support.toml:cve" \
  "od2-support.toml:support_source" \
  "od2-support.toml:lifecycle_finding" \
  "od2-support.toml:lifecycle_priority" \
  "od1-key-profile.toml:profile" \
  "retention.toml:months" \
  "retention.toml:start_event" \
  "retention.toml:deletion_authorized_by" \
  "retention.toml:deletion_mode"; do
  need_key "${pair%%:*}" "${pair#*:}"
done

need_value od3-builds.toml build 26B123
need_value od3-builds.toml source_ref AAK-LAB-MAC-001
need_value od3-builds.toml dedicated true
need_value od3-builds.toml lab_authorization AAK-LAB-AUTH-2026-11-16
need_value od3-builds.toml compatibility_26h2 VERIFIED
need_value od3-builds.toml status READY
need_value od4-lab.toml isolated true
need_value od4-lab.toml internet_access false
need_value od4-lab.toml dhcp static
need_value od4-lab.toml snapshot_rollback true
need_value od4-lab.toml status READY
need_value od2-support.toml cve OUT_OF_SCOPE_PRODUCT
need_value od2-support.toml lifecycle_priority P1
need_value od2-support.toml status READY
need_value od1-key-profile.toml profile SOFTWARE_KEYSTORE_ONLY
need_value od1-key-profile.toml status READY_FOR_V1
need_value retention.toml months 12
need_value retention.toml deletion_authorized_by PRODUCT_OWNER
need_value retention.toml deletion_mode SIMULATED
need_value retention.toml status READY_FOR_V1

if [[ "$missing" -ne 0 ]]; then
  echo "v1-complete-inputs=BLOCKED"
  exit 1
fi
if [[ "$blocked" -ne 0 ]]; then
  echo "v1-complete-inputs=BLOCKED"
  exit 1
fi

echo "v1-complete-inputs=READY"
