"""What weather, beasts and time leave on the ground (rust flora.rs).

surface/worn.png  frames of 64 by 64, two tiles a side, six across
and each of the six drawn twice. The rows:
rock, with lichen, cracks, a pool of rain and moss in its hollows; the highest
rock, with old snow and cracks full of it; the road, with grass between the
flags, puddles in the ruts, and places where the flags are gone; turf, with
molehills, a warren, a wet hollow, sunken stones, a ring of mushrooms and a
bare scrape; and the floor of a wood, with an anthill, roots, moss, a drift
of leaves and a sett; bare peat, with a cutting and its stack, dead roots, a
pool, moss and bones; the mire, with water lilies, duckweed, a drowned trunk
and tussocks; plough, with flattened corn, field stones, poppies, a wet
furrow, a dropped sheaf and thistles; and open water, with lilies, stones
that break it and weed under it.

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


def shade(d, x, y, wide, tall=3):
    d.ellipse((x - wide, y - tall, x + wide, y + tall), fill=(13, 17, 22, 100))


def heap(d, r, x, y, wide, tall, tones):
    """A small mound of loose stuff, its light from the left."""
    shade(d, x + 2, y, wide + 2)
    for row in range(tall + 1):
        t = row / tall
        half = wide * (1 - (1 - t) ** 2.2) ** 0.5 if t else 1
        for u in range(int(-half), int(half) + 1):
            k = 2.6 - u / wide * 1.5 - t * 0.9 + r.uniform(-0.9, 0.9)
            d.point((x + u, y - tall + row), fill=tones[int(min(len(tones) - 1, max(0, k)))])


def molehills(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    x, y = r.randint(10, 18), r.randint(16, 24)
    hills = []
    for _ in range(r.randint(4, 6)):
        hills.append((min(56, x), min(56, y)))
        x += r.randint(6, 13)
        y += r.randint(-5, 12)
    for x, y in sorted(hills, key=lambda p: p[1]):
        heap(d, r, x, y, r.randint(4, 6), r.randint(4, 5), SOIL[:5])
        for _ in range(4):
            u = x + r.randint(-8, 8)
            d.point((u, y + r.randint(0, 2)), fill=SOIL[r.randint(2, 4)])
    return image


def burrow(d, r, x, y, wide, tones):
    """A hole in a bank, and what has been thrown out of it."""
    for _ in range(wide * 9):
        a, q = r.uniform(-0.2, pi + 0.2), r.random() ** 0.6
        u, v = x + cos(a) * q * wide * 1.6, y + 2 + abs(sin(a)) * q * wide * 0.9
        d.line((u, v, u + 1, v), fill=tones[r.randint(1, len(tones) - 1)])
    d.ellipse((x - wide, y - wide * 0.8, x + wide, y + wide * 0.5), fill=tones[0])
    d.ellipse((x - wide + 1, y - wide * 0.8 + 1, x + wide - 1, y + wide * 0.4), fill=STONE[0])
    d.arc((x - wide - 1, y - wide * 0.8 - 1, x + wide + 1, y + wide * 0.6), 190, 350, fill=TURF[6])


def warren(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    holes = [(r.randint(12, 24), r.randint(16, 24)), (r.randint(38, 50), r.randint(20, 32)), (r.randint(20, 40), r.randint(40, 48))]
    for x, y in holes:
        burrow(d, r, x, y, r.randint(4, 5), SOIL[2:6])
    for _ in range(14):
        x, y = r.randint(8, 56), r.randint(14, 58)
        d.point((x, y), fill=SOIL[0])
    return image


def hollow(r):
    """Where the rain stands after the rest has dried, and rushes with it."""
    image = water(r, 19, 11, TURF[1])
    d = ImageDraw.Draw(image)
    for _ in range(r.randint(9, 13)):
        a = r.uniform(0, 2 * pi)
        x, y = int(32 + cos(a) * r.uniform(15, 22)), int(34 + sin(a) * r.uniform(9, 13))
        for k in range(-2, 3):
            high = r.randint(6, 12)
            d.line((x + k, y, x + k + k * high // 9, y - high), fill=TURF[r.randint(3, 8)])
        if r.random() < 0.4:
            d.line((x, y - 10, x, y - 8), fill=SOIL[2])
    return image


def sunken(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    for y in sorted(r.randint(16, 54) for _ in range(r.randint(4, 6))):
        x, wide, tall = r.randint(12, 52), r.randint(5, 11), r.randint(3, 5)
        d.ellipse((x - wide, y - tall + 1, x + wide, y + tall + 1), fill=TURF[1])
        d.ellipse((x - wide + 1, y - tall, x + wide - 1, y + tall), fill=STONE[4])
        d.arc((x - wide + 1, y - tall, x + wide - 1, y + tall), 150, 290, fill=STONE[7])
        for _ in range(wide):
            u, v = x + r.randint(-wide + 2, wide - 2), y + r.randint(-tall + 2, tall - 1)
            d.line((u, v, u + 2, v), fill=r.choice((STONE[3], STONE[5], TURF[4])))
        tuft(d, r, x + r.randint(-wide, wide), y + tall + 1, r.randint(4, 7), 4)
    return image


def ring(r):
    """The grass is darker where the mushrooms go, and they go outward."""
    a = np.zeros((SIDE, SIDE, 4), np.uint8)
    y, x = np.mgrid[0:SIDE, 0:SIDE]
    far = np.hypot((x - 32) / 25, (y - 33) / 18)
    grain = np.random.default_rng(r.randrange(1 << 30)).random((SIDE, SIDE))
    dots(a, (abs(far - 0.88) < 0.14) & (grain < 0.55), TURF[3])
    dots(a, (abs(far - 0.88) < 0.09) & (grain < 0.35), TURF[2])
    image = Image.fromarray(a)
    d = ImageDraw.Draw(image)
    caps = [k * 2 * pi / 17 + r.uniform(-0.12, 0.12) for k in range(17) if r.random() < 0.8]
    for angle in sorted(caps, key=sin):
        u, v = int(32 + cos(angle) * 23), int(33 + sin(angle) * 16.5)
        d.line((u, v, u, v - 2), fill="#cfc4a4")
        d.line((u - 1, v - 3, u + 1, v - 3), fill="#e6d9b4")
        d.point((u + 1, v - 3), fill="#a58d63")
        d.point((u + 1, v), fill=TURF[1])
    return image


def scrape(r):
    """Where something heavy likes to lie."""
    image = gone(r)
    d = ImageDraw.Draw(image)
    for _ in range(5):
        x, y = r.randint(18, 46), r.randint(24, 44)
        d.line((x, y, x + r.randint(3, 7), y - 1), fill=SOIL[4])
    return image


NEEDLES = ["#2a1c14", "#45301e", "#65482a", "#87643a", "#a98350"]


def anthill(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    x, y = 31, 48
    heap(d, r, x, y, 18, 23, NEEDLES)
    for _ in range(70):
        u, v = x + r.gauss(0, 8), y - abs(r.gauss(4, 6))
        if abs(u - x) < 17 and v > y - 21 + abs(u - x):
            d.line((u, v, u + r.choice((-2, 2)), v + 1), fill=NEEDLES[r.randint(1, 4)])
    # Its people, and the road they keep.
    for _ in range(26):
        d.point((x + r.gauss(0, 7), y - r.uniform(2, 17)), fill=STONE[0])
    for k in range(12):
        d.point((x + 14 + k * 1.4, y + 2 + sin(k * 0.8) * 1.5 + k * 0.4), fill=STONE[0])
    for u in (x - 17, x + 15, x - 8):
        d.line((u, y + 2, u - 1, y - r.randint(3, 6)), fill=TURF[6])
    return image


def roots(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    for _ in range(r.randint(4, 5)):
        x, y, angle = r.uniform(8, 24), r.uniform(12, 52), r.uniform(-0.5, 0.5)
        long = r.randint(24, 38)
        for step in range(long):
            wide = 1 + int(min(2.4 * (1 - step / long), step / 3))
            u, v = x + cos(angle), y + sin(angle) * 0.8
            if not (3 < u < 60 and 5 < v < 58):
                break
            # Now and then it dives.
            if step % 13 != 11:
                d.line((u, v + 1, u, v + wide), fill=NEEDLES[0])
                d.line((u, v - wide + 1, u, v), fill=NEEDLES[3 if wide > 1 else 2])
                d.point((u, v - wide + 1), fill=NEEDLES[4])
            x, y = u, v
            angle = max(-0.9, min(0.9, angle + r.uniform(-0.3, 0.3)))
    return image


def leaf_drift(r):
    a = np.zeros((SIDE, SIDE, 4), np.uint8)
    deep = pool(r, r.uniform(20, 26), r.uniform(12, 17))
    image = Image.fromarray(a)
    d = ImageDraw.Draw(image)
    tones = ("#5c3318", "#8a4c1e", "#b5702a", "#d19a3e", "#7b2f1c")
    for _ in range(620):
        x, y = r.randint(2, 60), r.randint(2, 60)
        if deep[y, x] > r.uniform(0, 0.35):
            d.line((x, y, x + r.randint(1, 2), y - r.randint(0, 1)), fill=r.choice(tones))
            d.point((x + 1, y + 1), fill="#33200f")
    return image


def sett(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    for y in sorted(((22, 13), (38, 44)), key=lambda p: p[0]):
        burrow(d, r, y[1] + r.randint(-3, 3), y[0], r.randint(6, 7), SOIL[1:6])
    return image


PEAT = ["#17110f", "#241a16", "#33251d", "#443226", "#594232"]
CORN = ["#4a3319", "#7a5626", "#a87c34", "#cfa24a", "#e6c574"]


def cutting(r):
    """A trench with a clean face, and the turves stood up to dry."""
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    x, y, long = r.randint(6, 10), r.randint(12, 16), r.randint(38, 46)
    d.rectangle((x, y, x + long, y + 13), fill=PEAT[0])
    for u in range(x, x + long, 5):
        d.rectangle((u, y, u + 3, y + 5), fill=PEAT[r.choice((1, 2, 2))])
        d.line((u, y, u + 3, y), fill=PEAT[3])
    for _ in range(3):
        u = r.randint(x + 4, x + long - 12)
        d.line((u, y + r.randint(8, 11), u + r.randint(4, 8), y + 9), fill=WATER[r.randint(3, 5)])
    for u in range(x, x + long, 2):
        d.line((u, y - r.randint(1, 3), u, y - 1), fill=TURF[r.randint(3, 6)])
    for k in range(r.randint(2, 3)):
        u, v = 14 + k * 17 + r.randint(-2, 2), 52 + r.randint(-3, 2)
        shade(d, u + 5, v, 9)
        for row in range(3):
            for col in range(3 - row):
                a, b = u + col * 5 + row * 2, v - row * 4
                d.rectangle((a, b - 3, a + 3, b), fill=PEAT[2])
                d.line((a, b - 3, a + 3, b - 3), fill=PEAT[4])
    return image


def bones(r):
    """Something that did not get out again."""
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    x, y = r.randint(16, 22), r.randint(28, 36)
    d.line((x, y, x + 24, y + 2), fill="#8f8468", width=1)
    for k in range(6):
        u = x + 4 + k * 3
        high = 7 - abs(k - 2)
        d.arc((u - 3, y - high, u + 3, y + 3), 200, 340, fill="#b9ad8c")
        d.line((u + 3, y - high // 2, u + 3, y + 1), fill="#8f8468")
    d.ellipse((x + 25, y - 2, x + 32, y + 4), fill="#b9ad8c")
    d.point((x + 29, y), fill=PEAT[0])
    d.line((x + 26, y - 2, x + 22, y - 8), fill="#8f8468")
    d.line((x + 29, y - 2, x + 31, y - 9), fill="#8f8468")
    return image


def lilies(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    pads = []
    for _ in range(60):
        x, y, wide = r.gauss(32, 12), r.gauss(33, 10), r.randint(3, 6)
        if 8 < x < 56 and 10 < y < 56 and all(abs(x - u) > wide + w or abs(y - v) > 5 for u, v, w in pads):
            pads.append((x, y, wide))
    for n, (x, y, wide) in enumerate(sorted(pads, key=lambda p: p[1])):
        cut, tall = r.randint(0, 330), wide * 0.6
        d.pieslice((x - wide, y - tall + 1, x + wide, y + tall + 1), cut + 30, cut + 360, fill=WATER[0])
        d.pieslice((x - wide, y - tall, x + wide, y + tall), cut + 30, cut + 360, fill=TURF[r.randint(4, 6)])
        d.arc((x - wide, y - tall, x + wide, y + tall), 170, 300, fill=TURF[7])
        if n % 5 == 2:
            for u, v in ((-2, -2), (0, -3), (2, -2), (-1, -1), (1, -1)):
                d.point((x + u, y + v), fill="#e4e2d2")
            d.point((x, y - 2), fill="#d6a63c")
    return image


def duckweed(r):
    a = np.zeros((SIDE, SIDE, 4), np.uint8)
    deep = pool(r, r.uniform(20, 26), r.uniform(12, 17))
    grain = np.random.default_rng(r.randrange(1 << 30)).random((SIDE, SIDE))
    for tone, share, least in ((3, 0.5, 0), (5, 0.3, 0.05), (7, 0.1, 0.12)):
        dots(a, (deep > least) & (grain < share), TURF[tone])
    return Image.fromarray(a)


def drowned(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    x, y, lean = r.randint(8, 12), r.randint(34, 40), r.uniform(-0.3, -0.1)
    for step in range(44):
        u, v = x + step, y + step * lean
        wide = 4 - step // 13
        d.line((u, v + wide, u, v + wide + 1), fill=WATER[4 if step % 7 else 6])
        d.line((u, v - wide, u, v + wide - 1), fill=NEEDLES[1])
        d.point((u, v - wide), fill=STONE[5])
        if r.random() < 0.35:
            d.point((u, v - wide + 1), fill=TURF[r.randint(4, 6)])
    for step, high in ((16, 9), (27, 12), (36, 7)):
        u, v = x + step, y + step * lean - 2
        d.line((u, v, u + high // 3, v - high), fill=NEEDLES[1], width=2)
        d.line((u, v, u + high // 3, v - high), fill=STONE[4])
    return image


def tussocks(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    for y in sorted(r.randint(20, 54) for _ in range(r.randint(3, 4))):
        x, wide = r.randint(12, 52), r.randint(5, 8)
        d.ellipse((x - wide - 1, y - 3, x + wide + 1, y + 4), fill=WATER[4])
        d.ellipse((x - wide, y - 4, x + wide, y + 2), fill=PEAT[1])
        for _ in range(wide * 4):
            u = r.randint(-wide, wide)
            high = r.randint(5, 13) - abs(u) // 2
            d.line((x + u, y - 1, x + u + u // 2, y - high), fill=TURF[r.randint(3, 8)])
    return image


def flattened(r):
    """Where a deer lay in the corn."""
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    d.ellipse((12, 18, 52, 50), fill=(*rgb(CORN[0]), 220))
    for _ in range(170):
        a, q = r.uniform(0, 2 * pi), r.uniform(0.15, 1)
        x, y = 32 + cos(a) * q * 20, 34 + sin(a) * q * 15
        turn = a + pi / 2 + r.uniform(-0.3, 0.3)
        d.line((x, y, x + cos(turn) * 6, y + sin(turn) * 4), fill=CORN[r.randint(1, 4)])
    return image


def field_stones(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    shade(d, 33, 47, 17, 4)
    for y in (32, 38, 43, 47):
        for _ in range(3 + (y - 30) // 5):
            half = 3 + (y - 28) // 2
            rock(d, r, 32 + r.randint(-half, half), y, r.randint(6, 10), r.randint(4, 7), r.randint(0, 1), False)
    for _ in range(4):
        tuft(d, r, 32 + r.randint(-16, 16), 50, r.randint(4, 6), 5)
    return image


def poppies(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    for y in sorted(int(min(58, max(14, r.gauss(36, 11)))) for _ in range(r.randint(20, 28))):
        x = int(min(58, max(5, r.gauss(32, 13))))
        high = r.randint(5, 9)
        d.line((x, y, x, y - high), fill=TURF[r.randint(4, 6)])
        dark, light = r.choice((("#7c1f1a", "#c23a28"),) * 3 + (("#35507e", "#5f86b8"),))
        d.rectangle((x - 1, y - high - 1, x + 1, y - high), fill=dark)
        d.line((x - 1, y - high - 1, x, y - high - 1), fill=light)
    return image


def sheaf(r):
    """One that fell off the cart."""
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    x, y = r.randint(14, 18), r.randint(32, 40)
    shade(d, x + 15, y + 5, 17, 4)
    for _ in range(90):
        k = r.uniform(-1, 1)
        tone = CORN[int(min(4, max(0, 2.4 - k * 1.4 + r.uniform(-0.8, 0.8))))]
        d.line((x, y + k * 6, x + 13, y + k * 3, x + 30, y + k * 8), fill=tone)
    for _ in range(26):
        u, v = x + r.randint(26, 34), y + r.randint(-8, 8)
        d.line((u, v, u + 2, v), fill=CORN[r.randint(3, 4)])
    d.line((x + 13, y - 4, x + 13, y + 4), fill=SOIL[1], width=2)
    return image


def thistles(r):
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    for y in sorted(r.randint(26, 57) for _ in range(r.randint(5, 7))):
        x, high = r.randint(10, 54), r.randint(9, 15)
        d.line((x, y, x, y - high), fill=TURF[5])
        for k in range(2, high - 1, 3):
            wide = 4 - k // 5
            d.line((x - wide, y - k - 1, x, y - k, x + wide, y - k - 1), fill=TURF[r.randint(4, 7)])
        d.line((x - 1, y - high, x + 1, y - high), fill="#6f4a86")
        d.line((x - 1, y - high - 1, x + 1, y - high - 1), fill="#a67bb8")
    return image


def breaking(r):
    """Stones that stand out of the water, and the water that goes round."""
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    for y in sorted(r.randint(20, 52) for _ in range(r.randint(2, 4))):
        x, wide = r.randint(16, 48), r.randint(8, 15)
        d.arc((x - wide * 0.8, y - 4, x + wide * 0.8, y + 4), 0, 180, fill=WATER[6])
        rock(d, r, x, y, wide, wide * 2 // 3, 0, True)
        d.line((x - wide // 2, y + 1, x + wide // 2, y + 1), fill=WATER[7])
    return image


def under(r):
    """Weed that the stream combs out."""
    image = Image.new("RGBA", (SIDE, SIDE))
    d = ImageDraw.Draw(image)
    for _ in range(r.randint(12, 18)):
        x, y = r.randint(6, 26), r.randint(14, 52)
        tone = (*rgb(TURF[r.randint(3, 5)]), 150)
        points = [(x + k * 4, y + sin(k * 0.9 + y) * 1.6) for k in range(r.randint(4, 8))]
        d.line(points, fill=tone)
    return image


ROWS = (
    (lichen, crack, moss, lichen, lambda r: water(r, 17, 11, STONE[3]), crack),
    (drift, lambda r: crack(r, SNOW[1]), drift, crack, drift, lichen),
    (between, gone, between, lambda r: water(r, 15, 8, SOIL[1]), between, lambda r: water(r, 20, 7, SOIL[1])),
    (molehills, warren, hollow, sunken, ring, scrape),
    (anthill, roots, moss, leaf_drift, sett, moss),
    (cutting, roots, lambda r: water(r, 18, 11, PEAT[1]), moss, bones, lambda r: water(r, 22, 9, PEAT[1])),
    (lilies, duckweed, drowned, tussocks, duckweed, tussocks),
    (flattened, field_stones, poppies, lambda r: water(r, 24, 5, SOIL[1]), sheaf, thistles),
    (lilies, breaking, under, breaking, under, lilies),
)


def build():
    sheet = Image.new("RGBA", (SIDE * 12, SIDE * len(ROWS)))
    for row, draws in enumerate(ROWS):
        for n, draw in enumerate(draws * 2):
            image = draw(Random(9300 + row * 20 + n))
            if n > 5:
                # Mirrored, or two of a kind would lean the same way.
                image = image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            sheet.paste(image, (n * SIDE, row * SIDE))
    return {"surface/worn.png": sheet}
