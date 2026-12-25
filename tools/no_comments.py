#!/usr/bin/env python3
"""Fails when code holds a comment; `--fix` removes them.

    python3 -I tools/no_comments.py
    python3 -I tools/no_comments.py --fix

Rust, Python, shell, YAML, TOML and CSS are read here; oxlint reads JavaScript and TypeScript
(.oxlintrc.json, tools/oxlint/no-comments.js).

Three kinds of text stay, because something reads them: `///` on the crate's public items and `//!` on
its modules (docs.rs, the TSX declarations and the docs site), a Python file's own docstring (its usage),
and the version beside a pinned action's commit (Dependabot).
"""

import ast
import io
import os
import re
import subprocess
import sys
import tokenize

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PINNED_ACTION = re.compile(r"uses: \S+@[0-9a-f]{40} $")
RUST_TOKEN = re.compile(
    r"""(?P<line>//[^\n]*)
    |(?P<block>/\*)
    |(?P<raw>\b(?:b|c)?r(?P<hashes>\#*)".*?"(?P=hashes))
    |(?P<string>"(?:[^"\\]|\\.)*")
    |(?P<char>'(?:[^'\\\n]|\\(?:x[0-9a-fA-F]{2}|u\{[^}]*\}|.))')""",
    re.X | re.S,
)


def tracked(*patterns):
    out = subprocess.check_output(["git", "-C", ROOT, "ls-files", "-co", "--exclude-standard", *patterns], text=True)
    return [path for path in out.splitlines() if os.path.exists(os.path.join(ROOT, path))]


def block_end(src, start):
    depth, i = 1, start + 2
    while depth and i < len(src):
        if src.startswith("/*", i):
            depth, i = depth + 1, i + 2
        elif src.startswith("*/", i):
            depth, i = depth - 1, i + 2
        else:
            i += 1
    return i


def rust_comments(src):
    i = 0
    while m := RUST_TOKEN.search(src, i):
        i = block_end(src, m.start()) if m.lastgroup == "block" else m.end()
        if m.lastgroup in ("line", "block"):
            yield m.start(), i


def without(src, spans, fill):
    out, last = [], 0
    for start, end in spans:
        out += [src[last:start], fill(src[start:end])]
        last = end
    return "".join(out) + src[last:]


def rust_code(src):
    spans, i = [], 0
    while m := RUST_TOKEN.search(src, i):
        i = block_end(src, m.start()) if m.lastgroup == "block" else m.end()
        spans.append((m.start(), i))
    return without(src, spans, lambda text: re.sub(r"[^\n]", " ", text))


def enclosing_headers(code, offset):
    headers, depth = [], 0
    for i in range(offset - 1, -1, -1):
        if code[i] == "}":
            depth += 1
        elif code[i] == "{" and depth:
            depth -= 1
        elif code[i] == "{":
            headers.append(re.split(r"[;{}]", code[:i])[-1])
    return headers


def documented_item(code, offset):
    rest = code[offset:].lstrip()
    while rest.startswith("#["):
        depth = 0
        for i, char in enumerate(rest):
            depth += (char == "[") - (char == "]")
            if char == "]" and not depth:
                break
        rest = rest[i + 1:].lstrip()
    return rest


def is_published(path, code, offset):
    if not path.startswith("src/") or path.endswith("tests.rs"):
        return False
    headers = enclosing_headers(code, offset)
    if any("cfg(test)" in header for header in headers):
        return False
    public = r"\bpub\s+(?:unsafe\s+)?"
    container = next((h for h in headers if re.search(r"\b(?:struct|enum|trait|union)\s+\w", h)), None)
    if container and not re.search(public + r"(?:struct|enum|trait|union)\s", container):
        return False
    if re.match(r"pub\s", documented_item(code, offset)):
        return True
    return bool(container and re.search(r"\b(?:enum|trait)\s", container))


def rust(path, src):
    code = rust_code(src)
    in_crate = path.startswith("src/") and not path.endswith("tests.rs")
    for start, end in rust_comments(src):
        text = src[start:end]
        if text.startswith("//!") and in_crate:
            continue
        if re.match(r"///(?!/)", text) and is_published(path, code, end):
            continue
        yield start, end


def line_starts(src):
    starts = [0]
    for line in src.splitlines(keepends=True):
        starts.append(starts[-1] + len(line))
    return starts


def characters(line, utf8_bytes):
    return len(line.encode()[:utf8_bytes].decode())


def python(path, src):
    starts, lines = line_starts(src), src.splitlines(keepends=True)
    for token in tokenize.generate_tokens(io.StringIO(src).readline):
        if token.type == tokenize.COMMENT and not token.string.startswith("#!"):
            yield starts[token.start[0] - 1] + token.start[1], starts[token.end[0] - 1] + token.end[1]
    for node in ast.walk(ast.parse(src)):
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)) and ast.get_docstring(node):
            doc = node.body[0]
            yield starts[doc.lineno - 1] + doc.col_offset, starts[doc.end_lineno - 1] + characters(lines[doc.end_lineno - 1], doc.end_col_offset)


def hashes(path, src):
    offset = 0
    for line in src.splitlines(keepends=True):
        bare = re.sub(r"'[^'\n]*'|\"(?:[^\"\\\n]|\\.)*\"", lambda m: "_" * len(m.group()), line)
        m = re.search(r"(?:^|(?<=\s))#(?!!).*", bare)
        if m and not PINNED_ACTION.search(line[:m.start()]):
            yield offset + m.start(), offset + len(line.rstrip("\n"))
        offset += len(line)


def css(path, src):
    for m in re.finditer(r"/\*.*?\*/", src, re.S):
        yield m.start(), m.end()


READERS = {
    rust: ["*.rs"],
    python: ["*.py"],
    hashes: ["*.sh", "*.yml", "*.yaml", "*.toml", "*.gitignore", "*.gitattributes"],
    css: ["*.css"],
}


def fixed(src, spans):
    out, dropped = [], False
    for line in without(src, spans, lambda comment: re.sub(r"[^\n]", "\0", comment)).splitlines(keepends=True):
        kept = line.replace("\0", "")
        if "\0" in line and not kept.strip():
            dropped = True
            continue
        after_gap = not out or not out[-1].strip() or out[-1].rstrip().endswith("{")
        if dropped and not kept.strip() and after_gap:
            continue
        dropped = False
        out.append(kept.rstrip() + "\n" if "\0" in line else line)
    return "".join(out)


def main():
    fix, found = "--fix" in sys.argv[1:], 0
    for reader, patterns in READERS.items():
        for path in tracked(*patterns):
            full = os.path.join(ROOT, path)
            with open(full, encoding="utf-8") as file:
                src = file.read()
            spans = sorted(reader(path, src))
            found += len(spans)
            if fix and spans:
                with open(full, "w", encoding="utf-8") as file:
                    file.write(fixed(src, spans))
            for start, end in spans if not fix else []:
                line = src.count("\n", 0, start) + 1
                print(f"{path}:{line}: {src[start:end].splitlines()[0]}")
    if fix:
        print(f"{found} comments removed")
    elif found:
        sys.exit(f"{found} comments: say it with a name, a file or DESIGN.md (python3 -I tools/no_comments.py --fix removes them)")


if __name__ == "__main__":
    main()
