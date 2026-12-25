#!/usr/bin/env python3
"""Writes the docs site's pages in site/: index.html, components/index.html and
components/<id>/index.html, one page per component, each with its own title,
description, canonical link and structured data, and its text in the HTML for
readers without the script (search engines, AI crawlers); then sitemap.xml,
llms.txt, llms-full.txt and a Markdown page per component, components/<id>.md
(tools/markdown.py). Every component runs live in its page: the
gallery's web build (`nsh package --target web`, in site/demo/) opens at the
component in an iframe, with how to use it and where NSH differs from the
browser beside it. Its landing page and component index show a card
per component from site/thumbs/ (tools/thumbs.py), when they are there.

The components and their order come from the gallery's pages
(examples/gallery/src/pages/<family>.rs). `tools/site.sh` builds the whole
site; serve site/ (GitHub Pages, or `python3 -m http.server -d site`).

    (cd examples/tsx && nsh check)   # writes the TSX types the Markdown pages show
    python3 tools/preview.py
"""

import html
import json
import os
import re

import markdown

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))
REPO = "https://github.com/caoxing9/nsh-shadcn"
# Where the site is served (GitHub Pages): canonical links, the sitemap and llms.txt use it.
SITE = "https://caoxing9.github.io/nsh-shadcn/"
# Makes a new app from templates/app (tools/new.sh, which tools/site.sh copies to the site).
NEW_APP = f"curl -fsSL {SITE}new.sh | sh -s my-app"
# The template's files llms-full.txt shows, in reading order: a whole app, which CI builds and tests.
TEMPLATE_FILES = ["src/lib.rs", "src/settings.rs", "src/pages/home.rs", "src/pages/tasks.rs", "src/pages/settings.rs",
                  "tests/app.test.tsx"]
PLATFORMS = "macOS, iOS, Android, Windows, Linux and the web"
SUMMARY = ("nsh-shadcn is shadcn/ui ported to Rust on NSH (Native Shell): every component of shadcn's new-york-v4 "
           "registry, with shadcn's own classes, variants and look, drawn with native views on "
           f"{PLATFORMS}. One crate that a Rust app calls and a TSX app imports.")
# IndexNow (https://www.indexnow.org): the site serves this key as <key>.txt, so a ping with it is
# trusted for every URL under SITE. Public by design. tools/indexnow.py sends the sitemap's URLs.
INDEXNOW_KEY = "c4ca25bdfc3e472db6391ffafed30306"
# Google Search Console's ownership check (the HTML tag method) for SITE. Public by design.
GOOGLE_SITE_VERIFICATION = "IzGLW4eCwQ5q7MOkgwIXWCkoSwIvsZJQ42Gne-7BWeU"
# Bing Webmaster Tools' ownership check (the meta tag method). Public by design.
BING_SITE_VERIFICATION = "462C260276890F8F309F82670EE64FF9"
TITLE_INTRO = "nsh-shadcn: shadcn/ui for Rust and native apps"
TITLE_COMPONENTS = "Components: every shadcn/ui component in Rust · nsh-shadcn"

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
    """The function that draws the page `page_id` in a gallery file: the one its
    `body:` names (a closure's inner call when it wraps it, `|| body(badge())`)."""
    m = re.search(r'id:\s*"%s",\s*title:\s*"[^"]+",\s*body(?::\s*([^}\n]+))?' % re.escape(page_id), src)
    if not m:
        return None
    if m.group(1) is None:  # `Page { id, title, body }`: the function is `body`
        m = re.match(r"(.*)", "body")
    names = re.findall(r"([a-z_][a-z0-9_]*)\s*(?=\(|,|$|\s*\})", m.group(1).strip().rstrip(","))
    defined = [n for n in names if re.search(r"\bfn %s\s*\(" % n, src)]
    if not defined:
        return None
    name = next((n for n in reversed(defined) if n != "body"), defined[-1])
    start = re.search(r"(?m)^(?:pub )?fn %s\s*\(" % name, src)
    if not start:
        return None
    # The doc comments above it, then the function to its closing brace.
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
    """The component's Rust file, if it has one of its own."""
    name = page_id.replace("-", "_")
    for path in (f"src/ui/{family}/{name}.rs", f"src/ui/{name}.rs"):
        if os.path.exists(os.path.join(ROOT, path)):
            return path
    return f"src/ui/{family}/mod.rs" if family != "button" else "src/ui/button.rs"


def adaptations(path):
    """The module doc's list of where NSH differs from shadcn (its `//! - ` items)."""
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



# Components shadcn has more of than the port: the docs page says what is left out.
PARTIAL = {}


def versions():
    """The crate's version and the NSH it is built on, from Cargo.toml."""
    toml = open(os.path.join(ROOT, "Cargo.toml")).read()
    crate = re.search(r'(?m)^version\s*=\s*"([^"]+)"', toml).group(1)
    nsh = re.search(r'(?m)^nsh-core\s*=\s*"([^"]+)"', toml).group(1)
    return crate, nsh


def component_title(c):
    return f"{c['title']}: shadcn/ui {c['title']} in Rust for native apps · nsh-shadcn"


def component_description(c):
    return (f"{c['description']} The shadcn/ui {c['title']} in Rust on NSH, with shadcn's classes and variants, "
            f"drawn with native views on {PLATFORMS}.").strip()


def head(*, base, url, title, description, image, ld, md=None):
    """The page's <head> lines that differ per page: <base> first, so every relative URL is from the site's root."""
    e = lambda v: html.escape(v, quote=True)
    lines = [
        f'<base href="{base}">',
        f"<title>{e(title)}</title>",
        f'<meta name="description" content="{e(description)}">',
        f'<link rel="canonical" href="{e(url)}">',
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
    # `</` cannot end the script early: JSON escapes it.
    lines.append('<script type="application/ld+json">%s</script>'
                 % json.dumps(ld, ensure_ascii=False).replace("</", "<\\/"))
    return "\n".join(lines)


def static_sidebar(data):
    """The sidebar as the script draws it, so the page has every link before (or without) the script."""
    out = ['<h4>Getting started</h4><a href="./">Introduction</a><a href="components/">All components</a>']
    for _, label in FAMILIES:
        out.append(f"<h4>{html.escape(label)}</h4>")
        out += [f'<a href="components/{c["id"]}/">{html.escape(c["title"])}</a>' for c in data if c["family"] == label]
    return "".join(out)


def static_list(data):
    return "<ul>" + "".join(
        f'<li><a href="components/{c["id"]}/">{html.escape(c["title"])}</a>: {html.escape(c["description"])}</li>'
        for c in data) + "</ul>"


def static_main(kind, data, c=None, props=""):
    """The page's text for readers without the script (search engines, AI crawlers); the script replaces it."""
    e = html.escape
    if kind == "intro":
        return (f'<div class="page"><div class="content"><h1>shadcn/ui, drawn natively.</h1>'
                f'<p class="lead">{e(SUMMARY)}</p>'
                f"<h2>Install</h2><pre><code>{e(NEW_APP)}   # a new Rust app\ncargo add nsh-shadcn   # a Rust app\nnsh add nsh-shadcn     # any NSH app, TSX included</code></pre>"
                f"<h2>Components</h2>{static_list(data)}</div></div>")
    if kind == "components":
        return (f'<div class="page"><div class="content"><h1>Components</h1>'
                f'<p class="lead">{len(data)} components of shadcn/ui\'s new-york-v4 in Rust, each running live on its page.</p>'
                f"{static_list(data)}</div></div>")
    notes = ("<h2>Where NSH differs</h2><ul>" + "".join(f"<li>{e(n)}</li>" for n in c["notes"]) + "</ul>") if c["notes"] else ""
    usage = f"<h2>Rust</h2><pre><code>{e(c['usage'])}</code></pre>" if c["usage"] else ""
    partial = f"<p>{e(c['partial'])}</p>" if c["partial"] else ""
    tsx = f"<h2>TSX</h2><pre><code>{e(c['tsx'])}</code></pre>"
    props = f"<h2>Props and events</h2>{props}" if props else ""
    return (f'<div class="page"><div class="content"><p><a href="components/">Components</a> / {e(c["family"])}</p>'
            f'<h1>{e(c["title"])}</h1><p class="lead">{e(component_description(c))}</p>{partial}'
            f'<p><a href="{e(c["source"])}">Source</a> · <a href="{e(c["shadcn"])}">shadcn/ui docs</a> · '
            f'<a href="components/{c["id"]}.md">Markdown</a></p>'
            f"<h2>Installation</h2><pre><code>cargo add nsh-shadcn</code></pre>{usage}{tsx}{props}{notes}</div></div>")


def template_text():
    """The starter's code for llms-full.txt: how the components make a whole app."""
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
    """The built-in icons' names, and how to use others."""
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


def write_seo_files(out, data, crate, nsh, md):
    """sitemap.xml, llms.txt and llms-full.txt (https://llmstxt.org). No robots.txt: crawlers read it only at the
    host's root, which a GitHub Pages project site does not own; submit the sitemap in Search Console instead."""
    urls = [SITE, SITE + "components/"] + [f"{SITE}components/{c['id']}/" for c in data]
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
  (its source: {REPO}/tree/main/templates/app)."""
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
- [Built-in icons]({SITE}icons.md): their names, and how to use other icons
- [Full text for LLMs]({SITE}llms-full.txt): a whole app, then every page below in one file; long, so prefer the pages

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
        # One document: each page's headings go a level down.
        fences = re.split(r"(?ms)(^```.*?^```$)", text)
        parts.append("".join(t if t.startswith("```") else re.sub(r"(?m)^#", "##", t) for t in fences))
    with open(os.path.join(out, "icons.md"), "w") as f:
        f.write(icons_text().replace("## ", "# ", 1))
    with open(os.path.join(out, "llms-full.txt"), "w") as f:
        f.write("\n".join(parts))


def main():
    descriptions = json.load(open(os.path.join(HERE, "descriptions.json")))
    out = os.path.join(ROOT, "site")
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
    paths = {c["id"]: c["source"].removeprefix(f"{REPO}/blob/main/") for c in data}
    md = markdown.load()
    os.makedirs(out, exist_ok=True)
    app_id = json.load(open(os.path.join(ROOT, "examples/gallery/nsh.json")))["id"]
    crate, nsh = versions()
    page = (TEMPLATE.replace("__DATA__", json.dumps(data, ensure_ascii=False))
            .replace("__FAMILIES__", json.dumps([label for _, label in FAMILIES]))
            .replace("__REPO__", html.escape(REPO))
            .replace("__VERSION__", crate)
            .replace("__NSH__", nsh)
            .replace("__NSH_MINOR__", ".".join(nsh.split(".")[:2]))
            .replace("__COUNT__", str(len(data)))
            .replace("__NEW_APP__", NEW_APP)
            .replace("__PREFIX__", f"nsh:{app_id}:"))
    page = (page.replace("__TITLE_INTRO__", json.dumps(TITLE_INTRO))
            .replace("__TITLE_COMPONENTS__", json.dumps(TITLE_COMPONENTS))
            .replace("__SIDEBAR__", static_sidebar(data)))
    image = lambda c: f"{SITE}thumbs/{c['id']}-light.webp" if c["thumb"] else og
    software = {
        "@type": "SoftwareSourceCode", "name": "nsh-shadcn", "description": SUMMARY, "url": SITE,
        "codeRepository": REPO, "programmingLanguage": "Rust", "runtimePlatform": f"NSH {nsh}",
        "license": "https://opensource.org/licenses/MIT", "version": crate,
        "keywords": "shadcn/ui, shadcn, Rust, native UI, UI components, NSH, cross-platform, macOS, iOS, Android, Windows, Linux",
    }

    def write(rel, base, kind, title, description, ld, c=None, img=None, md=None, props=""):
        path = os.path.join(out, rel, "index.html")
        os.makedirs(os.path.dirname(path), exist_ok=True)
        url = SITE + rel + ("/" if rel else "")
        meta = head(base=base, url=url, title=title, description=description, image=img,
                    ld={"@context": "https://schema.org", **ld}, md=md)
        with open(path, "w") as f:
            f.write(page.replace("__HEAD__", meta).replace("__MAIN__", static_main(kind, data, c, props)))

    og = SITE + "og.png" if os.path.exists(os.path.join(out, "og.png")) else None
    write("", "./", "intro", TITLE_INTRO, SUMMARY,
          {"@graph": [{"@type": "WebSite", "name": "nsh-shadcn", "url": SITE, "description": SUMMARY}, software]},
          img=og)
    write("components", "../", "components", TITLE_COMPONENTS,
          f"All {len(data)} shadcn/ui components ported to Rust on NSH, each running live: buttons, forms, dialogs, menus, charts and more.",
          {"@type": "CollectionPage", "name": "Components", "url": SITE + "components/", "isPartOf": software},
          img=og)
    for c in data:
        url = f"{SITE}components/{c['id']}/"
        c["path"] = paths[c["id"]]
        props = markdown.props_html(md, c)
        write(f"components/{c['id']}", "../../", "component", component_title(c), component_description(c), {
            "@graph": [
                {"@type": "TechArticle", "headline": f"{c['title']} (shadcn/ui in Rust)", "description": component_description(c),
                 "url": url, "about": c["title"], "isPartOf": {"@type": "WebSite", "name": "nsh-shadcn", "url": SITE},
                 "codeRepository": REPO},
                {"@type": "BreadcrumbList", "itemListElement": [
                    {"@type": "ListItem", "position": 1, "name": "Docs", "item": SITE},
                    {"@type": "ListItem", "position": 2, "name": "Components", "item": SITE + "components/"},
                    {"@type": "ListItem", "position": 3, "name": c["title"], "item": url}]},
            ]}, c=c, img=image(c), md=f"{SITE}components/{c['id']}.md", props=props)
        # The script puts it in the page it draws.
        with open(os.path.join(out, "components", c["id"], "props.html"), "w") as f:
            f.write(props)
    write_seo_files(out, data, crate, nsh, md)
    print(f"{out}: index, components/ and {len(data)} component pages, their Markdown, sitemap.xml, llms.txt, llms-full.txt")


ICONS = {
    "logo": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="4"/><path d="m8 9 3 3-3 3"/><path d="M13 15h3"/></svg>',
    "search": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><path d="m21 21-4.3-4.3"/></svg>',
    "github": '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M12 .3a12 12 0 0 0-3.8 23.4c.6.1.8-.3.8-.6v-2c-3.3.7-4-1.6-4-1.6-.6-1.4-1.4-1.8-1.4-1.8-1-.7.1-.7.1-.7 1.2.1 1.8 1.2 1.8 1.2 1 1.8 2.8 1.3 3.5 1 0-.8.4-1.3.7-1.6-2.7-.3-5.5-1.3-5.5-6 0-1.2.5-2.3 1.3-3.1-.2-.4-.6-1.6 0-3.2 0 0 1-.3 3.4 1.2a11.5 11.5 0 0 1 6 0C17.3 4.7 18.3 5 18.3 5c.7 1.6.2 2.9.1 3.2.8.8 1.3 1.9 1.3 3.2 0 4.6-2.8 5.6-5.5 5.9.5.4.9 1.1.9 2.2v3.3c0 .3.1.7.8.6A12 12 0 0 0 12 .3"/></svg>',
    "sun": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M6.3 17.7l-1.4 1.4M19.1 4.9l-1.4 1.4"/></svg>',
    "moon": '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>',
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


TEMPLATE = r"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
__HEAD__
<link rel="icon" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%23171717' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3E%3Crect x='3' y='3' width='18' height='18' rx='4'/%3E%3Cpath d='m8 9 3 3-3 3'/%3E%3Cpath d='M13 15h3'/%3E%3C/svg%3E">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@400;500&display=swap" rel="stylesheet">
<script>
  // Before the first paint, so a dark page does not flash light.
  (function () {
    var saved = localStorage.getItem("docs:theme");
    var dark = saved ? saved === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
    if (dark) document.documentElement.classList.add("dark");
  })();
</script>
<style>
:root {
  --background: #ffffff; --foreground: #0a0a0a; --card: #ffffff; --muted: #f5f5f5; --muted-foreground: #737373;
  --border: #e5e5e5; --accent: #f5f5f5; --primary: #171717; --primary-foreground: #fafafa; --ring: #a1a1a1;
  --code: #fafafa; --frame: #ffffff; --overlay: rgba(0, 0, 0, .4); --header: rgba(255, 255, 255, .8);
  --kw: #cf222e; --st: #0a3069; --fn: #8250df; --ty: #953800; --nu: #0550ae; --cm: #6e7781; --at: #116329;
  --sans: "Geist", -apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif;
  --mono: "Geist Mono", ui-monospace, SFMono-Regular, Menlo, monospace;
  color-scheme: light;
}
.dark {
  --background: #0a0a0a; --foreground: #fafafa; --card: #0f0f0f; --muted: #1c1c1c; --muted-foreground: #a1a1a1;
  --border: rgba(255, 255, 255, .1); --accent: #1f1f1f; --primary: #e5e5e5; --primary-foreground: #171717; --ring: #737373;
  --code: #111111; --frame: #0a0a0a; --overlay: rgba(0, 0, 0, .6); --header: rgba(10, 10, 10, .75);
  --kw: #ff7b72; --st: #a5d6ff; --fn: #d2a8ff; --ty: #ffa657; --nu: #79c0ff; --cm: #8b949e; --at: #7ee787;
  color-scheme: dark;
}
* { box-sizing: border-box; }
html { scroll-padding-top: 80px; }
body {
  margin: 0; font: 14px/1.6 var(--sans); background: var(--background); color: var(--foreground);
  -webkit-font-smoothing: antialiased; -moz-osx-font-smoothing: grayscale; text-rendering: optimizeLegibility;
}
a { color: inherit; }
svg { width: 16px; height: 16px; flex: none; }
button { font: inherit; color: inherit; }
::selection { background: var(--foreground); color: var(--background); }
:focus-visible { outline: 2px solid var(--ring); outline-offset: 2px; border-radius: 6px; }

/* ---- Header ---------------------------------------------------------- */
.site-header {
  position: sticky; top: 0; z-index: 40; height: 56px; background: var(--header);
  backdrop-filter: saturate(180%) blur(12px); -webkit-backdrop-filter: saturate(180%) blur(12px);
  border-bottom: 1px solid var(--border);
}
.container { max-width: 1440px; margin: 0 auto; padding: 0 24px; }
.header-inner { height: 100%; display: flex; align-items: center; gap: 4px; }
.logo { display: flex; align-items: center; gap: 8px; font-weight: 600; text-decoration: none; margin-right: 16px; }
.logo svg { width: 22px; height: 22px; }
.top-nav { display: flex; gap: 2px; }
.top-nav a {
  padding: 6px 10px; border-radius: 6px; text-decoration: none; color: var(--muted-foreground);
  font-weight: 500; transition: color .15s;
}
.top-nav a:hover, .top-nav a.active { color: var(--foreground); }
.spacer { flex: 1; }
.search-btn {
  display: flex; align-items: center; gap: 8px; height: 34px; width: 260px; padding: 0 6px 0 10px;
  border: 1px solid var(--border); border-radius: 8px; background: var(--muted); color: var(--muted-foreground);
  cursor: pointer; margin-right: 6px; transition: border-color .15s;
}
.search-btn:hover { border-color: var(--ring); }
.search-btn span { flex: 1; text-align: left; font-size: 13.5px; }
kbd {
  font: 500 11px/1 var(--sans); padding: 4px 6px; border-radius: 5px; border: 1px solid var(--border);
  background: var(--background); color: var(--muted-foreground);
}
.icon-btn {
  display: inline-flex; align-items: center; justify-content: center; width: 34px; height: 34px;
  border-radius: 8px; border: 0; background: transparent; cursor: pointer; color: var(--foreground);
  text-decoration: none; transition: background .15s;
}
.icon-btn:hover { background: var(--accent); }
.version {
  font: 500 12px/1 var(--mono); padding: 5px 8px; border-radius: 999px; border: 1px solid var(--border);
  color: var(--muted-foreground); text-decoration: none; margin-right: 6px; white-space: nowrap;
}
.version:hover { color: var(--foreground); }
.menu-btn { display: none; margin-right: 4px; }
.icon-btn > span { display: inline-flex; }
.dark .sun-icon, html:not(.dark) .moon-icon { display: none; }

/* ---- Layout ---------------------------------------------------------- */
.layout { display: grid; grid-template-columns: 232px minmax(0, 1fr); gap: 40px; }
.sidebar {
  position: sticky; top: 56px; height: calc(100vh - 56px); overflow-y: auto; padding: 24px 8px 40px 0;
  scrollbar-width: thin;
}
.sidebar h4 {
  margin: 20px 0 4px; padding: 0 10px; font-size: 12px; font-weight: 500; color: var(--muted-foreground);
  display: flex; justify-content: space-between;
}
.sidebar h4:first-child { margin-top: 0; }
.sidebar a {
  display: flex; align-items: center; gap: 8px; padding: 5px 10px; border-radius: 6px;
  text-decoration: none; font-size: 13.5px; color: var(--foreground); opacity: .82;
  transition: background .12s, opacity .12s;
}
.sidebar a:hover { background: var(--accent); opacity: 1; }
.sidebar a.active { background: var(--accent); font-weight: 500; opacity: 1; }
.dot { width: 6px; height: 6px; border-radius: 50%; background: #f59e0b; flex: none; }
.scrim { display: none; }
main { min-width: 0; padding: 32px 0 80px; }
.page { display: grid; grid-template-columns: minmax(0, 1fr) 200px; gap: 48px; }
.page.wide { grid-template-columns: minmax(0, 1fr); }
.content { min-width: 0; max-width: 960px; }
.page.wide .content { max-width: 1120px; }
.toc { position: sticky; top: 88px; align-self: start; font-size: 13px; }
.toc p { margin: 0 0 8px; font-weight: 500; }
.toc a { display: block; padding: 4px 0; color: var(--muted-foreground); text-decoration: none; cursor: pointer; }
.toc a:hover { color: var(--foreground); }

/* ---- Type ------------------------------------------------------------ */
.crumbs { display: flex; align-items: center; gap: 6px; font-size: 13.5px; color: var(--muted-foreground); margin-bottom: 10px; }
.crumbs a { text-decoration: none; } .crumbs a:hover { color: var(--foreground); }
.crumbs svg { width: 14px; height: 14px; }
h1 { margin: 0; font-size: 32px; line-height: 1.2; font-weight: 700; letter-spacing: -0.025em; }
.lead { margin: 10px 0 0; font-size: 16.5px; color: var(--muted-foreground); max-width: 720px; text-wrap: pretty; }
h2 {
  margin: 48px 0 14px; padding-bottom: 8px; font-size: 22px; line-height: 1.3; font-weight: 600;
  letter-spacing: -0.02em; border-bottom: 1px solid var(--border);
}
h3 { margin: 28px 0 10px; font-size: 17px; font-weight: 600; letter-spacing: -0.01em; }
p { margin: 0 0 14px; }
.prose p, .prose li { color: var(--muted-foreground); max-width: 760px; text-wrap: pretty; }
.prose p b, .prose li b { color: var(--foreground); font-weight: 500; }
.prose a { text-underline-offset: 3px; text-decoration-color: var(--ring); }
code {
  font: 500 12.5px/1.4 var(--mono); background: var(--muted); padding: 2px 5px; border-radius: 5px;
  color: var(--foreground); overflow-wrap: anywhere;
}

/* ---- Buttons, badges ------------------------------------------------- */
.btn {
  display: inline-flex; align-items: center; justify-content: center; gap: 6px; height: 34px; padding: 0 14px;
  border-radius: 8px; border: 1px solid var(--border); background: var(--background); color: var(--foreground);
  font-weight: 500; font-size: 13.5px; cursor: pointer; text-decoration: none; white-space: nowrap;
  transition: background .15s, border-color .15s, opacity .15s;
}
.btn:hover { background: var(--accent); }
.btn.primary { background: var(--primary); color: var(--primary-foreground); border-color: var(--primary); }
.btn.primary:hover { opacity: .9; }
.btn.lg { height: 40px; padding: 0 20px; font-size: 14px; }
.btn.sm { height: 30px; padding: 0 10px; font-size: 13px; gap: 5px; }
.btn svg { width: 15px; height: 15px; }
.badge {
  display: inline-flex; align-items: center; gap: 6px; padding: 2px 9px; border-radius: 999px; font-size: 12px;
  font-weight: 500; border: 1px solid var(--border); color: var(--muted-foreground);
}
.badge.warn { color: #b45309; border-color: rgba(245, 158, 11, .35); background: rgba(245, 158, 11, .08); }
.dark .badge.warn { color: #fbbf24; }
.actions { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; margin-top: 18px; }

/* ---- Tabs, preview, code --------------------------------------------- */
.tabs { display: flex; gap: 20px; border-bottom: 1px solid var(--border); margin-top: 28px; }
.tab {
  position: relative; padding: 8px 0 10px; border: 0; background: none; cursor: pointer; font-weight: 500;
  color: var(--muted-foreground); transition: color .15s;
}
.tab:hover { color: var(--foreground); }
.tab[aria-selected="true"] { color: var(--foreground); }
.tab[aria-selected="true"]::after {
  content: ""; position: absolute; left: 0; right: 0; bottom: -1px; height: 2px; border-radius: 2px; background: var(--foreground);
}
.panel { margin-top: 16px; }
.preview { border: 1px solid var(--border); border-radius: 12px; overflow: hidden; background: var(--frame); }
.preview-bar {
  display: flex; align-items: center; gap: 8px; height: 44px; padding: 0 8px 0 14px;
  border-bottom: 1px solid var(--border); background: var(--card); font-size: 12.5px; color: var(--muted-foreground);
}
.preview-bar .live-dot { width: 7px; height: 7px; border-radius: 50%; background: #22c55e; box-shadow: 0 0 0 3px rgba(34, 197, 94, .18); }
.preview-bar .icon-btn { width: 30px; height: 30px; color: var(--muted-foreground); }
.preview-bar .icon-btn:hover { color: var(--foreground); }
.stage { position: relative; height: 640px; }
.stage iframe { display: block; width: 100%; height: 100%; border: 0; background: var(--frame); }
/* Until the gallery draws: the component's picture (its card's), so the page is never blank. */
.loading { position: absolute; inset: 0; background: var(--frame); transition: opacity .15s; }
.loading.done { opacity: 0; pointer-events: none; }
.loading img { position: absolute; inset: 0; margin: auto; width: 400px; max-width: 100%; }
.loading p {
  position: absolute; left: 0; right: 0; bottom: 20px; margin: 0; display: flex; align-items: center;
  justify-content: center; gap: 10px; color: var(--muted-foreground); font-size: 13px;
}
.loading .spinner { width: 14px; height: 14px; }
.spinner {
  width: 22px; height: 22px; border-radius: 50%; border: 2px solid var(--border); border-top-color: var(--foreground);
  animation: spin .8s linear infinite;
}
@keyframes spin { to { transform: rotate(360deg); } }
.codeblock { position: relative; }
.codeblock .copy { position: absolute; top: 8px; right: 8px; z-index: 1; opacity: .9; }
.codeblock .copy.icon-btn { width: 30px; height: 30px; background: var(--code); border: 1px solid var(--border); color: var(--muted-foreground); }
.codeblock .copy.icon-btn:hover { color: var(--foreground); }
.codeblock .label {
  display: flex; align-items: center; height: 40px; padding: 0 14px; font: 500 12.5px var(--mono); color: var(--muted-foreground);
  border: 1px solid var(--border); border-bottom: 0; border-radius: 10px 10px 0 0; background: var(--code);
}
.codeblock .label + pre { margin-top: 0; border-top-left-radius: 0; border-top-right-radius: 0; }
.codeblock .label + pre + .copy { top: 5px; }
pre {
  margin: 0; padding: 16px 18px; border-radius: 10px; border: 1px solid var(--border); background: var(--code);
  overflow: auto; font: 13px/1.65 var(--mono); max-height: 620px; tab-size: 4; scrollbar-width: thin;
}
pre code { background: none; padding: 0; font: inherit; overflow-wrap: normal; }
.kw { color: var(--kw); } .st { color: var(--st); } .fn { color: var(--fn); } .ty { color: var(--ty); }
.nu { color: var(--nu); } .cm { color: var(--cm); font-style: italic; } .at { color: var(--at); }
.prose pre { margin: 10px 0 18px; }
.install-tabs { display: flex; gap: 4px; padding: 4px; border-radius: 10px 10px 0 0; border: 1px solid var(--border); border-bottom: 0; background: var(--code); }
.install-tabs button {
  height: 28px; padding: 0 10px; border: 0; border-radius: 6px; background: none; cursor: pointer;
  font: 500 12.5px var(--mono); color: var(--muted-foreground);
}
.install-tabs button[aria-selected="true"] { background: var(--background); color: var(--foreground); box-shadow: 0 0 0 1px var(--border); }
#install-code pre { margin: 0; border-top-left-radius: 0; border-top-right-radius: 0; }

/* ---- Callout, notes -------------------------------------------------- */
.callout {
  display: flex; gap: 12px; padding: 14px 16px; border-radius: 10px; border: 1px solid var(--border);
  background: var(--card); margin: 16px 0;
}
.callout svg { margin-top: 3px; color: var(--muted-foreground); }
.callout p { margin: 0; color: var(--muted-foreground); }
.props h3 { margin: 32px 0 4px; font-size: 16px; font-weight: 600; }
.props p { margin: 0 0 12px; color: var(--muted-foreground); font-size: 14px; }
.props .table { overflow-x: auto; border: 1px solid var(--border); border-radius: 12px; margin-bottom: 12px; }
.props table { width: 100%; border-collapse: collapse; font-size: 13px; }
.props th, .props td { padding: 8px 12px; text-align: left; vertical-align: top; }
.props th { font-weight: 500; color: var(--muted-foreground); white-space: nowrap; }
.props td { border-top: 1px solid var(--border); }
.props td:last-child { min-width: 260px; }
.props td code { font-size: 12px; word-break: normal; overflow-wrap: normal; }
.props td:first-child { white-space: nowrap; }
.notes { margin: 0; padding: 0; list-style: none; border: 1px solid var(--border); border-radius: 12px; overflow: hidden; }
.notes li {
  position: relative; padding: 12px 16px 12px 36px; color: var(--muted-foreground); border-top: 1px solid var(--border);
  text-wrap: pretty;
}
.notes li:first-child { border-top: 0; }
.notes li::before {
  content: ""; position: absolute; left: 17px; top: 21px; width: 6px; height: 6px; border-radius: 50%; background: var(--ring);
}

/* ---- Pager ----------------------------------------------------------- */
.pager { display: flex; justify-content: space-between; gap: 12px; margin-top: 56px; }
.pager a {
  display: flex; flex-direction: column; gap: 2px; min-width: 0; max-width: 48%; padding: 12px 16px;
  border: 1px solid var(--border); border-radius: 10px; text-decoration: none; transition: background .15s;
}
.pager a:hover { background: var(--accent); }
.pager a.next { margin-left: auto; text-align: right; }
.pager small { color: var(--muted-foreground); font-size: 12.5px; display: flex; align-items: center; gap: 4px; }
.pager a.next small { justify-content: flex-end; }
.pager small svg { width: 14px; height: 14px; }
.pager span { font-weight: 500; }

/* ---- Landing --------------------------------------------------------- */
.hero { padding: 40px 0 8px; }
.announce {
  display: inline-flex; align-items: center; gap: 8px; padding: 4px 6px 4px 4px; border-radius: 999px;
  border: 1px solid var(--border); text-decoration: none; font-size: 13px; transition: background .15s;
}
.announce:hover { background: var(--accent); }
.announce b { padding: 2px 8px; border-radius: 999px; background: var(--primary); color: var(--primary-foreground); font-weight: 500; font-size: 12px; }
.announce svg { width: 14px; height: 14px; color: var(--muted-foreground); }
.hero h1 { margin-top: 22px; font-size: clamp(34px, 5vw, 52px); line-height: 1.05; letter-spacing: -0.035em; max-width: 760px; }
.hero .lead { font-size: 18px; max-width: 680px; margin-top: 16px; }
.hero .actions { margin-top: 28px; }
.install { margin-top: 36px; max-width: 640px; }
.platforms { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 22px; }
.features { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; margin-top: 56px; }
.feature { padding: 18px; border: 1px solid var(--border); border-radius: 12px; background: var(--card); }
.feature .ic {
  display: inline-flex; align-items: center; justify-content: center; width: 34px; height: 34px; border-radius: 8px;
  border: 1px solid var(--border); background: var(--background); margin-bottom: 14px;
}
.feature h3 { margin: 0 0 6px; font-size: 14.5px; }
.feature p { margin: 0; font-size: 13.5px; color: var(--muted-foreground); text-wrap: pretty; }
.section-head { display: flex; align-items: end; justify-content: space-between; gap: 16px; margin: 64px 0 18px; }
.section-head h2 { margin: 0; padding: 0; border: 0; }
.section-head p { margin: 4px 0 0; color: var(--muted-foreground); }
.filters { display: flex; flex-wrap: wrap; gap: 6px; margin: 4px 0 18px; }
.filters button {
  height: 30px; padding: 0 12px; border-radius: 999px; border: 1px solid var(--border); background: var(--background);
  cursor: pointer; font-size: 13px; font-weight: 500; color: var(--muted-foreground); transition: all .15s;
}
.filters button:hover { color: var(--foreground); }
.filters button[aria-pressed="true"] { background: var(--primary); border-color: var(--primary); color: var(--primary-foreground); }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(250px, 1fr)); gap: 16px; }
.card {
  display: flex; flex-direction: column; border: 1px solid var(--border); border-radius: 12px; overflow: hidden;
  text-decoration: none; background: var(--card); transition: border-color .2s, transform .2s, box-shadow .2s;
}
.card:hover { border-color: var(--ring); transform: translateY(-2px); box-shadow: 0 8px 24px -12px rgba(0, 0, 0, .25); }
.card .shot { position: relative; aspect-ratio: 8 / 5; background: var(--frame); border-bottom: 1px solid var(--border); overflow: hidden; }
.card .shot img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; transition: transform .3s; }
.card:hover .shot img { transform: scale(1.03); }
.dark img.light, html:not(.dark) img.dark-img { display: none; }
.card .meta { padding: 12px 14px 14px; }
.card .meta div { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.card .meta b { font-weight: 600; font-size: 14px; }
.card .meta small { color: var(--muted-foreground); font-size: 12px; }
.card .meta p { margin: 4px 0 0; font-size: 12.5px; line-height: 1.5; color: var(--muted-foreground); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }

/* ---- Command palette ------------------------------------------------- */
.cmdk { position: fixed; inset: 0; z-index: 60; display: flex; align-items: flex-start; justify-content: center; padding-top: 12vh; }
.cmdk[hidden] { display: none; }
.cmdk-backdrop { position: absolute; inset: 0; background: var(--overlay); backdrop-filter: blur(2px); animation: fade .15s; }
.cmdk-panel {
  position: relative; width: min(600px, calc(100vw - 32px)); border-radius: 14px; border: 1px solid var(--border);
  background: var(--background); box-shadow: 0 24px 64px -16px rgba(0, 0, 0, .4); overflow: hidden; animation: pop .15s;
}
@keyframes fade { from { opacity: 0; } }
@keyframes pop { from { opacity: 0; transform: scale(.97) translateY(-6px); } }
.cmdk-input { display: flex; align-items: center; gap: 10px; padding: 0 14px; border-bottom: 1px solid var(--border); color: var(--muted-foreground); }
.cmdk-input input { flex: 1; height: 50px; border: 0; outline: 0; background: none; font: inherit; font-size: 15px; color: var(--foreground); }
.cmdk-list { max-height: min(420px, 60vh); overflow-y: auto; padding: 6px; scrollbar-width: thin; }
.cmdk-list h5 { margin: 8px 10px 4px; font-size: 12px; font-weight: 500; color: var(--muted-foreground); }
.cmdk-item { display: flex; align-items: center; gap: 10px; padding: 8px 10px; border-radius: 8px; cursor: pointer; text-decoration: none; }
.cmdk-item span { font-weight: 500; white-space: nowrap; }
.cmdk-item small { color: var(--muted-foreground); font-size: 12.5px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.cmdk-item.selected { background: var(--accent); }
.cmdk-empty { padding: 32px; text-align: center; color: var(--muted-foreground); }
.cmdk-foot { display: flex; gap: 14px; padding: 8px 14px; border-top: 1px solid var(--border); font-size: 12px; color: var(--muted-foreground); }
.cmdk-foot span { display: flex; align-items: center; gap: 5px; }

footer { border-top: 1px solid var(--border); padding: 24px 0; color: var(--muted-foreground); font-size: 13px; }
footer .container { display: flex; flex-wrap: wrap; gap: 8px 24px; justify-content: space-between; }
footer a { text-underline-offset: 3px; }

/* ---- Small screens --------------------------------------------------- */
@media (max-width: 1279px) { .page { grid-template-columns: minmax(0, 1fr); } .toc { display: none; } }
@media (max-width: 1023px) {
  .layout { grid-template-columns: minmax(0, 1fr); }
  .menu-btn { display: inline-flex; }
  .top-nav, .version { display: none; }
  .sidebar {
    position: fixed; top: 56px; left: 0; bottom: 0; height: auto; width: 280px; z-index: 50; padding: 20px 14px;
    background: var(--background); border-right: 1px solid var(--border); transform: translateX(-100%);
    transition: transform .2s ease;
  }
  body.nav-open .sidebar { transform: none; }
  body.nav-open .scrim { display: block; position: fixed; inset: 56px 0 0; z-index: 45; background: var(--overlay); }
  .features { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
@media (max-width: 640px) {
  .container { padding: 0 16px; }
  .search-btn { width: auto; } .search-btn span, .search-btn kbd { display: none; }
  .features { grid-template-columns: minmax(0, 1fr); }
  .stage { height: 560px; }
  h1 { font-size: 28px; }
}
@media (prefers-reduced-motion: reduce) { * { transition: none !important; animation: none !important; } }
</style>
</head>
<body>
<header class="site-header">
  <div class="container header-inner">
    <button class="icon-btn menu-btn" id="menu" aria-label="Open the menu">__ICON_menu__</button>
    <a class="logo" href="./">__ICON_logo__<span>nsh-shadcn</span></a>
    <nav class="top-nav" aria-label="Site">
      <a href="./" data-nav="docs">Docs</a>
      <a href="components/" data-nav="components">Components</a>
      <a href="__REPO__/releases">Changelog</a>
    </nav>
    <div class="spacer"></div>
    <button class="search-btn" id="open-search" aria-label="Search components">__ICON_search__<span>Search components…</span><kbd>⌘K</kbd></button>
    <a class="version" href="__REPO__/releases/tag/v__VERSION__" title="nsh-shadcn __VERSION__ on NSH __NSH__">v__VERSION__</a>
    <a class="icon-btn" href="__REPO__" aria-label="GitHub">__ICON_github__</a>
    <button class="icon-btn" id="theme" aria-label="Toggle the theme"><span class="sun-icon">__ICON_sun__</span><span class="moon-icon">__ICON_moon__</span></button>
  </div>
</header>
<div class="container layout">
  <aside class="sidebar" id="sidebar" aria-label="Components">__SIDEBAR__</aside>
  <div class="scrim" id="scrim"></div>
  <main id="main">__MAIN__</main>
</div>
<footer>
  <div class="container">
    <span>nsh-shadcn __VERSION__ on <a href="https://nsh.dev">NSH</a> __NSH__ · MIT · Components after <a href="https://ui.shadcn.com">shadcn/ui</a>; not affiliated with it.</span>
    <span><a href="__REPO__">Source on GitHub</a> · <a href="https://crates.io/crates/nsh-shadcn">crates.io</a></span>
  </div>
</footer>
<div class="cmdk" id="cmdk" hidden>
  <div class="cmdk-backdrop" id="cmdk-backdrop"></div>
  <div class="cmdk-panel" role="dialog" aria-modal="true" aria-label="Search components">
    <div class="cmdk-input">__ICON_search__<input id="cmdk-q" placeholder="Search components…" autocomplete="off" spellcheck="false"><kbd>Esc</kbd></div>
    <div class="cmdk-list" id="cmdk-list" role="listbox"></div>
    <div class="cmdk-foot"><span><kbd>↑</kbd><kbd>↓</kbd> to move</span><span><kbd>↵</kbd> to open</span></div>
  </div>
</div>
<script>
const DATA = __DATA__;
const FAMILIES = __FAMILIES__;
const REPO = "__REPO__";
const PREFIX = "__PREFIX__";
const ICON = __ICONS_JSON__;
const TITLES = {
  intro: __TITLE_INTRO__,
  components: __TITLE_COMPONENTS__,
  component: (c) => `${c.title}: shadcn/ui ${c.title} in Rust for native apps · nsh-shadcn`,
};
const $ = (s, el = document) => el.querySelector(s);
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
// A module doc's item: rustdoc links (`[`Field`]`) first, then code spans.
const inline = (s) => esc(String(s).replace(/\[`([^`]+)`\](?:\([^)]*\))?/g, "`$1`")).replace(/`([^`]+)`/g, "<code>$1</code>");
const state = { route: null, tab: "preview", filter: "All" };
const isDark = () => document.documentElement.classList.contains("dark");

// ---- Routes: a real page per component (components/<id>/), for links and search engines ----
// Every route is a static file (tools/preview.py writes them), and each sets <base> to the site's root.
const ROOT_PATH = new URL(document.baseURI).pathname;
const link = (id) => !id || id === "intro" ? "./" : id === "components" ? "components/" : `components/${id}/`;
function routeFromLocation() {
  const rest = location.pathname.startsWith(ROOT_PATH) ? location.pathname.slice(ROOT_PATH.length) : "";
  const m = rest.match(/^components\/([a-z0-9-]+)\/?(?:index\.html)?$/);
  if (m && DATA.some((d) => d.id === m[1])) return m[1];
  return /^components\/?(?:index\.html)?$/.test(rest) ? "components" : "intro";
}
function go(id) {
  history.pushState(null, "", new URL(link(id), document.baseURI));
  render();
}
// The old links (#button, #components) go to their page.
function fromHash() {
  const hash = decodeURIComponent(location.hash.slice(1));
  if (hash === "components" || DATA.some((d) => d.id === hash)) history.replaceState(null, "", new URL(link(hash), document.baseURI));
}
fromHash();
window.addEventListener("hashchange", () => { fromHash(); render(); });
// Links within the site change the page without reloading it.
document.addEventListener("click", (e) => {
  if (e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
  const a = e.target.closest("a[href]");
  if (!a || a.target) return;
  const url = new URL(a.href);
  if (url.origin !== location.origin || !url.pathname.startsWith(ROOT_PATH)) return;
  const rest = url.pathname.slice(ROOT_PATH.length);
  if (rest && !rest.startsWith("components")) return; // demo/, thumbs/, files
  e.preventDefault();
  if (url.href !== location.href) history.pushState(null, "", url);
  render();
});
window.addEventListener("popstate", render);

// ---- Highlighting: one pass over Rust or TSX source ----------------------
const TOKENS = new RegExp([
  "(\\/\\/[^\\n]*)",                                         // 1 comment
  "(\"(?:[^\"\\\\]|\\\\.)*\")",                              // 2 string
  "(#\\[[^\\]]*\\])",                                        // 3 attribute
  "\\b(fn|let|move|use|pub|impl|for|in|if|else|match|mut|return|struct|enum|const|as|self|Self|import|from|export|default|function|async|await|true|false)\\b", // 4 keyword
  "\\b([A-Z][A-Za-z0-9_]*)\\b",                              // 5 type
  "\\b(\\d+(?:\\.\\d+)?)\\b",                                // 6 number
  "\\b([a-z_][a-z0-9_]*)(?=\\s*\\(|!)",                      // 7 function or macro
].join("|"), "g");
const CLASSES = [null, "cm", "st", "at", "kw", "ty", "nu", "fn"];
function highlight(src) {
  let out = "", last = 0;
  src.replace(TOKENS, (m, ...groups) => {
    const at = groups[groups.length - 2];
    const k = groups.slice(0, 7).findIndex((g) => g !== undefined) + 1;
    out += esc(src.slice(last, at)) + `<span class="${CLASSES[k]}">${esc(m)}</span>`;
    last = at + m.length;
    return m;
  });
  return out + esc(src.slice(last));
}

function codeblock(src, { label = "", lang = "rust" } = {}) {
  const id = "c" + Math.random().toString(36).slice(2, 8);
  CODE[id] = src;
  return `<div class="codeblock">${label ? `<div class="label">${esc(label)}</div>` : ""}
    <pre><code>${lang === "sh" ? esc(src) : highlight(src)}</code></pre>
    <button class="icon-btn copy" data-copy="${id}" aria-label="Copy">${ICON.copy}</button></div>`;
}
const CODE = {};
document.addEventListener("click", (e) => {
  const btn = e.target.closest("[data-copy]");
  if (!btn) return;
  navigator.clipboard.writeText(CODE[btn.dataset.copy]).then(() => {
    btn.innerHTML = ICON.check;
    setTimeout(() => (btn.innerHTML = ICON.copy), 1400);
  });
});

// ---- Sidebar ----------------------------------------------------------
function renderSidebar() {
  const current = state.route;
  let html = `<h4>Getting started</h4>
    <a href="./" class="${current === "intro" ? "active" : ""}">Introduction</a>
    <a href="components/" class="${current === "components" ? "active" : ""}">All components <small style="margin-left:auto;color:var(--muted-foreground)">${DATA.length}</small></a>`;
  for (const family of FAMILIES) {
    const items = DATA.filter((c) => c.family === family);
    html += `<h4>${family}</h4>`;
    for (const c of items) {
      html += `<a href="${link(c.id)}" class="${c.id === current ? "active" : ""}">${esc(c.title)}${c.partial ? `<span class="dot" title="${esc(c.partial)}"></span>` : ""}</a>`;
    }
  }
  $("#sidebar").innerHTML = html;
  for (const a of document.querySelectorAll(".top-nav a[data-nav]")) {
    a.classList.toggle("active", (a.dataset.nav === "components") === (current !== "intro"));
  }
}

// ---- Cards ------------------------------------------------------------
// A component's picture in light and dark; the stylesheet shows the one of the page's theme.
function shots(c, loading) {
  return c.thumb
    ? `<img class="light" src="thumbs/${c.id}-light.webp" alt="" loading="${loading}" decoding="async"><img class="dark-img" src="thumbs/${c.id}-dark.webp" alt="" loading="${loading}" decoding="async">`
    : "";
}
function card(c) {
  return `<a class="card" href="${link(c.id)}"><div class="shot">${shots(c, "lazy")}</div>
    <div class="meta"><div><b>${esc(c.title)}</b><small>${esc(c.family)}</small></div><p>${esc(c.description)}</p></div></a>`;
}

// ---- Pages ------------------------------------------------------------
const PLATFORMS = ["macOS", "iOS", "Android", "Windows", "Linux", "Web"];
const RUST = `use nsh_core::prelude::*;
use nsh_shadcn::{self as ui, IconName};

#[component]
fn Toolbar() -> impl IntoElement {
    view()
        .flex_row()
        .gap_2()
        .child(ui::button("Save").on_press(|| save()))
        .child(ui::button("Cancel").outline())
        .child(ui::button("Delete").destructive().sm())
        .child(ui::icon_button(IconName::Plus, "Add").ghost())
}`;
const TSX = `import { Button } from "nsh-shadcn";

export default function Toolbar() {
  return <Button label="Save" variant="outline" size="sm" onPress={save} />;
}`;
const INSTALL = { "New Rust app": "__NEW_APP__", "Rust": "cargo add nsh-shadcn", "TSX / any NSH app": "nsh add nsh-shadcn" };

function introPage() {
  const featured = ["button", "card", "dialog", "calendar", "dropdown-menu", "chart", "field", "sidebar", "message-scroller"]
    .map((id) => DATA.find((c) => c.id === id)).filter(Boolean);
  const tabs = Object.keys(INSTALL);
  return `<div class="page"><div class="content">
  <section class="hero">
    <a class="announce" href="${REPO}/releases/tag/v__VERSION__"><b>New</b>v__VERSION__ runs on NSH __NSH_MINOR__ ${ICON.arrow}</a>
    <h1>shadcn/ui, drawn natively.</h1>
    <p class="lead">Every component of shadcn/ui's new-york-v4, with its own classes, variants and look, drawn by
      <a href="https://nsh.dev">NSH</a> with native views. One Rust crate for Rust and TSX apps.</p>
    <div class="actions">
      <a class="btn primary lg" href="components/">Browse components ${ICON.arrow}</a>
      <a class="btn lg" href="${REPO}">${ICON.github} GitHub</a>
    </div>
    <div class="install" id="install">
      <div class="install-tabs" role="tablist">${tabs.map((t, i) => `<button role="tab" data-install="${esc(t)}" aria-selected="${i === 0}">${esc(t)}</button>`).join("")}</div>
      <div id="install-code">${codeblock(INSTALL[tabs[0]], { lang: "sh" })}</div>
    </div>
    <div class="platforms">${PLATFORMS.map((p) => `<span class="badge">${p}</span>`).join("")}</div>
  </section>
  <div class="features">
    <div class="feature"><div class="ic">${ICON.classes}</div><h3>shadcn's own classes</h3><p>Every class string is copied from shadcn's source; each page lists the few places NSH needs another.</p></div>
    <div class="feature"><div class="ic">${ICON.native}</div><h3>Native views</h3><p>No web view: NSH draws them with the platform's views, on desktop, mobile and the web.</p></div>
    <div class="feature"><div class="ic">${ICON.rust}</div><h3>Rust and TSX</h3><p>An nshm: one crate a Rust app calls and a TSX app imports, with props named as shadcn's.</p></div>
    <div class="feature"><div class="ic">${ICON.live}</div><h3>Live here</h3><p>Every page runs the component on NSH's web runtime. Press, type and open things.</p></div>
  </div>
  <div class="section-head"><div><h2>Components</h2><p>__COUNT__ components, checked against shadcn's own rendering in light and dark.</p></div>
    <a class="btn sm" href="components/">View all ${ICON.arrow}</a></div>
  <div class="grid">${featured.map(card).join("")}</div>
  <div class="prose">
  <h2 id="rust">Use it from Rust</h2>
  ${codeblock(RUST, { label: "src/toolbar.rs" })}
  <p>Each component has a constructor taking what it needs (<code>button("Save")</code>, <code>badge("New")</code>,
  <code>card()</code>) and setters named as shadcn's props (<code>.variant(..)</code>, <code>.size(..)</code>,
  <code>.disabled(..)</code>), with shorthands for the variants (<code>.outline()</code>, <code>.sm()</code>).
  Restyle one as you would with <code>className</code>: <code>.app_class("w-full")</code>. Its classes come last, so
  they win. Every component page shows the Rust that draws it under <b>Code</b>.</p>
  <h2 id="tsx">Use it from TSX</h2>
  ${codeblock(TSX, { label: "src/Toolbar.tsx" })}
  <p>Components keep their Rust names; props are camelCase.</p>
  <h2 id="theme">Theme</h2>
  <p>The components draw on the app's theme, whose tokens are shadcn's (<code>background</code>, <code>primary</code>,
  <code>muted-foreground</code>, <code>radius</code>…). NSH's default theme is shadcn's neutral; set
  <code>"theme"</code> in <code>nsh.json</code> to a file of shadcn <code>cssVars</code> (from shadcn's themes or
  tweakcn) for another look. Light and dark follow the system.</p>
  <h2 id="differences">Differences from the browser</h2>
  <p>A component uses shadcn's own class strings. Where NSH has no equivalent (descendant selectors, some
  <code>calc()</code>, tw-animate-css…), its page lists what it does instead, under <b>Where NSH differs</b>.</p>
  <div class="callout">${ICON.info}<p>Requires NSH __NSH__ (<code>nsh-core</code> and <code>nsh-base</code>). An app still
  on NSH 0.10 stays on <code>nsh-shadcn = "=0.1.3"</code>, one on NSH 0.9 on <code>"=0.1.2"</code>, one on NSH 0.7 on
  <code>"=0.1.0"</code>.</p></div>
  </div>
  </div>
  <aside class="toc"><p>On this page</p>
    <a data-to="install">Install</a><a data-to="rust">Use it from Rust</a><a data-to="tsx">Use it from TSX</a>
    <a data-to="theme">Theme</a><a data-to="differences">Differences</a></aside>
  </div>`;
}

function componentsPage() {
  const list = DATA.filter((c) => state.filter === "All" || c.family === state.filter);
  return `<div class="page wide"><div class="content">
    <div class="crumbs"><a href="./">Docs</a>${ICON.right}<span>Components</span></div>
    <h1>Components</h1>
    <p class="lead">__COUNT__ components of shadcn/ui's new-york-v4, each running live on its page.</p>
    <div class="filters" style="margin-top:24px">${["All", ...FAMILIES].map((f) =>
      `<button data-filter="${esc(f)}" aria-pressed="${f === state.filter}">${esc(f)}</button>`).join("")}</div>
    <div class="grid">${list.map(card).join("")}</div>
  </div></div>`;
}

function componentPage(c) {
  const i = DATA.indexOf(c);
  const prev = DATA[i - 1], next = DATA[i + 1];
  const notes = c.notes.length ? `<h2 id="differs">Where NSH differs</h2>
    <p class="prose" style="color:var(--muted-foreground)">The component uses shadcn's own classes; these are the places NSH needs something else.</p>
    <ul class="notes">${c.notes.map((n) => `<li>${inline(n)}</li>`).join("")}</ul>` : "";
  const code = c.usage ? `<div class="callout" style="margin-top:0">${ICON.info}<p>The Rust that draws the preview, from
      <a href="${c.gallery}">the gallery</a> (<code>use nsh_shadcn as ui;</code>).</p></div>${codeblock(c.usage)}`
    : `<p class="prose">See <a href="${c.gallery}">the gallery's source</a>.</p>`;
  return `<div class="page"><div class="content">
    <div class="crumbs"><a href="components/">Components</a>${ICON.right}<span>${esc(c.family)}</span></div>
    <h1>${esc(c.title)}</h1>
    <p class="lead">${esc(c.description)}</p>
    <div class="actions">
      <a class="btn sm" href="${c.source}">${ICON.github} Source</a>
      <a class="btn sm" href="${c.shadcn}">shadcn/ui docs ${ICON.external}</a>
      <button class="btn sm" id="copy-page" title="Copy this page as Markdown, for a coding agent">${ICON.copy} Copy page</button>
      <a class="btn sm" href="components/${c.id}.md">Markdown</a>
      ${c.partial ? `<span class="badge warn" title="${esc(c.partial)}">${esc(c.partial)}</span>` : ""}
    </div>
    <div class="tabs" role="tablist" id="preview">
      <button class="tab" role="tab" data-tab="preview" aria-selected="${state.tab === "preview"}">Preview</button>
      <button class="tab" role="tab" data-tab="code" aria-selected="${state.tab === "code"}">Rust</button>
      <button class="tab" role="tab" data-tab="tsx" aria-selected="${state.tab === "tsx"}">TSX</button>
    </div>
    <div class="panel" id="panel-preview" ${state.tab === "preview" ? "" : "hidden"}>
      <div class="preview">
        <div class="preview-bar"><span class="live-dot"></span><span>Live on NSH's web runtime</span><span class="spacer"></span>
          <button class="icon-btn" id="reload" aria-label="Reload the preview" title="Reload">${ICON.refresh}</button>
          <a class="icon-btn" id="popout" href="demo/index.html" target="_blank" rel="noopener" aria-label="Open in a new tab" title="Open in a new tab">${ICON.external}</a></div>
        <div class="stage"><iframe id="demo" title="The live component"></iframe>
          <div class="loading" id="loading">${shots(c, "eager")}<p><span class="spinner"></span>Starting NSH…</p></div></div>
      </div>
    </div>
    <div class="panel" id="panel-code" ${state.tab === "code" ? "" : "hidden"}>${code}</div>
    <div class="panel" id="panel-tsx" ${state.tab === "tsx" ? "" : "hidden"}>${codeblock(c.tsx)}</div>
    <h2 id="install">Installation</h2>
    ${codeblock("cargo add nsh-shadcn   # a Rust app\nnsh add nsh-shadcn     # any NSH app, TSX included", { lang: "sh" })}
    <div id="props" class="props" data-for="${c.id}"></div>
    ${notes}
    <nav class="pager">
      ${prev ? `<a href="${link(prev.id)}"><small>${ICON.left} Previous</small><span>${esc(prev.title)}</span></a>` : ""}
      ${next ? `<a class="next" href="${link(next.id)}"><small>Next ${ICON.right}</small><span>${esc(next.title)}</span></a>` : ""}
    </nav>
  </div>
  <aside class="toc"><p>On this page</p><a data-to="preview">Preview</a><a data-to="install">Installation</a><a data-to="props">Props and events</a>
    ${c.notes.length ? `<a data-to="differs">Where NSH differs</a>` : ""}</aside>
  </div>`;
}

// ---- The live demo -----------------------------------------------------
// One iframe runs the gallery for as long as the site is open: starting it loads and starts NSH, turning it to
// another component is a message (examples/gallery/host.js). An iframe taken out of the document loads again, so
// the component page (#component) keeps its place and only what is around the iframe changes (showComponent).
function loadDemo(id) {
  // The gallery reads these when it starts (examples/gallery/src/lib.rs).
  const scheme = isDark() ? "dark" : "light";
  localStorage.setItem(PREFIX + "page", id);
  localStorage.setItem(PREFIX + "bare", "1");
  localStorage.setItem(PREFIX + "scheme", scheme);
  const frame = $("#demo"), loading = $("#loading");
  const src = `demo/index.html?${id}-${scheme}`;
  $("#popout").href = src;
  loading.classList.remove("done");
  frame.onload = () => whenStarted(frame, () => loading.classList.add("done"));
  // `replace`: a new `src` would add an entry to the browser's history.
  frame.contentWindow.location.replace(new URL(src, document.baseURI));
}

// Calls `done` once the gallery has drawn: its page (`nsh package --target web`) then hides its #status. A page that
// says why it could not start is shown as well.
function whenStarted(frame, done) {
  const status = frame.contentDocument?.getElementById("status");
  if (!status) return done();
  const check = () => {
    if (!status.hidden && !status.classList.contains("failed")) return;
    watch.disconnect();
    frame.contentWindow.requestAnimationFrame(() => frame.contentWindow.requestAnimationFrame(done));
  };
  const watch = new MutationObserver(check);
  watch.observe(status, { attributes: true });
  check();
}

// Shows `id` in the gallery that runs, in the page's theme. While it still starts, it reads the storage or gets the
// message, whichever comes first.
function showInDemo(id) {
  const scheme = isDark() ? "dark" : "light";
  localStorage.setItem(PREFIX + "page", id);
  localStorage.setItem(PREFIX + "scheme", scheme);
  $("#popout").href = `demo/index.html?${id}-${scheme}`;
  $("#demo").contentWindow.postMessage({ type: "nsh-shadcn:show", page: id, scheme }, location.origin);
}

// The parts' props and events, which the crate's sources give (tools/markdown.py): a file per component.
async function loadProps(id) {
  const res = await fetch(`components/${id}/props.html`).catch(() => null);
  const box = $(`#props[data-for="${id}"]`), html = res?.ok ? await res.text() : "";
  if (!box) return;
  if (html) box.innerHTML = `<h2>Props and events</h2><p>In Rust a prop is a setter in snake_case (<code>.default_value(..)</code>); it takes a value, or a closure or signal that follows state.</p>${html}`;
  else $('.toc [data-to="props"]')?.remove();
}

function showComponent(c) {
  loadProps(c.id);
  const page = $("#component"), next = document.createElement("template");
  next.innerHTML = componentPage(c);
  if (!page.firstElementChild) {
    page.append(next.content);
    loadDemo(c.id);
    return;
  }
  // Everything but the preview's panel, which has the iframe, is the new page's.
  const content = $(".content", page), kept = $("#panel-preview", page);
  const fresh = $(".content", next.content), at = $("#panel-preview", fresh);
  for (const el of [...content.children]) if (el !== kept) el.remove();
  while (fresh.firstElementChild !== at) kept.before(fresh.firstElementChild);
  at.remove();
  content.append(...fresh.children);
  $(".toc", page).replaceWith($(".toc", next.content));
  kept.hidden = false;
  $(".loading", page).replaceChildren(...$(".loading", at).children);
  showInDemo(c.id);
}

function render() {
  const at = routeFromLocation();
  const c = DATA.find((d) => d.id === at);
  const route = c ? c.id : at;
  const changed = route !== state.route;
  state.route = route;
  if (changed && c) state.tab = "preview";
  renderSidebar();
  // #component (the live demo's page) stays in the document beside #view, hidden, while another page shows.
  const main = $("#main");
  if (!$("#view")) main.innerHTML = '<div id="view"></div><div id="component"></div>';
  $("#view").hidden = !!c;
  $("#component").hidden = !c;
  if (route === "intro") {
    $("#view").innerHTML = introPage();
    document.title = TITLES.intro;
  } else if (route === "components") {
    $("#view").innerHTML = componentsPage();
    document.title = TITLES.components;
  } else {
    $("#view").innerHTML = "";
    document.title = TITLES.component(c);
    if (changed) showComponent(c);
  }
  if (changed) window.scrollTo(0, 0);
  document.body.classList.remove("nav-open");
  if (innerWidth >= 1024) $("#sidebar a.active")?.scrollIntoView({ block: "nearest" });
}

// ---- Events -----------------------------------------------------------
document.addEventListener("click", (e) => {
  const copy = e.target.closest("#copy-page");
  if (copy) {
    const text = fetch(`components/${state.route}.md`).then((r) => r.blob());
    navigator.clipboard.write([new ClipboardItem({ "text/plain": text.then((b) => new Blob([b], { type: "text/plain" })) })])
      .then(() => {
        copy.innerHTML = `${ICON.check} Copied`;
        setTimeout(() => (copy.innerHTML = `${ICON.copy} Copy page`), 1400);
      });
    return;
  }
  const t = e.target.closest("[data-tab],[data-filter],[data-install],[data-to],#reload");
  if (!t) return;
  if (t.dataset.tab) {
    state.tab = t.dataset.tab;
    for (const b of document.querySelectorAll("[data-tab]")) b.setAttribute("aria-selected", b.dataset.tab === state.tab);
    $("#panel-preview").hidden = state.tab !== "preview";
    $("#panel-code").hidden = state.tab !== "code";
    $("#panel-tsx").hidden = state.tab !== "tsx";
  } else if (t.dataset.filter) {
    state.filter = t.dataset.filter;
    $("#view").innerHTML = componentsPage();
  } else if (t.dataset.install) {
    for (const b of document.querySelectorAll("[data-install]")) b.setAttribute("aria-selected", b === t);
    $("#install-code").innerHTML = codeblock(INSTALL[t.dataset.install], { lang: "sh" });
  } else if (t.dataset.to) {
    document.getElementById(t.dataset.to)?.scrollIntoView({ behavior: "smooth", block: "start" });
  } else if (t.id === "reload") {
    loadDemo(state.route);
  }
});

$("#theme").onclick = () => {
  const dark = !isDark();
  document.documentElement.classList.toggle("dark", dark);
  localStorage.setItem("docs:theme", dark ? "dark" : "light");
  if ($("#demo")) showInDemo($("#component").hidden ? localStorage.getItem(PREFIX + "page") : state.route);
};
$("#menu").onclick = () => document.body.classList.toggle("nav-open");
$("#scrim").onclick = () => document.body.classList.remove("nav-open");

// ---- Command palette --------------------------------------------------
const cmdk = { items: [], index: 0 };
function openSearch() {
  $("#cmdk").hidden = false;
  $("#cmdk-q").value = "";
  renderSearch();
  $("#cmdk-q").focus();
}
function closeSearch() { $("#cmdk").hidden = true; }
function renderSearch() {
  const q = $("#cmdk-q").value.trim().toLowerCase();
  const pages = [{ id: "", title: "Introduction", family: "Getting started", description: "Install and use nsh-shadcn" },
                 { id: "components", title: "All components", family: "Getting started", description: "Every component, with a preview" }];
  cmdk.items = [...pages, ...DATA].filter((c) => !q || c.title.toLowerCase().includes(q) || c.id.includes(q)
    || c.family.toLowerCase().includes(q) || (c.description || "").toLowerCase().includes(q));
  cmdk.index = 0;
  let html = "", family = null;
  cmdk.items.forEach((c, i) => {
    if (c.family !== family) { family = c.family; html += `<h5>${esc(family)}</h5>`; }
    html += `<a class="cmdk-item${i === 0 ? " selected" : ""}" role="option" href="${link(c.id)}" data-i="${i}"><span>${esc(c.title)}</span><small>${esc(c.description || "")}</small></a>`;
  });
  $("#cmdk-list").innerHTML = html || `<div class="cmdk-empty">No component matches.</div>`;
}
function select(i) {
  const items = document.querySelectorAll(".cmdk-item");
  if (!items.length) return;
  cmdk.index = (i + items.length) % items.length;
  items.forEach((el, j) => el.classList.toggle("selected", j === cmdk.index));
  items[cmdk.index].scrollIntoView({ block: "nearest" });
}
$("#open-search").onclick = openSearch;
$("#cmdk-backdrop").onclick = closeSearch;
$("#cmdk-q").oninput = renderSearch;
$("#cmdk-list").addEventListener("click", closeSearch);
$("#cmdk-list").addEventListener("mousemove", (e) => {
  const item = e.target.closest(".cmdk-item");
  if (item && +item.dataset.i !== cmdk.index) select(+item.dataset.i);
});
$("#cmdk-q").addEventListener("keydown", (e) => {
  if (e.key === "ArrowDown") { e.preventDefault(); select(cmdk.index + 1); }
  if (e.key === "ArrowUp") { e.preventDefault(); select(cmdk.index - 1); }
  if (e.key === "Enter") {
    const item = cmdk.items[cmdk.index];
    if (item) { go(item.id); closeSearch(); }
  }
});
document.addEventListener("keydown", (e) => {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") { e.preventDefault(); $("#cmdk").hidden ? openSearch() : closeSearch(); return; }
  if (e.key === "Escape") { closeSearch(); document.body.classList.remove("nav-open"); return; }
  if (!$("#cmdk").hidden || /INPUT|TEXTAREA/.test(e.target.tagName)) return;
  if (e.key === "/") { e.preventDefault(); openSearch(); return; }
  const i = DATA.findIndex((d) => d.id === state.route);
  if (i < 0) return;
  if (e.key === "ArrowRight" && DATA[i + 1]) go(DATA[i + 1].id);
  if (e.key === "ArrowLeft" && DATA[i - 1]) go(DATA[i - 1].id);
});
if (/Mac|iPhone|iPad/.test(navigator.platform) === false) $(".search-btn kbd").textContent = "Ctrl K";

render();
</script>
</body>
</html>
"""

for _name, _svg in ICONS.items():
    TEMPLATE = TEMPLATE.replace(f"__ICON_{_name}__", _svg)
TEMPLATE = TEMPLATE.replace("__ICONS_JSON__", json.dumps(ICONS))

if __name__ == "__main__":
    main()
