#!/usr/bin/env python3
"""Writes src/theme/data.rs: shadcn/ui's theme tokens, as Rust tables.

The base colors are the `cssVarsV4` of shadcn's published registry
(`apps/v4/public/r/colors/<name>.json`, what `shadcn init --base-color
<name>` writes into a project's CSS); the accent themes (Amber, Blue, ...)
are those of `apps/v4/registry/themes.ts`, the theme picker of shadcn's
`create`, which lays one over a base color (`lib/merge-theme.ts`). The base
colors `themes.ts` also has must match the published ones; the script stops
when they do not.

shadcn's repository is read with `git show`, so its sparse checkout (only
`new-york-v4`, as AGENTS.md sets it up) is enough:

    python3 tools/themes.py [path/to/shadcn-ui]   # default: ../shadcn-ui, then ./shadcn-ui
"""

import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))
OUT = os.path.join(ROOT, "src", "theme", "data.rs")

BASE_COLORS = ["neutral", "stone", "zinc", "gray", "slate", "mauve", "olive", "mist", "taupe"]
ACCENTS = [
    "amber", "blue", "cyan", "emerald", "fuchsia", "green", "indigo", "lime", "orange",
    "pink", "purple", "red", "rose", "sky", "teal", "violet", "yellow",
]


def shadcn_repo():
    if len(sys.argv) > 1:
        return sys.argv[1]
    for candidate in (os.path.join(ROOT, "..", "shadcn-ui"), os.path.join(ROOT, "shadcn-ui")):
        if os.path.isdir(candidate):
            return candidate
    sys.exit("shadcn-ui not found: pass its path")


def show(repo, path):
    return subprocess.run(
        ["git", "-C", repo, "show", f"HEAD:{path}"], check=True, capture_output=True, text=True
    ).stdout


def themes_ts(source):
    """`themes.ts`'s entries: name -> {"light": {..}, "dark": {..}}."""
    themes, name, section = {}, None, None
    for line in source.splitlines():
        line = line.strip()
        if m := re.match(r'name: "([\w-]+)",', line):
            name, section = m.group(1), None
            themes[name] = {"light": {}, "dark": {}}
        elif line in ("light: {", "dark: {"):
            section = line.split(":")[0]
        elif line.startswith("}"):
            section = None
        elif section and (m := re.match(r'"?([\w-]+)"?: "([^"]*)",?$', line)):
            themes[name][section][m.group(1)] = m.group(2)
    return themes


def rust_vars(vars):
    pairs = ", ".join(f'("{k}", "{v}")' for k, v in vars.items())
    return f"&[{pairs}]"


def main():
    repo = shadcn_repo()
    picker = themes_ts(show(repo, "apps/v4/registry/themes.ts"))
    out = [
        "//! shadcn/ui's theme tokens, written by `tools/themes.py` from shadcn's",
        "//! repository: do not edit. The base colors are the `cssVarsV4` of",
        "//! `apps/v4/public/r/colors/<name>.json`; the accent themes are",
        "//! `apps/v4/registry/themes.ts`'s.",
        "",
        "/// A theme's CSS variables, as shadcn's `cssVars` has them, without `--`.",
        "pub(super) struct Vars {",
        "    /// `:root`'s.",
        "    pub light: &'static [(&'static str, &'static str)],",
        "    /// `.dark`'s.",
        "    pub dark: &'static [(&'static str, &'static str)],",
        "}",
        "",
    ]
    for name in BASE_COLORS:
        vars = json.loads(show(repo, f"apps/v4/public/r/colors/{name}.json"))["cssVarsV4"]
        if name in picker and picker[name] != {k: vars[k] for k in ("light", "dark")}:
            sys.exit(f"{name}: themes.ts and public/r/colors/{name}.json differ")
        out.append(f"/// `{name}`.")
        out.append(f"pub(super) const {name.upper()}: Vars = Vars {{")
        out.append(f"    light: {rust_vars(vars['light'])},")
        out.append(f"    dark: {rust_vars(vars['dark'])},")
        out.append("};")
    for name in ACCENTS:
        vars = picker[name]
        out.append(f"/// `{name}` (over a base color).")
        out.append(f"pub(super) const {name.upper()}: Vars = Vars {{")
        out.append(f"    light: {rust_vars(vars['light'])},")
        out.append(f"    dark: {rust_vars(vars['dark'])},")
        out.append("};")
    missing = sorted(set(picker) - set(BASE_COLORS) - set(ACCENTS))
    if missing:
        print(f"themes.ts has themes this script leaves out: {', '.join(missing)}", file=sys.stderr)
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w") as f:
        f.write("\n".join(out) + "\n")
    subprocess.run(["rustfmt", "--edition", "2024", OUT], check=False)
    print(f"wrote {os.path.relpath(OUT, ROOT)}")


if __name__ == "__main__":
    main()
