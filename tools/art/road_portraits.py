"""What a looter meets out in the country, for the head of its page: small
night and dusk pieces rather than faces, since most of it has none.

    ONLY=road_portraits python3 tools/art/build.py --extra

portraits/road_*.png are 96x96 each. Everything is drawn from fixed seeds.
"""

import math
import random

import numpy as np
from PIL import Image, ImageDraw

SIZE = 96
INK = (12, 9, 16)


def sky(top, foot, seed, stars=0, horizon=60):
    """Bands of sky, broken where they meet, and the stars in it."""
    rng = np.random.default_rng(seed)
    y = np.arange(SIZE)[:, None] / horizon * 7 + rng.random((SIZE, SIZE)) * 0.9
    band = np.clip(y.astype(int), 0, 7)[..., None] / 7
    a = np.array(top) * (1 - band) + np.array(foot) * band
    image = Image.fromarray(a.astype("u1"))
    g = random.Random(seed)
    for _ in range(stars):
        light = g.choice([(120, 122, 150), (176, 176, 190), (90, 92, 124)])
        image.putpixel((g.randrange(SIZE), g.randrange(horizon - 8)), light)
    return image


def ridge(d, y, height, colour, seed):
    """A line of moor against the sky, and all that is under it."""
    g = random.Random(seed)
    waves = [(g.uniform(0.03, 0.12), g.uniform(0, 6), g.random()) for _ in range(4)]
    for x in range(SIZE):
        top = y + height * sum(math.sin(x * f + p) * a for f, p, a in waves) / 2
        d.line([(x, round(top)), (x, SIZE)], fill=colour)


def grass(d, y0, y1, colours, count, seed):
    g = random.Random(seed)
    for _ in range(count):
        x, y = g.randrange(-2, SIZE + 2), g.randrange(y0, y1)
        d.line([(x, y), (x + g.randrange(-2, 3), y - g.randrange(2, 7))], fill=g.choice(colours))


def path(d, colour, edge, foot=(28, 74), far=(46, 50), top=58, bend=7):
    for y in range(top, SIZE):
        t = (y - top) / (SIZE - top)
        off = math.sin(t * 3.1) * bend
        left = far[0] + (foot[0] - far[0]) * t + off
        right = far[1] + (foot[1] - far[1]) * t + off
        d.line([(left, y), (right, y)], fill=colour)
        d.point([(left, y), (right, y)], fill=edge)


def hooded(d, x, foot, tall, cloth, lit, eyes=None, club=None):
    """A figure in a hood, its light from the left."""
    wide = tall * 0.21
    head = foot - tall
    body = [
        (x - wide * 0.55, head + tall * 0.2),
        (x + wide * 0.55, head + tall * 0.2),
        (x + wide * 1.1, head + tall * 0.42),
        (x + wide * 0.95, foot),
        (x - wide * 0.95, foot),
        (x - wide * 1.1, head + tall * 0.42),
    ]
    d.polygon(body, fill=cloth, outline=INK)
    d.line([body[5], (x - wide * 0.85, foot - 2)], fill=lit, width=2)
    d.line([(x, head + tall * 0.5), (x - 1, foot - 1)], fill=INK)
    r = tall * 0.13
    d.ellipse([x - r, head, x + r, head + r * 2.3], fill=cloth, outline=INK)
    d.arc([x - r + 1, head + 1, x + r, head + r * 2.2], 110, 260, fill=lit)
    d.ellipse([x - r * 0.55, head + r * 0.6, x + r * 0.6, head + r * 2], fill=INK)
    if eyes:
        d.point([(x - 2, head + r * 1.25), (x + 2, head + r * 1.25)], fill=eyes)
    if club:
        hand = (x + wide * 1.1 * club, head + tall * 0.58)
        end = (hand[0] + tall * 0.2 * club, hand[1] - tall * 0.34)
        d.line([hand, end], fill=INK, width=5)
        d.line([hand, end], fill=(122, 84, 50), width=3)
        d.ellipse([hand[0] - 2, hand[1] - 2, hand[0] + 2, hand[1] + 2], fill=(176, 122, 88))


def footpads():
    image = sky((48, 30, 58), (226, 122, 70), 1)
    d = ImageDraw.Draw(image)
    ridge(d, 58, 6, (70, 44, 54), 3)
    ridge(d, 66, 5, (44, 32, 40), 5)
    path(d, (104, 74, 56), (66, 46, 42), top=66)
    grass(d, 74, 98, [(66, 52, 40), (30, 24, 30), (92, 66, 42)], 130, 2)
    hooded(d, 26, 84, 48, (52, 44, 58), (122, 90, 92), (236, 170, 90), -1)
    hooded(d, 72, 83, 46, (62, 44, 42), (140, 92, 66), (236, 170, 90))
    hooded(d, 49, 92, 60, (40, 52, 54), (104, 126, 112), (255, 206, 120), 1)
    return image


def lost():
    image = sky((92, 104, 112), (150, 158, 152), 4)
    d = ImageDraw.Draw(image)
    ridge(d, 52, 6, (128, 138, 134), 8)
    ridge(d, 62, 6, (100, 112, 106), 9)
    path(d, (134, 128, 106), (92, 94, 82), top=70, bend=16)
    ridge(d, 90, 3, (62, 74, 62), 10)
    grass(d, 70, 98, [(74, 86, 66), (54, 64, 54), (112, 116, 88)], 170, 5)
    # A marker with nothing left on it, leaning, and the way it does not say.
    d.polygon([(50, 82), (45, 34), (50, 32), (56, 82)], fill=(78, 60, 46), outline=INK)
    d.line([(48, 36), (52, 80)], fill=(122, 98, 72))
    d.polygon([(30, 46), (60, 38), (68, 42), (62, 48), (32, 54)], fill=(94, 72, 54), outline=INK)
    d.line([(33, 48), (60, 41)], fill=(142, 114, 84))
    for x, y, long in ((36, 50, 5), (44, 47, 3), (52, 46, 6)):
        d.line([(x, y), (x + long, y - 1)], fill=(58, 44, 36))
    # Fog, in drifts.
    a = np.array(image).astype("f4")
    rng = np.random.default_rng(7)
    y, x = np.mgrid[0:SIZE, 0:SIZE]
    drift = np.sin(x * 0.07 + np.sin(y * 0.2) * 1.5) * 0.5 + np.sin(y * 0.33 + x * 0.02)
    thick = np.clip(0.16 + drift * 0.16 + rng.random((SIZE, SIZE)) * 0.1, 0, 0.5)
    thick = np.round(thick * 8) / 8
    a = a * (1 - thick[..., None]) + np.array((186, 194, 188)) * thick[..., None]
    return Image.fromarray(a.astype("u1"))


def fellow():
    image = sky((38, 56, 82), (190, 170, 132), 6)
    d = ImageDraw.Draw(image)
    ridge(d, 54, 7, (88, 96, 92), 12)
    ridge(d, 66, 5, (70, 76, 48), 13)
    grass(d, 68, 98, [(92, 98, 54), (48, 54, 34), (120, 118, 66)], 180, 6)
    # The stone they sit on, and the sack behind it.
    d.ellipse([54, 62, 84, 90], fill=(112, 84, 54), outline=INK)
    d.polygon([(64, 64), (68, 56), (74, 57), (74, 65)], fill=(134, 104, 68), outline=INK)
    d.polygon([(26, 90), (28, 74), (40, 69), (60, 72), (66, 90)], fill=(108, 108, 104), outline=INK)
    d.line([(29, 75), (41, 71)], fill=(160, 158, 148), width=2)
    # Legs, coat, arms, and a head under a hat.
    d.polygon(
        [(34, 72), (24, 76), (18, 92), (26, 93), (32, 82), (46, 80)], fill=(70, 54, 46), outline=INK
    )
    d.polygon([(36, 44), (54, 42), (60, 74), (34, 76)], fill=(60, 82, 74), outline=INK)
    d.line([(37, 46), (36, 74)], fill=(112, 142, 120), width=2)
    d.polygon(
        [(34, 48), (40, 46), (34, 66), (22, 66), (22, 61), (30, 60)], fill=(74, 98, 86), outline=INK
    )
    d.ellipse([36, 25, 53, 46], fill=(206, 150, 108), outline=INK)
    d.pieslice([37, 32, 52, 48], 20, 190, fill=(118, 92, 68))
    d.point([(40, 35), (46, 35)], fill=INK)
    d.line([(41, 41), (45, 41)], fill=(120, 60, 50))
    d.polygon(
        [(28, 30), (62, 28), (55, 24), (52, 15), (38, 16), (36, 25)],
        fill=(104, 78, 48),
        outline=INK,
    )
    d.line([(37, 25), (54, 24)], fill=(170, 60, 44), width=2)
    # The spade, in two pieces.
    d.line([(20, 38), (22, 74)], fill=INK, width=5)
    d.line([(20, 38), (22, 74)], fill=(150, 110, 68), width=3)
    d.line([(15, 38), (25, 37)], fill=(150, 110, 68), width=3)
    d.line([(68, 94), (78, 90)], fill=(150, 110, 68), width=3)
    d.polygon([(78, 88), (90, 84), (93, 90), (81, 95)], fill=(132, 138, 142), outline=INK)
    return image


def dog(d, x, y, size, body, lit, eye, flip=1):
    def at(a, b):
        return (x + a * size * flip, y + b * size)

    for a, b in ((-9, -13), (-5, -13), (6, -13), (10, -13)):
        d.line([at(a, b), at(a + 1, -5), at(a - 1, 0)], fill=body, width=max(2, round(size * 2.4)))
    d.polygon(
        [at(-12, -19), at(-2, -21), at(11, -22), at(13, -12), at(4, -9), at(-6, -11), at(-12, -11)],
        fill=body,
    )
    d.line([at(-12, -18), at(-18, -13), at(-20, -7)], fill=body, width=max(2, round(size * 2)))
    d.polygon(
        [at(8, -22), at(13, -28), at(20, -26), at(27, -21), at(26, -18), at(18, -17), at(13, -14)],
        fill=body,
    )
    d.polygon([at(13, -27), at(11, -34), at(17, -28)], fill=body)
    d.line([at(-11, -20), at(-2, -22), at(9, -23), at(13, -29), at(20, -27)], fill=lit)
    for hair in range(-9, 11, 3):
        d.line([at(hair, -20.5), at(hair - 1.5, -23)], fill=lit)
    d.line([at(20, -18.5), at(26, -19)], fill=(214, 202, 180))
    d.point([at(18, -24), at(18.6, -24)], fill=eye)


def dogs():
    image = sky((36, 32, 60), (196, 92, 72), 9, 14)
    d = ImageDraw.Draw(image)
    d.ellipse([60, 10, 78, 28], fill=(238, 214, 168))
    d.ellipse([64, 14, 69, 19], fill=(214, 186, 142))
    ridge(d, 60, 7, (62, 40, 56), 15)
    ridge(d, 74, 6, (38, 28, 40), 16)
    dog(d, 20, 70, 0.85, (58, 40, 52), (120, 76, 76), (250, 200, 90))
    dog(d, 76, 75, 0.95, (52, 38, 46), (116, 74, 70), (250, 200, 90), -1)
    grass(d, 74, 98, [(66, 48, 44), (26, 20, 30), (90, 62, 46)], 140, 7)
    dog(d, 40, 93, 1.45, (34, 28, 36), (146, 98, 76), (255, 222, 110))
    grass(d, 92, 99, [(52, 38, 38), (20, 16, 24)], 60, 8)
    return image


def dead():
    image = sky((10, 14, 32), (52, 74, 92), 10, 40)
    d = ImageDraw.Draw(image)
    d.ellipse([64, 8, 88, 32], fill=(196, 210, 204))
    for x, y, r in ((71, 15, 3), (80, 22, 3), (72, 26, 2)):
        d.ellipse([x - r, y - r, x + r, y + r], fill=(160, 178, 178))
    ridge(d, 62, 5, (30, 44, 56), 18)
    path(d, (62, 76, 82), (34, 46, 56), top=66)
    ridge(d, 94, 2, (14, 20, 26), 20)
    grass(d, 70, 98, [(40, 58, 60), (18, 26, 34), (66, 86, 82)], 130, 9)
    bone, dim = (206, 206, 178), (128, 136, 126)

    def limb(*points, w=2):
        d.line(points, fill=INK, width=w + 3)
        d.line(points, fill=bone, width=w)

    # Walking away, with its head turned further than a head turns.
    limb((44, 58), (40, 72), (43, 88))
    limb((52, 58), (57, 71), (53, 86))
    limb((41, 34), (33, 45), (36, 58))
    limb((55, 34), (63, 44), (66, 56))
    d.polygon([(40, 56), (56, 56), (53, 62), (43, 62)], fill=dim, outline=INK)
    d.line([(48, 30), (48, 57)], fill=INK, width=5)
    d.line([(48, 30), (48, 57)], fill=bone, width=2)
    for k, half in enumerate((8, 8, 7, 6)):
        y = 35 + k * 5
        d.arc([48 - half, y - 3, 48 + half, y + 4], 180, 360, fill=INK, width=3)
        d.arc([48 - half, y - 2, 48 + half, y + 4], 180, 360, fill=bone)
    d.polygon(
        [(38, 33), (58, 33), (62, 50), (57, 46), (54, 60), (50, 48), (45, 64), (41, 48), (36, 54)],
        fill=(44, 40, 58),
    )
    d.line([(38, 34), (37, 52)], fill=(92, 88, 112))
    d.polygon(
        [
            (42, 20),
            (45, 14),
            (52, 13),
            (57, 17),
            (57, 23),
            (54, 26),
            (54, 31),
            (47, 31),
            (46, 27),
            (42, 25),
        ],
        fill=bone,
        outline=INK,
    )
    d.polygon([(43, 21), (45, 16), (48, 15), (45, 25)], fill=dim)
    d.rectangle([45, 20, 47, 23], fill=INK)
    d.rectangle([51, 20, 54, 23], fill=INK)
    d.point([(49, 25), (50, 25)], fill=INK)
    d.line([(47, 28), (54, 28)], fill=INK)
    d.point([(46, 22), (52, 22)], fill=(130, 220, 200))
    return image


def light():
    image = sky((8, 14, 24), (24, 46, 52), 11, 18)
    d = ImageDraw.Draw(image)
    ridge(d, 52, 5, (18, 32, 36), 21)
    d.rectangle([0, 62, SIZE, SIZE], fill=(12, 26, 34))
    g = random.Random(12)
    for _ in range(70):
        x, y = g.randrange(SIZE), g.randrange(63, SIZE)
        d.line(
            [(x, y), (x + g.randrange(3, 10), y)],
            fill=g.choice([(20, 40, 48), (8, 18, 26), (30, 56, 60)]),
        )
    # The light, by rings, and what the water makes of it.
    a = np.array(image).astype("f4")
    y, x = np.mgrid[0:SIZE, 0:SIZE]
    far = np.hypot(x - 50, (y - 40) * 1.05)
    glow = np.round(np.clip(1 - far / 40, 0, 1) ** 1.6 * 9) / 9
    a = a + glow[..., None] * np.array((120, 210, 176))
    wake = np.clip(1 - np.abs(x - 50 - np.sin(y * 0.9) * 3) / (3 + (y - 62) * 0.22), 0, 1)
    wake = np.where((y > 62) & (y % 3 != 0), wake, 0) * np.clip(1.1 - (y - 62) / 40, 0, 1)
    a = a + wake[..., None] * np.array((90, 170, 140))
    image = Image.fromarray(np.clip(a, 0, 255).astype("u1"))
    d = ImageDraw.Draw(image)
    d.polygon([(50, 26), (55, 37), (54, 45), (50, 48), (46, 45), (45, 37)], fill=(150, 240, 196))
    d.polygon([(50, 32), (53, 39), (52, 45), (48, 45), (47, 39)], fill=(236, 255, 232))
    for bank, colour in ((78, (16, 24, 20)), (90, (8, 12, 14))):
        for _ in range(26):
            x = g.choice([g.randrange(-4, 30), g.randrange(66, 100)])
            top = bank - g.randrange(16, 40)
            d.line([(x, bank + 10), (x + g.randrange(-5, 6), top)], fill=colour, width=1)
            if g.random() < 0.4:
                d.line([(x + 1, top + 2), (x + 1, top + 8)], fill=(46, 34, 26), width=2)
    return image


def build():
    pieces = (footpads, lost, fellow, dogs, dead, light)
    return {f"portraits/road_{p.__name__}.png": p() for p in pieces}
