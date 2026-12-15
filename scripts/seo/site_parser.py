#!/usr/bin/env python3
"""HTML parser for the showcase SEO/GEO audit."""

from __future__ import annotations

from html.parser import HTMLParser
from pathlib import Path
from typing import Optional

from seo.site_models import SKIP_TAGS, PAGES, Document, Page


class _Parser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.doc = Document(page=PAGES[0], raw="")
        self._stack: list[str] = []
        self._heading: Optional[tuple[int, list[str]]] = None
        self._script: Optional[list[str]] = None
        self._script_json = False
        self._title: Optional[list[str]] = None
        self._skip_text = 0

    def handle_starttag(self, tag: str, attrs: list[tuple[str, Optional[str]]]) -> None:
        values = {key: value for key, value in attrs}
        if tag == "html":
            self.doc.html_attrs = values
        elif tag == "meta":
            self.doc.metas.append(values)
        elif tag == "link":
            self.doc.links.append(values)
        elif tag == "a":
            self.doc.anchors.append(values)
            if (values.get("href") or "") in ("#main", "#content") and "skip" in (values.get("class") or ""):
                self.doc.has_skip_link = True
        elif tag == "img":
            self.doc.images.append(values)
        elif tag in ("main", "header", "nav", "footer"):
            self.doc.landmarks.add(tag)
        elif tag == "title":
            self._title = []
        elif tag == "script":
            self._script_json = (values.get("type") or "").lower() == "application/ld+json"
            self._script = [] if self._script_json else None
            self._skip_text += 1
        elif tag in SKIP_TAGS:
            self._skip_text += 1
        elif len(tag) == 2 and tag[0] == "h" and tag[1].isdigit():
            self._heading = (int(tag[1]), [])

    def handle_endtag(self, tag: str) -> None:
        if tag == "title" and self._title is not None:
            self.doc.title = " ".join("".join(self._title).split())
            self._title = None
        elif tag == "script":
            if self._script is not None:
                self.doc.json_ld.append("".join(self._script))
                self._script = None
                self._script_json = False
            self._skip_text = max(0, self._skip_text - 1)
        elif tag in SKIP_TAGS:
            self._skip_text = max(0, self._skip_text - 1)
        elif tag in ("h1", "h2", "h3", "h4", "h5", "h6") and self._heading is not None:
            level, parts = self._heading
            self.doc.headings.append((level, " ".join("".join(parts).split())))
            self._heading = None

    def handle_data(self, data: str) -> None:
        if self._title is not None:
            self._title.append(data)
        if self._script is not None:
            self._script.append(data)
        if self._skip_text:
            return
        if self._heading is not None:
            self._heading[1].append(data)


def load(path: Path, page: Page) -> Document:
    parser = _Parser()
    parser.doc = Document(page=page, raw=path.read_text(encoding="utf-8"))
    parser.feed(parser.doc.raw)
    parser.close()
    return parser.doc
