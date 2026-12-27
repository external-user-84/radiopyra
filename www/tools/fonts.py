"""Radio Canada (text) and Radio Canada Big (headings), cut down to the
characters the site uses: Latin, Polish letters, common punctuation.
Run after changing the packages in package.json; the result is committed."""
import os, shutil, subprocess, sys

from fontTools.ttLib import TTFont

here = os.path.dirname(os.path.abspath(__file__))
mods = os.path.join(here, "..", "node_modules", "@fontsource-variable")
out = os.path.join(here, "..", "src", "fonts")
polish = "U+0104-0107,U+0118-0119,U+0141-0144,U+015A-015B,U+0179-017C"
latin = "U+0020-007E,U+00A0,U+00A9,U+00AB,U+00B0,U+00B7,U+00BB,U+00C0-00FF,U+2013-2014,U+2018-201E,U+2026,U+2212,U+00D7"
for family, short in (("radio-canada", "text"), ("radio-canada-big", "big")):
    for part, chars in (("latin", latin), ("latin-ext", polish)):
        name = f"{short}-{'pl' if part != 'latin' else 'latin'}.woff2"
        subprocess.run([sys.executable, "-m", "fontTools.subset", os.path.join(mods, family, "files", f"{family}-{part}-wght-normal.woff2"),
                        f"--unicodes={chars}", "--flavor=woff2", "--layout-features=kern,liga,mark,mkmk,ccmp,locl,tnum",
                        f"--output-file={os.path.join(out, name)}"], check=True)
        # the fonts' no-break space is narrower than the space: use the space
        font = TTFont(os.path.join(out, name))
        for table in font["cmap"].tables:
            if 0xA0 in table.cmap:
                table.cmap[0xA0] = table.cmap[0x20]
        font.save(os.path.join(out, name))
        print(name, os.path.getsize(os.path.join(out, name)) // 1024, "kB")
    shutil.copy(os.path.join(mods, family, "LICENSE"), os.path.join(out, f"{family}-LICENSE.txt"))
