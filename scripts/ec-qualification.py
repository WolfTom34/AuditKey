#!/usr/bin/env python3
"""Record E5 evidence and build a signed-off EC qualification manifest.

Usage:
  scripts/ec-qualification.py record <macos|windows> <REMxx> <PASS|FAIL|SKIP> <artifact> [reason]
  scripts/ec-qualification.py manifest <macos|windows>

The record step hashes one evidence artifact and writes a per-action record under
`reports/qualification/<os>/`. The manifest step aggregates records into
`qualification/<os>.json` and runs the existing shell validator.
"""

import argparse
import hashlib
import json
import subprocess
import sys
from pathlib import Path

BUILDS = {"macos": "26B131", "windows": "26300.9974"}
EC_IDS = {
    "REM01",
    "REM02",
    "REM03",
    "REM04",
    "REM05",
    "REM06",
    "REM07",
    "REM09",
    "REM11",
    "REM12",
    "REM14",
    "REM16",
    "REM17",
    "REM19",
    "REM20",
    "REM21",
    "REM22",
}
ROOT = Path(__file__).resolve().parent.parent


def fail(message: str) -> None:
    print(f"FAIL: {message}", file=sys.stderr)
    raise SystemExit(1)


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def record(args: argparse.Namespace) -> None:
    if args.os not in BUILDS:
        fail("os must be macos or windows")
    if args.action not in EC_IDS:
        fail(f"unknown EC action: {args.action}")
    if args.result not in {"PASS", "FAIL", "SKIP"}:
        fail("result must be PASS, FAIL, or SKIP")
    record = {"id": args.action, "result": args.result}
    if args.result == "PASS":
        if not args.artifact:
            fail("PASS requires an artifact")
        artifact = Path(args.artifact)
        if not artifact.is_file():
            fail(f"artifact not found: {artifact}")
        try:
            relative = artifact.resolve().relative_to(ROOT)
        except ValueError:
            fail("artifact must live inside the repository")
        if ".." in relative.parts or relative.is_absolute():
            fail("artifact path is not safe")
        if relative.parts[:2] != ("reports", "qualification"):
            fail("artifact must live under reports/qualification/")
        record["evidenceSha256"] = sha256_file(artifact)
        record["artifact"] = relative.as_posix()
    else:
        reason = (args.reason or "").strip()
        if not reason:
            fail(f"{args.result} requires a reason")
        record["reason"] = reason
    directory = ROOT / "reports" / "qualification" / args.os
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / f"{args.action}.record.json"
    path.write_text(json.dumps(record, indent=2) + "\n")
    print(f"recorded {args.action} {args.result} -> {path}")


def manifest(args: argparse.Namespace) -> None:
    if args.os not in BUILDS:
        fail("os must be macos or windows")
    directory = ROOT / "reports" / "qualification" / args.os
    if not directory.is_dir():
        fail(f"no evidence directory: {directory}")
    records = sorted(directory.glob("REM*.record.json"))
    if not records:
        fail("no evidence record found")
    actions = []
    seen = set()
    for path in records:
        try:
            entry = json.loads(path.read_text())
        except (OSError, json.JSONDecodeError) as error:
            fail(f"unreadable record {path}: {error}")
        action = entry.get("id")
        if action not in EC_IDS:
            fail(f"invalid action in {path}: {action!r}")
        if action in seen:
            fail(f"duplicate action: {action}")
        seen.add(action)
        actions.append(entry)
    manifest = {"os": args.os, "build": BUILDS[args.os], "actions": actions}
    output = ROOT / "qualification" / f"{args.os}.json"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(manifest, indent=2) + "\n")
    check = subprocess.run(
        [str(ROOT / "scripts" / "check-ec-qualification.sh"), str(output)],
        cwd=ROOT,
        check=False,
    )
    if check.returncode != 0:
        fail("generated manifest did not pass check-ec-qualification.sh")
    print(f"manifest={output}")


def main() -> None:
    parser = argparse.ArgumentParser()
    subparsers = parser.add_subparsers(dest="command", required=True)
    record_parser = subparsers.add_parser("record")
    record_parser.add_argument("os", choices=sorted(BUILDS))
    record_parser.add_argument("action")
    record_parser.add_argument("result", choices=["PASS", "FAIL", "SKIP"])
    record_parser.add_argument("artifact", nargs="?")
    record_parser.add_argument("reason", nargs="?")
    record_parser.set_defaults(handler=record)
    manifest_parser = subparsers.add_parser("manifest")
    manifest_parser.add_argument("os", choices=sorted(BUILDS))
    manifest_parser.set_defaults(handler=manifest)
    args = parser.parse_args()
    args.handler(args)


if __name__ == "__main__":
    main()
