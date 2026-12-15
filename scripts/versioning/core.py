#!/usr/bin/env python3
"""Version reading, surface planning and the check/sync/bump operations."""

from __future__ import annotations

import re
import sys
from pathlib import Path

from versioning.surfaces import SEMVER, SURFACES, VERSION_FILE, Surface


def repo_root() -> Path:
    # This module lives at scripts/versioning/core.py; two levels up is the repo root.
    return Path(__file__).resolve().parents[2]


def read_version(root: Path) -> str:
    path = root / VERSION_FILE
    if not path.is_file():
        raise ValueError(f"{VERSION_FILE} is missing at {root}")
    data = path.read_bytes()
    if data.startswith(b"\xef\xbb\xbf"):
        raise ValueError(f"{VERSION_FILE} must not contain a UTF-8 BOM")
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise ValueError(f"{VERSION_FILE} is not valid UTF-8: {exc}") from exc
    if not text.endswith("\n") or text.count("\n") != 1 or "\r" in text:
        raise ValueError(f"{VERSION_FILE} must be one LF-terminated line")
    value = text[:-1]
    if value != value.strip():
        raise ValueError(f"{VERSION_FILE} must not contain surrounding whitespace")
    if not SEMVER.fullmatch(value):
        raise ValueError(
            f"{VERSION_FILE} must be stable SemVer MAJOR.MINOR.PATCH, got {value!r}"
        )
    return value


def read_text(root: Path, relative: str) -> str:
    try:
        return (root / relative).read_bytes().decode("utf-8")
    except FileNotFoundError as exc:
        raise ValueError(f"{relative} is missing") from exc
    except UnicodeDecodeError as exc:
        raise ValueError(f"{relative} is not valid UTF-8: {exc}") from exc


def plan(root: Path, version: str) -> tuple[dict[str, str], list[str]]:
    errors: list[str] = []
    updates: dict[str, str] = {}
    surfaces_by_path: dict[str, list[Surface]] = {}

    for surface in SURFACES:
        surfaces_by_path.setdefault(surface.path, []).append(surface)

    for relative, surfaces in surfaces_by_path.items():
        try:
            text = read_text(root, relative)
        except ValueError as exc:
            errors.append(str(exc))
            continue

        for surface in surfaces:
            replacement = surface.replacement.replace("{version}", version)
            updated, count = re.subn(surface.pattern, replacement, text)
            if count != surface.expected:
                errors.append(
                    f"{relative}: {surface.label} expected {surface.expected} "
                    f"reference(s), found {count}"
                )
            text = updated

        updates[relative] = text

    return updates, errors


def check(root: Path) -> int:
    version = read_version(root)
    updates, errors = plan(root, version)
    stale = [
        relative
        for relative, text in updates.items()
        if text != read_text(root, relative)
    ]

    if errors or stale:
        print(f"FAIL: version surfaces do not match VERSION {version}", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        for relative in stale:
            print(f"  - {relative}: stale version reference", file=sys.stderr)
        print("Run: python scripts/version.py sync", file=sys.stderr)
        return 1

    print(f"OK: VERSION {version}; {len(SURFACES)} managed version references are in sync")
    return 0


def sync(root: Path) -> int:
    version = read_version(root)
    updates, errors = plan(root, version)
    if errors:
        print("FAIL: refusing to sync; managed surfaces are incomplete", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        return 1

    changed = 0
    for relative, text in updates.items():
        current = read_text(root, relative)
        if text != current:
            (root / relative).write_bytes(text.encode("utf-8"))
            print(f"updated: {relative}")
            changed += 1

    if changed == 0:
        print(f"OK: VERSION {version}; all managed version references already in sync")
    else:
        print(f"OK: VERSION {version}; updated {changed} file(s)")
    return 0


def bump(root: Path, part: str) -> int:
    old = read_version(root)
    major, minor, patch = (int(value) for value in old.split("."))
    if part == "major":
        new = f"{major + 1}.0.0"
    elif part == "minor":
        new = f"{major}.{minor + 1}.0"
    else:
        new = f"{major}.{minor}.{patch + 1}"

    updates, errors = plan(root, new)
    if errors:
        print("FAIL: refusing to bump; managed surfaces are incomplete", file=sys.stderr)
        for error in errors:
            print(f"  - {error}", file=sys.stderr)
        return 1

    (root / VERSION_FILE).write_bytes((new + "\n").encode("utf-8"))
    for relative, text in updates.items():
        current = read_text(root, relative)
        if text != current:
            (root / relative).write_bytes(text.encode("utf-8"))
            print(f"updated: {relative}")

    print(f"OK: bumped {old} -> {new}; run checks and tag v{new} only when ready")
    return 0
