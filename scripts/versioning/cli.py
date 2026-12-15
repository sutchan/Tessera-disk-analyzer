#!/usr/bin/env python3
"""Command-line interface for the single-source version checker."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from versioning.core import bump, check, read_version, sync


def main(description: str, default_root: Path) -> int:
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("--root", type=Path, default=default_root, help="repository root")
    subcommands = parser.add_subparsers(dest="command", required=True)
    subcommands.add_parser("show", help="print the authoritative version")
    subcommands.add_parser("check", help="verify every managed surface")
    subcommands.add_parser("sync", help="rewrite managed surfaces from VERSION")
    bump_parser = subcommands.add_parser("bump", help="raise VERSION and resync")
    bump_parser.add_argument("part", choices=("major", "minor", "patch"))
    args = parser.parse_args()

    try:
        if args.command == "show":
            print(read_version(args.root))
            return 0
        if args.command == "check":
            return check(args.root)
        if args.command == "sync":
            return sync(args.root)
        if args.command == "bump":
            return bump(args.root, args.part)
    except ValueError as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 1
    return 2
