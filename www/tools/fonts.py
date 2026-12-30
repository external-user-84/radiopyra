"""Radio Canada (text) and Radio Canada Big (headings), cut down to the
characters the site uses, in three files each: latin (western Europe and
punctuation, on every page), pl (Polish letters) and eu (the other languages
with accents: Czech, Slovak, the rare letters of the rest). Browsers take a
file only when the page has one of its characters (unicode-range in
src/scss/site.scss: the same lists, keep them so). Cyrillic, Japanese,
Chinese and Korean are not in these typefaces: the page uses the system's.
Run after changing the packages in package.json; the result is committed."""
import os, shutil, subprocess, sys

from fontTools.ttLib import TTFont
from fontTools.ttLib.tables._g_l_y_f import Glyph

here = os.path.dirname(os.path.abspath(__file__))
mods = os.path.join(here, "..", "node_modules", "@fontsource-variable")
out = os.path.join(here, "..", "src", "fonts")
PARTS = {
    "latin": ("latin", "U+0020-007E,U+00A0,U+00A1,U+00A7,U+00A9-00AB,U+00B0,U+00B7,U+00BA,U+00BB,U+00BF,U+00C0-00FF,U+0152-0153,"
              "U+2013-2014,U+2018-201A,U+201C-201E,U+2026,U+2039-203A,U+2212"),
    "pl": ("latin-ext", "U+0104-0107,U+0118-0119,U+0141-0144,U+015A-015B,U+0179-017C"),
    "eu": ("latin-ext", "U+010C-010F,U+011A-011B,U+0132-0133,U+0139-013A,U+013D-013E,U+0147-0148,U+0154-0155,U+0158-0159,"
           "U+0160-0161,U+0164-0165,U+016E-016F,U+0178,U+017D-017E,U+1E9E"),
}
# what each language needs beyond A-Z, a-z and digits
LETTERS = {
    "pl": "ąćęłńóśźż", "cs": "áčďéěíňóřšťúůýž", "sk": "áäčďéíĺľňóôŕšťúýž", "da": "æøåé", "nb": "æøåéèòôü", "sv": "åäöéàü", "de": "äöüßẞ",
    "es": "áéíñóúüªº", "fr": "àâæçéèêëîïôœùûüÿ", "it": "àèéìíîòóùúªº", "nl": "áàäéèëíïóöúüĳ", "pt": "áàâãçéêíóôõúüªº",
}
SIGNS = " \u00a0\u202f„“”‘’‚«»‹›¿¡–…·°§©-−"


def chars(font):
    return {c for table in font["cmap"].tables for c in table.cmap}


def narrow_space(font):
    """French has a narrow no-break space (U+202F) before ; : ! ?, which the typeface lacks."""
    name = "uni202F"
    space = font["hmtx"]["space"][0]
    for table in ("glyf", "gvar", "HVAR"):
        font[table]  # read with the old list of glyphs
    font.setGlyphOrder(font.getGlyphOrder() + [name])
    font["glyf"][name] = Glyph()
    font["hmtx"][name] = (round(space * 0.6), 0)
    font["gvar"].variations[name] = []
    widths = font["HVAR"].table.AdvWidthMap
    if widths:
        widths.mapping[name] = widths.mapping["space"]
    for table in font["cmap"].tables:
        if table.isUnicode():
            table.cmap[0x202F] = name


for family, short in (("radio-canada", "text"), ("radio-canada-big", "big")):
    have = set()
    for part, (source, wanted) in PARTS.items():
        file = os.path.join(out, f"{short}-{part}.woff2")
        subprocess.run([sys.executable, "-m", "fontTools.subset", os.path.join(mods, family, "files", f"{family}-{source}-wght-normal.woff2"),
                        f"--unicodes={wanted}", "--flavor=woff2", "--layout-features=kern,liga,mark,mkmk,ccmp,locl,tnum",
                        f"--output-file={file}"], check=True)
        font = TTFont(file, recalcTimestamp=False)
        # the fonts' no-break space is narrower than the space: use the space
        for table in font["cmap"].tables:
            if 0xA0 in table.cmap:
                table.cmap[0xA0] = table.cmap[0x20]
        if part == "latin":
            narrow_space(font)
        font.save(file)
        have |= chars(TTFont(file))
        print(os.path.basename(file), f"{os.path.getsize(file) / 1024:.1f} kB")
    for lang, letters in LETTERS.items():
        missing = {c for c in letters + letters.upper() + SIGNS if ord(c) not in have and c != "S"}
        if missing:
            sys.exit(f"{family}: no {' '.join(sorted(missing))} for {lang}")
    shutil.copy(os.path.join(mods, family, "LICENSE"), os.path.join(out, f"{family}-LICENSE.txt"))
