#!/usr/bin/env python3
"""Validate the order-key upload fixtures against the H3 contract (no HTTP)."""

from __future__ import annotations

import base64
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "inputs" / "order-key-upload"
ORDER_ID = re.compile(r"^[A-Za-z0-9._-]{1,128}$")
PUBLIC_KEY = re.compile(r"^age1[a-z0-9]{1,124}$")
FIELDS = {"orderId", "publicKey", "encryptedIdentityB64", "helperVersion"}


def validate(payload: object) -> list[str]:
    if not isinstance(payload, dict):
        return ["body must be a JSON object"]
    errors: list[str] = []
    extra = set(payload) - FIELDS
    if extra:
        errors.append(f"unknown fields: {sorted(extra)}")
    order_id = payload.get("orderId")
    if not isinstance(order_id, str) or not ORDER_ID.match(order_id):
        errors.append("invalid orderId")
    public_key = payload.get("publicKey")
    if not isinstance(public_key, str) or not PUBLIC_KEY.match(public_key):
        errors.append("invalid publicKey")
    identity = payload.get("encryptedIdentityB64")
    if not isinstance(identity, str) or not (1 <= len(identity) <= 4096):
        errors.append("invalid encryptedIdentityB64 length")
    else:
        try:
            decoded = base64.b64decode(identity, validate=True)
        except Exception:
            errors.append("encryptedIdentityB64 is not standard base64")
        else:
            if not decoded:
                errors.append("encryptedIdentityB64 is empty")
    version = payload.get("helperVersion")
    if not isinstance(version, str) or not (1 <= len(version) <= 32):
        errors.append("invalid helperVersion")
    if len(json.dumps(payload).encode()) > 8 * 1024:
        errors.append("body exceeds 8 KiB")
    return errors


def main() -> int:
    expected = {
        "valid.json": True,
        "unknown-field.json": False,
        "bad-public-key.json": False,
        "bad-identity.json": False,
        "wrong-order.json": True,
    }
    failed = False
    for name, should_be_valid in expected.items():
        path = FIXTURES / name
        if not path.is_file():
            print(f"MISSING {path}", file=sys.stderr)
            failed = True
            continue
        payload = json.loads(path.read_text())
        errors = validate(payload)
        valid = not errors
        print(
            f"{name}: {'VALID' if valid else 'INVALID'} ({'; '.join(errors) or 'ok'})"
        )
        if valid != should_be_valid:
            failed = True
    if failed:
        print("order-key-upload-fixtures=FAILED", file=sys.stderr)
        return 1
    print("order-key-upload-fixtures=OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
