#!/usr/bin/env python3
"""Keep Tessera's release version identical across its declared surfaces.

`VERSION` at the repository root is the single source of truth. This script
does not invent a version from any other file: it reads `VERSION`, then checks
or rewrites the managed surfaces that must display the current release version.

Commands:
    show    Print the authoritative version.
    check   Fail if any managed surface is missing or disagrees.
    sync    Rewrite managed surfaces to match `VERSION`.
    bump    Raise `VERSION` by major/minor/patch, then rewrite managed surfaces.
"""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from versioning.cli import main  # noqa: E402

if __name__ == "__main__":
    raise SystemExit(main(__doc__, Path(__file__).resolve().parent.parent))
