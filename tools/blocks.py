#!/usr/bin/env python3
"""The blocks of examples/blocks, each as one Rust file to paste into an app.

A block's source shares helpers with the others (`auth.rs`, `shell.rs`,
`nav_user.rs`, and `cls`, `div` and `span` of `mod.rs`) and reads its SVGs from
files. `load()` gives each block of tools/blocks.json with its `code`: the
block, then the helpers it uses and no others, with the SVGs inside; a block
that is a directory has its files as modules in the one file. `crates` are what
the code needs besides `nsh-core`. The docs site shows and serves it
(tools/preview.py).

    python3 tools/blocks.py login-card    # prints one block's file
    python3 tools/blocks.py --check       # compiles every file on its own, warnings denied
"""

import json
import os
import re
import subprocess
import sys
import tempfile
from typing import NamedTuple

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))
EXAMPLE = os.path.join(ROOT, "examples", "blocks")
SOURCE = os.path.join(EXAMPLE, "src", "blocks")
SHARED = ["auth", "shell", "nav_user"]

STRING = re.compile(r'r(#*)".*?"\1|"(?:\\.|[^"\\])*"', re.S)
CHARACTER = re.compile(r"'(?:\\[^']+|[^'\\])'")
NAME = re.compile(r"(?<![.\w])[A-Za-z_]\w*")
DEFINITION = re.compile(r"^(?:pub(?:\([a-z]+\))? )?(?:fn|const|static|struct|enum|type|trait) (\w+)", re.M)
IMPLEMENTED = re.compile(r"^impl(?:<[^>]*>)? (?:[\w:]+ for )?(\w+)", re.M)
IMPORT = re.compile(r"^(?:pub )?use ([^;]+);", re.M)


class Item(NamedTuple):
    names: frozenset
    text: str


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def without_literals(text):
    return CHARACTER.sub(lambda m: " " * len(m.group()), STRING.sub(lambda m: " " * len(m.group()), text))


def used_names(text):
    return set(NAME.findall(without_literals(text)))


def snake_case(name):
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name).lower()


def defined_names(text):
    found = DEFINITION.search(text) or IMPLEMENTED.search(text)
    if not found:
        return frozenset()
    name = found.group(1)
    made_by_component = {snake_case(name), f"{name}Element"} if "#[component]" in text else set()
    return frozenset({name} | made_by_component)


def top_level_items(source):
    bare = without_literals(source)
    items, start, depth = [], 0, 0
    for at, char in enumerate(bare):
        if char in "([{":
            depth += 1
        elif char in ")]}":
            depth -= 1
        ends = depth == 0 and (char == ";" or (char == "}" and not re.match(r"\s*;", bare[at + 1:])))
        if ends:
            text = source[start:at + 1].strip()
            items.append(Item(defined_names(text), text))
            start = at + 1
    return [i for i in items if not i.text.startswith("#[cfg(test)]")]


def with_svgs_inside(text, folder):
    def markup(m):
        return f'r##"{read(os.path.join(folder, m.group(1))).strip()}"##'
    return re.sub(r'include_str!\("([^"]+)"\)', markup, text)


def split_imports(path):
    items = top_level_items(with_svgs_inside(read(path), os.path.dirname(path)))
    return [i.text for i in items if IMPORT.match(i.text)], [i for i in items if not IMPORT.match(i.text)]


def is_local(import_text):
    return IMPORT.match(import_text).group(1).startswith("super::")


def still_needed(import_text, body):
    path = IMPORT.match(import_text).group(1)
    if path.endswith("*"):
        return True
    names = re.findall(r"(\w+)\s*(?=[,}]|$)", path)
    return bool(set(names) & used_names(body))


def private(text):
    return re.sub(r"^pub(?:\([a-z]+\))? (?=fn|const)", "", text, flags=re.M)


def reached_from(names, items):
    wanted, kept, grew = set(names), [], True
    while grew:
        grew = False
        for item in items:
            if item not in kept and item.names & wanted:
                kept.append(item)
                wanted |= used_names(item.text)
                grew = True
    return [i for i in items if i in kept]


def indented(text):
    return "\n".join(f"    {line}" if line else "" for line in text.split("\n"))


def as_module(name, path):
    source = with_svgs_inside(read(path), os.path.dirname(path))
    source = source.split("#[cfg(test)]\nmod tests")[0].strip()
    return f"mod {name} {{\n{indented(source.replace('super::super::', 'super::'))}\n}}"


def one_file(module):
    folder = os.path.join(SOURCE, module)
    whole_folder = os.path.isdir(folder)
    imports, items = split_imports(os.path.join(folder, "mod.rs") if whole_folder else f"{folder}.rs")
    submodules = re.findall(r"^mod (\w+);$", "\n".join(i.text for i in items), re.M)
    items = [i for i in items if not i.text.startswith("mod ")]
    modules = [as_module(name, os.path.join(folder, f"{name}.rs")) for name in submodules]
    code = "\n\n".join([i.text for i in items] + modules)
    helpers = []
    for name in SHARED:
        if any(re.search(rf"\b{name}\b", i) for i in imports if is_local(i)):
            shared_imports, shared_items = split_imports(os.path.join(SOURCE, f"{name}.rs"))
            imports += shared_imports
            helpers += shared_items
    _, own_helpers = split_imports(os.path.join(SOURCE, "mod.rs"))
    helpers += [i for i in own_helpers if i.names & {"cls", "div", "span"}]
    code = re.sub(rf"\b(?:{'|'.join(SHARED)})::", "", code)
    wanted = used_names(code) - {n for i in items for n in i.names}
    code = "\n\n".join([code] + [private(i.text) for i in reached_from(wanted, helpers)])
    kept = [i for i in dict.fromkeys(imports) if not is_local(i) and still_needed(i, code)]
    first = [i for i in kept if not i.startswith("use ui::")]
    return "\n".join(sorted(first) + [i for i in kept if i not in first]) + "\n\n" + code + "\n"


def crates(code):
    found = set(re.findall(r"\b(nsh_\w+)(?=::| as )", without_literals(code))) - {"nsh_core", "nsh_shadcn"}
    return ["nsh-shadcn"] + sorted(name.replace("_", "-") for name in found)


def load():
    blocks = json.loads(read(os.path.join(HERE, "blocks.json")))
    listed = re.findall(r'id:\s*"([a-z0-9-]+)"', read(os.path.join(SOURCE, "mod.rs")))
    described = [b["id"] for b in blocks]
    if listed != described:
        sys.exit(f"tools/blocks.json describes {described}, examples/blocks/src/blocks/mod.rs lists {listed}")
    for block in blocks:
        module = block["id"].replace("-", "_")
        path = f"examples/blocks/src/blocks/{module}"
        block["module"] = module
        block["path"] = path if os.path.isdir(os.path.join(ROOT, path)) else f"{path}.rs"
        block["code"] = one_file(module)
        block["crates"] = crates(block["code"])
    return blocks


def check(blocks):
    manifest = read(os.path.join(EXAMPLE, "Cargo.toml"))
    shared = manifest[manifest.index("[dependencies]"):manifest.index("[target.")].replace("../..", ROOT).replace('env_logger = "0.11"\n', "")
    with tempfile.TemporaryDirectory() as crate:
        os.mkdir(os.path.join(crate, "src"))
        files = {f"src/{b['module']}.rs": b["code"] for b in blocks}
        files["src/lib.rs"] = "#![deny(warnings)]\n" + "".join(f"pub mod {b['module']};\n" for b in blocks)
        files["Cargo.toml"] = f'[package]\nname = "pasted-blocks"\nversion = "0.0.0"\nedition = "2024"\n\n[workspace]\n\n{shared}'
        files["Cargo.lock"] = read(os.path.join(EXAMPLE, "Cargo.lock"))
        for name, text in files.items():
            with open(os.path.join(crate, name), "w", encoding="utf-8") as f:
                f.write(text)
        return subprocess.run(["cargo", "check"], cwd=crate).returncode


def main(arguments):
    blocks = load()
    if arguments == ["--check"]:
        return check(blocks)
    chosen = [b for b in blocks if b["id"] in arguments]
    if not chosen:
        sys.exit(f"usage: tools/blocks.py --check | {' | '.join(b['id'] for b in blocks)}")
    print("\n".join(b["code"] for b in chosen), end="")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
