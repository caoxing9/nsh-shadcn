#!/usr/bin/env python3
"""Writes src/style/data.rs: the classes of shadcn/ui's styles (Vega, Nova, ...), as Rust tables.

shadcn's components in `apps/v4/registry/bases/radix/ui/<name>.tsx` name a part (`cn-button`) beside the classes every
style shares, and `apps/v4/registry/styles/style-<style>.css` gives the part's classes in each style. A table here is
the two joined, one string per style, with what NSH cannot parse adapted by the rules below (RENAMED, DROPPED, the
functions `value` and `settle`). DESIGN.md, "Styles", says what each rule loses.

A modifier neither PLAIN, RENAMED, DROPPED nor taken by a part of the component stops the script: a class NSH would
parse but never match does not get through. What NSH cannot parse at all fails the crate's tests.

    python3 tools/styles.py [path/to/shadcn-ui]   # default: ../shadcn-ui, then ./shadcn-ui
"""

import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, ".."))
OUT = os.path.join(ROOT, "src", "style", "data.rs")

STYLES = ["vega", "nova", "maia", "lyra", "mira", "luma", "rhea", "sera"]

RADIUS_STEPS = {"sm": 0.6, "md": 0.8, "lg": 1.0, "xl": 1.4, "2xl": 1.8, "3xl": 2.2, "4xl": 2.6}
DEFAULT_RADIUS_POINTS = 10
SPACING_POINTS = 4

PLAIN = {
    "hover", "focus", "focus-visible", "active", "disabled", "dark", "sm", "md", "placeholder", "aria-invalid",
    "aria-expanded", "checked", "selected",
}
RENAMED = {
    "data-checked": "checked",
    "aria-checked": "checked",
    "data-active": "selected",
    "data-disabled": "disabled",
    "data-unchecked": None,
    "not-aria-[haspopup]": None,
    "not-dark": None,
    "supports-backdrop-filter": None,
}
DROPPED = {
    "links in the text, which are the app's": ["[a]", "[&_a]"],
    "paragraphs and pictures in the content, which are the app's": [
        "[&_p:not(:last-child)]", "[img:first-child]", "[img:last-child]", "has-[>img:first-child]", "[span]",
    ],
    "a border the app adds to a card's header or footer": ["[.border-b]", "[.border-t]"],
    "enter and exit animations, which are nsh-base's transitions": [
        "data-closed", "data-[side=top]", "data-[side=bottom]", "data-[side=left]", "data-[side=right]",
        "data-[state=delayed-open]", "data-[state=closed]", "data-[align-trigger=true]", "data-[position=popper]",
    ],
    "a field's or a button group's hold on its control": [
        "group-has-[:focus-visible]/field-label", "group-has-disabled/field", "in-data-[slot=button-group]",
    ],
    "an icon after the label, which is the app's": ["has-data-[icon=inline-end]"],
    "parts and sizes this crate does not have": [
        "has-data-[slot=alert-action]", "group-data-[size=sm]/card", "file", "has-data-[slot=kbd]",
        "data-[slot=kbd]",
    ],
    "a descendant's color, which it inherits": ["**", "group-focus/dropdown-menu-item"],
    "pointer events and shrinking of an icon, which are the icon's own": ["[&_svg]"],
    "a row the header's grid makes by itself": ["has-data-[slot=card-description]"],
}
DROPPED_MODIFIERS = {modifier for modifiers in DROPPED.values() for modifier in modifiers}

LEFT_OUT = {
    "the area around a control that takes presses, as wide as the control here": [
        ("checkbox", "after"), ("radio-group-item", "after"), ("switch", "after"),
    ],
    "the underline of a line tab, an element of the trigger": [
        ("tabs-trigger", "after"), ("tabs-trigger", "group-data-horizontal/tabs"),
    ],
    "a small card, a size this crate does not have": [("card", "data-[size=sm]")],
    "an icon's color, which is its text's": [
        ("dropdown-menu-item", "*"), ("dropdown-menu-item", "[svg]"), ("alert-variant-destructive", "[svg]"),
    ],
    "an icon's size, which another part gives": [
        ("select-trigger", "[&_svg:not([class*='size-'])]"), ("dropdown-menu-sub-trigger", "[&_svg:not([class*='size-'])]"),
        ("dropdown-menu-checkbox-item", "[&_svg:not([class*='size-'])]"),
    ],
    "the menu item's inset, which every row of a menu takes": [
        ("dropdown-menu-checkbox-item", "data-inset"), ("dropdown-menu-label", "data-inset"),
        ("dropdown-menu-sub-trigger", "data-inset"),
    ],
}

DROPPED_UTILITIES = re.compile(
    r"^(peer|isolate|animate-.*|fade-.*|zoom-.*|slide-.*|duration-100|bg-clip-padding|resize-none|"
    r"field-sizing-content|scroll-my-.*|overflow-x-hidden|overflow-y-auto|origin-\(.*|max-h-\(.*|w-\(.*|"
    r"max-w-\[calc\(100%-2rem\)\]|cn-.*|group/.*|\[--.*|motion-reduce.*)$"
)
RENAMED_UTILITIES = {
    "transition-[color,box-shadow]": "transition",
    "transition-[color,box-shadow,background-color]": "transition",
    "transition-[color,border-color]": "transition-colors",
}

ICON = "[&_svg:not([class*='size-'])]"
ICON_START = "has-data-[icon=inline-start]"
LINE = "group-data-[variant=line]/tabs-list"
RAISED = "group-data-[variant=default]/tabs-list"
HORIZONTAL = "group-data-horizontal/tabs"
VERTICAL = "group-data-vertical/tabs"


def shadcn_repo():
    if len(sys.argv) > 1:
        return sys.argv[1]
    for candidate in (os.path.join(ROOT, "..", "shadcn-ui"), os.path.join(ROOT, "shadcn-ui")):
        if os.path.isdir(candidate):
            return candidate
    sys.exit("shadcn-ui not found: pass its path")


def show(repo, path):
    return subprocess.run(
        ["git", "-C", repo, "show", f"HEAD:apps/v4/registry/{path}"], check=True, capture_output=True, text=True
    ).stdout


def style_rules(css):
    rules = {}
    for name, body in re.findall(r"\n  \.cn-([\w-]+) \{([^}]*)\}", css):
        tokens = " ".join(body.split()).replace("@apply ", "").rstrip(";").split()
        rules.setdefault(name, []).extend(tokens)
    return rules


def structure(source, name):
    literal = r'"((?:[^"\\]|\\.)*)"'
    for found in re.finditer(literal, source):
        tokens = found.group(1).split()
        if f"cn-{name}" not in tokens:
            continue
        rest = source[found.end():]
        while more := re.match(r"\s*,\s*" + literal + r"(?!\s*:)", rest):
            tokens += more.group(1).split()
            rest = rest[more.end():]
        return tokens
    return []


def split(token):
    parts, depth, start = [], 0, 0
    for at, char in enumerate(token):
        depth += char in "[("
        depth -= char in "])"
        if char == ":" and depth == 0:
            parts.append(token[start:at])
            start = at + 1
    return parts, token[start:]


def points(number):
    return f"{number:g}px"


def radius(match):
    side, step, cap = match.group(1) or "", match.group(2), match.group(3)
    factor = RADIUS_STEPS[step]
    if cap:
        factor = min(factor, float(cap) / DEFAULT_RADIUS_POINTS)
    return f"rounded{side}-[var(--radius)]" if factor == 1 else f"rounded{side}-[calc(var(--radius)*{factor:g})]"


def value(utility, card_spacing):
    utility = RENAMED_UTILITIES.get(utility, utility)
    utility = re.sub(r"\[calc\(--spacing\(([\d.]+)\)\)\]", r"\1", utility)
    utility = re.sub(r"\(--card-spacing\)", card_spacing, utility)
    utility = re.sub(r"^rounded(-[trbl]{1,2})?-(sm|md|lg|xl|2xl|3xl|4xl)()$", radius, utility)
    return re.sub(r"^rounded(-[trbl]{1,2})?-\[min\(var\(--radius-(\w+)\),(\d+)px\)\]$", radius, utility)


BORDER_WIDTH = re.compile(r"^border(-[trblxy])?(-\d+)?$")
BORDER_COLOR = re.compile(r"^border-(?!([trblxy]|\d+|[trblxy]-\d+)$)")


def settle(tokens):
    split_tokens = [split(token) for token in tokens]
    plain = [utility for modifiers, utility in split_tokens if not modifiers]
    if any(BORDER_WIDTH.match(u) for u in plain) and not any(BORDER_COLOR.match(u) for u in plain):
        tokens = tokens + ["border-border"]
    dark_fill = any(m == ["dark"] and u.startswith("bg-") for m, u in split_tokens)
    for state in ("checked",):
        fills = [u for m, u in split_tokens if m == [state] and u.startswith("bg-")]
        if dark_fill and fills and not any(m == ["dark", state] and u.startswith("bg-") for m, u in split_tokens):
            tokens = tokens + [f"dark:{state}:{fills[-1]}"]
        borders = [u for m, u in split_tokens if m == [state] and u.startswith("border-")]
        if borders and any(m == ["focus-visible"] and u.startswith("border-") for m, u in split_tokens):
            tokens = tokens + [f"focus-visible:{state}:{borders[-1]}"]
    return tokens


class Style:
    def __init__(self, name, css):
        self.name = name
        self.rules = style_rules(css)
        spacing = [t for t in self.rules["card"] if t.startswith("[--card-spacing:")]
        self.card_spacing = re.search(r"--spacing\((\d+)\)", spacing[0]).group(1)


class Source:
    def __init__(self, repo):
        self.styles = [Style(s, show(repo, f"styles/style-{s}.css")) for s in STYLES]
        self.repo, self.files, self.seen, self.taken = repo, {}, {}, set()

    def file(self, name):
        if name not in self.files:
            self.files[name] = show(self.repo, f"bases/radix/ui/{name}.tsx")
        return self.files[name]

    def tokens(self, style, file, name):
        shared = [t for t in structure(self.file(file), name) if t != f"cn-{name}"]
        own = style.rules.get(name, [])
        if not shared and not any(name in s.rules for s in self.styles):
            sys.exit(f"{file}.tsx: no part cn-{name}")
        return own + shared

    def part(self, style, file, names, given=(), only=None, keep=None, leave=None, add="", bare=False):
        given = set(given)
        base, conditional = [], []
        for name in names:
            for token in self.tokens(style, file, name):
                modifiers, utility = split(token)
                important = utility.endswith("!")
                utility = utility.removesuffix("!")
                if DROPPED_UTILITIES.match(utility) or DROPPED_MODIFIERS & set(modifiers):
                    continue
                if modifiers[:1] == ["*"]:
                    modifiers = modifiers[1:]
                facets = [m for m in modifiers if m not in PLAIN and m not in RENAMED]
                for facet in facets:
                    self.seen.setdefault((name, facet), style.name)
                if only is not None and only not in facets:
                    continue
                if any(f not in given and f != only for f in facets):
                    continue
                self.taken.update((name, f) for f in facets)
                rest = [RENAMED.get(m, m) for m in modifiers if m not in facets]
                out = ":".join([m for m in rest if m] + [value(utility, style.card_spacing)])
                out += "!" if important and not only else ""
                if (keep and not re.match(keep, out)) or (leave and re.match(leave, out)):
                    continue
                strong = important or any(f in given for f in facets)
                (conditional if strong else base).append(out)
        tokens = base + conditional + add.split()
        tokens = tokens if only or keep or bare else settle(tokens)
        return " ".join(dict.fromkeys(reversed(tokens)).__reversed__())

    def check(self):
        left_out = {part for parts in LEFT_OUT.values() for part in parts}
        missed = {k: v for k, v in self.seen.items() if k not in self.taken and k not in left_out}
        for (name, facet), style in missed.items():
            print(f"cn-{name} ({style}): no rule for `{facet}:`", file=sys.stderr)
        if missed:
            sys.exit(1)


def length(tokens, prefix):
    found = [t for t in tokens.split() if re.match(prefix + r"-[\d.]+$", t)]
    return float(found[-1].rsplit("-", 1)[1]) * SPACING_POINTS if found else 0


class Tables:
    def __init__(self, source):
        self.source, self.parts, self.numbers = source, {}, {}

    def add(self, name, file, names, after=None, **how):
        strings = []
        for style in self.source.styles:
            tokens = self.source.part(style, file, names.split(), **how)
            strings.append(after(style, tokens) if after else tokens)
        self.parts[name] = strings

    def __getitem__(self, name):
        return self.parts[name]


INVALID = "aria-invalid"


def button(tables):
    tables.add("BUTTON", "button", "button", leave=".*aria-invalid:", bare=True)
    for variant in ["default", "outline", "secondary", "ghost", "destructive", "link"]:
        tables.add(f"BUTTON_VARIANT_{variant.upper()}", "button", f"button-variant-{variant}", bare=True)
    for size in ["default", "xs", "sm", "lg", "icon", "icon-xs", "icon-sm", "icon-lg"]:
        name = f"BUTTON_SIZE_{size.upper().replace('-', '_')}"
        tables.add(name, "button", f"button-size-{size}")
        tables.add(f"{name}_GLYPH", "button", f"button button-size-{size}", only=ICON)
        if not size.startswith("icon"):
            tables.add(f"{name}_WITH_ICON", "button", f"button-size-{size}", only=ICON_START)


def fields(tables):
    tables.add("INPUT", "input", "input", add="shrink")
    tables.add("TEXTAREA", "textarea", "textarea", add="shrink")
    tables.numbers["TEXTAREA_CHROME"] = [2 * length(t, "py") + 2 for t in tables["TEXTAREA"]]


def card(tables):
    footer = "has-data-[slot=card-footer]"
    tables.add("CARD", "card", "card", leave="group/")
    tables.add("CARD_HEADER", "card", "card-header", leave="group/")
    tables.add("CARD_HEADER_WITH_ACTION", "card", "card-header", only="has-data-[slot=card-action]")
    for part in ["title", "description", "action", "content"]:
        tables.add(f"CARD_{part.upper()}", "card", f"card-{part}")
    tables.add("CARD_FLUSH", "card", "card", only=footer)
    tables.add("CARD_FOOTER", "card", "card-footer")
    for at, style in enumerate(tables.source.styles):
        if tables.parts["CARD_FLUSH"][at]:
            tables.parts["CARD_FOOTER"][at] += f" -mb-{style.card_spacing}"
    del tables.parts["CARD_FLUSH"]


def badge(tables):
    tables.add("BADGE", "badge", "badge", leave=".*aria-invalid:")
    tables.add("BADGE_WITH_ICON", "badge", "badge", only=ICON_START)
    tables.add("BADGE_GLYPH", "badge", "badge", only="[&>svg]")
    tables.add("BADGE_INVALID", "badge", "badge", after=stripped(INVALID), keep=".*aria-invalid:")
    for variant in ["default", "secondary", "destructive", "outline", "ghost", "link"]:
        tables.add(f"BADGE_VARIANT_{variant.upper()}", "badge", f"badge-variant-{variant}", bare=True)


def stripped(modifier):
    return lambda _style, tokens: " ".join(t.replace(f"{modifier}:", "") for t in tokens.split())


def checks(tables):
    tables.add("CHECKBOX", "checkbox", "checkbox", given=["not-data-checked"])
    tables.add("CHECKBOX_INDICATOR", "checkbox", "checkbox-indicator")
    tables.add("CHECKBOX_GLYPH", "checkbox", "checkbox-indicator", only="[&>svg]")
    tables.add("RADIO_GROUP", "radio-group", "radio-group")
    tables.add("RADIO", "radio-group", "radio-group-item", leave=".*aria-invalid:")
    tables.add("RADIO_INVALID", "radio-group", "radio-group-item", after=stripped(INVALID), keep=".*aria-invalid:")
    tables.add("RADIO_DOT", "radio-group", "radio-group-indicator-icon")
    for size in ["default", "sm"]:
        tables.add(
            f"SWITCH_{size.upper()}", "switch", "switch", given=[f"data-[size={size}]"], leave=".*aria-invalid:"
        )
        tables.add(
            f"SWITCH_THUMB_{size.upper()}", "switch", "switch-thumb", given=[f"group-data-[size={size}]/switch"],
            after=slide,
        )


def slide(_style, tokens):
    width = length(tokens, "size") or length(tokens, "w")

    def moved(match):
        return f"translate-x-[{points(width + float(match.group(1)))}]"

    return re.sub(r"translate-x-\[calc\(100%([+-]\d+)px\)\]", moved, tokens)


def select(tables):
    value_slot = "data-[slot=select-value]"
    for size in ["default", "sm"]:
        tables.add(
            f"SELECT_TRIGGER_{size.upper()}", "select", "select-trigger", given=[f"data-[size={size}]"],
            leave="(.*aria-invalid:|w-fit)",
        )
    tables.add("SELECT_INVALID", "select", "select-trigger", after=stripped(INVALID), keep=".*aria-invalid:")
    tables.add("SELECT_PLACEHOLDER", "select", "select-trigger", only="data-placeholder")
    tables.add("SELECT_VALUE", "select", "select-trigger", only=value_slot)
    tables.add("SELECT_CHEVRON", "select", "select-trigger-icon")
    tables.add("SELECT_CONTENT", "select", "select-content")
    tables.add("SELECT_VIEWPORT", "select", "select-group")
    tables.add("SELECT_LABEL", "select", "select-label")
    tables.add("SELECT_ITEM", "select", "select-item", add="group flex-col items-stretch")
    tables.add("SELECT_GLYPH", "select", "select-item", only=ICON)
    tables.parts["SELECT_INDICATOR"] = [
        f"absolute -right-[{points((length(item, 'pr') or length(item, 'px')) - 2 * SPACING_POINTS)}] flex size-4 "
        "items-center justify-center opacity-0 group-selected:opacity-100"
        for item in tables["SELECT_ITEM"]
    ]


def tabs(tables):
    tables.add("TABS_HORIZONTAL", "tabs", "tabs", given=["data-horizontal"])
    tables.add("TABS_VERTICAL", "tabs", "tabs")
    tables.add("TABS_CONTENT", "tabs", "tabs-content")
    tables.add("TABS_GLYPH", "tabs", "tabs-trigger", only=ICON)
    tables.add("TABS_WITH_ICON", "tabs", "tabs-trigger", only=ICON_START)
    for direction, along in [("HORIZONTAL", HORIZONTAL), ("VERTICAL", VERTICAL)]:
        for variant, own in [("DEFAULT", RAISED), ("LINE", LINE)]:
            listed = [along] + (["data-[variant=line]"] if variant == "LINE" else [])
            tables.add(
                f"TABS_LIST_{variant}_{direction}", "tabs", f"tabs-list tabs-list-variant-{variant.lower()}",
                given=listed,
            )
            heights = {
                style: length(lists, "h") - (2 * length(lists, "p") or 6) - 1
                for style, lists in zip(STYLES, tables[f"TABS_LIST_{variant}_{direction}"])
            }

            def sized(style, tokens, heights=heights, vertical=direction == "VERTICAL"):
                height = [] if vertical else [f"h-[{points(heights[style.name])}]"]
                kept = [t for t in tokens.split() if t != "h-[calc(100%-1px)]"]
                return " ".join(["flex-auto" if t == "flex-1" else t for t in kept] + height + ["group"])

            tables.add(
                f"TABS_TRIGGER_{variant}_{direction}", "tabs", "tabs-trigger", given=[along, own], after=sized
            )


def dialog(tables):
    tables.add("DIALOG_OVERLAY", "dialog", "dialog-overlay")
    placed = r"(fixed|top-1/2|left-1/2|-translate-[xy]-1/2)$"
    tables.add("DIALOG_CONTENT", "dialog", "dialog-content", leave=placed, add="relative")
    for part in ["close", "header", "footer", "title", "description"]:
        tables.add(f"DIALOG_{part.upper()}", "dialog", f"dialog-{part}")


def dropdown_menu(tables):
    menu, padding, destructive = "dropdown-menu", r"p-[\d.]+$", "data-[variant=destructive]"
    tables.add("DROPDOWN_CONTENT", menu, f"{menu}-content", leave=padding)
    tables.add("DROPDOWN_ITEMS", menu, f"{menu}-content", keep=padding)
    tables.add("DROPDOWN_ITEM", menu, f"{menu}-item")
    tables.add("DROPDOWN_ITEM_DESTRUCTIVE", menu, f"{menu}-item", only=destructive, leave=".*svg")
    tables.add("DROPDOWN_INSET", menu, f"{menu}-item", only="data-inset")
    tables.add("DROPDOWN_GLYPH", menu, f"{menu}-item", only=ICON)
    tables.add("DROPDOWN_CHECKABLE", menu, f"{menu}-checkbox-item")
    tables.add(
        "DROPDOWN_INDICATOR", menu, f"{menu}-item-indicator", add="opacity-0 checked:opacity-100"
    )
    tables.add("DROPDOWN_LABEL", menu, f"{menu}-label")
    tables.add("DROPDOWN_SEPARATOR", menu, f"{menu}-separator")
    tables.add("DROPDOWN_SHORTCUT", menu, f"{menu}-shortcut")
    tables.add("DROPDOWN_SUB_TRIGGER", menu, f"{menu}-sub-trigger")
    tables.add("DROPDOWN_SUB_TRIGGER_OPEN", menu, f"{menu}-sub-trigger", only="data-open")


def popups(tables):
    tables.add("POPOVER_CONTENT", "popover", "popover-content")
    for part in ["header", "title", "description"]:
        tables.add(f"POPOVER_{part.upper()}", "popover", f"popover-{part}")
    tables.add("TOOLTIP_CONTENT", "tooltip", "tooltip-content", add="relative")
    tables.add(
        "TOOLTIP_ARROW", "tooltip", "tooltip-arrow", leave=r"(-?translate-y|fill-|data-)"
    )


def alert(tables):
    icon = "[svg]"
    tables.add("ALERT", "alert", "alert")
    tables.add("ALERT_WITH_ICON", "alert", "alert", only="has-[>svg]")
    tables.add("ALERT_GLYPH", "alert", "alert", only=icon)
    tables.add("ALERT_GLYPH_SIZE", "alert", "alert", only="[svg:not([class*='size-'])]")
    tables.add("ALERT_BAR", "alert", "alert", only="after")
    for variant in ["default", "destructive"]:
        tables.add(f"ALERT_VARIANT_{variant.upper()}", "alert", f"alert-variant-{variant}", bare=True)
        tables.add(f"ALERT_BAR_{variant.upper()}", "alert", f"alert-variant-{variant}", only="after")
    tables.add("ALERT_TITLE", "alert", "alert-title")
    tables.add("ALERT_BESIDE_ICON", "alert", "alert-title", only="group-has-[>svg]/alert")
    tables.add("ALERT_DESCRIPTION", "alert", "alert-description")
    tables.add(
        "ALERT_DESCRIPTION_DESTRUCTIVE", "alert", "alert-variant-destructive", only="data-[slot=alert-description]"
    )


def rust(tables):
    count = len(STYLES)
    out = [
        "//! The classes of shadcn/ui's styles, written by `tools/styles.py` from",
        "//! shadcn's repository: do not edit. A table has a string per style, in the",
        f"//! order {', '.join(s.title() for s in STYLES[:4])},",
        f"//! {', '.join(s.title() for s in STYLES[4:])}.",
        "",
        "use super::Part;",
        "",
    ]
    for name, strings in tables.parts.items():
        out.append(f"pub(crate) const {name}: Part = [")
        out += [f'    "{s}",' for s in strings]
        out.append("];")
    for name, numbers in tables.numbers.items():
        values = ", ".join(f"{n:.1f}" for n in numbers)
        out.append(f"pub(crate) const {name}: [f32; {count}] = [{values}];")
    out += ["", "#[cfg(test)]", "pub(crate) const ALL: &[(&str, Part)] = &["]
    out += [f'    ("{name}", {name}),' for name in tables.parts]
    out.append("];")
    return "\n".join(out) + "\n"


def main():
    source = Source(shadcn_repo())
    tables = Tables(source)
    for component in [button, fields, card, badge, checks, select, tabs, dialog, dropdown_menu, popups, alert]:
        component(tables)
    source.check()
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w") as f:
        f.write(rust(tables))
    print(f"wrote {os.path.relpath(OUT, ROOT)}: {len(tables.parts)} parts in {len(STYLES)} styles")


if __name__ == "__main__":
    main()
