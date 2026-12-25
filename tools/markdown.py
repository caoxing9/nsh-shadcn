"""A Markdown page per component, for coding agents: site/components/<id>.md, written by tools/preview.py, which
llms.txt links and llms-full.txt joins. A page has the Rust and TSX examples, the constructors and shorthands Rust
code calls, every part's props and events with their types and defaults, and where NSH differs from the browser.

Everything comes from the sources, so it cannot go stale: the crate (`#[derive(Props)]` structs, `#[derive(Event)]`
enums, `PropEnum`s, the constructors in the families' `mod.rs`), the gallery's pages (the Rust examples) and
examples/tsx/components/ (the TSX ones, which CI type-checks and runs).
"""

import html
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))

# Pages whose parts are in a file of another name, or that are made of other components.
SOURCES = {"textarea": ["src/ui/forms/input.rs"], "chart": ["src/ui/layout/chart.rs"]}
ONLY = {"textarea": ["Textarea"], "input": ["Input"]}
# What a page has besides components: the methods of these types and these functions, from this file.
API = {
    "data-table": ("src/ui/basics/data_table.rs", ["DataTableState"], []),
    "sonner": ("src/ui/overlays/sonner.rs", ["SonnerToast"], ["toast", "dismiss", "dismiss_all"]),
    "chart": ("src/ui/layout/chart.rs", [], ["chart_bar", "chart_area", "chart_line", "chart_band_scale", "chart_linear_scale"]),
    "sidebar": ("src/ui/layout/sidebar.rs", ["UseSidebar"], ["use_sidebar"]),
    "message-scroller": ("src/ui/chat/message_scroller.rs", ["MessageScrollerHandle"], ["use_message_scroller"]),
}
# TSX's declarations of the crate, which `nsh check` writes: the types the props name.
TYPES = "examples/tsx/.nsh/types/nsh-shadcn.d.ts"
COMPOSED = {
    "date-picker": ["popover", "calendar"],
    "typography": [],
}

DOC = r"((?:[ \t]*///[^\n]*\n)*)"
TS_TYPES = {
    "bool": "boolean", "SharedString": "string", "u32": "number", "usize": "number", "f32": "number", "f64": "number",
    "Points": "number", "Children": "JSX.Element", "Slot": "JSX.Element", "IconSource": "IconName | string (an image URI)",
    "ImageSrc": "string | ImageAsset", "SelectValue": "string | null", "Rows": "T[]", "Date": 'string ("2026-10-28")',
    "CalendarMonth": 'string ("2026-10")', "Matcher": "DateMatcher",
}


def read(path):
    with open(os.path.join(ROOT, path)) as f:
        return f.read()


def docs(comment):
    """A `///` comment as one line of Markdown, its intra-doc links as code."""
    text = " ".join(line.strip()[3:].strip() for line in comment.strip().split("\n") if line.strip())
    text = re.sub(r"\[(`[^`\]]+`)\](?:\([^)]*\))?", r"\1", text)
    return re.sub(r"\s+", " ", text).strip()


def camel(name):
    head, *rest = name.split("_")
    return head + "".join(p.capitalize() for p in rest)


def snake(name):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def kebab(name):
    return snake(name).replace("_", "-")


def block(src, at):
    """The text between the brace at or after `at` and the one that closes it."""
    start = src.index("{", at)
    depth = 0
    for i in range(start, len(src)):
        depth += {"{": 1, "}": -1}.get(src[i], 0)
        if depth == 0:
            return src[start + 1:i]
    raise ValueError("unbalanced braces")


def split_args(text):
    """`a, B<c, d>` at its top-level commas."""
    out, depth, current = [], 0, ""
    for ch in text:
        depth += {"<": 1, "(": 1, "[": 1, ">": -1, ")": -1, "]": -1}.get(ch, 0)
        if ch == "," and depth == 0:
            out.append(current.strip())
            current = ""
        else:
            current += ch
    return [a for a in out + [current.strip()] if a]


def rust_sources():
    out = {}
    for base, _, files in os.walk(os.path.join(ROOT, "src")):
        for name in sorted(files):
            if name.endswith(".rs"):
                path = os.path.relpath(os.path.join(base, name), ROOT)
                out[path] = read(path)
    return out


def load():
    """Every enum, props struct, event enum, component and constructor of the crate."""
    crate = {"enums": {}, "props": {}, "events": {}, "components": {}, "functions": [], "methods": {}}
    for path, src in rust_sources().items():
        src = re.split(r"#\[cfg\(test\)\]\nmod ", src)[0]
        for m in re.finditer(DOC + r"#\[derive\(([^)]*)\)\]\n((?:#\[[^\n]*\]\n)*)pub (enum|struct) (\w+)", src):
            derives = [d.strip() for d in m.group(2).split(",")]
            name, body = m.group(5), block(src, m.end())
            if "PropEnum" in derives:
                crate["enums"][name] = enum_values(body)
            elif "Props" in derives:
                crate["props"][name] = fields(body)
            elif "Event" in derives:
                crate["events"][name] = events(body)
        for m in re.finditer(DOC + r"#\[component\]\n(?:#\[[^\n]*\]\n)*pub fn (\w+)(?:<[^>]*>)?\(\s*\w+: (\w+)(?:,\s*\w+: Scope<(\w+)>)?", src):
            crate["components"][m.group(2)] = {"docs": docs(m.group(1)), "props": m.group(3), "event": m.group(4), "path": path}
        if path in ("src/lib.rs", "src/ui/layout/chart.rs") or re.search(r"src/ui/\w+/mod\.rs$", path):
            for m in re.finditer(r"(?m)^((?:///[^\n]*\n)*)pub fn ([a-z]\w*)(\([^{]*?)\s*\{", src):
                sig = re.sub(r"\s+", " ", m.group(2) + m.group(3)).replace("( ", "(").replace(", )", ")")
                crate["functions"].append({"name": m.group(2), "sig": sig, "docs": docs(m.group(1))})
        for m in re.finditer(r"(?m)^impl (\w+)Element \{", src):
            body = block(src, m.start())
            found = re.findall(r"(?m)^ {4}pub fn (\w+)(\(self[^{]*?)\s*\{", body)
            crate["methods"].setdefault(m.group(1), []).extend(
                re.sub(r"\s+", " ", n + s).replace("(self, ", "(").replace("(self)", "()").replace(" -> Self", "")
                for n, s in found)
    return crate


def enum_values(body):
    """[(the Rust variant, its TSX value, whether it is the default)]"""
    out, rename, default = [], None, False
    for line in body.split("\n"):
        line = line.strip()
        if m := re.search(r'rename = "([^"]+)"', line):
            rename = m.group(1)
        if line == "#[default]":
            default = True
        if m := re.match(r"(\w+),?$", line):
            out.append((m.group(1), rename or m.group(1)[0].lower() + m.group(1)[1:], default))
            rename, default = None, False
    return out


def fields(body):
    out = []
    pattern = r"((?:\s*///[^\n]*\n)*)((?:\s*#\[[^\n]*\]\n)*)\s*pub (?:r#)?(\w+): Prop<(.*)>,"
    for comment, attrs, name, kind in re.findall(pattern, body):
        default = re.search(r"default = (.+?)\)\]", attrs)
        out.append({"name": name, "type": kind.replace("nsh_base::", ""), "docs": docs(comment),
                    "default": default.group(1) if default else None,
                    "required": "#[prop(" not in attrs and kind in ("SharedString",)})
    return out


def events(body):
    out = []
    pattern = r"((?:\s*///[^\n]*\n)*)((?:\s*#\[[^\n]*\]\n)*)\s*(\w+)(?:\((.*)\))?,"
    for comment, attrs, name, args in re.findall(pattern, body):
        names = re.search(r"#\[args\(([^)]*)\)\]", attrs)
        out.append({"name": name, "docs": docs(comment), "types": split_args(args) if args else [],
                    "args": split_args(names.group(1)) if names else []})
    return out


def ts_type(crate, kind):
    """What TSX takes for the Rust type `kind`."""
    if m := re.match(r"Option<(.*)>$", kind):
        inner = ts_type(crate, m.group(1))
        return inner if inner.endswith("| null") or "JSX" in inner else f"{inner} | null"
    if m := re.match(r"Vec<(.*)>$", kind):
        inner = ts_type(crate, m.group(1))
        return f"({inner})[]" if " " in inner else f"{inner}[]"
    if m := re.match(r"Renderer<(.*)>$", kind):
        return f"(item: {m.group(1)}) => JSX.Element"
    if kind in crate["enums"]:
        return " | ".join(f'"{value}"' for _, value, _ in crate["enums"][kind])
    return TS_TYPES.get(kind, kind)


def rust_type(crate, kind):
    """The Rust side of a prop, in words of one line: an enum with its variants."""
    if kind == "Children":
        return ".child(..)"
    return kind


def default_of(crate, field):
    if field["default"] is not None:
        value = field["default"]
        if m := re.match(r"(\w+)::(\w+)$", value):
            return next((f'"{ts}"' for rust, ts, _ in crate["enums"].get(m.group(1), []) if rust == m.group(2)),
                        kebab(m.group(2)))
        m = re.match(r"(?:px|Points)\((.*)\)$", value)
        value = m.group(1) if m else value
        return re.sub(r"\.0$", "", value)
    if field["type"] in crate["enums"]:
        return next((f'"{ts}"' for _, ts, default in crate["enums"][field["type"]] if default), "")
    return "false" if field["type"] == "bool" else ""


def cell(text):
    return text.replace("|", "\\|")


def table(rows, header):
    return "\n".join(["| " + " | ".join(header) + " |", "|" + "---|" * len(header)]
                     + ["| " + " | ".join(cell(c) for c in row) + " |" for row in rows])


def tables(crate, name):
    """A component's props and events: [(header, rows)], the cells in Markdown."""
    c = crate["components"][name]
    out = []
    props = crate["props"].get(c["props"], [])
    rows = []
    for f in props:
        code = f"`{camel(f['name'])}`" + (" (required)" if f["required"] else "")
        rust = "`.child(..)`" if f["type"] == "Children" else f"`{f['type']}`"
        default = default_of(crate, f)
        rows.append([code, f"`{ts_type(crate, f['type'])}`", rust, f"`{default}`" if default else "", f["docs"]])
    if rows:
        out.append((["Prop", "TSX type", "Rust type", "Default", "What it is"], rows))
    heard = crate["events"].get(c["event"], [])
    if heard:
        rows = []
        for e in heard:
            tsx = "{ " + ", ".join(f"{camel(a)}: {ts_type(crate, t)}" for a, t in zip(e["args"], e["types"])) + " }"
            rust = ", ".join(f"{a}: &{t}" for a, t in zip(e["args"] or ["_"] * len(e["types"]), e["types"]))
            rows.append([f"`on{e['name']}`", f"`(e: {tsx}) => void`" if e["types"] else "`() => void`",
                         f"`.on_{snake(e['name'])}(|{rust}| ..)`" if rust else f"`.on_{snake(e['name'])}(|| ..)`",
                         e["docs"]])
        out.append((["Event", "TSX", "Rust", "When"], rows))
    return out


def part(crate, name):
    """A component's section."""
    return "\n\n".join([f"### {name}", crate["components"][name]["docs"]]
                       + [table(rows, header) for header, rows in tables(crate, name)])


def inline_html(text):
    """A line of the Markdown above as HTML: only code spans are marked up."""
    return re.sub(r"`([^`]+)`", r"<code>\1</code>", html.escape(text, quote=False)).replace("\n", "<br>")


def props_html(crate, c):
    """The page's "Props and events" as HTML, for the docs site."""
    out = []
    for name in parts_of(crate, c["id"], c["path"]):
        out.append(f"<h3>{name}</h3><p>{inline_html(crate['components'][name]['docs'])}</p>")
        for header, rows in tables(crate, name):
            # TSX's type over Rust's, in one column: the page is narrower than a Markdown reader.
            header = [header[0], "Type: TSX, Rust", *header[3:]]
            rows = [[row[0], f"{row[1]}\n{row[2]}", *row[3:]] for row in rows]
            head = "".join(f"<th>{h}</th>" for h in header)
            body = "".join("<tr>" + "".join(f"<td>{inline_html(v)}</td>" for v in row) + "</tr>" for row in rows)
            out.append(f'<div class="table"><table><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table></div>')
    return "".join(out)


def parts_of(crate, page_id, path):
    """The components of a page, in the order of its file, the root first."""
    if page_id in COMPOSED:
        return []
    paths = SOURCES.get(page_id, [path])
    names = [n for n, c in crate["components"].items() if c["path"] in paths]
    return [n for n in names if n in ONLY[page_id]] if page_id in ONLY else names


def constructors(crate, names):
    """The functions that make `names`, and the shorthands their elements have."""
    lines = []
    for name in names:
        made = [f for f in crate["functions"] if re.search(r"-> (?:\w+::)*%sElement$" % name, f["sig"])]
        for f in made:
            lines.append(f"/// {f['docs']}")
            lines.append(f"pub fn {f['sig']};")
        methods = crate["methods"].get(name, [])
        if methods:
            lines.append(f"// {name}Element: " + " ".join("." + m for m in dict.fromkeys(methods)))
    return "\n".join(lines)


def other_api(page_id):
    """The signatures of what a page has besides components (`API`), each with its doc comment."""
    if page_id not in API:
        return ""
    path, types, functions = API[page_id]
    src = re.split(r"#\[cfg\(test\)\]\nmod ", read(path))[0]
    lines = []

    def add(text, pattern, indent):
        for comment, name, sig in re.findall(pattern, text):
            if indent == "" and name not in functions:
                continue
            sig = re.sub(r"\s+", " ", sig).replace("( ", "(").replace(", )", ")")
            lines.append(f"{indent}/// {docs(comment)}" if comment.strip() else "")
            lines.append(f"{indent}pub fn {name}{sig};")

    add(src, r"(?m)^((?:///[^\n]*\n)*)(?:#\[[^\n]*\]\n)*pub fn (\w+)([^{]*?)\s*\{", "")
    for name in types:
        lines.append(f"impl {name} {{")
        for m in re.finditer(r"(?m)^impl(?:<[^>]*>)? %s \{" % name, src):
            add(block(src, m.start()), r"(?m)^((?: {4}///[^\n]*\n)*)(?: {4}#\[[^\n]*\]\n)* {4}pub fn (\w+)([^{]*?)\s*\{", "    ")
        lines.append("}")
    return "\n".join(line for line in lines if line)


def named_types(crate, names):
    """TSX's declarations of the types the props and events of `names` name, and of those they name in turn."""
    declared = dict((m.group(2), m.group(0).strip()) for m in re.finditer(
        r"(?ms)^(?:/\*\*(?:(?!\*/).)*\*/\n)?export (type|interface) (\w+)(?:.*?;$|[^\n]*\{.*?^\})", read(TYPES)))
    declared.pop("IconName", None)  # every built-in icon's name: llms-full.txt lists them once
    text = " ".join(ts_type(crate, f["type"]) for n in names for f in crate["props"][crate["components"][n]["props"]])
    text += " ".join(ts_type(crate, t) for n in names for e in crate["events"].get(crate["components"][n]["event"], [])
                     for t in e["types"])
    found, seen = [], set()
    while True:
        new = [t for t in declared if t not in seen and re.search(r"\b%s\b" % t, text)]
        if not new:
            return "\n\n".join(declared[t] for t in found)
        seen.update(new)
        found += new
        text = " ".join(declared[t] for t in new)


def tsx_example(page_id):
    path = os.path.join(ROOT, "examples/tsx/components", f"{page_id}.tsx")
    with open(path) as f:
        return f.read().strip()


def component(crate, c, site, version, nsh):
    """The page of the component `c` (an entry of preview.py's data)."""
    page_id, path = c["id"], c["path"]
    names = parts_of(crate, page_id, path)
    out = [
        f"# {c['title']}",
        f"> {c['description']} shadcn/ui's {c['title']} for native apps: nsh-shadcn {version}, on NSH {nsh}.",
        f"Live: {site}components/{page_id}/ · Source: {c['source']} · shadcn/ui: {c['shadcn']} · "
        f"All components: {site}llms.txt",
    ]
    if c["partial"]:
        out.append(c["partial"])
    if page_id in COMPOSED:
        of = COMPOSED[page_id]
        out.append("No component of its own, as in shadcn/ui: " + (
            "it is made of " + " and ".join(f"[{i}]({site}components/{i}.md)" for i in of) + "."
            if of else "classes on text."))
    if c["usage"]:
        out += ["## Rust", "`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. "
                "From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:",
                f"```rust\n{c['usage']}\n```"]
    made = constructors(crate, names)
    if made:
        out += ["Constructors (`ui::…`), with the shorthands of what they return:", f"```rust\n{made}\n```"]
    other = other_api(page_id)
    if other:
        out += ["Also in Rust:", f"```rust\n{other}\n```"]
    out += ["## TSX", "`nsh add nsh-shadcn`.", f"```tsx\n{tsx_example(page_id)}\n```"]
    if names:
        out += ["## Props and events",
                "A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or "
                "a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every "
                "component also takes `class` in TSX and `.app_class(\"..\")` in Rust: Tailwind classes, which win over "
                "its own."]
        out += [part(crate, n) for n in names]
        types = named_types(crate, names)
        if types:
            out += ["### Types", "As TSX has them; in Rust the names are the same, in `nsh_shadcn`.", f"```ts\n{types}\n```"]
    if c["notes"]:
        out += ["## Where it differs from shadcn/ui in the browser", "\n".join(f"- {n}" for n in c["notes"])]
    return "\n\n".join(out) + "\n"
