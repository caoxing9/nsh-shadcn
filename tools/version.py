#!/usr/bin/env python3
"""Keeps the crate's version the same everywhere it is written.

`Cargo.toml` is the source of truth. The places that repeat it are:

- `Cargo.lock`, `examples/gallery/Cargo.lock` and `examples/blocks/Cargo.lock` (the `nsh-shadcn` package),
- `examples/tsx/nsh.lock` (the `nsh-shadcn` package).

    python3 -I tools/version.py            # exits 1 and lists every place that differs
    python3 -I tools/version.py 0.1.3      # sets Cargo.toml and all of those to 0.1.3

The docs site (tools/site.sh) reads Cargo.toml when it is built, and CI's site workflow builds it on every push
to main, so a release needs nothing else beyond this.
"""

import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CARGO_LOCKS = ["Cargo.lock", "examples/gallery/Cargo.lock", "examples/blocks/Cargo.lock"]
NSH_LOCK = "examples/tsx/nsh.lock"

TOML_VERSION = re.compile(r'(?m)^(version\s*=\s*")([^"]+)(")')
LOCK_VERSION = re.compile(r'(\[\[package\]\]\nname = "nsh-shadcn"\nversion = ")([^"]+)(")')
NSH_LOCK_VERSION = re.compile(r'("name": "nsh-shadcn",\n\s*"version": ")([^"]+)(")')
SEMVER = re.compile(r"^\d+\.\d+\.\d+$")


def read(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        return f.read()


def write(path, text):
    with open(os.path.join(ROOT, path), "w", encoding="utf-8") as f:
        f.write(text)


def found():
    """Every place's version: {path: version}."""
    out = {"Cargo.toml": TOML_VERSION.search(read("Cargo.toml")).group(2)}
    for path in CARGO_LOCKS:
        match = LOCK_VERSION.search(read(path))
        out[path] = match.group(2) if match else None
    packages = json.loads(read(NSH_LOCK))["packages"]
    out[NSH_LOCK] = next((p["version"] for p in packages if p["name"] == "nsh-shadcn"), None)
    return out


def check():
    versions = found()
    want = versions["Cargo.toml"]
    bad = {path: v for path, v in versions.items() if v != want}
    for path, v in bad.items():
        print(f"{path}: {v}, Cargo.toml has {want}", file=sys.stderr)
    if bad:
        print(f"Run `python3 tools/version.py {want}` to set them all.", file=sys.stderr)
        return 1
    print(f"nsh-shadcn {want} everywhere ({len(versions)} files)")
    return 0


def bump(version):
    if not SEMVER.match(version):
        print(f"not a X.Y.Z version: {version}", file=sys.stderr)
        return 2
    write("Cargo.toml", TOML_VERSION.sub(rf"\g<1>{version}\g<3>", read("Cargo.toml"), count=1))
    for path, pattern in [(p, LOCK_VERSION) for p in CARGO_LOCKS] + [(NSH_LOCK, NSH_LOCK_VERSION)]:
        text, n = pattern.subn(rf"\g<1>{version}\g<3>", read(path))
        if n != 1:
            print(f"{path}: no nsh-shadcn package", file=sys.stderr)
            return 2
        write(path, text)
    return check()


if __name__ == "__main__":
    sys.exit(bump(sys.argv[1]) if len(sys.argv) > 1 else check())
