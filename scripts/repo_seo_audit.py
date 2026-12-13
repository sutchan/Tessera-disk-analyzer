#!/usr/bin/env python3
"""Audit Tessera's GitHub SEO/GEO surfaces and search visibility.

The audit is read-only and uses public GitHub endpoints by default. Set
GITHUB_TOKEN (or pass --github-token) to raise rate limits and read authenticated
metadata. It reports repository profile fields, README structure, machine-readable
metadata, release notes, site metadata and GitHub search positions for a fixed
query set.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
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


def rank_number(rank: object) -> Optional[int]:
    return rank if isinstance(rank, int) else None


def get_path(data: dict, *keys: str, default=None):
    node = data
    for key in keys:
        if not isinstance(node, dict) or key not in node:
            return default
        node = node[key]
    return node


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

    before_desc = get_path(old, "repository", "description_length")
    after_desc = get_path(current, "repository", "description_length")
    check(
        "repo.description",
        "仓库 Description 长度",
        before_desc,
        after_desc,
        "<= 170 字符",
        bool(after_desc is not None and after_desc <= 170),
    )

    before_topics = get_path(old, "repository", "topic_count")
    after_topics = get_path(current, "repository", "topic_count")
    check(
        "repo.topics",
        "Topics 覆盖度",
        before_topics,
        after_topics,
        ">= 18 个",
        bool(after_topics is not None and after_topics >= 18),
    )

    check(
        "repo.wiki",
        "Wiki 功能开关",
        get_path(old, "repository", "has_wiki"),
        get_path(current, "repository", "has_wiki"),
        "true",
        bool(get_path(current, "repository", "has_wiki")),
    )

    for lang, label in (("readme_zh", "中文 README"), ("readme_en", "英文 README")):
        before = get_path(old, lang, "h1")
        after = get_path(current, lang, "h1")
        check(f"{lang}.h1", f"{label} H1", before, after, "恰好 1 个", after == 1)
        before = get_path(old, lang, "has_faq")
        after = get_path(current, lang, "has_faq")
        check(f"{lang}.faq", f"{label} FAQ", before, after, "存在", bool(after))
        before = get_path(old, lang, "has_project_facts")
        after = get_path(current, lang, "has_project_facts")
        check(
            f"{lang}.facts",
            f"{label} 项目事实表",
            before,
            after,
            "存在",
            bool(after),
        )

    for key, label in (
        ("citation_cff", "CITATION.cff"),
        ("llms_txt", "根目录 llms.txt"),
    ):
        before = get_path(old, "machine_readable", key)
        after = get_path(current, "machine_readable", key)
        check(
            f"machine.{key}",
            label,
            before,
            after,
            "存在",
            bool(after),
        )

    before_body = get_path(old, "release", "body_length")
    after_body = get_path(current, "release", "body_length")
    check(
        "release.body",
        "最新 Release 正文长度",
        before_body,
        after_body,
        ">= 1000 字符",
        bool(after_body is not None and after_body >= 1000),
    )
    before_headings = get_path(old, "release", "heading_count")
    after_headings = get_path(current, "release", "heading_count")
    check(
        "release.headings",
        "最新 Release 结构化小标题",
        before_headings,
        after_headings,
        ">= 2 个",
        bool(after_headings is not None and after_headings >= 2),
    )

    before_wiki = get_path(old, "wiki_page_count")
    after_wiki = get_path(current, "wiki_page_count")
    check(
        "wiki.pages",
        "Wiki 页面数",
        before_wiki,
        after_wiki,
        ">= 5 个",
        bool(after_wiki is not None and after_wiki >= 5),
    )

    wiki_source = get_path(current, "wiki_source", default={})
    check(
        "wiki.source_pages",
        "Wiki 版本化源文件页面数",
        0,
        wiki_source.get("page_count"),
        ">= 5 个",
        bool(wiki_source.get("page_count", 0) >= 5),
    )
    check(
        "wiki.source_nav",
        "Wiki 源文件导航与页脚",
        False,
        bool(wiki_source.get("has_sidebar") and wiki_source.get("has_footer")),
        "均存在",
        bool(wiki_source.get("has_sidebar") and wiki_source.get("has_footer")),
    )

    site_checks = (
        ("canonical", "站点 canonical", "存在"),
        ("hreflang", "站点 hreflang", ">= 3 条"),
        ("json_ld", "站点 JSON-LD", "存在"),
        ("og_url", "站点 og:url", "存在"),
        ("og_image_absolute", "站点绝对 OG 图", "存在"),
        ("twitter_title", "Twitter title", "存在"),
        ("robots_meta", "robots meta", "存在"),
        ("sitemap", "sitemap.xml", "存在"),
        ("llms_txt", "站点 llms.txt", "存在"),
    )
    for key, label, target in site_checks:
        before = get_path(old, "site", key)
        after = get_path(current, "site", key)
        if key == "hreflang":
            passed = bool(after and after >= 3)
        else:
            passed = bool(after)
        check(f"site.{key}", label, before, after, target, passed)

    before_ranks = get_path(old, "search_ranks", default=[])
    after_ranks = current.get("search_ranks", [])
    before_brand = next(
        (rank_number(item.get("rank")) for item in before_ranks if item.get("query") == "tessera disk space"),
        None,
    )
    after_brand = next(
        (rank_number(item.get("rank")) for item in after_ranks if item.get("query") == "tessera disk space"),
        None,
    )
    check(
        "search.brand",
        "品牌查询 tessera disk space 排名",
        f"top {before_brand}" if before_brand else "not_top10",
        f"top {after_brand}" if after_brand else "not_top10",
        "top 10",
        bool(after_brand and after_brand <= 10),
    )

    generic = [
        item
        for item in after_ranks
        if item.get("query") in {
            "disk space analyzer",
            "treemap disk usage",
            "rust disk analyzer",
            "cross platform disk analyzer",
        }
    ]
    generic_top10 = sum(1 for item in generic if rank_number(item.get("rank")))
    check(
        "search.generic",
        "四个通用查询进入 GitHub top 10 的数量",
        0,
        generic_top10,
        ">= 1（长期目标 >= 3）",
        generic_top10 >= 1,
    )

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


def wiki_source_metrics(root: Path) -> dict:
    wiki = root / "docs" / "wiki"
    pages = sorted(path.stem for path in wiki.glob("*.md") if path.name != "README.md")
    return {
        "pages": pages,
        "page_count": len(pages),
        "has_sidebar": (wiki / "_Sidebar.md").is_file(),
        "has_footer": (wiki / "_Footer.md").is_file(),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default=DEFAULT_REPO)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    parser.add_argument("--github-token", default=os.environ.get("GITHUB_TOKEN"))
    parser.add_argument("--json-out", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument(
        "--strict",
        action="store_true",
        help="exit 2 when any SEO/GEO gate in the evaluation fails",
    )
    args = parser.parse_args()

    try:
        repo = github_json(f"https://api.github.com/repos/{args.repo}", args.github_token)
        release = github_json(
            f"https://api.github.com/repos/{args.repo}/releases/latest", args.github_token
        )
        page = repo_page_metadata(args.repo)
        wiki = wiki_pages(args.repo)
        ranks = [search_rank(query, args.repo, args.github_token) for query in QUERIES]
    except urllib.error.HTTPError as exc:
        print(f"GitHub request failed: HTTP {exc.code} for {exc.url}", file=sys.stderr)
        return 1
    except urllib.error.URLError as exc:
        print(f"GitHub request failed: {exc}", file=sys.stderr)
        return 1

    root = args.root
    zh = markdown_metrics(read(root / "README.md"))
    en = markdown_metrics(read(root / "docs" / "README.en.md"))
    release_body = release.get("body") or ""

    current = {
        "captured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "repository": {
            "full_name": repo.get("full_name"),
            "name": repo.get("name"),
            "description": repo.get("description"),
            "description_length": len(repo.get("description") or ""),
            "homepage": repo.get("homepage"),
            "topics": repo.get("topics", []),
            "topic_count": len(repo.get("topics", [])),
            "has_wiki": repo.get("has_wiki"),
            "has_discussions": repo.get("has_discussions"),
            "stars": repo.get("stargazers_count"),
            "forks": repo.get("forks_count"),
            "license": (repo.get("license") or {}).get("spdx_id"),
        },
        "readme_zh": zh,
        "readme_en": en,
        "machine_readable": {
            "citation_cff": (root / "CITATION.cff").is_file(),
            "llms_txt": (root / "llms.txt").is_file(),
            "license": (root / "LICENSE").is_file(),
            "contributing": (root / ".github" / "CONTRIBUTING.md").is_file(),
            "code_of_conduct": (root / ".github" / "CODE_OF_CONDUCT.md").is_file(),
        },
        "release": {
            "tag": release.get("tag_name"),
            "body_length": len(release_body),
            "heading_count": len(re.findall(r"(?m)^#{2,3} ", release_body)),
            "asset_count": len(release.get("assets", [])),
        },
        "github_page": page,
        "wiki_page_count": wiki,
        "wiki_source": wiki_source_metrics(root),
        "site": site_metrics(root),
        "search_ranks": ranks,
    }
    page_title = page.get("title") or ""
    page_description = page.get("description") or ""
    current["github_page"]["title_length"] = len(page_title)
    current["github_page"]["description_length"] = len(page_description)

    if args.baseline and args.baseline.is_file():
        baseline = json.loads(read(args.baseline))
        current["baseline_captured_at"] = baseline.get("captured_at")
        current["baseline"] = baseline
    else:
        baseline = None
    current["evaluation"] = build_evaluation(current, baseline)

    text = json.dumps(current, ensure_ascii=False, indent=2)
    print(text)
    if args.json_out:
        args.json_out.write_text(text + "\n", encoding="utf-8")
    if args.strict and current["evaluation"]["passed"] < current["evaluation"]["total"]:
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
