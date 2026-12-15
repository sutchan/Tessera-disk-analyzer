#!/usr/bin/env python3
"""Repository SEO/GEO audit: baseline comparison and gate evaluation."""

from __future__ import annotations

from typing import Optional

from seo.repo_checks import (
    check_machine_readable,
    check_readmes,
    check_release,
    check_repository,
)
from seo.repo_checks_ext import check_search, check_site, check_wiki


def build_evaluation(current: dict, baseline: Optional[dict]) -> dict:
    """Compare the current audit with the baseline and fixed SEO/GEO gates."""

    old = baseline or {}
    checks = []

    def check(
        key: str,
        label: str,
        before,
        after,
        target: str,
        passed: bool,
    ) -> None:
        checks.append(
            {
                "key": key,
                "label": label,
                "baseline": before,
                "current": after,
                "target": target,
                "status": "pass" if passed else "fail",
            }
        )

    check_repository(check, old, current)
    check_readmes(check, old, current)
    check_machine_readable(check, old, current)
    check_release(check, old, current)
    check_wiki(check, old, current)
    check_site(check, old, current)
    check_search(check, old, current)

    passed = sum(1 for item in checks if item["status"] == "pass")
    return {
        "generated_at": current.get("captured_at"),
        "passed": passed,
        "total": len(checks),
        "items": checks,
        "notes": [
            "GitHub search ranks are noisy and change with query competition; they are directional, not a guarantee.",
            "Release and Wiki gates remain fail until the v0.4.3 body is replaced and the first Wiki page is created.",
            "Generic-query ranking needs backlinks, stars, time and external citations; metadata alone is not sufficient.",
        ],
    }
