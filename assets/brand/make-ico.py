"""Build radiopyra.ico (Windows executable icon) from the logo PNG.

Run from the repository root: python assets/brand/make-ico.py
"""
from PIL import Image

SRC = "assets/brand/radiopyra-1254.png"
OUT = "apps/radiopyra/radiopyra.ico"
SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]

img = Image.open(SRC).convert("RGBA")
# square canvas with the logo centred, transparent padding
bbox = img.getbbox()
img = img.crop(bbox)
side = max(img.size)
canvas = Image.new("RGBA", (side, side), (0, 0, 0, 0))
canvas.paste(img, ((side - img.width) // 2, (side - img.height) // 2))
# each size scaled separately from the full image for the sharpest result
frames = [canvas.resize((s, s), Image.LANCZOS) for s in SIZES]
frames[-1].save(OUT, format="ICO", sizes=[(s, s) for s in SIZES],
                append_images=frames[:-1])
preview = Image.new("RGBA", (sum(SIZES) + 10 * len(SIZES), 256), (255, 255, 255, 255))
x = 0
for f in frames:
    preview.paste(f, (x, 0), f)
    x += f.width + 10
preview.save("target/ico-preview.png")
print("ok", OUT)

# Picture for the system media panel ("now playing") when a song has no
# cover: the pyra on the cream of the brand, 300x300 PNG.
cover = Image.new("RGBA", (300, 300), (255, 246, 228, 255))
logo = canvas.resize((240, 240), Image.LANCZOS)
cover.paste(logo, (30, 34), logo)
cover.convert("RGB").save("apps/radiopyra/ui/now-playing.png", optimize=True)
print("ok apps/radiopyra/ui/now-playing.png")

# Linux (desktop file, AppImage, Flatpak) and macOS (.icns via iconutil)
# icons: the logo on a transparent square.
canvas.resize((512, 512), Image.LANCZOS).save(
    "packaging/linux/com.radiopyra.RadioPyra.png", optimize=True)
canvas.resize((1024, 1024), Image.LANCZOS).save(
    "packaging/macos/icon-1024.png", optimize=True)
print("ok packaging/linux, packaging/macos icons")
