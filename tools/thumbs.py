#!/usr/bin/env python3
"""Writes site/thumbs/<id>-<light|dark>.webp: the docs site's component cards,
made from the gallery's screenshots (screenshots/<id>-<scheme>.png). Each is the
page's content below its header, cropped to what it draws and centered on the
page's background, so a small component and a large one both fill their card.

Needs Pillow: `uv run --no-project --with pillow python3 tools/thumbs.py`
(tools/site.sh runs it so).
"""

import os

from PIL import Image, ImageChops

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))
SHOTS = os.path.join(ROOT, "screenshots")
OUT = os.path.join(ROOT, "site", "thumbs")

# A screenshot is the 880 x 640 window at device scale 2: its title bar and
# the page's header (title, theme switch) end at about y = 170; the window's
# border and rounded corners take the outer pixels.
CONTENT = (12, 172, 1748, 1268)
SIZE = (800, 500)  # the card's image, at device scale 2 for a 400 x 250 card
PAD = 56
THRESHOLD = 10


def thumb(path):
    shot = Image.open(path).convert("RGB")
    content = shot.crop(CONTENT)
    background = content.getpixel((content.width - 4, content.height - 4))
    diff = ImageChops.difference(content, Image.new("RGB", content.size, background))
    mask = diff.convert("L").point(lambda v: 255 if v > THRESHOLD else 0)
    box = mask.getbbox() or (0, 0, content.width, content.height)
    drawn = content.crop(box)
    room = (SIZE[0] - 2 * PAD, SIZE[1] - 2 * PAD)
    scale = min(room[0] / drawn.width, room[1] / drawn.height, 1.0)
    if scale < 1.0:
        drawn = drawn.resize(
            (max(1, round(drawn.width * scale)), max(1, round(drawn.height * scale))),
            Image.LANCZOS,
        )
    card = Image.new("RGB", SIZE, background)
    card.paste(drawn, ((SIZE[0] - drawn.width) // 2, (SIZE[1] - drawn.height) // 2))
    return card


def main():
    os.makedirs(OUT, exist_ok=True)
    count = 0
    for name in sorted(os.listdir(SHOTS)):
        if not name.endswith(".png"):
            continue
        thumb(os.path.join(SHOTS, name)).save(
            os.path.join(OUT, name[:-4] + ".webp"), "WEBP", quality=82, method=6
        )
        count += 1
    print(f"{OUT}: {count} thumbnails")


if __name__ == "__main__":
    main()
