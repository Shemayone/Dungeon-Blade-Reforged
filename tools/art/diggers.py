"""The looters of the camp at work on the moor, and what they leave.

    ONLY=diggers python3 tools/art/build.py --extra

`camp/diggers.png` has four frames of 64 pixels for every class, in the
order of `players.NAMES`: the spade sunk, the spade lifted with earth on
it, the pick raised and the pick brought down. The figures are the bare ones
of `players.py`, for the old art style. In the new one the game bends the
looter's own figure over in the same way, and lays `tools()` on it
(`DIGGING` in the front end's `figure.rs`).

`surface/pits.png` has eight frames: a pit at four depths with its heap
beside it, one of the day before, and three heaps from an entrance.
"""
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw

from players import NAMES

ART = Path(__file__).resolve().parents[2] / "godot" / "art"
INK = "#150f1c"
WOOD, OAK, SHINE = "#7d4a2c", "#b0713c", "#e0a35c"
IRON, STEEL, GLINT = "#4d5a70", "#9fb0c0", "#eef4f2"
EARTH = ("#2a1d1c", "#412b24", "#5b3b2b", "#775036", "#956a45")


def strip(frames):
    sheet = Image.new("RGBA", (64 * len(frames), 64))
    for n, im in enumerate(frames):
        sheet.paste(im, (64 * n, 0))
    return sheet


def figure(name, sheet):
    with Image.open(ART / f"player/{name}_bare_{sheet}.png") as im:
        return im.convert("RGBA").crop((0, 0, 64, 64))


def leaning(im, lean, drop, hip=42):
    """The body above the hips goes forward and down, row by row."""
    out = Image.new("RGBA", (64, 64))
    out.paste(im.crop((0, hip, 64, 64)), (0, hip))
    for y in range(hip):
        to = y + drop
        if to <= hip:
            row = im.crop((0, y, 64, y + 1))
            out.alpha_composite(row, (round((hip - y) * lean), to))
    return out


def haft(d, a, b):
    d.line((a, b), INK, 5)
    d.line((a, b), WOOD, 3)
    d.line(((a[0], a[1] - 1), (b[0], b[1] - 1)), OAK, 1)


def along(a, b):
    n = math.dist(a, b)
    ux, uy = (b[0] - a[0]) / n, (b[1] - a[1]) / n
    return lambda s, v: (b[0] + ux * s - uy * v, b[1] + uy * s + ux * v)


def spade(d, a, b, sunk):
    haft(d, a, b)
    p = along(a, b)
    grip = along(b, a)
    d.line((grip(0, -4), grip(0, 4)), INK, 5)
    d.line((grip(0, -3), grip(0, 3)), OAK, 2)
    edge = [p(-2, -5), p(7, -5), p(12, 0), p(7, 5), p(-2, 5)]
    if sunk:
        edge = [p(-2, -5), p(5, -5), p(5, 5), p(-2, 5)]
    d.polygon(edge, STEEL, INK)
    d.line((p(0, -3), p(4, -3)), GLINT, 2)
    d.line((p(-1, 3), p(5, 3)), IRON, 1)


def clods(d, r, x, y, wide, n):
    """A little earth, lit from the left."""
    for _ in range(n):
        u, v = x + r.randint(-wide, wide), y - r.randint(0, max(1, wide - 1)) // 2
        s = r.choice((1, 2, 2, 3))
        d.ellipse((u - s, v - s, u + s, v + s), r.choice(EARTH[1:4]), None)
        d.point((u - 1, v - s + 1), EARTH[4])


def pick(d, a, b, flip):
    haft(d, a, b)
    p = along(a, b)
    s = -1 if flip else 1
    head = [p(-3, -13 * s), p(1, -7 * s), p(3, 0), p(1, 7 * s), p(-2, 10 * s), p(-3, 6 * s), p(-1, 0), p(-3, -7 * s)]
    d.polygon(head, STEEL, INK)
    d.line((p(0, -7 * s), p(2, -1 * s)), GLINT, 1)


def fist(im, figure_, box):
    """The hand again, over what it holds."""
    im.alpha_composite(figure_.crop(box), box[:2])


def digging(name, n):
    r = random.Random(40 + n)
    if name is None:
        body = Image.new("RGBA", (64, 64))
    elif n in (0, 3):
        body = leaning(figure(name, "act"), .16, 4)
    else:
        body = figure(name, "d" if n == 1 else "act")
    im = body.copy()
    d = ImageDraw.Draw(im)
    if n == 0:
        spade(d, (47, 17), (57, 50), True)
        clods(d, r, 57, 58, 5, 8)
        fist(im, body, (47, 22, 55, 30))
    elif n == 1:
        spade(d, (31, 43), (52, 25), False)
        clods(d, r, 57, 20, 4, 9)
        fist(im, body, (40, 28, 48, 36))
    elif n == 2:
        pick(d, (43, 32), (53, 10), False)
        fist(im, body, (44, 18, 52, 26))
    else:
        pick(d, (42, 22), (57, 40), True)
        clods(d, r, 58, 56, 4, 5)
        fist(im, body, (47, 22, 55, 30))
    return im


def tools():
    """The four beats with nobody at them."""
    return strip([digging(None, n) for n in range(4)])


def blob(r, x, y, a, b, rough=.16, n=26):
    out = []
    for k in range(n):
        t = 2 * math.pi * k / n
        s = 1 + r.uniform(-rough, rough)
        out.append((x + a * s * math.cos(t), y + b * s * math.sin(t)))
    return out


def dome(r, x, y, a, h, n=24):
    """A mound of loose stuff seen from the front: round above, all but
    flat below."""
    out = []
    for k in range(n):
        t = 2 * math.pi * k / n
        s = 1 + r.uniform(-.05, .05)
        v = math.sin(t)
        out.append((x + a * s * math.cos(t), y + (h * abs(v) ** 1.3 * -s if v > 0 else -v * h * .24)))
    return out


def heap(d, r, x, y, a, h):
    """Turned earth, with the light on its left."""
    d.polygon(blob(r, x + 3, y + 1, a + 2, h * .3, .05), (10, 6, 14, 120))
    d.polygon(dome(r, x, y, a, h), EARTH[1], INK)
    d.polygon(dome(r, x - a * .1, y - h * .06, a * .78, h * .82), EARTH[2])
    d.polygon(dome(r, x - a * .22, y - h * .3, a * .48, h * .52), EARTH[3])
    for _ in range(int(a * h / 9)):
        t, s = r.uniform(0, math.pi), r.random() ** .5
        u, v = x + a * .84 * s * math.cos(t), y - h * .86 * s * math.sin(t)
        q = r.choice((0, 1, 1, 2))
        d.ellipse((u - q, v - q, u + q, v + q), r.choice(EARTH[1:]))
    for _ in range(3):
        u, v = x + r.uniform(-a, a) * .7, y - h * r.uniform(0, .4)
        d.ellipse((u - 2, v - 1, u + 2, v + 2), "#6f7285", INK)
        d.point((u - 1, v), "#b6bcc6")


def pit(depth):
    r = random.Random(300 + depth)
    im = Image.new("RGBA", (64, 64))
    d = ImageDraw.Draw(im)
    wide, deep = (15, 9) if depth == 0 else (17 + depth, 11 + depth)
    x, y = 25, 40
    if depth:
        heap(d, r, 49, 37, 7 + 2 * depth, 9 + 6 * depth)
    d.polygon(blob(r, x, y, wide + 3, deep + 3, .09), EARTH[2], None)
    d.polygon(blob(r, x, y, wide, deep, .06), EARTH[1], INK)
    if depth:
        # The near side is hidden; what shows is the cut face at the back.
        d.polygon(blob(r, x, y + 1 + depth, wide - 2, deep - 1 - depth * .8, .05), EARTH[0] if depth < 3 else "#140d14")
        for u in range(int(x - wide * .7), int(x + wide * .7), 3):
            v = y - deep * math.sqrt(max(0, 1 - ((u - x) / wide) ** 2))
            d.line((u, v + 2, u, v + 2 + depth * 2), EARTH[3] if u % 2 else EARTH[2])
    # Turves laid by, green side up.
    for k in range(3):
        u, v = 6 + k * 9 + r.randint(-1, 1), 57 + r.randint(-2, 1)
        d.rectangle((u - 4, v - 2, u + 4, v + 2), "#2f3f28", "#1c2419")
        d.line((u - 3, v - 1, u + 3, v - 1), "#5d7040")
    clods(d, r, x, y + deep + 2, 12, 5)
    return im


def old():
    r = random.Random(77)
    im = Image.new("RGBA", (64, 64))
    d = ImageDraw.Draw(im)
    heap(d, r, 48, 38, 13, 13)
    d.polygon(blob(r, 25, 40, 21, 14, .14), EARTH[2])
    d.polygon(blob(r, 25, 40, 18, 11, .12), EARTH[1])
    d.polygon(blob(r, 25, 42, 14, 7, .06), "#1d2a38", INK)
    d.line((17, 40, 25, 39), "#5f86a0")
    d.line((24, 44, 33, 43), "#40607a")
    for u, v in ((8, 34), (12, 52), (38, 52), (44, 24), (52, 28)):
        for k in (-1, 0, 1):
            d.line((u + k, v, u + 3 * k, v - 5 - (k == 0)), "#5d7040" if k else "#7d8d50")
    return im


def spoil(n):
    r = random.Random(500 + n)
    im = Image.new("RGBA", (64, 64))
    d = ImageDraw.Draw(im)
    heap(d, r, 31, 54, 17 + 5 * n, 16 + 12 * n)
    return im


def build():
    return {
        "camp/diggers.png": strip([digging(name, n) for name in NAMES for n in range(4)]),
        "surface/pits.png": strip([pit(n) for n in range(4)] + [old()] + [spoil(n) for n in range(3)]),
    }
