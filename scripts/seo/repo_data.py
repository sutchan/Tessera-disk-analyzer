#!/usr/bin/env python3
"""Repository SEO/GEO audit: constants and read-only data gathering helpers.

Standard library only. All network access is read-only against public GitHub
endpoints; the optional token only raises rate limits and unlocks metadata.
"""

from __future__ import annotations

import json
import re
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Optional

DEFAULT_REPO = "sutchan/tessera-disk-analyzer"
QUERIES = (
    "disk space analyzer",
    "treemap disk usage",
    "rust disk analyzer",
    "cross platform disk analyzer",
    "tessera disk space",
)


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def github_json(url: str, token: Optional[str]) -> dict:
    headers = {"User-Agent": "Tessera-SEO-Audit", "Accept": "application/vnd.github+json"}
    if token:
        headers["Authorization"] = f"Bearer {token}"
    request = urllib.request.Request(url, headers=headers)
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.load(response)


def github_html(url: str) -> str:
    request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
    with urllib.request.urlopen(request, timeout=30) as response:
        return response.read().decode("utf-8", "replace")


def count_headings(markdown: str, level: int) -> int:
    return len(re.findall(rf"(?m)^{'#' * level} ", markdown))


def markdown_metrics(markdown: str) -> dict:
    h2 = re.findall(r"(?m)^## (.+)$", markdown)
    h3 = re.findall(r"(?m)^### (.+)$", markdown)
    images = re.findall(r"!\[([^\]]*)\]\([^)]+\)", markdown)
    return {
        "bytes": len(markdown.encode("utf-8")),
        "h1": count_headings(markdown, 1),
        "h2": len(h2),
        "h3": len(h3),
        "headings": h2 + h3,
        "word_tokens": len(re.findall(r"[\w\u4e00-\u9fff]+", markdown)),
        "images": len(images),
        "images_with_alt": sum(1 for alt in images if alt.strip()),
        "has_faq": bool(re.search(r"(?mi)^## .*FAQ|^## .*常见问题", markdown)),
        "has_project_facts": bool(re.search(r"(?mi)^## .*Project facts|^## .*项目事实", markdown)),
        "has_install": bool(re.search(r"(?mi)^## .*Install|^## .*安装", markdown)),
        "has_usage": bool(re.search(r"(?mi)^## .*Usage|^## .*使用", markdown)),
    }


def repo_page_metadata(repo: str) -> dict:
    html = github_html(f"https://github.com/{repo}")
    title = re.search(r"<title>(.*?)</title>", html, re.S)
    description = re.search(r'<meta name="description" content="(.*?)"', html, re.S)
    og_image = re.search(r'<meta property="og:image" content="(.*?)"', html, re.S)
    return {
        "title": title.group(1).strip() if title else None,
        "description": description.group(1).strip() if description else None,
        "og_image": og_image.group(1).strip() if og_image else None,
    }


def wiki_pages(repo: str) -> int:
    html = github_html(f"https://github.com/{repo}/wiki")
    prefix = f"/{repo}/wiki/"
    pages = set(re.findall(rf'href="{re.escape(prefix)}([^"#?]+)"', html))
    return len(pages)


def search_rank(query: str, repo: str, token: Optional[str]) -> dict:
    url = (
        "https://api.github.com/search/repositories?q="
        + urllib.parse.quote_plus(query)
        + "&per_page=10"
    )
    result = github_json(url, token)
    rank = "not_top10"
    for index, item in enumerate(result.get("items", []), start=1):
        if item.get("full_name", "").lower() == repo.lower():
            rank = index
            break
    return {"query": query, "total_count": result.get("total_count"), "rank": rank}


def site_metrics(root: Path) -> dict:
    site = read(root / "site" / "index.html")
    return {
        "canonical": bool(re.search(r'rel="canonical"', site)),
        "hreflang": len(re.findall(r'rel="alternate" hreflang=', site)),
        "json_ld": "application/ld+json" in site,
        "og_url": bool(re.search(r'property="og:url"', site)),
        "og_image_absolute": bool(re.search(r'property="og:image" content="https://', site)),
        "twitter_title": bool(re.search(r'name="twitter:title"', site)),
        "robots_meta": bool(re.search(r'name="robots"', site)),
        "sitemap": (root / "site" / "sitemap.xml").is_file(),
        "llms_txt": (root / "site" / "llms.txt").is_file(),
    }


def wiki_source_metrics(root: Path) -> dict:
    wiki = root / "docs" / "wiki"
    pages = sorted(path.stem for path in wiki.glob("*.md") if path.name != "README.md")
    return {
        "pages": pages,
        "page_count": len(pages),
        "has_sidebar": (wiki / "_Sidebar.md").is_file(),
        "has_footer": (wiki / "_Footer.md").is_file(),
    }
