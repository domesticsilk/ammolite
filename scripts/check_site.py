#!/usr/bin/env python3
"""Validate the static Ammolite site before GitHub Pages deploys it."""

import os
import re
import struct
import sys
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
HTML = SITE / "index.html"
CSS = SITE / "styles.css"

RELEASE_BASE = "https://github.com/domesticsilk/ammolite/releases/latest/download/"
DOWNLOADS = [
    RELEASE_BASE + "ammolite-linux-x86_64",
    RELEASE_BASE + "ammolite-windows-x86_64.exe",
]
SCREENSHOTS = [
    "dark-running.png",
    "focus-light.png",
    "main-light.png",
    "main-wide.png",
    "mini-dark.png",
    "stats-charts.png",
    "stats-light.png",
    "task-details.png",
    "theme-picker.png",
]
REQUIRED_CSS = [
    "--bg:",
    "--surface:",
    "--ink:",
    "--ink-muted:",
    "--line:",
    "--accent:",
    "--on-accent:",
    "prefers-reduced-motion",
    "cursor: pointer",
    "aspect-ratio: 430 / 760",
]
VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}

failures = []


def fail(message):
    failures.append(message)


class Collector(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.tags = []
        self.ids = set()
        self.text = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        self.tags.append((tag, attrs))
        if attrs.get("id"):
            self.ids.add(attrs["id"])

    handle_startendtag = handle_starttag

    def handle_data(self, data):
        self.text.append(data)


def png_size(path):
    with open(path, "rb") as fh:
        head = fh.read(24)
    if head[:8] != b"\x89PNG\r\n\x1a\n":
        return None
    return struct.unpack(">II", head[16:24])


def local_path(url):
    return (SITE / url).resolve()


def check_asset(url, label):
    if url.startswith(("http://", "https://", "//", "mailto:", "data:")):
        return None
    path = url.split("#")[0].split("?")[0]
    if not path:
        return None
    target = local_path(path)
    if not target.is_file():
        fail(f"{label}: missing file {path}")
        return None
    return target


def main():
    if not HTML.is_file() or not CSS.is_file():
        print("FAIL: site/index.html or site/styles.css is missing")
        return 1

    html = HTML.read_text(encoding="utf-8")
    css = CSS.read_text(encoding="utf-8")
    parser = Collector()
    parser.feed(html)
    tags = parser.tags
    by_tag = {}
    for tag, attrs in tags:
        by_tag.setdefault(tag, []).append(attrs)

    # Document basics.
    if 'lang="en"' not in html:
        fail("html lang is not en")
    titles = re.findall(r"<title>(.*?)</title>", html, re.S)
    if len(titles) != 1 or not titles[0].strip():
        fail("expected exactly one non-empty <title>")
    if len(by_tag.get("h1", [])) != 1:
        fail("expected exactly one h1")
    description = [a for a in by_tag.get("meta", []) if a.get("name") == "description"]
    if not description or not description[0].get("content", "").strip():
        fail("missing meta description")
    viewport = [a for a in by_tag.get("meta", []) if a.get("name") == "viewport"]
    if not viewport:
        fail("missing meta viewport")
    canonical = [a for a in by_tag.get("link", []) if a.get("rel") == "canonical"]
    if not canonical or not canonical[0].get("href", "").startswith("https://"):
        fail("missing HTTPS canonical link")

    # Landmarks and skip link.
    for landmark in ("header", "nav", "main", "footer"):
        if landmark not in by_tag:
            fail(f"missing <{landmark}> landmark")
    main_ids = [a.get("id") for a in by_tag.get("main", [])]
    skip = [a for a in by_tag.get("a", []) if a.get("class") == "skip-link"]
    if not skip or skip[0].get("href") != "#main":
        fail("missing skip link to #main")
    if "main" not in main_ids:
        fail("main element needs id=main")

    # Local links and anchors.
    for a in by_tag.get("a", []):
        href = a.get("href", "")
        if not href:
            fail("anchor without href")
            continue
        if href.startswith("#"):
            if href[1:] not in parser.ids:
                fail(f"anchor {href} has no target id")
        elif href.startswith(("http://", "https://", "mailto:")):
            if href.startswith("http://"):
                fail(f"external link is not HTTPS: {href}")
        else:
            check_asset(href, "link")

    # Assets and images.
    for tag in ("link", "source", "script"):
        for a in by_tag.get(tag, []):
            url = a.get("href") or a.get("src") or ""
            if tag == "script":
                fail("page must not contain scripts")
            if url.startswith(("http://", "//")):
                fail(f"{tag} points at an insecure or external URL: {url}")
            if url and not url.startswith("https://"):
                check_asset(url, tag)
    for a in by_tag.get("link", []):
        if a.get("rel") == "stylesheet":
            check_asset(a.get("href", ""), "stylesheet")
        if a.get("href", "").startswith("http") and a.get("rel") != "canonical":
            fail(f"external link element: {a.get('href')}")

    images = by_tag.get("img", [])
    if not images:
        fail("no images on the page")
    for img in images:
        src = img.get("src", "")
        alt = img.get("alt")
        width, height = img.get("width"), img.get("height")
        if alt is None:
            fail(f"image without alt attribute: {src}")
        if not (width and height):
            fail(f"image without width/height: {src}")
            continue
        target = check_asset(src, "img")
        if target:
            size = png_size(target)
            if size != (int(width), int(height)):
                fail(f"image dimensions mismatch for {src}: html {width}x{height}, file {size}")
        hero = src.endswith("main-wide.png")
        screenshot = "/screenshots/" in src
        if hero:
            if img.get("fetchpriority") != "high" or img.get("loading") == "lazy":
                fail("hero image must be eager with fetchpriority=high")
        elif screenshot and img.get("loading") != "lazy":
            fail(f"screenshot must use loading=lazy: {src}")
    for source in by_tag.get("source", []):
        srcset = source.get("srcset", "")
        for candidate in srcset.split(","):
            url = candidate.strip().split(" ")[0]
            if url:
                check_asset(url, "source")
        if source.get("width") and source.get("height"):
            target = local_path(srcset.split(",")[0].strip().split(" ")[0])
            if target.is_file() and png_size(target) != (int(source["width"]), int(source["height"])):
                fail(f"source dimensions mismatch for {srcset}")

    # Required content.
    for url in DOWNLOADS:
        if url not in html:
            fail(f"missing release download URL {url}")
    for name in SCREENSHOTS:
        if f"assets/screenshots/{name}" not in html:
            fail(f"screenshot not used: {name}")
    for section in ("timer", "tasks", "stats", "details", "download"):
        if section not in parser.ids:
            fail(f"missing section id #{section}")

    # Copy and colour rules.
    if "\u2014" in html or "\u2014" in css:
        fail("em dash (U+2014) found")
    lowered = css.lower()
    for pattern, label in (
        (r"#(?:fff|ffffff)\b", "pure white"),
        (r"#(?:000|000000)\b", "pure black"),
        (r"rgb\(\s*255\s*,\s*255\s*,\s*255\s*\)", "pure white"),
        (r"rgb\(\s*0\s*,\s*0\s*,\s*0\s*\)", "pure black"),
    ):
        if re.search(pattern, lowered):
            fail(f"{label} colour in CSS")
    if "@import" in css:
        fail("CSS must not use @import")
    if "url(http" in lowered:
        fail("CSS must not load external resources")
    for token in REQUIRED_CSS:
        if token not in css:
            fail(f"CSS missing required token or block: {token}")
    if "transition" in lowered and "prefers-reduced-motion" not in lowered:
        fail("transitions present without a reduced-motion block")

    if failures:
        print(f"FAIL: {len(failures)} problem(s)")
        for message in failures:
            print(f"  - {message}")
        return 1
    print("PASS: site checks are clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
