"""The docs site's articles: docs/<section>/<slug>.md, whose front matter has the title,
the description and, in the blog, the date, as HTML for <section>/<slug>/ and as
Markdown for <section>/<slug>.md. The sections are the guides and the blog.

A line `{{ path }}` stands for that file of the repository, so an article shows the
code that CI runs. Links are relative to the site's root.
"""

import datetime
import html
import os
import re

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
ORDER = {
    "guides": ["rust-desktop-app", "ai-chat-app"],
    "blog": ["nsh-ui-libraries", "shadcn-ui-in-rust"],
}
MOVED = {
    "guides/nsh-ui-libraries": "blog/nsh-ui-libraries",
    "guides/shadcn-ui-in-rust": "blog/shadcn-ui-in-rust",
}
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


def as_markdown(article, site):
    def absolute(m):
        target = m.group(1)
        if re.match(r"https?://", target):
            return m.group(0)
        page = target.rstrip("/")
        return f"]({site}{page}.md)" if "/" in page else f"]({site}{target})"
    body = re.sub(r"\]\(([^)\s]+)\)", absolute, article["body"])
    return f"# {article['title']}\n\n{article['description']}\n\n{body.strip()}\n"


def readable_date(iso):
    day = datetime.date.fromisoformat(iso)
    return f"{day:%B} {day.day}, {day.year}"


def load(section):
    articles = []
    for slug in ORDER[section]:
        with open(os.path.join(ROOT, "docs", section, f"{slug}.md"), encoding="utf-8") as f:
            front, body = re.match(r"(?s)---\n(.*?)\n---\n(.*)", f.read()).groups()
        fields = dict(line.split(": ", 1) for line in front.split("\n"))
        body = included(body)
        date = fields.get("date", "")
        articles.append({"id": f"{section}/{slug}", "section": section, "title": fields["title"],
                         "description": fields["description"], "date": date, "day": readable_date(date) if date else "",
                         "body": body, "html": to_html(body)})
    return articles


def moved_page(target, site):
    url = html.escape(f"{site}{target}/")
    return (f'<!doctype html>\n<html lang="en"><head><meta charset="utf-8"><title>Moved</title>'
            f'<link rel="canonical" href="{url}"><meta http-equiv="refresh" content="0; url={url}"></head>'
            f'<body><p>This page moved to <a href="{url}">{url}</a>.</p></body></html>\n')
