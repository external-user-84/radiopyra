#!/usr/bin/env python3
"""Refresh the translation files of all languages from the sources.

Collects every text marked with @tr("…") in ui/*.slint and tr!("…") in
src/*.rs, and writes

* radiopyra.pot, the template for a new language (also the list of texts
  that the program is built with),
* <code>/LC_MESSAGES/radiopyra.po for every language in
  crates/radiopyra-app/src/lang.rs except Polish, the source language.

Existing translations stay, new texts get an empty msgstr (the program then
shows them in English) and texts no longer used are dropped. The comment
"#. …" above a text is its English version, for translators who do not know
Polish. English itself must be complete: a test checks that.

    python apps/radiopyra/translations/update-po.py
"""
import glob
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.dirname(HERE)
REGISTRY = os.path.join(APP, "..", "..", "crates", "radiopyra-app", "src", "lang.rs")
ISSUES = "https://github.com/external-user-84/radiopyra/issues"
MARK = re.compile(r'(?:@tr|(?<!\w)tr!)\(\s*"((?:[^"\\]|\\.)*)"')
# Rust constants translated as a whole: name -> source file
CONSTS = {"INFO": "src/dialogs.rs"}


def unescape(s):
    return re.sub(r'\\(.)', lambda m: {"n": "\n", "t": "\t"}.get(m.group(1), m.group(1)), s)


def escape(s):
    return (s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
            .replace("\t", "\\t"))


def languages():
    """Codes and names from the registry."""
    text = open(REGISTRY, encoding="utf-8").read()
    found = re.findall(r'^\s*language\("(\w+)", "([^"]+)"', text, re.M)
    assert len(found) > 10, "the registry in lang.rs looks different now"
    return found


def collect():
    ids = []
    files = sorted(glob.glob(os.path.join(APP, "ui", "*.slint"))) + sorted(
        glob.glob(os.path.join(APP, "src", "*.rs")))
    for f in files:
        text = open(f, encoding="utf-8").read()
        text = re.split(r"^#\[cfg\(test\)\]\s*mod ", text, flags=re.M)[0]  # nor tests
        text = re.sub(r"^\s*//.*$", "", text, flags=re.M)  # nor comments
        for m in MARK.finditer(text):
            s = unescape(m.group(1))
            if s not in ids:
                ids.append(s)
    for name, f in CONSTS.items():
        text = open(os.path.join(APP, f), encoding="utf-8").read()
        m = re.search(r'const ' + name + r': &str = "((?:[^"\\]|\\.)*)";', text, re.S)
        if m:
            # Rust line continuation: backslash-newline plus leading spaces
            raw = re.sub(r'\\\n\s*', '', m.group(1))
            ids.append(unescape(raw))
    return ids


class Entry:
    """A translation with what its translator noted next to it."""

    def __init__(self):
        self.notes, self.fuzzy, self.id, self.text = [], False, "", ""


def read_po(path):
    """{source text: Entry}; the header is under ""."""
    table = {}
    if not os.path.exists(path):
        return table
    entry, field = Entry(), None
    for line in open(path, encoding="utf-8").read().splitlines() + ["#"]:
        line = line.strip()
        if field == "text" and line.startswith(("#", "msgid ")):
            table[entry.id] = entry
            entry, field = Entry(), None
        if line.startswith("#,"):
            entry.fuzzy = "fuzzy" in line
        elif line.startswith("# "):
            entry.notes.append(line)
        elif line.startswith("msgid "):
            entry.id, field = unescape(line[7:-1]), "id"
        elif line.startswith("msgstr "):
            entry.text, field = unescape(line[8:-1]), "text"
        elif line.startswith('"') and field:
            setattr(entry, field, getattr(entry, field) + unescape(line[1:-1]))
    return table


def po_string(s):
    if "\n" not in s.rstrip("\n"):
        return '"%s"' % escape(s)
    parts = s.split("\n")
    lines = ['""']
    for i, p in enumerate(parts):
        last = i == len(parts) - 1
        if last and not p:
            break
        lines.append('"%s"' % escape(p + ("" if last else "\n")))
    return "\n".join(lines)


def header(code, old):
    """The header, with the lines that the translator's editor added."""
    fields = {
        "Project-Id-Version": "RadioPyra",
        "Report-Msgid-Bugs-To": ISSUES,
        "Language": code,
        "MIME-Version": "1.0",
        "Content-Type": "text/plain; charset=UTF-8",
        "Content-Transfer-Encoding": "8bit",
        "X-Source-Language": "pl",
    }
    for line in old.splitlines():
        key, _, value = line.partition(":")
        fields.setdefault(key.strip(), value.strip())
    return "".join(f"{k}: {v}\n" for k, v in fields.items())


def write(path, title, code, ids, old, english):
    head = old.get("", Entry())
    out = head.notes or title
    out = out + ['msgid ""', "msgstr " + po_string(header(code, head.text)), ""]
    missing = 0
    for s in ids:
        e = old.get(s, Entry())
        missing += not e.text or e.fuzzy
        out += e.notes
        if english is not None:
            out += ["#. " + line if line else "#." for line in english.get(s, "").split("\n")]
        if e.fuzzy and e.text:
            out.append("#, fuzzy")
        out += ["msgid " + po_string(s), "msgstr " + po_string(e.text), ""]
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w", encoding="utf-8", newline="\n").write("\n".join(out))
    return missing


def main():
    ids = collect()
    print(f"{len(ids)} texts; untranslated:")
    po = lambda code: os.path.join(HERE, code, "LC_MESSAGES", "radiopyra.po")
    english = {k: e.text for k, e in read_po(po("en")).items()}
    for code, name in languages():
        if code == "pl":
            continue
        latin = re.search(r"\((.+)\)", name)
        title = [
            f"# RadioPyra - {latin.group(1) if latin else name}. The source language is Polish,",
            '# the English version of every text is in the comment "#." above it.',
            "# How to translate: CONTRIBUTING.md. What is in braces stays as it is.",
        ]
        if code == "en":
            title = [
                "# RadioPyra - English (the source language is Polish). All other",
                "# translations are made from this one, so it has to be complete.",
                "# The list of texts comes from translations/update-po.py.",
            ]
        missing = write(po(code), title, code, ids, read_po(po(code)),
                        None if code == "en" else english)
        print(f"  {code} {missing}")
    title = [
        "# RadioPyra - template for a translation. The source language is Polish,",
        '# the English version of every text is in the comment "#." above it.',
        "# Copy this file, name the copy with the code of your language (es.po,",
        "# pt_BR.po) and translate that. What is in braces stays as it is.",
    ]
    write(os.path.join(HERE, "radiopyra.pot"), title, "", ids, {}, english)


if __name__ == "__main__":
    main()
