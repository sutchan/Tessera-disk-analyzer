#!/usr/bin/env python3
"""Audit Tessera's GitHub SEO/GEO surfaces and search visibility.

The audit is read-only and uses public GitHub endpoints by default. Set
GITHUB_TOKEN (or pass --github-token) to raise rate limits and read authenticated
metadata. It reports repository profile fields, README structure, machine-readable
metadata, release notes, site metadata and GitHub search positions for a fixed
query set.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from seo.repo_audit import main  # noqa: E402

if __name__ == "__main__":
    raise SystemExit(main(__doc__, Path(__file__).resolve().parent.parent))
