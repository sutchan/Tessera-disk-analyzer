#!/usr/bin/env python3
"""Authoritative version format and the registry of managed version surfaces."""

from __future__ import annotations

import re
from dataclasses import dataclass

SEMVER = re.compile(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")
VERSION_FILE = "VERSION"


@dataclass(frozen=True)
class Surface:
    path: str
    label: str
    pattern: str
    replacement: str
    expected: int = 1


# Every mutable, current-release version surface. Historical records such as
# CHANGELOG entries, tasks-done.md, feasibility snapshots and git tags are
# intentionally absent: they describe the past and must not be rewritten.
SURFACES = (
    Surface(
        "Cargo.toml",
        "crate package version",
        r'(?m)(^\[package\]\r?\nname = "tessera"\r?\nversion = ")([0-9]+\.[0-9]+\.[0-9]+)(")',
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "Cargo.lock",
        "locked tessera package version",
        r'(?m)(^\[\[package\]\]\r?\nname = "tessera"\r?\nversion = ")([0-9]+\.[0-9]+\.[0-9]+)(")',
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "README.md",
        "Chinese download release link",
        r"(\[Tessera )([0-9]+\.[0-9]+\.[0-9]+)(\]\(https://github\.com/sutchan/tessera-disk-analyzer/releases/tag/v)([0-9]+\.[0-9]+\.[0-9]+)(\))",
        r"\g<1>{version}\g<3>{version}\g<5>",
    ),
    Surface(
        "docs/README.en.md",
        "English download release link",
        r"(\[Tessera )([0-9]+\.[0-9]+\.[0-9]+)(\]\(https://github\.com/sutchan/tessera-disk-analyzer/releases/tag/v)([0-9]+\.[0-9]+\.[0-9]+)(\))",
        r"\g<1>{version}\g<3>{version}\g<5>",
    ),
    Surface(
        "site/index.html",
        "showcase release badge",
        r'(<span class="ver-badge">LATEST RELEASE · v)([0-9]+\.[0-9]+\.[0-9]+)(</span>)',
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "site/index.html",
        "showcase Chinese lead",
        r"(当前版本 <strong>)([0-9]+\.[0-9]+\.[0-9]+)(</strong>)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "site/assets/index.js",
        "showcase English lead",
        r"(Current version <strong>)([0-9]+\.[0-9]+\.[0-9]+)(</strong>)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "site/index.html",
        "showcase release button",
        r'(id="downloadRelease" href="https://github\.com/sutchan/tessera-disk-analyzer/releases/tag/v)([0-9]+\.[0-9]+\.[0-9]+)(")',
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "site/README.md",
        "showcase release note",
        r"(当前发布版本为 `)([0-9]+\.[0-9]+\.[0-9]+)(`)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "docs/project-standard.md",
        "project-standard baseline",
        r"(基线 `)([0-9]+\.[0-9]+\.[0-9]+)(`（审查起点)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "docs/project-standard.md",
        "project-standard current release status",
        r"(\*\*当前状态\*\*：`)([0-9]+\.[0-9]+\.[0-9]+)(` (?:已发布|待发布)（tag `v)([0-9]+\.[0-9]+\.[0-9]+)(`)",
        r"\g<1>{version}\g<3>{version}\g<5>",
    ),
    Surface(
        "docs/architecture.md",
        "architecture baseline",
        r"(基线：`)([0-9]+\.[0-9]+\.[0-9]+)(`（审查起点)",
        r"\g<1>{version}\g<3>",
    ),
    Surface(
        "docs/functional-spec.md",
        "functional-spec baseline",
        r"(当前实现基线（`)([0-9]+\.[0-9]+\.[0-9]+)(`，审查起点)",
        r"\g<1>{version}\g<3>",
    ),
)
