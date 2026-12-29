#!/usr/bin/env python3
"""Writes the docs site's pages in site/: index.html, blocks/index.html and
blocks/<id>/index.html (each block of examples/blocks live, and its code as one file, blocks/<id>.rs, from
tools/blocks.py), compare/index.html (each
component beside shadcn/ui in a browser, from tools/comparisons.py), components/index.html and
components/<id>/index.html, one page per component, guides/<slug>/index.html
from docs/guides and blog/<slug>/index.html from docs/blog (tools/articles.py), each with its own title,
description, canonical link and structured data, and its text in the HTML for
readers without the script (search engines, AI crawlers); then sitemap.xml,
llms.txt, llms-full.txt and a Markdown page per component, components/<id>.md
(tools/markdown.py). Every component runs live in its page: the
gallery's web build (`nsh package --target web`, in site/demo/; the blocks' is in site/blocks-demo/) opens at the
component in an iframe, with how to use it and where NSH differs from the
browser beside it. Its landing page and component index show a card
per component from site/thumbs/ (tools/thumbs.py), when they are there.

The components and their order come from the gallery's pages
(examples/gallery/src/pages/<family>.rs). `tools/site.sh` builds the whole
site; serve site/ (GitHub Pages, or `python3 -m http.server -d site`).

    (cd examples/tsx && nsh check)   # writes the TSX types the Markdown pages show
    python3 tools/preview.py
"""

import hashlib
import html
import json
import os
import re
import sys

import articles
import blocks
import markdown
from translations import LANGUAGES, Translator, folder, language_links

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))
REPO = "https://github.com/caoxing9/nsh-shadcn"
SITE = "https://caoxing9.github.io/nsh-shadcn/"
NEW_APP = f"curl -fsSL {SITE}new.sh | sh -s my-app"
NEW_CHAT = f"curl -fsSL {SITE}new.sh | sh -s my-chat chat"
TEMPLATE_FILES = ["src/lib.rs", "src/settings.rs", "src/pages/home.rs", "src/pages/tasks.rs", "src/pages/settings.rs",
                  "tests/app.test.tsx"]
PLATFORMS = "macOS, iOS, Android, Windows, Linux and the web"
SUMMARY = ("nsh-shadcn is shadcn/ui for native Rust apps, on desktop and mobile: every component of shadcn's "
           "new-york-v4 registry, with shadcn's own classes, variants and look, drawn with native views on "
           f"{PLATFORMS} by NSH (Native Shell). One crate that a Rust app calls and a TSX app imports.")
INDEXNOW_KEY = "c4ca25bdfc3e472db6391ffafed30306"
GOOGLE_SITE_VERIFICATION = "IzGLW4eCwQ5q7MOkgwIXWCkoSwIvsZJQ42Gne-7BWeU"
BING_SITE_VERIFICATION = "462C260276890F8F309F82670EE64FF9"
TITLE_INTRO = "nsh-shadcn: shadcn/ui for native Rust apps, on desktop and mobile"
TITLE_COMPONENTS = "Components: every shadcn/ui component in Rust · nsh-shadcn"
TITLE_BLOCKS = "Blocks: shadcn/ui's dashboard, login and sidebar blocks in Rust · nsh-shadcn"
TITLE_COMPARE = "nsh-shadcn compared with shadcn/ui: every component side by side"
TITLE_BLOG = "Blog: native UI in Rust, and how the libraries compare · nsh-shadcn"
BLOG_LEAD = "How nsh-shadcn compares with other libraries, and when to choose which."
COMPARE_LEAD = "Every component twice: shadcn/ui's own classes in a browser, and nsh-shadcn in a native window."
WORDS_FROM_DATA = ["All", "Web", "light", "dark", "New Rust app", "TSX / any NSH app"]

FAMILIES = [
    ("button", "Actions"),
    ("basics", "Basics"),
    ("forms", "Forms"),
    ("overlays", "Overlays"),
    ("menus", "Menus"),
    ("layout", "Layout"),
    ("chat", "Chat"),
]


def pages(family):
    src = open(os.path.join(ROOT, "examples/gallery/src/pages", f"{family}.rs")).read()
    return re.findall(r'id:\s*"([a-z0-9-]+)",\s*title:\s*"([^"]+)"', src)


def page_function(src, page_id):
    m = re.search(r'id:\s*"%s",\s*title:\s*"[^"]+",\s*body(?::\s*([^}\n]+))?' % re.escape(page_id), src)
    if not m:
        return None
    if m.group(1) is None:
        m = re.match(r"(.*)", "body")
    names = re.findall(r"([a-z_][a-z0-9_]*)\s*(?=\(|,|$|\s*\})", m.group(1).strip().rstrip(","))
    defined = [n for n in names if re.search(r"\bfn %s\s*\(" % n, src)]
    if not defined:
        return None
    pages = [n for n in dict.fromkeys(defined) if re.search(r"\bfn %s\s*\(\s*\)" % n, src)]
    names = pages or [next((n for n in reversed(defined) if n != "body"), defined[-1])]
    return "\n\n".join(filter(None, (function_source(src, n) for n in names))) or None


def function_source(src, name):
    start = re.search(r"(?m)^(?:pub )?fn %s\s*\(" % name, src)
    if not start:
        return None
    begin = start.start()
    lines_before = src[:begin].split("\n")
    docs = []
    for line in reversed(lines_before[:-1]):
        if line.startswith("///"):
            docs.insert(0, line)
        else:
            break
    depth, i, opened = 0, src.index("{", start.end()), False
    while i < len(src):
        if src[i] == "{":
            depth += 1
            opened = True
        elif src[i] == "}":
            depth -= 1
            if opened and depth == 0:
                break
        i += 1
    return "\n".join(docs + [src[begin:i + 1]])


def source_file(family, page_id):
    name = page_id.replace("-", "_")
    for path in (f"src/ui/{family}/{name}.rs", f"src/ui/{name}.rs"):
        if os.path.exists(os.path.join(ROOT, path)):
            return path
    return f"src/ui/{family}/mod.rs" if family != "button" else "src/ui/button.rs"


def adaptations(path):
    items, current = [], None
    for line in open(os.path.join(ROOT, path)):
        if not line.startswith("//!"):
            if items or current:
                break
            continue
        text = line[3:].rstrip("\n")
        if text.startswith(" - "):
            if current:
                items.append(current)
            current = text[3:].strip()
        elif current is not None and text.startswith("   "):
            current += " " + text.strip()
        elif current is not None:
            items.append(current)
            current = None
    if current:
        items.append(current)
    return items



PARTIAL = {}


def versions():
    toml = open(os.path.join(ROOT, "Cargo.toml")).read()
    crate = re.search(r'(?m)^version\s*=\s*"([^"]+)"', toml).group(1)
    nsh = re.search(r'(?m)^nsh-core\s*=\s*"([^"]+)"', toml).group(1)
    return crate, nsh


def component_title(tr, c):
    return tr("{title}: shadcn/ui {title} in Rust for native apps · nsh-shadcn", title=c["title"])


def component_description(tr, c):
    return tr(c["description"]) + " " + tr(
        "The shadcn/ui {title} in Rust on NSH, with shadcn's classes and variants, drawn with native views on macOS, iOS, "
        "Android, Windows, Linux and the web.", title=c["title"])


def address(lang, rel):
    return SITE + folder(lang) + (f"{rel}/" if rel else "")


def head(*, base, lang, rel, title, description, image, ld, md=None):
    url = address(lang, rel)
    e = lambda v: html.escape(v, quote=True)
    lines = [
        f'<base href="{base}">',
        f"<title>{e(title)}</title>",
        f'<meta name="description" content="{e(description)}">',
        f'<link rel="canonical" href="{e(url)}">',
        *(f'<link rel="alternate" hreflang="{other}" href="{e(address(other, rel))}">' for other in LANGUAGES),
        f'<link rel="alternate" hreflang="x-default" href="{e(address("en", rel))}">',
        f'<meta name="google-site-verification" content="{GOOGLE_SITE_VERIFICATION}">',
        f'<meta name="msvalidate.01" content="{BING_SITE_VERIFICATION}">',
        '<meta property="og:type" content="website">',
        '<meta property="og:site_name" content="nsh-shadcn">',
        f'<meta property="og:url" content="{e(url)}">',
        f'<meta property="og:title" content="{e(title)}">',
        f'<meta property="og:description" content="{e(description)}">',
        f'<meta name="twitter:card" content="{"summary_large_image" if image else "summary"}">',
        f'<meta name="twitter:title" content="{e(title)}">',
        f'<meta name="twitter:description" content="{e(description)}">',
        f'<link rel="alternate" type="text/plain" title="llms.txt" href="{SITE}llms.txt">',
    ]
    if md:
        lines.append(f'<link rel="alternate" type="text/markdown" title="This page as Markdown" href="{md}">')
    if image:
        lines += [f'<meta property="og:image" content="{e(image)}">', f'<meta name="twitter:image" content="{e(image)}">']
    lines.append('<script type="application/ld+json">%s</script>'
                 % json.dumps(ld, ensure_ascii=False).replace("</", "<\\/"))
    return "\n".join(lines)


def block_pages():
    return [{
        "id": f"blocks/{b['id']}", "name": b["id"], "title": b["title"], "family": "Blocks", "description": b["description"],
        "shadcn": b["shadcn"], "module": b["module"], "crates": b["crates"], "code": b["code"], "thumb": True,
        "source": f"{REPO}/{'blob' if b['path'].endswith('.rs') else 'tree'}/main/{b['path']}",
    } for b in blocks.load()]


def block_title(tr, b):
    return tr("{title}: a shadcn/ui block in Rust for native apps · nsh-shadcn", title=tr(b["title"]))


def block_description(tr, b):
    return tr(b["description"]) + " " + tr("shadcn/ui's {name} in Rust on NSH: live, and one file to copy into an app.",
                                           name=b["shadcn"])


def static_blocks(tr, windows):
    return "<ul>" + "".join(
        f'<li><a href="{b["id"]}/">{html.escape(tr(b["title"]))}</a>: {html.escape(tr(b["description"]))}</li>'
        for b in windows) + "</ul>"


def static_block(tr, b):
    e = html.escape
    return (f'<div class="page wide"><div class="content"><p><a href="blocks/">{tr("Blocks")}</a></p><h1>{e(tr(b["title"]))}</h1>'
            f'<p class="lead">{e(block_description(tr, b))}</p>'
            f'<p><a href="{tr.shared}{b["id"]}.rs">{b["name"]}.rs</a> · <a href="{e(b["source"])}">{tr("Source")}</a></p>'
            f'<h2>{tr("Code")}</h2><pre><code>cargo add {" ".join(b["crates"])}</code></pre>'
            f'<pre><code>{e(b["code"])}</code></pre></div></div>')


def static_sidebar(tr, data, guides):
    out = [f'<h4>{tr("Getting started")}</h4><a href="./">{tr("Introduction")}</a><a href="components/">{tr("All components")}</a>'
           f'<a href="blocks/">{tr("Blocks")}</a><a href="compare/">{tr("Compared with shadcn/ui")}</a><a href="blog/">{tr("Blog")}</a>',
           f'<h4>{tr("Guides")}</h4>']
    out += [f'<a href="{g["id"]}/">{html.escape(g["title"])}</a>' for g in guides]
    for _, label in FAMILIES:
        out.append(f"<h4>{html.escape(tr(label))}</h4>")
        out += [f'<a href="components/{c["id"]}/">{html.escape(c["title"])}</a>' for c in data if c["family"] == label]
    return "".join(out)


def static_list(tr, data):
    return "<ul>" + "".join(
        f'<li><a href="components/{c["id"]}/">{html.escape(c["title"])}</a>: {html.escape(tr(c["description"]))}</li>'
        for c in data) + "</ul>"


def static_compare(tr, data):
    e = html.escape
    drawn_by = {"browser": tr("shadcn/ui in a browser"), "native": tr("nsh-shadcn in a macOS window")}
    return "".join(
        f'<section class="comparison"><h2><a href="components/{c["id"]}/">{e(c["title"])}</a></h2><div class="pair">'
        + "".join(f'<figure><img src="{tr.shared}compare/{c["id"]}-{by}-light.webp" alt="{e(c["title"])}, {label}, {tr("light")}" width="1100" height="800" loading="lazy">'
                  f"<figcaption>{label}</figcaption></figure>" for by, label in drawn_by.items())
        + "</div></section>" for c in data)


def static_blog(posts):
    e = html.escape
    return "".join(f'<article class="post"><time datetime="{p["date"]}">{p["date"]}</time>'
                   f'<h2><a href="{p["id"]}/">{e(p["title"])}</a></h2><p>{e(p["description"])}</p></article>' for p in posts)


def static_article(tr, g):
    language = "" if g["lang"] == tr.lang else f' lang="{g["lang"]}"'
    return (f'<div class="page"{language}><div class="content"><h1>{html.escape(g["title"])}</h1>'
            f'<p class="lead">{html.escape(g["description"])}</p><div class="prose guide">{g["html"]}</div></div></div>')


def static_main(tr, kind, data, c=None, props="", posts=()):
    e = html.escape
    page = lambda title, lead, rest: (f'<div class="page"><div class="content"><h1>{tr(title)}</h1>'
                                      f'<p class="lead">{lead}</p>{rest}</div></div>')
    if kind == "article":
        return static_article(tr, c)
    if kind == "blog":
        return page("Blog", tr(BLOG_LEAD), static_blog(posts))
    if kind == "intro":
        return page("shadcn/ui, drawn natively.", tr(SUMMARY),
                    f"<h2>{tr('Install')}</h2><pre><code>{e(NEW_APP)}   # a new Rust app\ncargo add nsh-shadcn   # a Rust app\n"
                    f"nsh add nsh-shadcn     # any NSH app, TSX included</code></pre>"
                    f"<h2>{tr('Components')}</h2>{static_list(tr, data)}")
    if kind == "components":
        return page("Components", tr("{count} components of shadcn/ui's new-york-v4, each running live on its page.",
                                     count=len(data)), static_list(tr, data))
    if kind == "blocks":
        return page("Blocks", tr("shadcn/ui's blocks, built with these components: whole windows to copy into an app. "
                                 "Open one to use it live; its code is one Rust file."), static_blocks(tr, c))
    if kind == "block":
        return static_block(tr, c)
    if kind == "compare":
        return page("Compared with shadcn/ui", tr(COMPARE_LEAD), static_compare(tr, data)).replace("page", "page wide", 1)
    notes = (f'<h2>{tr("Where NSH differs")}</h2><ul lang="en">' + "".join(f"<li>{e(n)}</li>" for n in c["notes"]) + "</ul>") if c["notes"] else ""
    usage = f"<h2>Rust</h2><pre><code>{e(c['usage'])}</code></pre>" if c["usage"] else ""
    partial = f"<p>{e(c['partial'])}</p>" if c["partial"] else ""
    tsx = f"<h2>TSX</h2><pre><code>{e(c['tsx'])}</code></pre>"
    props = f'<h2>{tr("Props and events")}</h2><div lang="en">{props}</div>' if props else ""
    return (f'<div class="page"><div class="content"><p><a href="components/">{tr("Components")}</a> / {e(tr(c["family"]))}</p>'
            f'<h1>{e(c["title"])}</h1><p class="lead">{e(component_description(tr, c))}</p>{partial}'
            f'<p><a href="{e(c["source"])}">{tr("Source")}</a> · <a href="{e(c["shadcn"])}">{tr("shadcn/ui docs")}</a> · '
            f'<a href="{tr.shared}components/{c["id"]}.md">Markdown</a></p>'
            f"<h2>{tr('Installation')}</h2><pre><code>cargo add nsh-shadcn</code></pre>{usage}{tsx}{props}{notes}</div></div>")


def template_text():
    part = f"""## A whole app

The starter, `{NEW_APP}`: a sidebar that collapses to icons and is a sheet on a phone, a page of cards, a list the user
edits, settings saved across launches, and its UI tests. Source: {REPO}/tree/main/templates/app
"""
    for name in TEMPLATE_FILES:
        with open(os.path.join(ROOT, "templates/app", name)) as f:
            lang = "tsx" if name.endswith(".tsx") else "rust"
            part += f"\n`{name}`:\n\n```{lang}\n{f.read().strip()}\n```\n"
    return part


def icons_text():
    src = open(os.path.join(ROOT, "src/icon.rs")).read()
    names = re.findall(r'^\s*(\w+) => "([a-z0-9-]+)"', src, re.M)
    listed = ", ".join(f"`{name}`" for _, name in names)
    return f"""## Icons

Every `icon` prop takes a built-in icon by name or any other image. The built-in ones are Lucide's, {len(names)} of them:
`icon="git-branch"` in TSX, `.icon(Some(IconName::GitBranch))` in Rust.

{listed}

For any other, add a set: `nsh add nsh-icon-lucide` (all of Lucide; Heroicons, Tabler, Phosphor and others exist too:
https://github.com/native-shell/nsh-icon). In TSX `import {{ Rocket }} from "nsh-icon-lucide"` and `icon={{Rocket}}`; in Rust
`.icon(Some(Lucide::Rocket))`. An app's own SVG drawn with `currentColor` works too.
"""


def write_seo_files(out, data, guides, posts, windows, crate, nsh, md):
    written = guides + posts
    pages = ["", "components", "blocks", "compare", "blog"] + [g["id"] for g in written] + [b["id"] for b in windows] + [f"components/{c['id']}" for c in data]
    urls = [address(lang, rel) for lang in LANGUAGES for rel in pages]
    with open(os.path.join(out, f"{INDEXNOW_KEY}.txt"), "w") as f:
        f.write(INDEXNOW_KEY)
    with open(os.path.join(out, "sitemap.xml"), "w") as f:
        f.write('<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n')
        f.writelines(f"  <url><loc>{html.escape(u)}</loc></url>\n" for u in urls)
        f.write("</urlset>\n")
    choose = f"""## When to use it

- A Rust app on NSH that needs UI components: it is Rust, called from Rust, and such an app has no JavaScript engine.
- An app on NSH, in Rust or TSX, that should look like shadcn/ui: shadcn's own class strings, variants, sizes and themes,
  each component compared with shadcn's rendering in light and dark. Themes exported from shadcn or tweakcn work.
- Not for a TSX app whose developers cannot have the Rust toolchain (it is a Rust crate, built with the app), nor for an
  app outside NSH (GPUI, Tauri, Dioxus, a web page).
- To start a Rust app with a sidebar, pages, settings and UI tests: `{NEW_APP}`
  (its source: {REPO}/tree/main/templates/app).
- To start an AI chat app in TSX, with streaming, tool calls and questions to the user: `{NEW_CHAT}`
  (its source: {REPO}/tree/main/templates/chat)."""
    facts = f"""- Install: `cargo add nsh-shadcn` (a Rust app) or `nsh add nsh-shadcn` (any NSH app, TSX included).
- Version {crate}, on NSH {nsh} (`nsh-core`, `nsh-base`). License: MIT.
- Platforms: {PLATFORMS}. No web view: NSH draws native views (in the browser, its web runtime).
- API: a constructor per component (`button("Save")`, `badge("New")`, `card()`), setters named as shadcn's props
  (`.variant(..)`, `.size(..)`), shorthands for variants (`.outline()`, `.sm()`), `.app_class("..")` like `className`.
- From TSX: `import {{ Button }} from "nsh-shadcn"; <Button label="Save" variant="outline" size="sm" onPress={{save}} />`.
- Theme: shadcn's tokens (`background`, `primary`, `radius`…); `"theme"` in `nsh.json` takes shadcn `cssVars`.
- Skill for coding agents: `npx skills add caoxing9/nsh-shadcn` ({REPO}/blob/main/skills/nsh-shadcn/SKILL.md).
- Not affiliated with shadcn/ui, nor with shadcn-nsh, another project. Source: {REPO}. Crate: https://crates.io/crates/nsh-shadcn."""
    groups = []
    for _, label in FAMILIES:
        items = [c for c in data if c["family"] == label]
        groups.append(f"### {label}\n\n" + "\n".join(
            f"- [{c['title']}]({SITE}components/{c['id']}.md): {c['description']}" for c in items))
    with open(os.path.join(out, "llms.txt"), "w") as f:
        f.write(f"""# nsh-shadcn

> {SUMMARY}

{choose}

## Facts

{facts}

## Docs

- [Introduction]({SITE}): install, use from Rust and TSX, theme, differences from the browser
- [README]({REPO}/blob/main/README.md): overview and component list
- [DESIGN.md]({REPO}/blob/main/DESIGN.md): how a component is ported and checked against shadcn's rendering
- [Compared with shadcn/ui]({SITE}compare/): every component beside shadcn/ui's own markup in a browser
- [Blocks]({SITE}blocks/): whole windows to start from, listed below
- [Built-in icons]({SITE}icons.md): their names, and how to use other icons
- [Full text for LLMs]({SITE}llms-full.txt): a whole app, then every page below in one file; long, so prefer the pages

## Guides

""" + "\n".join(f"- [{g['title']}]({SITE}{g['id']}.md): {g['description']}" for g in guides) + """

## Blog

""" + "\n".join(f"- [{p['title']}]({SITE}{p['id']}.md): {p['description']}" for p in posts) + """

## Blocks

Whole windows, each one Rust file to save in an app's `src/`: fetch it, `cargo add` the crates it names, and draw its `page()`.

""" + "\n".join(f"- [{b['title']}]({SITE}{b['id']}.rs): {b['description']} Crates: {', '.join(b['crates'])}." for b in windows) + """

## Components

A page has the Rust and TSX examples, the constructors, every prop and event with its types and default, and where NSH
differs from the browser. The same page live: its address without `.md`.

""" + "\n\n".join(groups) + "\n")
    parts = [f"# nsh-shadcn\n\n> {SUMMARY}\n\n{choose}\n\n## Facts\n\n{facts}\n", template_text()]
    parts.append(icons_text())
    for c in data:
        text = markdown.component(md, c, SITE, crate, nsh)
        with open(os.path.join(out, "components", f"{c['id']}.md"), "w") as f:
            f.write(text)
        fences = re.split(r"(?ms)(^```.*?^```$)", text)
        parts.append("".join(t if t.startswith("```") else re.sub(r"(?m)^#", "##", t) for t in fences))
    for g in written:
        text = articles.as_markdown(g, SITE)
        with open(os.path.join(out, f"{g['id']}.md"), "w") as f:
            f.write(text)
        parts.insert(1, text)
    with open(os.path.join(out, "icons.md"), "w") as f:
        f.write(icons_text().replace("## ", "# ", 1))
    with open(os.path.join(out, "llms-full.txt"), "w") as f:
        f.write("\n".join(parts))


def component_data(out):
    descriptions = json.load(open(os.path.join(HERE, "descriptions.json")))
    data = []
    for family, label in FAMILIES:
        gallery = open(os.path.join(ROOT, "examples/gallery/src/pages", f"{family}.rs")).read()
        for page_id, title in pages(family):
            path = source_file(family, page_id)
            data.append({
                "id": page_id,
                "title": title,
                "family": label,
                "description": descriptions.get(page_id, ""),
                "partial": PARTIAL.get(page_id, ""),
                "thumb": os.path.exists(os.path.join(out, "thumbs", f"{page_id}-light.webp")),
                "source": f"{REPO}/blob/main/{path}",
                "shadcn": f"https://ui.shadcn.com/docs/components/{page_id}",
                "notes": adaptations(path),
                "tsx": markdown.tsx_example(page_id),
                "usage": page_function(gallery, page_id),
                "gallery": f"{REPO}/blob/main/examples/gallery/src/pages/{family}.rs",
            })
    return data


def storage_prefix(example):
    with open(os.path.join(ROOT, "examples", example, "nsh.json")) as f:
        return f"nsh:{json.load(f)['id']}:"


def page_script(data, windows, crate, nsh):
    return ("".join(page_part("scripts", f"{name}.js") for name in SCRIPTS)
            .replace("__DATA__", json.dumps(data, ensure_ascii=False))
            .replace("__FAMILIES__", json.dumps([label for _, label in FAMILIES]))
            .replace("__BLOCKS__", json.dumps([{k: v for k, v in b.items() if k != "code"} for b in windows], ensure_ascii=False))
            .replace("__ICONS_JSON__", json.dumps(ICONS))
            .replace("__REPO__", REPO)
            .replace("__VERSION__", crate)
            .replace("__NSH__", nsh)
            .replace("__NSH_MINOR__", ".".join(nsh.split(".")[:2]))
            .replace("__NEW_APP__", NEW_APP)
            .replace("__PREFIX__", storage_prefix("gallery"))
            .replace("__BLOCKS_PREFIX__", storage_prefix("blocks")))


def locale_script(tr, written):
    shown = [{k: g[k] for k in ("id", "section", "title", "description", "date", "lang", "outdated")} for g in written]
    return "".join(f"const {name} = {json.dumps(value, ensure_ascii=False)};\n" for name, value in
                   [("LANG", tr.lang), ("STRINGS", tr.for_scripts()), ("ARTICLES", shown)])


def write_language(tr, out, data, windows, props, script, style, crate, nsh):
    guides, posts = articles.load("guides", tr.lang), articles.load("blog", tr.lang)
    written = guides + posts
    tr.use_script("".join(page_part("scripts", f"{name}.js") for name in SCRIPTS))
    for text in WORDS_FROM_DATA + [label for _, label in FAMILIES] + [x["description"] for x in data + windows] + [b["title"] for b in windows]:
        tr(text)
    template = (tr.markup(page_template())
                .replace("__LANG__", tr.lang)
                .replace("__SHARED__", tr.shared)
                .replace("__REPO__", html.escape(REPO))
                .replace("__VERSION__", crate)
                .replace("__NSH__", nsh)
                .replace("__SIDEBAR__", static_sidebar(tr, data, guides)))
    home = address(tr.lang, "")
    software = {
        "@type": "SoftwareSourceCode", "name": "nsh-shadcn", "description": tr(SUMMARY), "url": home,
        "codeRepository": REPO, "programmingLanguage": "Rust", "runtimePlatform": f"NSH {nsh}",
        "license": "https://opensource.org/licenses/MIT", "version": crate,
        "keywords": "shadcn/ui, shadcn, Rust, native UI, UI components, NSH, cross-platform, macOS, iOS, Android, Windows, Linux",
    }
    website = {"@type": "WebSite", "name": "nsh-shadcn", "url": home}
    og = SITE + "og.png" if os.path.exists(os.path.join(out, "og.png")) else None
    written_pages = []

    def write(rel, kind, title, description, ld, c=None, img=og, md=None, props=""):
        written_pages.append((rel, kind, title, description, ld, c, img, md, props))

    def collection(name, rel, kind="CollectionPage"):
        return {"@type": kind, "name": tr(name), "url": address(tr.lang, rel), "inLanguage": tr.lang, "isPartOf": software}

    write("", "intro", tr(TITLE_INTRO), tr(SUMMARY),
          {"@graph": [{**website, "description": tr(SUMMARY), "inLanguage": tr.lang}, software]})
    write("components", "components", tr(TITLE_COMPONENTS),
          tr("All {count} shadcn/ui components ported to Rust on NSH, each running live: buttons, forms, dialogs, menus, charts and more.",
             count=len(data)), collection("Components", "components"))
    write("blocks", "blocks", tr(TITLE_BLOCKS),
          tr("shadcn/ui's blocks ported to Rust on NSH: a dashboard, login and sign-up pages and sidebars, each live and one file to copy."),
          collection("Blocks", "blocks"), c=windows)
    for b in windows:
        write(b["id"], "block", block_title(tr, b), block_description(tr, b),
              {"@type": "TechArticle", "headline": block_title(tr, b), "description": block_description(tr, b),
               "url": address(tr.lang, b["id"]), "inLanguage": tr.lang, "codeRepository": REPO, "isPartOf": website},
              c=b, img=f"{SITE}thumbs/{b['id']}-light.webp")
    write("compare", "compare", tr(TITLE_COMPARE), tr(COMPARE_LEAD), collection("Compared with shadcn/ui", "compare"))
    write("blog", "blog", tr(TITLE_BLOG), tr(BLOG_LEAD), collection("Blog", "blog", "Blog"))
    for g in written:
        dated = {"@type": "BlogPosting", "datePublished": g["date"]} if g["date"] else {"@type": "TechArticle"}
        write(g["id"], "article", f"{g['title']} · nsh-shadcn", g["description"],
              {**dated, "headline": g["title"], "description": g["description"], "url": address(tr.lang, g["id"]),
               "inLanguage": g["lang"], "isPartOf": website},
              c=g, md=f"{SITE}{g['id']}.md")
    for c in data:
        rel = f"components/{c['id']}"
        url = address(tr.lang, rel)
        write(rel, "component", component_title(tr, c), component_description(tr, c), {
            "@graph": [
                {"@type": "TechArticle", "headline": component_title(tr, c), "description": component_description(tr, c),
                 "url": url, "about": c["title"], "inLanguage": tr.lang, "isPartOf": website, "codeRepository": REPO},
                {"@type": "BreadcrumbList", "itemListElement": [
                    {"@type": "ListItem", "position": 1, "name": tr("Docs"), "item": home},
                    {"@type": "ListItem", "position": 2, "name": tr("Components"), "item": address(tr.lang, "components")},
                    {"@type": "ListItem", "position": 3, "name": c["title"], "item": url}]},
            ]}, c=c, img=f"{SITE}thumbs/{c['id']}-light.webp" if c["thumb"] else og,
            md=f"{SITE}components/{c['id']}.md", props=props[c["id"]])

    mains = [static_main(tr, kind, data, c, props, posts) for _, kind, _, _, _, c, _, _, props in written_pages]
    locale = locale_script(tr, written)
    root = os.path.join(out, tr.folder)
    os.makedirs(root, exist_ok=True)
    with open(os.path.join(root, "locale.js"), "w") as f:
        f.write(locale)
    digest = hashlib.sha256((script + style + locale).encode()).hexdigest()[:12]
    template = template.replace("__PAGE_HASH__", digest)
    for (rel, _, title, description, ld, _, img, md, _), main in zip(written_pages, mains):
        path = os.path.join(root, rel, "index.html")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        meta = head(base="../" * len(rel.split("/")) if rel else "./", lang=tr.lang, rel=rel, title=title,
                    description=description, image=img, ld={"@context": "https://schema.org", **ld}, md=md)
        links = language_links(tr.lang, lambda lang: address(lang, rel)).replace("__ICON_check__", ICONS["check"])
        with open(path, "w") as f:
            f.write(template.replace("__LANGUAGES__", links).replace("__HEAD__", meta).replace("__MAIN__", main))
    for g in written:
        with open(os.path.join(root, g["id"], "content.html"), "w") as f:
            f.write(g["html"])
    return written


def lacking(tr, written):
    missing = [g["id"] for g in written if g["lang"] != tr.lang]
    outdated = [g["id"] for g in written if g["outdated"]]
    return {"texts": tr.untranslated(), "unused": tr.unused(), "articles": missing, "outdated": outdated}


def main():
    out = os.path.join(ROOT, "site")
    os.makedirs(out, exist_ok=True)
    data = component_data(out)
    windows = block_pages()
    crate, nsh = versions()
    script = page_script(data, windows, crate, nsh)
    style = "".join(page_part("styles", f"{name}.css") for name in STYLES)
    for name, text in [("page.js", script), ("page.css", style), ("favicon.svg", FAVICON)]:
        with open(os.path.join(out, name), "w") as f:
            f.write(text)
    md = markdown.load()
    for c in data:
        c["path"] = c["source"].removeprefix(f"{REPO}/blob/main/")
    props = {c["id"]: markdown.props_html(md, c) for c in data}
    report = {}
    for lang in LANGUAGES:
        tr = Translator(lang)
        report[lang] = lacking(tr, write_language(tr, out, data, windows, props, script, style, crate, nsh))
    for page_id, text in props.items():
        with open(os.path.join(out, "components", page_id, "props.html"), "w") as f:
            f.write(text)
    for old, new in articles.MOVED.items():
        os.makedirs(os.path.join(out, old), exist_ok=True)
        with open(os.path.join(out, old, "index.html"), "w") as f:
            f.write(articles.moved_page(new, SITE))
        with open(os.path.join(out, f"{old}.md"), "w") as f:
            f.write(f"This page moved to {SITE}{new}.md\n")
    for b in windows:
        with open(os.path.join(out, f"{b['id']}.rs"), "w") as f:
            f.write(b["code"])
    guides, posts = articles.load("guides"), articles.load("blog")
    write_seo_files(out, data, guides, posts, windows, crate, nsh, md)
    if "--untranslated" in sys.argv:
        print(json.dumps(report, ensure_ascii=False, indent=1))
        return
    print(f"{out}: index, components/, {len(guides)} guides, {len(posts)} blog posts and {len(data)} component pages "
          f"in {len(LANGUAGES)} languages, their Markdown, sitemap.xml, llms.txt, llms-full.txt")
    for lang, lacks in report.items():
        if any(lacks.values()):
            print(f"{lang}: " + ", ".join(f"{len(found)} {kind}" for kind, found in lacks.items() if found)
                  + " (tools/preview.py --untranslated)")


LOGO = ("M8 2h8a6 6 0 0 1 6 6v8a6 6 0 0 1-6 6H8a6 6 0 0 1-6-6V8a6 6 0 0 1 6-6Z"
        "M14.866 5.866a1.25 1.25 0 0 1 1.768 1.768l-9 9a1.25 1.25 0 0 1-1.768-1.768Z"
        "M16.366 11.866a1.25 1.25 0 0 1 1.768 1.768l-4.5 4.5a1.25 1.25 0 0 1-1.768-1.768Z")
FAVICON = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="2 2 20 20"><style>path{{fill:#0a0a0a}}@media(prefers-color-scheme:dark){{path{{fill:#fafafa}}}}</style><path fill-rule="evenodd" d="{LOGO}"/></svg>
"""

ICONS = {
    "logo": f'<svg viewBox="0 0 24 24" fill="currentColor"><path fill-rule="evenodd" d="{LOGO}"/></svg>',
    "search": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/></svg>',
    "github": '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M12 .3a12 12 0 0 0-3.8 23.4c.6.1.8-.3.8-.6v-2c-3.3.7-4-1.6-4-1.6-.6-1.4-1.4-1.8-1.4-1.8-1-.7.1-.7.1-.7 1.2.1 1.8 1.2 1.8 1.2 1 1.8 2.8 1.3 3.5 1 0-.8.4-1.3.7-1.6-2.7-.3-5.5-1.3-5.5-6 0-1.2.5-2.3 1.3-3.1-.2-.4-.6-1.6 0-3.2 0 0 1-.3 3.4 1.2a11.5 11.5 0 0 1 6 0C17.3 4.7 18.3 5 18.3 5c.7 1.6.2 2.9.1 3.2.8.8 1.3 1.9 1.3 3.2 0 4.6-2.8 5.6-5.5 5.9.5.4.9 1.1.9 2.2v3.3c0 .3.1.7.8.6A12 12 0 0 0 12 .3"/></svg>',
    "star": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m12 2 3.1 6.3 6.9 1-5 4.9 1.2 6.8-6.2-3.2L5.8 21 7 14.2 2 9.3l6.9-1L12 2Z"/></svg>',
    "sun": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M6.3 17.7l-1.4 1.4M19.1 4.9l-1.4 1.4"/></svg>',
    "moon": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>',
    "languages": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 8 6 6M4 14l6-6 2-3M2 5h12M7 2h1M22 22l-5-10-5 10M14 18h6"/></svg>',
    "menu": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6h16M4 12h16M4 18h16"/></svg>',
    "copy": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="8" y="8" width="14" height="14" rx="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>',
    "check": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>',
    "external": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/></svg>',
    "refresh": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 0 1 15-6.7L21 8M21 3v5h-5M21 12a9 9 0 0 1-15 6.7L3 16M3 21v-5h5"/></svg>',
    "left": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>',
    "right": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>',
    "arrow": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14M12 5l7 7-7 7"/></svg>',
    "info": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4M12 8h.01"/></svg>',
    "classes": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m16 18 6-6-6-6M8 6l-6 6 6 6"/></svg>',
    "native": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/></svg>',
    "rust": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2 2 7l10 5 10-5-10-5Z"/><path d="m2 17 10 5 10-5M2 12l10 5 10-5"/></svg>',
    "live": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 12h-4l-3 9L9 3l-3 9H2"/></svg>',
}


PAGE = os.path.join(HERE, "page")
STYLES = ["tokens", "header", "layout", "type", "buttons", "preview", "notes", "pager", "landing", "blog", "languages", "star-mascot", "blocks", "compare", "command-palette", "small-screens"]
SCRIPTS = ["shared", "routes", "highlight", "sidebar", "cards", "live-page", "blocks", "compare", "star-mascot", "pages", "articles", "live-demo", "events", "languages", "command-palette", "star-count"]


def page_part(*path):
    with open(os.path.join(PAGE, *path), encoding="utf-8") as f:
        return f.read()


def page_template():
    template = page_part("page.html").replace("__SCRIPT_THEME__", page_part("scripts", "theme-before-first-paint.js"))
    for name, svg in ICONS.items():
        template = template.replace(f"__ICON_{name}__", svg)
    return template


if __name__ == "__main__":
    main()
