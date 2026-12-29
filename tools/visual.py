#!/usr/bin/env python3
"""Compares the screenshots of a run of the gallery's tests with a baseline's
and writes a picture of every difference: the baseline, the new screenshot and
the pixels that differ, in red, side by side. It fails when a page differs
that nothing says should.

    uv run --with pillow python tools/visual.py BASELINE CURRENT \\
        --platform macos --out visual [--expected FILE] [--report-only]

BASELINE and CURRENT are directories of <page>-{light,dark}.png from the same
kind of machine. FILE lists the screenshots a change means to update, one path
per line: those are reported, never failed. The summary is Markdown, on
standard output and in $GITHUB_STEP_SUMMARY when it is set.
"""

import argparse
import os
import sys
from pathlib import Path

from PIL import Image, ImageChops

CHANNEL_TOLERANCE = 8
PIXEL_TOLERANCE = 60
MOVING = {
    "macos": {"spinner", "skeleton", "trace", "badge"},
    "linux": {"spinner", "skeleton", "trace", "badge", "empty"},
    "windows": {"spinner", "skeleton", "trace", "badge"},
}
FAILS = "changed"


def difference_mask(before, after):
    red, green, blue = ImageChops.difference(before, after).split()
    strongest = ImageChops.lighter(ImageChops.lighter(red, green), blue)
    return strongest.point(lambda value: 255 if value > CHANNEL_TOLERANCE else 0)


def side_by_side(before, after, mask):
    gap = 16
    height = max(before.height, after.height)
    sheet = Image.new("RGB", (before.width + after.width + mask.width + 2 * gap, height), "white")
    sheet.paste(before, (0, 0))
    sheet.paste(after, (before.width + gap, 0))
    faded = Image.blend(after, Image.new("RGB", after.size, "white"), 0.75)
    faded.paste((255, 0, 0), (0, 0), mask.crop((0, 0, *after.size)))
    sheet.paste(faded, (before.width + after.width + 2 * gap, 0))
    return sheet


def on_canvas(image, size):
    canvas = Image.new("RGB", size, "magenta")
    canvas.paste(image, (0, 0))
    return canvas


def compare_page(before_path, after_path):
    before = Image.open(before_path).convert("RGB")
    after = Image.open(after_path).convert("RGB")
    size = (max(before.width, after.width), max(before.height, after.height))
    before, after = on_canvas(before, size), on_canvas(after, size)
    mask = difference_mask(before, after)
    return mask.histogram()[255], lambda: side_by_side(before, after, mask)


def verdict(name, pixels, platform, expected):
    if pixels <= PIXEL_TOLERANCE:
        return None
    if name.rsplit("-", 1)[0] in MOVING.get(platform, set()):
        return "moves, not checked"
    return "expected" if name in expected else FAILS


def compare(baseline, current, platform, expected, out):
    before = {path.stem: path for path in Path(baseline).glob("*.png")}
    after = {path.stem: path for path in Path(current).glob("*.png")}
    rows = []
    for name in sorted(before.keys() | after.keys()):
        if name not in before:
            rows.append((name, None, "new"))
        elif name not in after:
            rows.append((name, None, "expected" if name in expected else "missing"))
        else:
            pixels, picture = compare_page(before[name], after[name])
            found = verdict(name, pixels, platform, expected)
            if found:
                rows.append((name, pixels, found))
                out.mkdir(parents=True, exist_ok=True)
                picture().save(out / f"{name}.png")
    return rows, len(before.keys() & after.keys())


def summary(platform, rows, compared):
    lines = [f"### Screenshots on {platform}", "", f"{compared} compared with the baseline, {len(rows)} to look at.", ""]
    if rows:
        lines += ["| Page | Pixels | |", "|---|---:|---|"]
        lines += [f"| {name} | {'' if pixels is None else pixels} | {found} |" for name, pixels, found in rows]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("baseline")
    parser.add_argument("current")
    parser.add_argument("--platform", required=True, choices=sorted(MOVING))
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--expected", type=Path)
    parser.add_argument("--report-only", action="store_true")
    args = parser.parse_args()
    expected = {Path(line).stem for line in args.expected.read_text().split()} if args.expected else set()
    rows, compared = compare(args.baseline, args.current, args.platform, expected, args.out)
    if not compared:
        sys.exit(f"no screenshot of {args.current} is in {args.baseline}")
    report = summary(args.platform, rows, compared)
    print(report)
    if step := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(step, "a", encoding="utf-8") as file:
            file.write(report + "\n")
    bad = [name for name, _, found in rows if found in (FAILS, "missing")]
    if bad:
        level = "warning" if args.report_only else "error"
        print(f"::{level}::Screenshots differ on {args.platform}: {', '.join(bad)}")
    return 1 if bad and not args.report_only else 0


if __name__ == "__main__":
    sys.exit(main())
