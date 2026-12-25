#!/usr/bin/env python3
"""Writes site/og.png: the 1200 x 630 image a link to the docs site shows on
social sites and chats (Open Graph, Twitter cards). The name and the line on the
left, a column of component cards (site/thumbs/, tools/thumbs.py) on the right.

Needs Pillow: `uv run --no-project --with pillow python3 tools/og.py`
(tools/site.sh runs it so, after tools/thumbs.py).
"""

import os

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))
SITE = os.path.join(ROOT, "site")
SIZE = (1200, 630)
CARDS = ["dialog", "calendar", "card", "dropdown-menu", "chart", "field"]
FONTS = ["/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/HelveticaNeue.ttc"]
MONO = ["/System/Library/Fonts/SFNSMono.ttf", "/System/Library/Fonts/Menlo.ttc"]


def font(paths, size, style=None):
    for path in paths:
        if os.path.exists(path):
            f = ImageFont.truetype(path, size)
            if style:
                try:
                    f.set_variation_by_name(style)
                except (OSError, ValueError):
                    pass
            return f
    return ImageFont.load_default(size)


def main():
    img = Image.new("RGB", SIZE, "#ffffff")
    draw = ImageDraw.Draw(img)
    col_w, gap = 260, 20
    x0 = 700
    for i, cid in enumerate(CARDS):
        path = os.path.join(SITE, "thumbs", f"{cid}-light.webp")
        if not os.path.exists(path):
            continue
        card = Image.open(path).convert("RGB")
        card = card.resize((col_w, round(card.height * col_w / card.width)), Image.LANCZOS)
        col, row = i % 2, i // 2
        x = x0 + col * (col_w + gap)
        y = -50 + row * (card.height + gap) + (80 if col else 0)
        draw.rounded_rectangle((x - 1, y - 1, x + card.width, y + card.height), 14, outline="#e5e5e5", width=2)
        mask = Image.new("L", card.size, 0)
        ImageDraw.Draw(mask).rounded_rectangle((0, 0, card.width - 1, card.height - 1), 13, fill=255)
        img.paste(card, (x, y), mask)

    left = 72
    draw.rounded_rectangle((left, 84, left + 56, 140), 14, outline="#171717", width=5)
    draw.line([(left + 17, 101), (left + 27, 112), (left + 17, 123)], fill="#171717", width=5, joint="curve")
    draw.line([(left + 32, 123), (left + 42, 123)], fill="#171717", width=5)
    draw.text((left + 76, 112), "nsh-shadcn", font=font(FONTS, 36, "Semibold"), fill="#0a0a0a", anchor="lm")
    title = font(FONTS, 66, "Bold")
    draw.text((left, 210), "shadcn/ui,", font=title, fill="#0a0a0a")
    draw.text((left, 286), "drawn natively.", font=title, fill="#0a0a0a")
    body = font(FONTS, 25, "Regular")
    draw.text((left, 392), "Every shadcn/ui component, in Rust,", font=body, fill="#737373")
    draw.text((left, 428), "on native views: desktop, mobile, web.", font=body, fill="#737373")
    mono = font(MONO, 24)
    draw.rounded_rectangle((left, 500, left + 330, 556), 10, fill="#f5f5f5", outline="#e5e5e5", width=2)
    draw.text((left + 22, 528), "cargo add nsh-shadcn", font=mono, fill="#171717", anchor="lm")
    img.save(os.path.join(SITE, "og.png"), optimize=True)
    print(os.path.join(SITE, "og.png"))


if __name__ == "__main__":
    main()
