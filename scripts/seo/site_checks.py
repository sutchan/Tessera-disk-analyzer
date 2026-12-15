#!/usr/bin/env python3
"""Per-document checks for the showcase SEO/GEO audit."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Optional

from seo.site_models import ASSET_FILES, ASSET_PREFIXES, SOCIAL_IMAGE, Document, issue


def _link_exists(site: Path, href: str) -> Optional[str]:
    """Resolve a root-relative href to a file path inside the site directory."""
    clean = href.split("#", 1)[0].split("?", 1)[0]
    if not clean.startswith("/") or clean.startswith("//"):
        return None
    if clean == "/" or clean.endswith("/"):
        candidate = site / clean.strip("/") / "index.html"
    else:
        candidate = site / clean.lstrip("/")
    return str(candidate) if candidate.is_file() else None


def check_document(doc: Document, site: Path) -> list[dict[str, str]]:
    page = doc.page
    url = page.url
    found: list[dict[str, str]] = []

    def expect(condition: bool, code: str, message: str, severity: str = "error") -> None:
        if not condition:
            found.append(issue(code, severity, url, message))

    expect(doc.bytes <= page.max_bytes, "page.weight", f"{doc.bytes} B exceeds the {page.max_bytes} B budget", "warn")
    expect(doc.html_attrs.get("lang") == page.lang, "html.lang", f'html lang is {doc.html_attrs.get("lang")!r}, expected {page.lang!r}')

    expect(bool(doc.title), "title.missing", "no <title>")
    expect(12 <= len(doc.title) <= 70, "title.length", f"title is {len(doc.title)} chars, aim for 12-70")
    expect("Tessera" in doc.title, "title.brand", "title does not mention Tessera", "warn")

    description = doc.meta("description") or ""
    expect(bool(description), "description.missing", "no meta description")
    expect(60 <= len(description) <= 220, "description.length", f"description is {len(description)} chars, aim for 60-220")
    expect(description != (doc.title or ""), "description.copy", "description duplicates the title", "warn")

    robots = (doc.meta("robots") or "").lower()
    if page.noindex:
        expect("noindex" in robots, "robots.noindex", "expected noindex on this page")
        expect(doc.canonical() is None, "canonical.on-404", "404 must not declare a canonical URL", "warn")
    else:
        expect("noindex" not in robots, "robots.indexable", "indexable page declares noindex")
        expect(doc.canonical() == url, "canonical.value", f"canonical is {doc.canonical()!r}, expected {url!r}")
        alternates = doc.hreflang()
        expect(set(alternates) == {"zh-CN", "en", "x-default"}, "hreflang.set", f"hreflang set is {sorted(alternates)}")
        expect(alternates.get("zh-CN") == url, "hreflang.zh", f"zh-CN points to {alternates.get('zh-CN')!r}")
        expect(alternates.get("en") == f"{url}?lang=en", "hreflang.en", f"en points to {alternates.get('en')!r}")
        expect(alternates.get("x-default") == url, "hreflang.default", f"x-default points to {alternates.get('x-default')!r}")

        expect(doc.meta("og:title") == doc.title, "og.title", "og:title differs from <title>", "warn")
        expect(bool(doc.meta("og:description")), "og.description", "og:description missing")
        expect(doc.meta("og:url") == url, "og.url", f"og:url is {doc.meta('og:url')!r}")
        expect(doc.meta("og:type") in ("website", "article"), "og.type", f"og:type is {doc.meta('og:type')!r}")
        expect(doc.meta("og:image") == SOCIAL_IMAGE, "og.image", "og:image must be the 1280x640 social preview")
        expect(doc.meta("og:image:width") == "1280" and doc.meta("og:image:height") == "640", "og.image.size", "og:image width/height must be 1280x640")
        expect(doc.meta("og:image:type") == "image/png", "og.image.type", "og:image:type missing or wrong")
        expect(bool(doc.meta("og:image:alt")), "og.image.alt", "og:image:alt missing")
        expect((doc.meta("twitter:card") or "") == "summary_large_image", "twitter.card", "twitter:card must be summary_large_image")
        expect(doc.meta("twitter:image") == SOCIAL_IMAGE, "twitter.image", "twitter:image must be the social preview")
        expect(bool(doc.meta("twitter:image:alt")), "twitter.image.alt", "twitter:image:alt missing")

    levels = [level for level, _ in doc.headings]
    h1s = [text for level, text in doc.headings if level == 1]
    expect(len(h1s) == 1, "heading.h1", f"expected exactly one h1, found {len(h1s)}")
    expect(bool(h1s and h1s[0]), "heading.h1-text", "h1 has no text")
    if levels:
        expect(levels[0] == 1, "heading.order", "first heading is not an h1")
        jumps = [(a, b) for a, b in zip(levels, levels[1:]) if b > a + 1]
        expect(not jumps, "heading.jump", f"heading level jumps: {jumps[:3]}")
    expect(sum(1 for level in levels if level == 2) >= page.min_h2, "heading.h2", f"expected at least {page.min_h2} h2 sections")

    for image in doc.images:
        src = image.get("src") or ""
        expect("alt" in image, "img.alt", f"image without alt: {src or '(inline)'}")
        if src:
            expect(bool(image.get("width")) and bool(image.get("height")), "img.size", f"image without width/height: {src}", "warn")

    types: set[str] = set()
    for block in doc.json_ld:
        try:
            json.loads(block)
        except json.JSONDecodeError as err:
            found.append(issue("jsonld.parse", "error", url, f"invalid JSON-LD: {err}"))
    types = doc.schema_types()
    for wanted in page.schema_types:
        expect(wanted in types, "jsonld.type", f"missing structured data type {wanted}")

    expect("main" in doc.landmarks, "a11y.main", "no <main> landmark", "warn")
    expect(bool(doc.anchors) and any((a.get("href") or "").startswith("#main") for a in doc.anchors), "a11y.skip", "no skip link to #main", "warn")

    internal = [a.get("href") or "" for a in doc.anchors if (a.get("href") or "").startswith("/")]
    for href in internal:
        path = href.split("#", 1)[0].split("?", 1)[0]
        if not path or path in ASSET_FILES or path.startswith(ASSET_PREFIXES):
            continue
        expect(_link_exists(site, href) is not None, "link.broken", f"internal link target missing: {href}")
    return found


def internal_targets(doc: Document) -> set[str]:
    """Root-relative link targets without query or fragment."""
    return {
        (a.get("href") or "").split("#", 1)[0].split("?", 1)[0]
        for a in doc.anchors
        if (a.get("href") or "").startswith("/") and not (a.get("href") or "").startswith("//")
    }
