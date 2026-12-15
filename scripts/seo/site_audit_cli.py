#!/usr/bin/env python3
"""Command-line entry for the showcase SEO/GEO audit."""

from __future__ import annotations

import argparse
import json
from pathlib import Path

from seo.site_audit_report import SITE, diff_against, run


def main() -> int:
    parser = argparse.ArgumentParser(description="Audit the Tessera showcase for SEO/GEO quality")
    parser.add_argument("--site", type=Path, default=SITE, help="site root to audit (default: repo site/)")
    parser.add_argument("--json", type=Path, help="write the report to this path instead of stdout")
    parser.add_argument("--baseline", type=Path, help="compare against a previously stored report")
    parser.add_argument("--strict", action="store_true", help="fail on warnings as well as errors")
    args = parser.parse_args()

    report = run(args.site)
    if args.baseline and args.baseline.is_file():
        report["comparison"] = diff_against(report, json.loads(args.baseline.read_text(encoding="utf-8")))
    payload = json.dumps(report, ensure_ascii=False, indent=2)
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(payload + "\n", encoding="utf-8")
        summary = report["summary"]
        print(f"site audit: {summary['pages']} pages, {summary['errors']} error(s), {summary['warnings']} warning(s) -> {args.json}")
        if report.get("comparison"):
            print(f"  added: {len(report['comparison']['added'])}  resolved: {len(report['comparison']['resolved'])}")
    else:
        print(payload)
    blocking = report["summary"]["errors"] + (report["summary"]["warnings"] if args.strict else 0)
    return 1 if blocking else 0
