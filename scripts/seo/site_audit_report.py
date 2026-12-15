#!/usr/bin/env python3
"""Showcase SEO/GEO audit report assembly and baseline comparison."""

from __future__ import annotations

from datetime import date, datetime, timezone
from pathlib import Path

from seo.site_audit_checks import (
    check_duplicates,
    check_internal_links,
    check_llms,
    check_robots,
    check_sitemap,
    local_date,
)
from seo.site_checks import check_document
from seo.site_models import PAGES, Document, issue
from seo.site_parser import load

ROOT = Path(__file__).resolve().parents[2]
SITE = ROOT / "site"


def run(site: Path = SITE) -> dict:
    docs: list[Document] = []
    for page in PAGES:
        path = site / page.path
        if not path.is_file():
            docs.append(Document(page=page, raw=""))
            continue
        docs.append(load(path, page))

    issues: list[dict[str, str]] = []
    for doc in docs:
        if not (site / doc.page.path).is_file():
            issues.append(issue("page.missing", "error", doc.page.url, f"{doc.page.path} not found"))
            continue
        issues.extend(check_document(doc, site))
    issues.extend(check_duplicates(docs))
    issues.extend(check_internal_links(docs))
    issues.extend(check_sitemap(docs, site))
    issues.extend(check_robots(site))
    issues.extend(check_llms(docs, site))

    errors = sum(1 for item in issues if item["severity"] == "error")
    warnings = len(issues) - errors
    return {
        "generated_at": datetime.now(timezone.utc).replace(microsecond=0).isoformat(),
        "site_root": str(site),
        "pages": [
            {
                "url": doc.page.url,
                "path": doc.page.path,
                "bytes": doc.bytes,
                "title": doc.title,
                "description_chars": len(doc.meta("description") or ""),
                "h1": next((text for level, text in doc.headings if level == 1), ""),
                "h2": sum(1 for level, _ in doc.headings if level == 2),
                "json_ld_types": sorted(doc.schema_types()),
                "noindex": doc.page.noindex,
                "modified": local_date(site / doc.page.path) if (site / doc.page.path).is_file() else None,
            }
            for doc in docs
        ],
        "summary": {"pages": len(docs), "errors": errors, "warnings": warnings, "checked_on": date.today().isoformat()},
        "issues": sorted(issues, key=lambda item: (item["severity"] != "error", item["page"], item["code"])),
    }


def diff_against(report: dict, baseline: dict) -> dict:
    def keys(payload: dict) -> set[tuple[str, str]]:
        issues = payload.get("issues", []) if isinstance(payload, dict) else payload
        return {(item["page"], item["code"]) for item in issues}

    before, after = keys(baseline), keys(report["issues"])
    return {
        "baseline_generated_at": baseline.get("generated_at"),
        "resolved": sorted(f"{page} :: {code}" for page, code in before - after),
        "added": sorted(f"{page} :: {code}" for page, code in after - before),
        "before": baseline.get("summary", {}),
        "after": report["summary"],
    }
