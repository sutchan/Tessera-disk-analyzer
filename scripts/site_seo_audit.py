#!/usr/bin/env python3
"""Audit the Tessera showcase (site/) for page-level SEO and GEO quality.

Read-only. Checks every HTML document, then cross-checks sitemap.xml, robots.txt
and llms.txt against the pages actually shipped. Emits a JSON report so a run can
be compared with a stored baseline.

Usage:
    python scripts/site_seo_audit.py
    python scripts/site_seo_audit.py --json docs/site-seo-baseline.json
    python scripts/site_seo_audit.py --baseline docs/site-seo-baseline.json --strict
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from seo.site_audit_cli import main  # noqa: E402

if __name__ == "__main__":
    raise SystemExit(main())
