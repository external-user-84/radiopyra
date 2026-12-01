"""Hand-built pixel-art pyra (from the RadioPyra logo) for the spectrum display.

Usage: python pixel-pyra.py ../../apps/radiopyra/ui/pyra-pixel.png [preview.png]
"""
import sys
from PIL import Image

W, H = 22, 26
g = [['.'] * W for _ in range(H)]

def put(x, y, c):
    if 0 <= x < W and 0 <= y < H:
        g[y][x] = c

# body: pear profile (half widths per row, from the top of the body)
top = 7
hw = [3.5, 5, 6, 6.5, 7, 7.5, 8, 8.5, 9, 9.5, 10, 10, 10, 10, 9.5, 9, 8.5, 7, 5]
cx = 11.0
for t, w in enumerate(hw):
    y = top + t
    for x in range(W):
        if abs(x + 0.5 - cx) <= w:
            put(x, y, 'B')
# outline: body pixels touching the outside
inside = {(x, y) for y in range(H) for x in range(W) if g[y][x] == 'B'}
for (x, y) in inside:
    if any((x + dx, y + dy) not in inside for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
        put(x, y, 'O')

# antenna with ball and base (light, to stand out on the dark display)
for y in range(2, 6):
    put(10, y, 'W'); put(11, y, 'W')
for x in (10, 11):
    put(x, 0, 'W')
for x in (9, 10, 11, 12):
    put(x, 1, 'W')
for x in (9, 10, 11, 12):
    put(x, 6, 'O')

def mirror(points, c='O'):
    for x, y in points:
        put(x, y, c)
        put(W - 1 - x, y, c)

# radio waves
mirror([(7, 1), (6, 2), (6, 3), (7, 4)], 'W')
mirror([(4, 0), (3, 1), (3, 2), (3, 3), (3, 4), (4, 5)], 'W')

# spots
for x, y in [(6, 10), (7, 10), (14, 12), (15, 12), (15, 11), (4, 19), (5, 19), (16, 20), (17, 20), (16, 21), (8, 23), (9, 23)]:
    put(x, y, 'S')
# happy closed eyes and smile
mirror([(6, 15), (7, 14), (8, 15)])
mirror([(8, 18), (9, 19), (10, 19)])

colors = {
    'O': (90, 36, 16, 255),
    'B': (236, 170, 76, 255),
    'S': (196, 122, 46, 255),
    'W': (236, 236, 236, 255),
    '.': (0, 0, 0, 0),
}
im = Image.new('RGBA', (W, H))
for y in range(H):
    for x in range(W):
        im.putpixel((x, y), colors[g[y][x]])
im.save(sys.argv[1])
if len(sys.argv) > 2:
    im.resize((W * 12, H * 12), Image.NEAREST).save(sys.argv[2])
print('\n'.join(''.join(r) for r in g))
