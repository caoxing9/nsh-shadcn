"""The docs site's languages. English is the source: it stays in the page's scripts, in tools/preview.py and in the
English articles. tools/page/translations/<language>.json maps an English text to its translation, and
docs/<section>/<language>/<slug>.md is a translated article.

A text without a translation shows in English, so a changed English text is never shown with the translation of the
old one. A translation keeps the tags, links, code and {values} of its English (`faults`), or the site does not build.
`python3 tools/preview.py --untranslated` lists what each language lacks.
"""

import html
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
FOLDER = os.path.join(HERE, "page/translations")
LANGUAGES = {
    "en": "English",
    "zh-CN": "简体中文",
    "ja": "日本語",
    "ko": "한국어",
    "ru": "Русский",
    "de": "Deutsch",
    "fr": "Français",
    "es": "Español",
    "pt-BR": "Português (Brasil)",
}
IN_SCRIPT = re.compile(r'\btr\((["`])(.*?)(?<!\\)\1', re.S)
IN_MARKUP = re.compile(r"__TR\((.*?)\)__", re.S)


def folder(lang):
    return "" if lang == "en" else f"{lang}/"


def one_line(text):
    return re.sub(r"\s+", " ", text).strip()


class Translator:
    def __init__(self, lang):
        self.lang = lang
        self.folder = folder(lang)
        self.shared = "../" if self.folder else ""
        self.used = set()
        self.strings = {}
        if lang != "en":
            with open(os.path.join(FOLDER, f"{lang}.json"), encoding="utf-8") as f:
                self.strings = json.load(f)
            if wrong := faults(self.strings):
                raise SystemExit(f"{lang}.json: tags, code or values differ from the English of: {wrong}")

    def __call__(self, text, **values):
        english = one_line(text)
        self.used.add(english)
        translated = self.strings.get(english, english)
        return re.sub(r"\{(\w+)\}", lambda m: str(values.get(m.group(1), m.group(0))), translated)

    def markup(self, page):
        return IN_MARKUP.sub(lambda m: self(m.group(1)), page)

    def use_script(self, script):
        self.used.update(one_line(text) for _, text in IN_SCRIPT.findall(script))

    def for_scripts(self):
        return {text: self.strings[text] for text in sorted(self.used) if text in self.strings}

    def untranslated(self):
        return sorted(self.used - self.strings.keys()) if self.lang != "en" else []

    def unused(self):
        return sorted(self.strings.keys() - self.used)


def kept(text):
    return sorted(re.findall(r"<code>.*?</code>|<[^>]+>|\{\w+\}", text))


def faults(strings):
    return [english for english, translated in strings.items() if kept(english) != kept(translated)]


def language_links(current, page):
    return "".join(
        f'<a href="{html.escape(page(lang))}" data-path="{folder(lang)}" lang="{lang}" hreflang="{lang}"'
        f'{" aria-current=" + chr(34) + "true" + chr(34) if lang == current else ""}>{name}__ICON_check__</a>'
        for lang, name in LANGUAGES.items())
