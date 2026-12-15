#!/usr/bin/env python3
"""Repository SEO/GEO audit: wiki, site and search gate checks.

Companion to ``repo_checks``; split out to keep each module under the 200-line
limit. Emitted item order is preserved by ``build_evaluation``.
"""

from __future__ import annotations

from seo.repo_checks import CheckFn, get_path, rank_number


def check_wiki(check: CheckFn, old: dict, current: dict) -> None:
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


def check_site(check: CheckFn, old: dict, current: dict) -> None:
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


def check_search(check: CheckFn, old: dict, current: dict) -> None:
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
