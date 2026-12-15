#!/usr/bin/env python3
"""Individual SEO/GEO gate checks for the repository audit.

Each helper receives the ``check`` recorder supplied by ``build_evaluation``
so the emitted item order stays identical to the original single-function
implementation.
"""

from __future__ import annotations

from typing import Callable, Optional

CheckFn = Callable[[str, str, object, object, str, bool], None]


def rank_number(rank: object) -> Optional[int]:
    return rank if isinstance(rank, int) else None


def get_path(data: dict, *keys: str, default=None):
    node = data
    for key in keys:
        if not isinstance(node, dict) or key not in node:
            return default
        node = node[key]
    return node


def check_repository(check: CheckFn, old: dict, current: dict) -> None:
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


def check_readmes(check: CheckFn, old: dict, current: dict) -> None:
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


def check_machine_readable(check: CheckFn, old: dict, current: dict) -> None:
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


def check_release(check: CheckFn, old: dict, current: dict) -> None:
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
