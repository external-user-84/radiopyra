#!/usr/bin/env python3
"""Refresh the English translation file from the sources.

Collects every text marked with @tr("…") in ui/*.slint and tr!("…") in
src/*.rs, keeps existing translations, adds new texts with an empty msgstr
(the `every_message_translated` test then fails until they are translated)
and drops texts no longer used.

    python apps/radiopyra/translations/update-po.py
"""
import glob
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.dirname(HERE)
PO = os.path.join(HERE, "en", "LC_MESSAGES", "radiopyra.po")
MARK = re.compile(r'(?:@tr|(?<!\w)tr!)\(\s*"((?:[^"\\]|\\.)*)"')
# Rust constants translated as a whole: name -> source file
CONSTS = {"INFO": "src/dialogs.rs"}


def unescape(s):
    return re.sub(r'\\(.)', lambda m: {"n": "\n", "t": "\t"}.get(m.group(1), m.group(1)), s)


def escape(s):
    return s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")


def collect():
    ids = []
    files = sorted(glob.glob(os.path.join(APP, "ui", "*.slint"))) + sorted(
        glob.glob(os.path.join(APP, "src", "*.rs")))
    for f in files:
        text = open(f, encoding="utf-8").read()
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


def read_po():
    table = {}
    if not os.path.exists(PO):
        return table
    cur, field = None, None
    msgid, msgstr = "", ""
    for line in open(PO, encoding="utf-8").read().splitlines() + ["msgid \"\""]:
        line = line.strip()
        if line.startswith("msgid "):
            if msgid:
                table[msgid] = msgstr
            msgid, msgstr, field = unescape(line[7:-1]), "", "id"
        elif line.startswith("msgstr "):
            msgstr, field = unescape(line[8:-1]), "str"
        elif line.startswith('"'):
            if field == "id":
                msgid += unescape(line[1:-1])
            elif field == "str":
                msgstr += unescape(line[1:-1])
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


def main():
    old = read_po()
    ids = collect()
    out = [
        '# RadioPyra – English translation (source language: Polish).',
        '# Regenerate the list of texts with translations/update-po.py.',
        'msgid ""',
        'msgstr ""',
        '"Content-Type: text/plain; charset=UTF-8\\n"',
        '"Language: en\\n"',
        '',
    ]
    missing = 0
    for s in ids:
        tr = old.get(s, "")
        missing += not tr
        out.append("msgid " + po_string(s))
        out.append("msgstr " + po_string(tr))
        out.append("")
    os.makedirs(os.path.dirname(PO), exist_ok=True)
    open(PO, "w", encoding="utf-8", newline="\n").write("\n".join(out))
    print(f"{len(ids)} texts, {missing} untranslated -> {PO}")


if __name__ == "__main__":
    main()
