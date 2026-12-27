"""The badges at the top of the README files, as SVG files of our own
(GitHub's image proxy often cannot reach shields.io)."""
import os
from PIL import ImageFont

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".github", "img")
font = ImageFont.truetype("C:/Windows/Fonts/verdana.ttf", 110)
BADGES = {
    "badge-systems": (None, "Windows | Linux | macOS", "#541700"),
    "badge-rust": (None, "Rust", "#000000"),
    "badge-languages-en": ("languages", "English | Polski", "#a4531c"),
    "badge-languages-pl": ("języki", "polski | English", "#a4531c"),
    "badge-license-en": ("license", "GPL-3.0-or-later", "#a4531c"),
    "badge-license-pl": ("licencja", "GPL-3.0-or-later", "#a4531c"),
}


def width(text):
    return round(font.getlength(text) / 10 * 1.02) + 12


for name, (label, value, colour) in BADGES.items():
    parts, x = [], 0
    for text, fill in ((label, "#3d3230"), (value, colour)):
        if text:
            w = width(text)
            parts.append((x, w, text, fill))
            x += w
    rects = "".join(f'<path fill="{f}" d="M{a} 0h{w}v20h-{w}z"/>' for a, w, _, f in parts)
    texts = "".join(f'<text x="{a + w / 2:g}" y="14" textLength="{w - 12}">{t}</text>' for a, w, t, _ in parts)
    title = ": ".join(t for _, _, t, _ in parts)
    with open(os.path.join(out, name + ".svg"), "w", encoding="utf-8", newline="\n") as f:
        f.write(f'<svg xmlns="http://www.w3.org/2000/svg" width="{x}" height="20" role="img" aria-label="{title}"><title>{title}</title>'
                f'<clipPath id="r"><rect width="{x}" height="20" rx="3"/></clipPath><g clip-path="url(#r)">{rects}</g>'
                f'<g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" font-size="11">{texts}</g></svg>\n')
