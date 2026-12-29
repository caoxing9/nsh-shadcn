"""The docs site's guides: docs/guides/<slug>.md, whose front matter has the title
and the description, as HTML for guides/<slug>/ and as Markdown for guides/<slug>.md.

A line `{{ path }}` stands for that file of the repository, so a guide shows the
code that CI runs. Links are relative to the site's root.
"""

import html
import os
import re

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
FOLDER = os.path.join(ROOT, "docs/guides")
ORDER = ["rust-desktop-app", "ai-chat-app", "nsh-ui-libraries", "shadcn-ui-in-rust"]
BLOCK = re.compile(
    r"(?ms)^```(?P<lang>\w*)\n(?P<code>.*?)^```$"
    r"|^(?P<level>#{2,3}) (?P<heading>[^\n]+)$"
    r"|^(?P<table>\|[^\n]*\n\|[-| ]+\|\n(?:\|[^\n]*(?:\n|\Z))+)"
    r"|^(?P<list>- .*?)(?=\n\n|\Z)"
    r"|^(?P<paragraph>\S.*?)(?=\n\n|\Z)")


def included(text):
    def file(m):
        with open(os.path.join(ROOT, m.group(1)), encoding="utf-8") as f:
            return f.read().rstrip()
    return re.sub(r"(?m)^\{\{ (\S+) \}\}$", file, text)


def anchor(heading):
    return re.sub(r"[^a-z0-9]+", "-", heading.lower()).strip("-")


def inline(text):
    pieces = re.split(r"(`[^`]+`)", text)
    out = []
    for piece in pieces:
        if piece.startswith("`"):
            out.append(f"<code>{html.escape(piece[1:-1], quote=False)}</code>")
        else:
            out.append(re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", html.escape(piece, quote=False)))
    return re.sub(r"\[([^\]]+)\]\(([^)\s]+)\)", r'<a href="\2">\1</a>', "".join(out))


def table(text):
    rows = [[cell.strip() for cell in line.strip().strip("|").split("|")] for line in text.strip().split("\n")]
    head = "".join(f"<th>{inline(cell)}</th>" for cell in rows[0])
    body = "".join("<tr>" + "".join(f"<td>{inline(cell)}</td>" for cell in row) + "</tr>" for row in rows[2:])
    return f'<div class="table"><table><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table></div>'


def to_html(text):
    out = []
    for m in BLOCK.finditer(text):
        if m["code"] is not None:
            out.append(f'<pre data-lang="{m["lang"]}"><code>{html.escape(m["code"].rstrip(), quote=False)}</code></pre>')
        elif m["heading"]:
            tag = f"h{len(m['level'])}"
            out.append(f'<{tag} id="{anchor(m["heading"])}">{inline(m["heading"])}</{tag}>')
        elif m["table"]:
            out.append(table(m["table"]))
        elif m["list"]:
            items = re.split(r"(?m)^- ", m["list"])[1:]
            out.append("<ul>" + "".join(f"<li>{inline(item.strip())}</li>" for item in items) + "</ul>")
        else:
            out.append(f"<p>{inline(m['paragraph'])}</p>")
    return "\n".join(out)


def as_markdown(guide, site):
    def absolute(m):
        target = m.group(1)
        if re.match(r"https?://", target):
            return m.group(0)
        page = target.rstrip("/")
        return f"]({site}{page}.md)" if "/" in page else f"]({site}{target})"
    body = re.sub(r"\]\(([^)\s]+)\)", absolute, guide["body"])
    return f"# {guide['title']}\n\n{guide['description']}\n\n{body.strip()}\n"


def load():
    guides = []
    for slug in ORDER:
        with open(os.path.join(FOLDER, f"{slug}.md"), encoding="utf-8") as f:
            front, body = re.match(r"(?s)---\n(.*?)\n---\n(.*)", f.read()).groups()
        fields = dict(line.split(": ", 1) for line in front.split("\n"))
        body = included(body)
        guides.append({"id": f"guides/{slug}", "slug": slug, "title": fields["title"],
                       "description": fields["description"], "body": body, "html": to_html(body)})
    return guides
