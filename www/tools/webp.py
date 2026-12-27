"""PNG files from tools/images.mjs -> .github/img (README) as WebP."""
import glob, os
from concurrent.futures import ProcessPoolExecutor
from PIL import Image
here = os.path.dirname(os.path.abspath(__file__))
to = os.path.join(here, "..", "..", ".github", "img")
names = {"compact-pl-dark": "compact-pl", "compact-en-dark": "compact-en"}


def convert(f):
    n = os.path.splitext(os.path.basename(f))[0]
    im = Image.open(f)
    if n.startswith("og-"):
        im.convert("RGB").save(os.path.join(to, n + ".png"), optimize=True)
        return
    for a in ("equalizer", "recording"):
        n = n.removesuffix("-light") if n.startswith(a) else n
    n = names.get(n, n)
    if n.startswith("banner"):
        im = im.convert("RGB")
    im.save(os.path.join(to, n + ".webp"), quality=88, method=4)
    print(n, im.size, os.path.getsize(os.path.join(to, n + ".webp")) // 1024, "kB")


if __name__ == "__main__":
    with ProcessPoolExecutor(6) as pool:
        list(pool.map(convert, sorted(glob.glob(os.path.join(here, "out", "*.png")))))
