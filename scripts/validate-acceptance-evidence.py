#!/usr/bin/env python3
"""Validates the five acceptance evidence files without printing secrets."""

import argparse
import json
import pathlib
import re
import sys

HEX64 = re.compile(r"^[0-9a-f]{64}$")


def load(path: pathlib.Path):
    if not path.is_file():
        raise SystemExit(f"MISSING: {path}")
    try:
        data = json.loads(path.read_text())
    except Exception as error:
        raise SystemExit(f"INVALID JSON: {path}: {error}")
    if not isinstance(data, dict) or not data:
        raise SystemExit(f"INVALID OBJECT: {path}")
    return data


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--dir", default="inputs/acceptance")
    args = parser.parse_args()
    root = pathlib.Path(args.dir)

    mac = load(root / "macos-27.2.1.json")
    win = load(root / "windows-26h2.json")
    certs = load(root / "certificates.json")
    ci = load(root / "ci-proof.json")
    signatures = load(root / "signature-proof.json")

    assert mac.get("build") == "macOS 27.2.1 (26B131)", "macOS build mismatch"
    assert isinstance(mac.get("acceptedAtUtcS"), int) and mac["acceptedAtUtcS"] > 0
    assert HEX64.match(str(mac.get("evidenceSha256", ""))), "macOS evidence hash"

    assert str(win.get("build", "")).startswith("Windows 11 26H2 26300.9974"), (
        "Windows build mismatch"
    )
    assert isinstance(win.get("acceptedAtUtcS"), int) and win["acceptedAtUtcS"] > 0
    assert HEX64.match(str(win.get("evidenceSha256", ""))), "Windows evidence hash"

    for provider in ("apple", "windows"):
        entry = certs.get(provider, {})
        assert HEX64.match(str(entry.get("fingerprintSha256", ""))), (
            f"{provider} fingerprint"
        )
        assert (
            isinstance(entry.get("expiresAtUtcS"), int) and entry["expiresAtUtcS"] > 0
        )

    runs = ci.get("runUrls")
    assert (
        isinstance(runs, list)
        and runs
        and all(isinstance(url, str) and url.startswith("https://") for url in runs)
    )

    for platform in ("macos", "windows"):
        entry = signatures.get(platform, {})
        assert HEX64.match(str(entry.get("fingerprintSha256", ""))), (
            f"{platform} signature fingerprint"
        )
        assert entry.get("verified") is True, f"{platform} signature not verified"

    print("acceptance-evidence=OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
