#!/usr/bin/env python3
"""Repository SEO/GEO audit: CLI orchestration and current-state assembly."""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
import urllib.error
from datetime import datetime, timezone
from pathlib import Path

from seo.repo_data import (
    DEFAULT_REPO,
    QUERIES,
    github_json,
    markdown_metrics,
    read,
    repo_page_metadata,
    search_rank,
    site_metrics,
    wiki_pages,
    wiki_source_metrics,
)
from seo.repo_evaluation import build_evaluation


def main(description: str, default_root: Path) -> int:
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument("--repo", default=DEFAULT_REPO)
    parser.add_argument("--root", type=Path, default=default_root)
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
