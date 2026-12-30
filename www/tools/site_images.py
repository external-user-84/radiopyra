"""Pictures for the website from the PNG files of tools/images.mjs:
several widths of each, AVIF, in src/img/ (committed). Every language that
is in tools/out/."""
import os
from concurrent.futures import ProcessPoolExecutor
from PIL import Image

here = os.path.dirname(os.path.abspath(__file__))
src, to = os.path.join(here, "out"), os.path.join(here, "..", "src", "img")
WIDTHS = {"window": (480, 760, 1482), "compact": (480, 760, 1482), "recording": (480, 760, 1248), "equalizer": (400, 700, 1092)}


def convert(job):
    name, width = job
    im = Image.open(os.path.join(src, name + ".png")).convert("RGBA")
    if width < im.width:
        im = im.resize((width, round(im.height * width / im.width)), Image.LANCZOS)
    f = os.path.join(to, f"{name}-{width}.avif")
    im.save(f, quality=62 if width > 1000 else 70, speed=4)
    return f"{os.path.basename(f)} {im.size} {os.path.getsize(f) // 1024} kB"


if __name__ == "__main__":
    jobs = [(n[:-4], w) for n in sorted(os.listdir(src)) if n.split("-")[0] in WIDTHS for w in WIDTHS[n.split("-")[0]]]
    with ProcessPoolExecutor(6) as pool:
        print("\n".join(pool.map(convert, jobs)))
    # the picture people see when somebody shares a link
    for name in (n[:-4] for n in sorted(os.listdir(src)) if n.startswith("og-")):
        Image.open(os.path.join(src, name + ".png")).convert("RGB").save(os.path.join(to, name + ".jpg"), quality=86, optimize=True, progressive=True)
