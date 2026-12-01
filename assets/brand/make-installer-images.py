"""Images for the Windows installer (Inno Setup) in the pyra colours.

Run from the repository root: python assets/brand/make-installer-images.py
Writes packaging/windows/wizard-*.png: the tall picture on the welcome and
finish pages and the small one in the header of the other pages, each at
100/125/150/200 % display scaling.
"""
from PIL import Image, ImageDraw, ImageFilter, ImageFont

LOGO = "assets/brand/radiopyra-1254.png"
OUT = "packaging/windows"
ORANGE = (240, 176, 68)
LIGHT = (252, 214, 140)
BROWN = (79, 21, 5)
DEEP = (52, 14, 4)
CREAM = (255, 246, 228)

logo = Image.open(LOGO).convert("RGBA")
logo = logo.crop(logo.getbbox())


def font(size, bold=True):
    name = "segoeuib.ttf" if bold else "segoeui.ttf"
    try:
        return ImageFont.truetype(f"C:/Windows/Fonts/{name}", size)
    except OSError:
        return ImageFont.load_default(size)


def tall(scale):
    w, h = round(164 * scale), round(314 * scale)
    img = Image.new("RGB", (w, h))
    px = img.load()
    # warm orange at the top fading to deep brown
    for y in range(h):
        t = y / (h - 1)
        t = t * t * (3 - 2 * t)
        a, b = (LIGHT, ORANGE) if t < 0.45 else (ORANGE, DEEP)
        u = t / 0.45 if t < 0.45 else (t - 0.45) / 0.55
        c = tuple(round(a[i] + (b[i] - a[i]) * u) for i in range(3))
        for x in range(w):
            px[x, y] = c
    d = ImageDraw.Draw(img, "RGBA")
    # radio waves spreading from the antenna tip
    size = round(118 * scale)
    sx, sy = (w - size) // 2, round(h * 0.2)
    cx, cy = w / 2, sy + size * 0.13
    for i, r in enumerate([0.5, 0.66, 0.82, 0.98]):
        rr = r * w
        d.arc((cx - rr, cy - rr, cx + rr, cy + rr), 200, 340,
              fill=(255, 255, 255, 80 - i * 15), width=max(2, round(2 * scale)))
    # soft shadow, then the pyra
    pyra = logo.resize((size, size), Image.LANCZOS)
    shadow = Image.new("RGBA", img.size, (0, 0, 0, 0))
    alpha = pyra.split()[3].point(lambda v: v * 0.45)
    shadow.paste((40, 10, 0, 255), (sx + round(3 * scale), sy + round(5 * scale)), alpha)
    shadow = shadow.filter(ImageFilter.GaussianBlur(4 * scale))
    img.paste(shadow, (0, 0), shadow)
    img.paste(pyra, (sx, sy), pyra)
    # the name only: the same picture serves every installer language
    f = font(round(21 * scale))
    text = "RadioPyra"
    tw = d.textlength(text, font=f)
    ty = round(h * 0.68)
    d.text(((w - tw) / 2, ty), text, font=f, fill=CREAM)
    return img


def small(scale):
    s = round(55 * scale)
    img = Image.new("RGBA", (s, s), CREAM + (255,))
    d = ImageDraw.Draw(img)
    r = round(8 * scale)
    pad = round(2 * scale)
    d.rounded_rectangle((pad, pad, s - pad - 1, s - pad - 1), r, fill=ORANGE)
    inner = round(s * 0.82)
    pyra = logo.resize((inner, inner), Image.LANCZOS)
    img.paste(pyra, ((s - inner) // 2, (s - inner) // 2 + round(1 * scale)), pyra)
    return img.convert("RGB")


for pct, scale in [(100, 1), (125, 1.25), (150, 1.5), (200, 2)]:
    tall(scale).save(f"{OUT}/wizard-{pct}.png")
    small(scale).save(f"{OUT}/wizard-small-{pct}.png")
print("ok")
