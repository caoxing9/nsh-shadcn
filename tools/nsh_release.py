#!/usr/bin/env python3
"""Tells whether a stable NSH release is newer than the one Cargo.toml depends on.

The newest stable release is the newest of longbridge/nsh's GitHub releases tagged `vX.Y.Z` (drafts, pre-releases
and the `nightly` release left out) and crates.io's `max_stable_version` of `nsh-core`. Prints a JSON object
(`current`, `latest`, `release`, `crate`) and exits 1 when `latest` is newer than `current`, 0 when not, 2 on an error.

    python3 -I tools/nsh_release.py

It reads GitHub's API (and GITHUB_TOKEN or GH_TOKEN when set, for its rate limit) and crates.io's.
"""

import json
import os
import re
import sys
import urllib.error
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REPO = "longbridge/nsh"
CRATE = "nsh-core"
STABLE = re.compile(r"^v?(\d+)\.(\d+)\.(\d+)$")


def get_json(url):
    headers = {"Accept": "application/vnd.github+json", "User-Agent": "nsh-shadcn-release-watch"}
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token and url.startswith("https://api.github.com/"):
        headers["Authorization"] = f"Bearer {token}"
    with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=60) as res:
        return json.load(res)


def version(text):
    m = STABLE.match(text.strip())
    return tuple(int(x) for x in m.groups()) if m else None


def current():
    """The version of `nsh-core` in Cargo.toml (`nsh-core = "0.9.0"` or `nsh-core = { version = "0.9.0", … }`)."""
    with open(os.path.join(ROOT, "Cargo.toml"), encoding="utf-8") as fh:
        text = fh.read()
    m = re.search(rf'^{CRATE}\s*=\s*(?:"([^"]+)"|\{{[^}}]*version\s*=\s*"([^"]+)")', text, re.M)
    if not m:
        raise SystemExit(f"no {CRATE} dependency in Cargo.toml")
    return (m.group(1) or m.group(2)).lstrip("=^~ ")


def main():
    try:
        releases = get_json(f"https://api.github.com/repos/{REPO}/releases?per_page=30")
        crate = get_json(f"https://crates.io/api/v1/crates/{CRATE}")["crate"]
    except urllib.error.URLError as e:
        print(f"error: {e}", file=sys.stderr)
        return 2
    candidates = [
        (version(r["tag_name"]), r["html_url"])
        for r in releases
        if not r["draft"] and not r["prerelease"] and version(r["tag_name"])
    ]
    if crate.get("max_stable_version") and version(crate["max_stable_version"]):
        v = crate["max_stable_version"]
        candidates.append((version(v), f"https://github.com/{REPO}/releases/tag/v{v}"))
    have = current()
    latest, url = max(candidates, key=lambda c: c[0], default=(version(have), None))
    text = ".".join(map(str, latest))
    newer = latest > version(have)
    print(json.dumps({
        "current": have,
        "latest": text,
        "newer": newer,
        "release": url,
        "crate": f"https://crates.io/crates/{CRATE}/{text}",
    }))
    return 1 if newer else 0


if __name__ == "__main__":
    sys.exit(main())
