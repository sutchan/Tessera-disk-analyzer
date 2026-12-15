#!/usr/bin/env python3
"""Page registry and document model for the showcase SEO/GEO audit."""

from __future__ import annotations

import json
from dataclasses import dataclass, field
from typing import Optional

ORIGIN = "https://tessera.appti.cn"
SOCIAL_IMAGE = f"{ORIGIN}/assets/social-preview.png"

SKIP_TAGS = {"script", "style", "svg"}


@dataclass(frozen=True)
class Page:
    """A page the audit knows about, described by URL rather than by file path."""

    path: str
    url: str
    lang: str
    schema_types: tuple[str, ...]
    noindex: bool = False
    max_bytes: int = 160_000
    min_h2: int = 6


PAGES: tuple[Page, ...] = (
    Page("index.html", f"{ORIGIN}/", "zh-CN", ("SoftwareApplication", "WebSite"), max_bytes=170_000, min_h2=7),
    Page(
        "guide/index.html",
        f"{ORIGIN}/guide/",
        "zh-CN",
        ("BreadcrumbList", "HowTo", "FAQPage"),
        max_bytes=100_000,
        min_h2=6,
    ),
    Page(
        "cli/index.html",
        f"{ORIGIN}/cli/",
        "zh-CN",
        ("BreadcrumbList", "TechArticle", "FAQPage"),
        max_bytes=100_000,
        min_h2=6,
    ),
    Page("404.html", f"{ORIGIN}/404.html", "zh-CN", (), noindex=True, max_bytes=12_000, min_h2=0),
)

# Served files that are not HTML pages but are legitimately linked.
ASSET_PREFIXES = ("/assets/",)
ASSET_FILES = ("/favicon.svg", "/favicon-32.png", "/apple-touch-icon.png", "/llms.txt", "/robots.txt", "/sitemap.xml")


@dataclass
class Document:
    page: Page
    raw: str
    html_attrs: dict[str, Optional[str]] = field(default_factory=dict)
    metas: list[dict[str, Optional[str]]] = field(default_factory=list)
    links: list[dict[str, Optional[str]]] = field(default_factory=list)
    anchors: list[dict[str, Optional[str]]] = field(default_factory=list)
    images: list[dict[str, Optional[str]]] = field(default_factory=list)
    headings: list[tuple[int, str]] = field(default_factory=list)
    json_ld: list[str] = field(default_factory=list)
    title: str = ""
    landmarks: set[str] = field(default_factory=set)
    has_skip_link: bool = False

    @property
    def bytes(self) -> int:
        return len(self.raw.encode("utf-8"))

    def meta(self, key: str) -> Optional[str]:
        for item in self.metas:
            if (item.get("name") or "").lower() == key.lower():
                return item.get("content")
            if (item.get("property") or "").lower() == key.lower():
                return item.get("content")
        return None

    def meta_names(self) -> set[str]:
        return {
            ((item.get("name") or item.get("property") or "").lower())
            for item in self.metas
            if item.get("content") is not None
        }

    def hreflang(self) -> dict[str, str]:
        return {
            (item.get("hreflang") or ""): (item.get("href") or "")
            for item in self.links
            if "alternate" in (item.get("rel") or "") and item.get("hreflang")
        }

    def canonical(self) -> Optional[str]:
        for item in self.links:
            if (item.get("rel") or "").lower() == "canonical":
                return item.get("href")
        return None

    def schema_types(self) -> set[str]:
        found: set[str] = set()

        def walk(node: object) -> None:
            if isinstance(node, dict):
                for key, value in node.items():
                    if key == "@type":
                        if isinstance(value, str):
                            found.add(value)
                        elif isinstance(value, list):
                            found.update(str(entry) for entry in value)
                    else:
                        walk(value)
            elif isinstance(node, list):
                for entry in node:
                    walk(entry)

        for block in self.json_ld:
            try:
                walk(json.loads(block))
            except json.JSONDecodeError:
                continue
        return found


def issue(code: str, severity: str, page: str, message: str) -> dict[str, str]:
    return {"code": code, "severity": severity, "page": page, "message": message}
