#!/usr/bin/env python3
"""Cross-document and support-file checks for the showcase SEO/GEO audit."""

from __future__ import annotations

import re
from datetime import datetime, timezone
from pathlib import Path

from seo.site_checks import internal_targets
from seo.site_models import ORIGIN, Document, issue

AI_AGENTS = ("GPTBot", "ClaudeBot", "PerplexityBot", "Google-Extended")


def local_date(path: Path) -> str:
    return datetime.fromtimestamp(path.stat().st_mtime, tz=timezone.utc).date().isoformat()


def title_overlap(left: str, right: str) -> float:
    def grams(text: str) -> set[str]:
        clean = re.sub(r"[\s\W_]+", "", text.lower())
        return {clean[i : i + 3] for i in range(max(0, len(clean) - 2))}

    a, b = grams(left), grams(right)
    if not a or not b:
        return 0.0
    return len(a & b) / len(a | b)


def check_duplicates(docs: list[Document]) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    indexed = [doc for doc in docs if not doc.page.noindex]
    for attr, code in (("title", "title.duplicate"), ("description", "description.duplicate")):
        seen: dict[str, str] = {}
        for doc in indexed:
            value = doc.title if attr == "title" else (doc.meta("description") or "")
            if value and value in seen:
                found.append(issue(code, "error", doc.page.url, f"same {attr} as {seen[value]}"))
            seen.setdefault(value, doc.page.url)
    h1s: dict[str, str] = {}
    for doc in indexed:
        h1 = next((text for level, text in doc.headings if level == 1), "")
        if h1 in h1s:
            found.append(issue("heading.duplicate", "error", doc.page.url, f"same h1 as {h1s[h1]}"))
        else:
            h1s[h1] = doc.page.url
    for i, left in enumerate(indexed):
        for right in indexed[i + 1 :]:
            ratio = title_overlap(left.title, right.title)
            if ratio >= 0.7:
                found.append(
                    issue("title.overlap", "warn", right.page.url, f"{ratio:.0%} 3-gram overlap with {left.page.url}")
                )
    return found


def check_internal_links(docs: list[Document]) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    inlinks = {"/guide/": 0, "/cli/": 0, "/": 0}
    for doc in docs:
        targets = internal_targets(doc)
        for key in inlinks:
            if key in targets:
                inlinks[key] += 1
        if not doc.page.noindex:
            for required in ("/guide/", "/cli/"):
                if required not in targets:
                    found.append(issue("link.hub", "warn", doc.page.url, f"no link to {required}"))
        else:
            if "/" not in targets:
                found.append(issue("link.home", "error", doc.page.url, "no link back to the home page"))
    for key in ("/guide/", "/cli/"):
        if inlinks[key] < 2:
            found.append(issue("link.inlinks", "error", key, f"only {inlinks[key]} inlink(s); aim for 2+"))
    return found


def check_sitemap(docs: list[Document], site: Path) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    path = site / "sitemap.xml"
    if not path.is_file():
        return [issue("sitemap.missing", "error", "/sitemap.xml", "sitemap.xml not found")]
    text = path.read_text(encoding="utf-8")
    locs = set(re.findall(r"<loc>(.*?)</loc>", text))
    expected = {doc.page.url for doc in docs if not doc.page.noindex}
    for missing in sorted(expected - locs):
        found.append(issue("sitemap.missing-url", "error", missing, "indexable page missing from sitemap"))
    for extra in sorted(locs - expected):
        found.append(issue("sitemap.extra-url", "error", extra, "sitemap lists a URL that is not an indexable page"))
    blocks = re.findall(r"<url>(.*?)</url>", text, re.S)
    for block in blocks:
        loc = re.search(r"<loc>(.*?)</loc>", block)
        if not loc:
            continue
        alternates = dict(re.findall(r'hreflang="([^"]+)"\s+href="([^"]+)"', block))
        if set(alternates) != {"zh-CN", "en", "x-default"}:
            found.append(issue("sitemap.hreflang", "error", loc.group(1), f"alternates are {sorted(alternates)}"))
        lastmod = re.search(r"<lastmod>(.*?)</lastmod>", block)
        if not lastmod:
            found.append(issue("sitemap.lastmod", "warn", loc.group(1), "no lastmod"))
    return found


def check_robots(site: Path) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    path = site / "robots.txt"
    if not path.is_file():
        return [issue("robots.missing", "error", "/robots.txt", "robots.txt not found")]
    text = path.read_text(encoding="utf-8")
    if "User-agent: *" not in text or "Allow: /" not in text:
        found.append(issue("robots.allow-all", "error", "/robots.txt", "missing a permissive wildcard group"))
    if f"Sitemap: {ORIGIN}/sitemap.xml" not in text:
        found.append(issue("robots.sitemap", "error", "/robots.txt", "does not declare the sitemap URL"))
    if "Disallow: /404" in text:
        found.append(issue("robots.noindex-conflict", "warn", "/robots.txt", "404 is disallowed, so its noindex is never read"))
    for agent in AI_AGENTS:
        if f"User-agent: {agent}" not in text:
            found.append(issue("robots.ai-agent", "warn", "/robots.txt", f"{agent} is not explicitly allowed"))
    return found


def check_llms(docs: list[Document], site: Path) -> list[dict[str, str]]:
    found: list[dict[str, str]] = []
    path = site / "llms.txt"
    if not path.is_file():
        return [issue("llms.missing", "error", "/llms.txt", "llms.txt not found")]
    text = path.read_text(encoding="utf-8")
    for doc in docs:
        if doc.page.noindex:
            continue
        if doc.page.url not in text:
            found.append(issue("llms.page", "warn", doc.page.url, "page is not listed in llms.txt"))
    if "## Preferred citation" not in text:
        found.append(issue("llms.citation", "warn", "/llms.txt", "no citation guidance for generative engines"))
    return found
