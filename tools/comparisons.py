#!/usr/bin/env python3
"""Writes site/compare/<id>-<browser|native>-<light|dark>.webp: the pictures of
the docs site's Compare page. "browser" is shadcn/ui's markup and classes in a
browser (reference/<id>-<scheme>.png, tools/reference.py), "native" is the same
page of the gallery in a macOS window (screenshots/<id>-<scheme>.png). A window
has round corners, which are transparent in its screenshot; they are filled with
the page's background.

Needs Pillow: `uv run --no-project --with pillow python3 tools/comparisons.py`
(tools/site.sh runs it so).
"""

import os

from PIL import Image

from screenshot import in_srgb

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))
OUT = os.path.join(ROOT, "site", "compare")
SOURCES = {"browser": "reference", "native": "screenshots"}
SCHEMES = ("light", "dark")
SIZE = (1100, 800)
INSIDE_THE_CORNER = (8, 640)


def compared():
    return sorted(name.removesuffix(".html") for name in os.listdir(os.path.join(HERE, "reference"))
                  if name.endswith(".html"))


def picture(path):
    shot = in_srgb(path)
    page = Image.new("RGBA", shot.size, shot.getpixel(INSIDE_THE_CORNER)[:3] + (255,))
    page.alpha_composite(shot)
    return page.convert("RGB").resize(SIZE, Image.LANCZOS)


def main():
    os.makedirs(OUT, exist_ok=True)
    pages = compared()
    for page in pages:
        for drawn_by, folder in SOURCES.items():
            for scheme in SCHEMES:
                picture(os.path.join(ROOT, folder, f"{page}-{scheme}.png")).save(
                    os.path.join(OUT, f"{page}-{drawn_by}-{scheme}.webp"), "WEBP", quality=80, method=6)
    print(f"{OUT}: {len(pages)} components compared")


if __name__ == "__main__":
    main()
