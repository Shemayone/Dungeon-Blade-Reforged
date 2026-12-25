"""What weather leaves on bare rock and on the old road (rust flora.rs).

surface/worn.png  frames of 64 by 64, two tiles a side, six across. The rows:
rock, with lichen, cracks, a pool of rain and moss in its hollows; the highest
rock, with old snow and cracks full of it; and the road, with grass between
the flags, puddles in the ruts, and places where the flags are gone.

    ONLY=worn python3 tools/art/build.py --extra
"""

from math import cos, pi, sin
from random import Random

import numpy as np
from PIL import Image, ImageDraw

from growth import SNOW, rgb
from moor import SOIL, STONE, TURF, WATER, noise, rock, tuft

SIDE = 64
LICHEN = (("#6f6a3c", "#948a48", "#b8aa5c"), ("#6d7268", "#8d9384", "#b0b4a0"), ("#6a4a34", "#856040", "#a07a50"))


def pool(r, wide, tall, at=(32, 32)):
    """The outline of something that lies in a hollow: how deep each dot is,
    from nought at its edge."""
    slow, fast = noise(r, (SIDE, SIDE), 16), noise(r, (SIDE, SIDE), 6)
    y, x = np.mgrid[0:SIDE, 0:SIDE]
    far = np.hypot((x - at[0]) / wide, (y - at[1]) / tall)
    rough = np.array([[slow(a, b) + fast(a, b) * 0.5 for a in range(SIDE)] for b in range(SIDE)])
    deep = 1 - far + rough * 0.42
    rim = np.minimum(np.minimum(x, SIDE - 1 - x), np.minimum(y, SIDE - 1 - y))
    return np.where(rim < 2, -1, deep)


def dots(a, where, colour, alpha=255):
    a[where] = (*rgb(colour), alpha)


def water(r, wide, tall, mud):
    a = np.zeros((SIDE, SIDE, 4), np.uint8)
    deep = pool(r, wide, tall)
    dots(a, deep > -0.12, mud, 150)
    dots(a, deep > 0, STONE[1])
    dots(a, deep > 0.06, WATER[2])
    dots(a, deep > 0.3, WATER[3])
    image = Image.fromarray(a)
    d = ImageDraw.Draw(image)
    # The sky in it.
    for _ in range(int(wide * tall / 12)):
        x, y, long = r.randint(8, 52), r.randint(12, 52), r.randint(2, 7)
        if deep[y, x] > 0.16 and deep[y, min(63, x + long)] > 0.1:
            d.line((x, y, x + long, y), fill=WATER[r.choice([4, 5, 5, 6])])
    return image


def crack(r, filled=None):
    """One long break in the rock with a few short ones off it."""
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    turn = r.uniform(-0.5, 0.5) + r.choice([0, pi / 2])

    def run(x, y, angle, long, branch):
        for step in range(long):
            u, v = x + cos(angle), y + sin(angle) * 0.8
            if not (3 < u < 60 and 3 < v < 60):
                return
            wide = 1 if step < 3 or step > long - 5 or not branch else 2
            d.line((x, y + wide, u, v + wide), fill=STONE[7])
            d.line((x, y, u, v), fill=filled or STONE[0], width=wide)
            if filled and wide == 2:
                d.point((u, v), fill=SNOW[2])
            x, y = u, v
            angle += r.uniform(-0.45, 0.45) + (turn - angle) * 0.12 * branch
            if branch and r.random() < 0.09:
                run(x, y, angle + r.choice([-1, 1]) * r.uniform(0.7, 1.2), r.randint(5, 12), 0)

    run(32 - cos(turn) * 25, 32 - sin(turn) * 20, turn, r.randint(40, 54), 1)
    return image


def lichen(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    a = np.array(image)
    y, x = np.mgrid[0:SIDE, 0:SIDE]
    for _ in range(r.randint(5, 9)):
        dark, mid, light = r.choice(LICHEN)
        u, v, wide = r.randint(10, 54), r.randint(10, 54), r.uniform(2.5, 6.5)
        far = np.hypot(x - u, (y - v) * 1.25) / wide
        grain = np.random.default_rng(r.randrange(1 << 30)).random((SIDE, SIDE))
        # It grows outward in rings and dies from the middle.
        dots(a, (far < 1) & (grain < 0.72), dark)
        dots(a, (far < 0.92) & (far > 0.45) & (grain < 0.6), mid)
        dots(a, (far < 0.85) & (far > 0.6) & (grain < 0.3), light)
    return Image.fromarray(a)


def moss(r):
    a = np.zeros((SIDE, SIDE, 4), np.uint8)
    deep = pool(r, r.uniform(16, 22), r.uniform(12, 17))
    grain = np.random.default_rng(r.randrange(1 << 30)).random((SIDE, SIDE))
    dots(a, deep > 0, TURF[2])
    dots(a, deep > 0.08, TURF[3])
    dots(a, (deep > 0.1) & (grain < 0.45), TURF[4])
    dots(a, (deep > 0.2) & (grain < 0.2), TURF[6])
    image = Image.fromarray(a)
    d = ImageDraw.Draw(image)
    for _ in range(r.randint(3, 6)):
        x, y = r.randint(14, 50), r.randint(18, 48)
        if deep[y, x] > 0.1:
            tuft(d, r, x, y, r.randint(5, 8), 6)
    if r.random() < 0.7:
        rock(d, r, r.randint(18, 46), r.randint(34, 48), r.randint(8, 13), r.randint(5, 8))
    return image


def drift(r):
    """Old snow, lit from the north-west, thin at its edge."""
    a = np.zeros((SIDE, SIDE, 4), np.uint8)
    deep = pool(r, r.uniform(20, 27), r.uniform(13, 20))
    grain = np.random.default_rng(r.randrange(1 << 30)).random((SIDE, SIDE))
    dots(a, (deep > -0.06) & (grain < 0.35), SNOW[0])
    dots(a, deep > 0, SNOW[0])
    dots(a, np.roll(deep, (1, 1), (0, 1)) > 0.06, SNOW[1])
    dots(a, (np.roll(deep, (3, 3), (0, 1)) > 0.24) | ((deep > 0.12) & (grain < 0.12)), SNOW[2])
    a[deep < -0.06] = 0
    image = Image.fromarray(a)
    d = ImageDraw.Draw(image)
    for _ in range(r.randint(1, 3)):
        rock(d, r, r.randint(16, 48), r.randint(24, 46), r.randint(5, 10), r.randint(3, 6), 1, False)
    return image


def between(r):
    """Grass that has found its way up between the flags."""
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    spots = sorted(((r.gauss(32, 12), r.gauss(33, 11)) for _ in range(r.randint(16, 26))), key=lambda p: p[1])
    for x, y in spots:
        x, y = int(min(58, max(6, x))), int(min(60, max(9, y)))
        d.line((x - 3, y, x + r.randint(1, 4), y), fill=TURF[r.randint(2, 4)])
        tuft(d, r, x, y, r.randint(4, 7), r.randint(3, 6))
    return image


def gone(r):
    """Where somebody has had the flags for a wall of their own."""
    a = np.zeros((SIDE, SIDE, 4), np.uint8)
    deep = pool(r, r.uniform(15, 21), r.uniform(12, 17))
    grain = np.random.default_rng(r.randrange(1 << 30)).random((SIDE, SIDE))
    dots(a, deep > 0, SOIL[0])
    dots(a, np.roll(deep, (-2, -1), (0, 1)) > 0.02, SOIL[1])
    dots(a, (deep > 0.1) & (grain < 0.35), SOIL[2])
    dots(a, (deep > 0.16) & (grain < 0.09), SOIL[3])
    a[deep < 0] = 0
    image = Image.fromarray(a)
    d = ImageDraw.Draw(image)
    for _ in range(r.randint(3, 6)):
        x, y = r.randint(14, 50), r.randint(18, 50)
        if deep[y, x] > 0.05:
            if r.random() < 0.5:
                tuft(d, r, x, y, r.randint(4, 6), 4)
            else:
                rock(d, r, x, y, r.randint(5, 9), r.randint(3, 5))
    return image


ROWS = (
    (lichen, crack, moss, lichen, lambda r: water(r, 17, 11, STONE[3]), crack),
    (drift, lambda r: crack(r, SNOW[1]), drift, crack, drift, lichen),
    (between, gone, between, lambda r: water(r, 15, 8, SOIL[1]), between, lambda r: water(r, 20, 7, SOIL[1])),
)


def build():
    sheet = Image.new("RGBA", (SIDE * 6, SIDE * len(ROWS)))
    for row, draws in enumerate(ROWS):
        for n, draw in enumerate(draws):
            sheet.paste(draw(Random(9300 + row * 10 + n)), (n * SIDE, row * SIDE))
    return {"surface/worn.png": sheet}
