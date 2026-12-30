"""The small flags of the language menu: one file, src/img/flags.svg
(committed), one flag below another in the order of the LANGUAGES list in
site/lib/languages.php. Our own drawings from the published proportions and
colours, fitted into 4:3; coats of arms are cut down to what can be seen at
20 pixels. Each flag is 40 x 30 units in a row of 40; the numbers of the
rows are in src/scss/site.scss."""
import math, os

out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src", "img", "flags.svg")


def n(x):
    return f"{x:.2f}".rstrip("0").rstrip(".").replace("-0.", "-.") if x else "0"


def box(x, y, w, h, fill):
    return f'<path fill="{fill}" d="M{n(x)} {n(y)}h{n(w)}v{n(h)}H{n(x)}z"/>'


def rows(*bands):
    y, s = 0, ""
    for height, fill in bands:
        s += box(0, y, 40, height, fill)
        y += height
    return s


def columns(*bands):
    x, s = 0, ""
    for width, fill in bands:
        s += box(x, 0, width, 30, fill)
        x += width
    return s


def cross(x, y, wide, fill):
    """a Nordic cross around the point where its arms meet"""
    return f'<path fill="{fill}" d="M0 {n(y - wide / 2)}h40v{n(wide)}H0zM{n(x - wide / 2)} 0h{n(wide)}v30h{n(-wide)}z"/>'


def star(x, y, r, turn=0.0):
    points = []
    for i in range(10):
        a = math.radians(turn - 90 + 36 * i)
        k = r if i % 2 == 0 else r * 0.381966
        points.append(f"{n(x + k * math.cos(a))} {n(y + k * math.sin(a))}")
    return "M" + "L".join(points) + "z"


def china():
    d = star(7.5, 7.5, 4.5)
    # a point of every small star looks at the middle of the large one
    for x, y in ((15, 3), (18, 6), (18, 10.5), (15, 13.5)):
        d += star(x, y, 1.5, math.degrees(math.atan2(7.5 - y, 7.5 - x)) + 90)
    return box(0, 0, 40, 30, "#de2910") + f'<path fill="#ffde00" d="{d}"/>'


def korea():
    turn = math.degrees(math.atan2(2, 3))
    r = 7.5
    circle = (f'<circle r="{r}" fill="#0047a0"/>'
              f'<path fill="#cd2e3a" d="M{-r} 0A3.75 3.75 0 0 0 0 0A3.75 3.75 0 0 1 {r} 0A{r} {r} 0 0 0 {-r} 0z"/>')

    def bars(at, lines):
        """three bars across the diagonal, from the middle of the flag outwards"""
        d = ""
        for i, whole in enumerate(lines):
            x = at * (11.25 + i * 1.875 + 0.625)
            d += f"M{n(x)} -3.75V3.75" if whole else f"M{n(x)} -3.75V-.4M{n(x)} .4V3.75"
        return d
    falling = bars(-1, (1, 1, 1)) + bars(1, (0, 0, 0))
    rising = bars(1, (0, 1, 0)) + bars(-1, (1, 0, 1))
    return (box(0, 0, 40, 30, "#fff") + f'<g transform="translate(20 15)"><g transform="rotate({turn:.2f})">{circle}'
            f'<path stroke="#000" stroke-width="1.25" d="{falling}"/></g>'
            f'<path stroke="#000" stroke-width="1.25" d="{rising}" transform="rotate({-turn:.2f})"/></g>')


def britain():
    diagonals = 'd="M0 0L40 30M40 0L0 30"'
    return (box(0, 0, 40, 30, "#012169") + f'<path stroke="#fff" stroke-width="6" {diagonals}/>'
            '<clipPath id="w"><path d="M20 15h20v15zM20 15v15H0zM20 15H0V0zM20 15V0h20z"/></clipPath>'
            f'<path stroke="#c8102e" stroke-width="4" clip-path="url(#w)" {diagonals}/>'
            '<path fill="#fff" d="M15 0h10v10h15v10H25v10H15V20H0V10h15z"/><path fill="#c8102e" d="M17 0h6v12h17v6H23v12h-6V18H0v-6h17z"/>')


def spain():
    return (rows((7.5, "#aa151b"), (15, "#f1bf00"), (7.5, "#aa151b"))
            # the pillars, the crown, the shield with its castle, lion, stripes and chains
            + '<path fill="#d9d9d9" d="M6.6 12.2h1.5v7H6.6zM17.4 12.2h1.5v7h-1.5z"/><path fill="#aa151b" d="M6.1 14.4h2.5v1H6.1zM16.9 14.4h2.5v1h-2.5z"/>'
            '<path fill="#aa151b" d="M9.4 12.3h6.7v5.2a3.35 3.2 0 0 1-6.7 0z"/><path fill="#fff" d="M12.75 12.3h3.35v3.4h-3.35z"/><path fill="#f1bf00" d="M9.9 15.7h2.85v4.4q-2.85-.5-2.85-2.7zM10.4 13.1h1.4v1.8h-1.4z"/>'
            '<path fill="#aa151b" d="M10.6 15.7h.6v3.7h-.6zM11.8 15.7h.6v4.3h-.6z"/><path fill="#8b3a8f" d="M13.6 13h1.6v2h-1.6z"/>'
            '<path fill="#aa151b" d="M9.8 11.9L9.2 9.6l1.9 1L12.75 9l1.65 1.6 1.9-1-.6 2.3z"/><path fill="#fff" d="M10 11.3h5.5v.6H10z"/>')


def portugal():
    shields = "".join(f"M{n(x - .75)} {n(y - .9)}h1.5v1.1a.75 .75 0 0 1-1.5 0z" for x, y in ((16, 12.6), (16, 15), (16, 17.4), (13.95, 15), (18.05, 15)))
    return (columns((16, "#046a38"), (24, "#da291c"))
            + '<g fill="none" stroke="#ffe900" stroke-width="1.3"><circle cx="16" cy="15" r="6.9"/><ellipse cx="16" cy="15" rx="6.9" ry="2.6"/><path d="M11.2 10.1Q16 14 20.8 10.1M11.2 19.9Q16 16 20.8 19.9"/></g>'
            '<path fill="#da291c" d="M11.2 9.7h9.6v6.8a4.8 4.4 0 0 1-9.6 0z"/><path fill="#fff" d="M12.7 11.1h6.6v5.4a3.3 3.1 0 0 1-6.6 0z"/>'
            f'<path fill="#002d73" d="{shields}"/>')


def slovakia():
    return (rows((10, "#fff"), (10, "#0b4ea2"), (10, "#ee1c25"))
            + '<path fill="#fff" d="M4.6 5.6h13.8v9.6q0 6.8-6.9 9.8-6.9-3-6.9-9.8z"/><path fill="#ee1c25" d="M5.8 6.8h11.4v8.4q0 5.8-5.7 8.4-5.7-2.6-5.7-8.4z"/>'
            '<path fill="#0b4ea2" d="M6.8 19.3q1.3-1.9 2.9-.9 .4-1.9 1.8-1.9t1.8 1.9q1.6-1 2.9 .9-1.5 2.8-4.7 4.3-3.2-1.5-4.7-4.3z"/>'
            '<path fill="#fff" d="M10.75 8.2h1.5v1.7h2.1v1.4h-2.1v1.6h3v1.5h-3v2.6h-1.5v-2.6h-3v-1.5h3v-1.6H8.65V9.9h2.1z"/>')


FLAGS = [  # in the order of the languages: cs da de en es fr it nl nb pl pt sk sv ru ja zh ko
    ("cz", rows((15, "#fff"), (15, "#d7141a")) + '<path fill="#11457e" d="M0 0l20 15L0 30z"/>'),
    ("dk", box(0, 0, 40, 30, "#c8102e") + cross(15, 15, 30 / 7, "#fff")),
    ("de", rows((10, "#000"), (10, "#d00"), (10, "#ffce00"))),
    ("gb", britain()),
    ("es", spain()),
    ("fr", columns((40 / 3, "#000091"), (40 / 3, "#fff"), (40 / 3, "#e1000f"))),
    ("it", columns((40 / 3, "#008c45"), (40 / 3, "#fff"), (40 / 3, "#cd212a"))),
    ("nl", rows((10, "#ae1c28"), (10, "#fff"), (10, "#21468b"))),
    ("no", box(0, 0, 40, 30, "#ba0c2f") + cross(15, 15, 7.5, "#fff") + cross(15, 15, 3.75, "#00205b")),
    ("pl", rows((15, "#fff"), (15, "#dc143c"))),
    ("pt", portugal()),
    ("sk", slovakia()),
    ("se", box(0, 0, 40, 30, "#006aa7") + cross(15.5, 15, 6, "#fecc02")),
    ("ru", rows((10, "#fff"), (10, "#0039a6"), (10, "#d52b1e"))),
    ("jp", box(0, 0, 40, 30, "#fff") + '<circle cx="20" cy="15" r="9" fill="#bc002d"/>'),
    ("cn", china()),
    ("kr", korea()),
]

svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 {40 * len(FLAGS)}" width="40" height="{40 * len(FLAGS)}">'
for i, (code, drawing) in enumerate(FLAGS):
    # its own small picture, so that nothing sticks out over the edge
    svg += f'\n<svg id="{code}" y="{40 * i}" width="40" height="30" viewBox="0 0 40 30">{drawing}</svg>'
with open(out, "w", encoding="utf-8", newline="\n") as f:
    f.write(svg + "\n</svg>\n")
print(len(FLAGS), "flags,", os.path.getsize(out), "bytes")
