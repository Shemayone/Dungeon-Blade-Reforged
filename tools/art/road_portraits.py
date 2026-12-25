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


def trunks(d, seed, count, foot, tones, wide=(3, 7)):
    g = random.Random(seed)
    for _ in range(count):
        x, w = g.randrange(-3, SIZE), g.randrange(*wide)
        d.rectangle([x, -1, x + w, foot + g.randrange(-3, 4)], fill=tones[0])
        d.line([(x, 0), (x, foot - 3)], fill=tones[1])


def burners():
    image = sky((30, 34, 40), (92, 88, 76), 31)
    d = ImageDraw.Draw(image)
    trunks(d, 32, 12, 62, ((38, 40, 42), (62, 64, 60)))
    d.rectangle([0, 60, SIZE, SIZE], fill=(36, 32, 30))
    # The clamp, and its smoke going up between the trees.
    for k in range(7):
        x, y, r = 66 + math.sin(k * 0.9) * 5, 38 - k * 7, 5 + k * 1.6
        d.ellipse([x - r, y - r * 0.8, x + r, y + r * 0.8], fill=(98 - k * 5, 96 - k * 4, 92 - k * 3))
    trunks(d, 33, 4, 66, ((22, 22, 26), (52, 50, 48)), (5, 9))
    d.pieslice([40, 36, 94, 104], 180, 360, fill=(30, 28, 28), outline=INK)
    d.arc([42, 38, 90, 102], 190, 262, fill=(84, 78, 70), width=2)
    for x, y in ((56, 66), (60, 63), (76, 60), (82, 67)):
        d.line([(x, y), (x + 3, y + 1)], fill=(214, 104, 40))
        d.point([(x + 1, y)], fill=(255, 204, 110))
    hooded(d, 18, 82, 44, (40, 36, 38), (184, 116, 66), (255, 220, 170))
    hooded(d, 38, 88, 40, (48, 40, 38), (204, 126, 70), (255, 220, 170))
    grass(d, 82, 99, [(26, 24, 24), (58, 50, 42), (42, 38, 32)], 90, 34)
    # A little fire of their own before them.
    d.ellipse([24, 88, 50, 97], fill=(74, 40, 26))
    for x, tall, c in ((31, 11, (206, 84, 34)), (37, 16, (236, 132, 48)), (43, 10, (206, 84, 34)), (37, 9, (255, 222, 132))):
        d.polygon([(x - 4, 94), (x, 94 - tall), (x + 4, 94)], fill=c)
    return image


def ox(d, x, y, s, hide, lit, horn=(214, 204, 176)):
    def at(a, b):
        return (x + a * s, y + b * s)

    for a in (-11, -7, 7, 11):
        d.line([at(a, -12), at(a, 0)], fill=INK, width=max(3, round(s * 4)))
        d.line([at(a, -12), at(a, -1)], fill=hide, width=max(1, round(s * 2.4)))
    d.polygon([at(-14, -24), at(-4, -27), at(10, -28), at(15, -20), at(13, -10), at(-12, -9)], fill=hide, outline=INK)
    d.line([at(-13, -23), at(-4, -26), at(9, -27)], fill=lit, width=max(1, round(s)))
    d.line([at(-14, -22), at(-17, -10)], fill=INK, width=2)
    d.polygon([at(12, -28), at(21, -27), at(25, -18), at(21, -14), at(13, -18)], fill=hide, outline=INK)
    d.line([at(14, -27), at(20, -26), at(24, -19)], fill=lit)
    for a, b, u, v in ((14, -28, 11, -36), (19, -28, 24, -35)):
        d.line([at(a, b), at(u, v)], fill=INK, width=max(3, round(s * 3)))
        d.line([at(a, b), at(u, v)], fill=horn, width=max(1, round(s * 1.5)))
    d.point([at(19, -23)], fill=(240, 220, 170))


def drover():
    image = sky((104, 122, 138), (206, 188, 150), 35)
    d = ImageDraw.Draw(image)
    ridge(d, 46, 7, (112, 120, 108), 36)
    ridge(d, 58, 6, (84, 94, 66), 37)
    ridge(d, 74, 4, (68, 78, 50), 38)
    grass(d, 62, 98, [(92, 102, 60), (54, 62, 40), (126, 126, 76)], 170, 39)
    for x, y, s in ((64, 58, 0.45), (82, 60, 0.5), (50, 61, 0.5)):
        ox(d, x, y, s, (46, 38, 36), (104, 88, 76))
    ox(d, 74, 80, 0.85, (36, 30, 30), (112, 88, 72))
    # The old man, with his stick up.
    hooded(d, 22, 88, 52, (96, 74, 52), (160, 128, 86), None, 1)
    ox(d, 56, 97, 1.15, (42, 32, 30), (128, 96, 74))
    grass(d, 92, 99, [(62, 70, 42), (100, 104, 62)], 50, 40)
    return image


def fisher():
    image = sky((86, 110, 118), (182, 196, 176), 41, horizon=46)
    d = ImageDraw.Draw(image)
    ridge(d, 40, 6, (92, 112, 98), 42)
    ridge(d, 48, 4, (62, 82, 66), 43)
    d.rectangle([0, 54, SIZE, SIZE], fill=(58, 88, 94))
    g = random.Random(44)
    for _ in range(90):
        x, y = g.randrange(SIZE), g.randrange(55, SIZE)
        d.line([(x, y), (x + g.randrange(3, 12), y)], fill=g.choice([(84, 118, 120), (44, 70, 78), (128, 156, 148)]))
    # Her back, her hat, and the rod out over the pool.
    d.line([(44, 48), (92, 20)], fill=INK, width=3)
    d.line([(44, 48), (92, 20)], fill=(168, 128, 78))
    d.line([(92, 20), (84, 74)], fill=(214, 222, 208))
    for r in (3, 7):
        d.arc([84 - r * 1.6, 75 - r * 0.6, 84 + r * 1.6, 75 + r * 0.6], 0, 360, fill=(188, 208, 196))
    d.polygon([(24, 42), (44, 42), (48, 78), (20, 78)], fill=(116, 66, 50), outline=INK)
    d.line([(25, 44), (22, 76)], fill=(176, 108, 76), width=2)
    d.polygon([(40, 44), (47, 50), (45, 54), (36, 52)], fill=(134, 78, 58), outline=INK)
    d.rectangle([31, 34, 37, 43], fill=(196, 146, 108), outline=INK)
    d.polygon([(30, 40), (38, 40), (36, 60), (32, 60)], fill=(74, 50, 36))
    d.polygon([(19, 35), (49, 35), (42, 29), (39, 21), (29, 21), (26, 29)], fill=(170, 142, 84), outline=INK)
    d.line([(26, 30), (42, 30)], fill=(98, 72, 44), width=2)
    for y in (77, 80, 84):
        d.line([(14 - (y - 77), y), (54 + (y - 77), y)], fill=(150, 176, 168))
    grass(d, 88, 99, [(48, 66, 44), (82, 98, 58), (32, 46, 34)], 90, 45)
    for x in (6, 11, 80, 88, 92):
        d.line([(x, 98), (x + 2, 70)], fill=(62, 82, 50), width=2)
        d.line([(x + 2, 66), (x + 2, 73)], fill=(74, 48, 30), width=3)
    return image


def pack():
    image = sky((8, 12, 26), (36, 52, 70), 46, 30)
    d = ImageDraw.Draw(image)
    d.ellipse([10, 6, 30, 26], fill=(206, 214, 204))
    trunks(d, 47, 9, 66, ((16, 22, 32), (40, 54, 68)))
    d.rectangle([0, 62, SIZE, SIZE], fill=(20, 28, 36))
    path(d, (46, 58, 66), (28, 38, 46), top=64)
    dog(d, 74, 70, 0.8, (44, 52, 64), (84, 98, 110), (246, 206, 92), -1)
    dog(d, 20, 74, 0.9, (46, 54, 66), (84, 98, 110), (246, 206, 92))
    trunks(d, 48, 3, 78, ((8, 10, 16), (30, 40, 52)), (7, 11))
    dog(d, 54, 94, 1.5, (58, 68, 80), (158, 174, 182), (255, 220, 110), -1)
    for x, y in ((8, 48), (12, 48), (86, 52), (90, 52), (64, 46), (67, 46)):
        d.point([(x, y), (x, y + 1)], fill=(246, 206, 92))
    grass(d, 80, 99, [(16, 22, 28), (44, 58, 64), (28, 38, 44)], 110, 49)
    return image


def ewe(d, x, y, s, lit=(226, 218, 200), flip=1):
    def at(a, b):
        return (x + a * s * flip, y + b * s)

    def box(a, b, u, v):
        (x0, y0), (x1, y1) = at(a, b), at(u, v)
        return [min(x0, x1), y0, max(x0, x1), y1]

    for a in (-6, -3, 4, 7):
        d.line([at(a, -6), at(a, 0)], fill=INK, width=max(2, round(s * 2)))
    d.ellipse(box(-10, -18, 10, -4), fill=(172, 164, 150), outline=INK)
    for a, b in ((-7, -15), (-2, -17), (3, -16), (-4, -12), (1, -12), (6, -13)):
        d.arc(box(a - 3, b - 2, a + 3, b + 3), 180, 340, fill=lit)
    d.polygon([at(8, -18), at(13, -19), at(17, -12), at(14, -10), at(9, -12)], fill=(52, 44, 44), outline=INK)
    d.line([at(9, -17), at(6, -14)], fill=(52, 44, 44), width=max(1, round(s * 1.5)))
    d.point([at(13, -16)], fill=(236, 214, 150))


def shepherd():
    image = sky((112, 132, 150), (214, 204, 172), 51)
    d = ImageDraw.Draw(image)
    ridge(d, 40, 9, (118, 130, 124), 52)
    ridge(d, 54, 8, (92, 108, 76), 53)
    ridge(d, 68, 5, (72, 90, 54), 54)
    grass(d, 58, 98, [(98, 116, 66), (58, 74, 44), (132, 138, 84)], 190, 55)
    for x, y, s, f in ((60, 52, 0.4, 1), (72, 55, 0.45, -1), (84, 53, 0.4, 1), (50, 58, 0.45, -1)):
        ewe(d, x, y, s, flip=f)
    ewe(d, 78, 76, 0.95, flip=-1)
    # The girl, her plaid, her hair in the wind and the crook.
    d.line([(47, 90), (45, 36)], fill=INK, width=4)
    d.line([(47, 90), (45, 36)], fill=(158, 118, 72), width=2)
    d.arc([38, 27, 47, 40], 170, 20, fill=INK, width=4)
    d.arc([39, 28, 46, 39], 170, 20, fill=(158, 118, 72), width=2)
    d.line([(24, 84), (23, 94)], fill=INK, width=5)
    d.line([(33, 84), (35, 94)], fill=INK, width=5)
    d.polygon([(21, 52), (36, 52), (41, 86), (16, 86)], fill=(86, 92, 116), outline=INK)
    d.line([(22, 58), (18, 84)], fill=(136, 146, 168), width=2)
    d.polygon([(19, 50), (37, 50), (40, 64), (30, 70), (17, 63)], fill=(140, 62, 48), outline=INK)
    for y in (54, 59, 64):
        d.line([(19, y), (38, y)], fill=(188, 108, 74))
    d.line([(29, 51), (29, 69)], fill=(188, 108, 74))
    d.rectangle([26, 45, 32, 52], fill=(190, 138, 104), outline=INK)
    d.line([(37, 57), (46, 58)], fill=INK, width=5)
    d.line([(37, 57), (46, 58)], fill=(206, 154, 116), width=3)
    d.polygon([(21, 36), (27, 31), (35, 34), (35, 41), (25, 45), (12, 47), (18, 42)], fill=(124, 72, 38), outline=INK)
    d.ellipse([24, 34, 35, 48], fill=(214, 162, 124), outline=INK)
    d.arc([22, 31, 36, 46], 180, 320, fill=(168, 104, 54), width=3)
    d.point([(29, 41), (33, 41)], fill=INK)
    d.line([(30, 45), (33, 45)], fill=(142, 84, 70))
    ewe(d, 74, 97, 1.35)
    grass(d, 90, 99, [(62, 80, 46), (108, 124, 70)], 60, 56)
    return image


def stag(d, x, y, s, hide, lit, flip=1):
    """Head down and pushing."""
    def at(a, b):
        return (x + a * s * flip, y + b * s)

    for a, b in ((-15, -19), (-10, -3), (6, 9), (11, 4)):
        d.line([at(a, -14), at(b, 0)], fill=INK, width=max(3, round(s * 3.4)))
        d.line([at(a, -14), at(b, -1)], fill=hide, width=max(1, round(s * 1.8)))
    d.polygon([at(-19, -25), at(-6, -26), at(8, -29), at(15, -22), at(12, -12), at(-4, -11), at(-18, -13)], fill=hide, outline=INK)
    d.line([at(-18, -24), at(-6, -25), at(8, -28)], fill=lit, width=max(1, round(s * 1.4)))
    d.polygon([at(6, -28), at(14, -26), at(24, -14), at(20, -7), at(10, -13)], fill=tuple(c - 14 for c in hide), outline=INK)
    d.polygon([at(20, -15), at(25, -14), at(24, -3), at(20, -2), at(18, -8)], fill=hide, outline=INK)
    d.point([at(22, -11)], fill=(240, 220, 170))
    for path_ in (((22, -15), (28, -22), (36, -22), (41, -28)), ((24, -14), (31, -15), (38, -12), (43, -15))):
        d.line([at(*p) for p in path_], fill=INK, width=max(3, round(s * 3)))
        d.line([at(*p) for p in path_], fill=(216, 200, 162), width=max(1, round(s * 1.3)))
    for a, b, u, v in ((28, -22, 27, -30), (36, -22, 34, -30), (31, -15, 35, -8), (38, -12, 42, -7)):
        d.line([at(a, b), at(u, v)], fill=INK, width=max(2, round(s * 2.4)))
        d.line([at(a, b), at(u, v)], fill=(216, 200, 162))


def stags():
    image = sky((116, 112, 104), (204, 178, 128), 57)
    d = ImageDraw.Draw(image)
    trunks(d, 58, 13, 60, ((112, 100, 82), (150, 132, 100)))
    d.rectangle([0, 58, SIZE, SIZE], fill=(84, 64, 40))
    trunks(d, 59, 5, 63, ((58, 46, 40), (104, 80, 56)), (5, 9))
    g = random.Random(60)
    for _ in range(260):
        x, y = g.randrange(SIZE), g.randrange(58, SIZE)
        d.line([(x, y), (x + g.randrange(1, 4), y)], fill=g.choice([(150, 88, 40), (184, 122, 54), (62, 48, 32), (112, 76, 42)]))
    d.ellipse([26, 76, 72, 88], fill=(50, 38, 28))
    # Their breath, and what flies up between them.
    for x, y, r in ((42, 63, 5), (47, 57, 4), (54, 61, 5), (51, 53, 3)):
        d.ellipse([x - r, y - r * 0.6, x + r, y + r * 0.6], fill=(190, 172, 140))
    stag(d, 21, 86, 0.74, (118, 74, 46), (188, 132, 82))
    stag(d, 75, 87, 0.74, (92, 60, 42), (158, 110, 72), -1)
    for _ in range(26):
        x, y = g.randrange(24, 74), g.randrange(70, 86)
        d.rectangle([x, y, x + 1, y + 1], fill=g.choice([(40, 30, 24), (184, 122, 54), (128, 84, 44)]))
    # Holly, close, where somebody might lie.
    for _ in range(70):
        x, y = g.randrange(SIZE), g.randrange(89, 99)
        d.polygon([(x - 3, y), (x, y - 3), (x + 3, y), (x, y + 2)], fill=g.choice([(26, 48, 34), (44, 74, 44), (18, 34, 28)]))
    for x, y in ((9, 91), (13, 94), (70, 93), (88, 91), (45, 95)):
        d.rectangle([x, y, x + 1, y + 1], fill=(196, 52, 40))
    return image


def gatherer():
    image = sky((132, 146, 138), (208, 210, 172), 61, horizon=48)
    d = ImageDraw.Draw(image)
    ridge(d, 42, 5, (128, 144, 118), 62)
    trunks(d, 63, 4, 50, ((92, 100, 80), (122, 130, 100)), (2, 5))
    ridge(d, 52, 5, (92, 112, 68), 64)
    ridge(d, 72, 4, (66, 86, 48), 65)
    grass(d, 56, 98, [(108, 128, 70), (60, 80, 44), (144, 150, 86)], 210, 66)
    g = random.Random(67)
    for _ in range(26):
        x, y = g.randrange(SIZE), g.randrange(58, 80)
        d.rectangle([x, y, x + 1, y + 1], fill=g.choice([(226, 214, 120), (214, 206, 220), (168, 116, 170)]))
    # On their knees, back bent, the shawl over the head.
    d.polygon([(18, 92), (22, 66), (36, 54), (52, 56), (58, 70), (54, 92)], fill=(78, 70, 88), outline=INK)
    d.polygon([(22, 68), (34, 48), (50, 46), (60, 60), (56, 72), (38, 66)], fill=(104, 96, 62), outline=INK)
    d.line([(25, 66), (35, 51), (48, 49)], fill=(164, 154, 100), width=2)
    for a, b in (((30, 60), (52, 70)), ((36, 53), (57, 64))):
        d.line([a, b], fill=(78, 70, 46))
    d.ellipse([47, 42, 65, 62], fill=(104, 96, 62), outline=INK)
    d.arc([48, 43, 64, 60], 170, 300, fill=(164, 154, 100), width=2)
    d.polygon([(56, 49), (63, 50), (66, 56), (62, 61), (55, 60)], fill=(196, 150, 118), outline=INK)
    d.line([(57, 50), (62, 51)], fill=(222, 218, 206), width=2)
    d.point([(62, 54)], fill=INK)
    d.line([(58, 57), (61, 58)], fill=(134, 88, 74))
    d.line([(50, 70), (66, 80), (74, 80)], fill=INK, width=7)
    d.line([(50, 70), (66, 80)], fill=(78, 70, 88), width=5)
    d.line([(66, 80), (74, 80)], fill=(196, 150, 118), width=4)
    d.arc([70, 72, 84, 86], 300, 90, fill=(206, 212, 212), width=2)
    # The plant that is being told, and the basket.
    for x, tall, bend in ((80, 26, -5), (84, 32, 3), (88, 24, 7), (77, 18, -8)):
        d.line([(84, 92), (x + bend * 0.4, 92 - tall * 0.6), (x + bend, 92 - tall)], fill=(52, 82, 40), width=2)
        for k in range(4):
            a, b = x + bend + (k - 1.5) * 3, 92 - tall - (k % 2) * 2
            d.rectangle([a, b, a + 1, b + 1], fill=(232, 228, 206))
    d.arc([5, 62, 31, 98], 180, 360, fill=INK, width=4)
    d.arc([6, 63, 30, 97], 180, 360, fill=(166, 122, 70), width=2)
    for x, tall in ((9, 12), (14, 16), (19, 14), (24, 17), (27, 11)):
        d.line([(x, 82), (x + 1, 82 - tall)], fill=(84, 118, 58), width=2)
        d.rectangle([x, 80 - tall, x + 2, 82 - tall], fill=(210, 188, 92))
    d.polygon([(4, 80), (32, 80), (28, 96), (8, 96)], fill=(142, 100, 56), outline=INK)
    for y in (84, 88, 92):
        d.line([(6, y), (30, y)], fill=(94, 64, 38))
    for x in (11, 17, 23):
        d.line([(x, 81), (x, 95)], fill=(188, 142, 84))
    grass(d, 91, 99, [(62, 82, 44), (112, 130, 70)], 60, 68)
    return image


def build():
    pieces = (footpads, lost, fellow, dogs, dead, light, burners, drover, fisher, pack, shepherd, stags, gatherer)
    return {f"portraits/road_{p.__name__}.png": p() for p in pieces}
