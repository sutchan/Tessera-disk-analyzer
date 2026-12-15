#!/usr/bin/env python3
"""Per-document parsing and checks for the Tessera showcase SEO/GEO audit.

Standard library only. Every check is read-only: the module parses one HTML file
and returns a list of issues so the CLI in ``site_seo_audit.py`` can aggregate
them, compare against a baseline and set an exit code.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from seo.site_checks import _link_exists, check_document, internal_targets  # noqa: E402
from seo.site_models import (  # noqa: E402
    ASSET_FILES,
    ASSET_PREFIXES,
    ORIGIN,
    PAGES,
    SKIP_TAGS,
    SOCIAL_IMAGE,
    Document,
    Page,
    issue,
)
from seo.site_parser import _Parser, load  # noqa: E402

__all__ = [
    "ASSET_FILES",
    "ASSET_PREFIXES",
    "ORIGIN",
    "PAGES",
    "SKIP_TAGS",
    "SOCIAL_IMAGE",
    "Document",
    "Page",
    "_Parser",
    "_link_exists",
    "check_document",
    "internal_targets",
    "issue",
    "load",
]
