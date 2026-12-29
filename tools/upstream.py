#!/usr/bin/env python3
"""Reports the shadcn/ui components whose upstream source changed since they were ported.

DESIGN.md: a component draws with the class strings of its shadcn source, so "a shadcn update is a diff of strings".
`tools/upstream.json` records, for every ported `new-york-v4/ui/<name>.tsx`, the shadcn commit it was ported from.
This compares each file at that commit with the same file upstream now and prints the strings (class strings, and
the other literals: variant names, `data-slot`s) that changed, as Markdown. Comparing upstream with upstream leaves
the port's intentional adaptations (listed in each module doc) out of it: only what shadcn changed shows.

The record has a source per upstream directory: `new-york-v4`, and `bases/radix`, where shadcn adds the components
that new-york-v4 does not get. A component of `bases` has its look in a style's stylesheet (`.cn-trace { @apply … }`),
so its source also names that `style`, and the component's rules in it are compared like its own strings.

It also reports new upstream components of either source, removed ones, and a mismatch between the record and the
module docs of `src/` (each module doc names its shadcn file: "after shadcn/ui's `button.tsx`").

    python3 -I tools/upstream.py                    # report; exit 1 when something changed, 2 on an error
    python3 -I tools/upstream.py --ref <sha>        # against another upstream commit than main's
    python3 -I tools/upstream.py --accept button    # after porting button.tsx's change: record main's commit
    python3 -I tools/upstream.py --accept-all       # ... for every component

It reads GitHub's API (and GITHUB_TOKEN or GH_TOKEN when set, for its rate limit) and raw.githubusercontent.com.
"""

import argparse
import difflib
import json
import os
import re
import sys
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
RECORD = os.path.join(HERE, "upstream.json")
SRC = os.path.join(ROOT, "src")


def get(url, accept="application/vnd.github+json"):
    headers = {"Accept": accept, "User-Agent": "nsh-shadcn-upstream-check"}
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token and url.startswith("https://api.github.com/"):
        headers["Authorization"] = f"Bearer {token}"
    with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=60) as res:
        return res.read().decode()


def commit(repo, ref):
    return get(f"https://api.github.com/repos/{repo}/commits/{ref}", "application/vnd.github.sha").strip()


class Upstream:
    def __init__(self, repo, path, style=None):
        self.repo, self.path, self.style = repo, path, style
        self._listings, self._files, self._styles = {}, {}, {}

    def listing(self, sha):
        if sha not in self._listings:
            items = json.loads(get(f"https://api.github.com/repos/{self.repo}/contents/{self.path}?ref={sha}"))
            self._listings[sha] = {
                i["name"][: -len(".tsx")]: i["sha"] for i in items if i["type"] == "file" and i["name"].endswith(".tsx")
            }
        return self._listings[sha]

    def source(self, sha, name):
        key = (sha, name)
        if key not in self._files:
            self._files[key] = get(f"https://raw.githubusercontent.com/{self.repo}/{sha}/{self.path}/{name}.tsx")
        return self._files[key]

    def style_rules(self, sha, name):
        if not self.style:
            return []
        if sha not in self._styles:
            css = get(f"https://raw.githubusercontent.com/{self.repo}/{sha}/{self.style}")
            self._styles[sha] = rules_by_component(css, self.listing(sha))
        return self._styles[sha].get(name, [])

    def compared(self, sha, name):
        return strings(self.source(sha, name)) + self.style_rules(sha, name)


STYLE_RULE = re.compile(r"\.cn-([a-z0-9-]+)[^{};]*\{([^{}]*)\}")


def rules_by_component(css, names):
    found = {}
    for part, body in STYLE_RULE.findall(css):
        owners = [n for n in names if part == n or part.startswith(n + "-")]
        if owners:
            classes = " ".join(body.replace("@apply", " ").replace(";", " ").split())
            found.setdefault(max(owners, key=len), []).append(f"cn-{part}: {classes}")
    return found


LITERAL = re.compile(r'"(?:[^"\\\n]|\\.)*"|\'(?:[^\'\\\n]|\\.)*\'|`(?:[^`\\]|\\.)*`')


def strings(source):
    out = []
    for line in source.splitlines():
        code = line.strip()
        if code.startswith(("import ", "//", "*", "/*")) or re.match(r"^}?\s*from\s", code) or code == '"use client"':
            continue
        for m in LITERAL.finditer(line):
            text = " ".join(m.group(0)[1:-1].split())
            if text:
                out.append(text)
    return out


def diff_strings(old, new):
    lines = []
    matcher = difflib.SequenceMatcher(a=old, b=new, autojunk=False)
    for op, a1, a2, b1, b2 in matcher.get_opcodes():
        if op == "equal":
            continue
        olds, news = old[a1:a2], new[b1:b2]
        while olds and news:
            o, n = olds.pop(0), news.pop(0)
            ot, nt = o.split(), n.split()
            if set(ot) & set(nt):
                gone = [t for t in ot if t not in nt]
                came = [t for t in nt if t not in ot]
                change = " ".join([f"-`{t}`" for t in gone] + [f"+`{t}`" for t in came]) or "(order)"
                lines.append(f"  - `{short(o)}`: {change}")
            else:
                lines.append(f"  - removed `{short(o)}`")
                lines.append(f"  - added `{short(n)}`")
        lines += [f"  - removed `{short(o)}`" for o in olds]
        lines += [f"  - added `{short(n)}`" for n in news]
    return lines


def short(text, limit=160):
    text = text.replace("`", "'")
    return text if len(text) <= limit else text[: limit - 1] + "…"


def ported_names():
    found = {}
    for dirpath, _, files in os.walk(SRC):
        for f in sorted(files):
            if not f.endswith(".rs"):
                continue
            path = os.path.join(dirpath, f)
            doc = []
            with open(path, encoding="utf-8") as fh:
                for line in fh:
                    if not line.startswith("//!"):
                        break
                    if not line[3:].strip() and doc:
                        break
                    doc.append(line[3:])
            for name in re.findall(r"`([a-z0-9-]+)\.tsx`", " ".join(doc)):
                found.setdefault(name, []).append(os.path.relpath(path, ROOT))
    return found


def load_record():
    with open(RECORD, encoding="utf-8") as fh:
        return json.load(fh)


def save_record(record):
    with open(RECORD, "w", encoding="utf-8") as fh:
        json.dump(record, fh, indent=2)
        fh.write("\n")


def accept(record, head, names):
    known = {name: source for source in record["sources"] for name in source["components"]}
    unknown = [n for n in names if n not in known]
    if unknown:
        sys.exit(f"not in tools/upstream.json: {', '.join(unknown)}")
    for name in names:
        known[name]["components"][name] = head
    save_record(record)
    print(f"recorded {head[:12]} for {', '.join(names)}")


def changed_components(comps, upstream, head):
    now = upstream.listing(head)
    sections = []
    for name in sorted(comps):
        base = comps[name]
        if name not in now:
            sections.append(f"### `{name}.tsx`: removed upstream\n")
            continue
        same_file = upstream.listing(base).get(name) == now[name]
        if same_file and upstream.style_rules(base, name) == upstream.style_rules(head, name):
            continue
        lines = diff_strings(upstream.compared(base, name), upstream.compared(head, name))
        link = f"https://github.com/{upstream.repo}/compare/{base[:12]}...{head[:12]}"
        history = f"https://github.com/{upstream.repo}/commits/{head[:12]}/{upstream.path}/{name}.tsx"
        body = "\n".join(lines) if lines else "  - no string changed (structure, props or types did): see the history"
        what = f"{len(lines)} string change{'s' * (len(lines) != 1)}" if lines else "changed, no string"
        sections.append(
            f"### `{name}.tsx` ({what})\n\n"
            f"Ported from `{base[:12]}`; [history]({history}), [compare]({link}).\n\n{body}\n"
        )
    return sections


def new_components(record, upstreams, head):
    known = {n for source in record["sources"] for n in [*source["components"], *source.get("not_ported", {})]}
    lines = []
    for upstream in upstreams:
        for name in sorted(set(upstream.listing(head)) - known):
            lines.append(f"- `{name}.tsx` (`{upstream.path}`)")
            known.add(name)
    return ["### New upstream components\n\n" + "\n".join(lines) + "\n"] if lines else []


def disagreements(record):
    recorded = {n for source in record["sources"] for n in source["components"]}
    not_ported = {n for source in record["sources"] for n in source.get("not_ported", {})}
    ported = ported_names()
    problems = [
        f"- `{name}.tsx` is in tools/upstream.json but no module doc in src/ names it"
        for name in sorted(recorded - set(ported))
    ] + [
        f"- {', '.join(ported[name])} names `{name}.tsx`, which tools/upstream.json does not record"
        for name in sorted(set(ported) - recorded - not_ported)
    ]
    return ["### Record and src/ disagree\n\n" + "\n".join(problems) + "\n"] if problems else []


def report(record, upstreams, head):
    sections = []
    for source, upstream in zip(record["sources"], upstreams):
        sections += changed_components(source["components"], upstream, head)
    sections += new_components(record, upstreams, head)
    sections += disagreements(record)

    repo = record["repo"]
    paths = ", ".join(f"`{upstream.path}`" for upstream in upstreams)
    print("# shadcn/ui upstream drift\n")
    print(f"Upstream: `{repo}` {paths} at [`{head[:12]}`](https://github.com/{repo}/commit/{head}).\n")
    if not sections:
        count = sum(len(source["components"]) for source in record["sources"])
        print(f"No drift: the {count} ported components' sources are as they were ported.")
        return 0
    print(f"{len(sections)} finding(s). Port each change (DESIGN.md), then record it: "
          "`python3 -I tools/upstream.py --accept <name>`.\n")
    print("\n".join(sections))
    return 1


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--ref", default="main", help="the upstream commit or branch to compare with (main)")
    parser.add_argument("--accept", nargs="+", metavar="NAME", help="record --ref's commit for these components")
    parser.add_argument("--accept-all", action="store_true", help="record --ref's commit for every component")
    args = parser.parse_args()

    record = load_record()
    upstreams = [Upstream(record["repo"], source["path"], source.get("style")) for source in record["sources"]]
    try:
        head = commit(record["repo"], args.ref)
        if args.accept or args.accept_all:
            every = sorted(name for source in record["sources"] for name in source["components"])
            accept(record, head, every if args.accept_all else args.accept)
            return 0
        return report(record, upstreams, head)
    except urllib.error.URLError as e:
        print(f"error: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
