"""What grows and lies low on the open country (rust flora.rs).

surface/undergrowth.png  frames of 32 by 32, four looks across and a row to a
kind, in the order of `Under`: fern, bilberry, crowberry, cloudberry, cep,
toadstool, dead branches, flowers, tussock, reeds, water lilies, mossy stone,
thistle, cotton grass, fallen leaves, nettles, antler, bones.
surface/trail.png  four dabs of bare earth, 48 by 48, laid over each other
along a path that animals have trodden.
"""

from math import cos, pi, sin
from random import Random

import numpy as np
from PIL import Image, ImageDraw

from growth import LEAF, RUST, rgb
from moor import SOIL, TURF, WATER, rock, tuft

FROND = ["#1f3a26", "#2c5230", "#3f6b37", "#5a8640", "#7da34f"]


def blank():
    image = Image.new("RGBA", (32, 32))
    return image, ImageDraw.Draw(image)


def shade(d, x, y, rx, ry=2):
    d.ellipse((x - rx, y - ry, x + rx, y + ry), fill=(13, 17, 22, 90))


def fern(r):
    image, d = blank()
    for x, y in sorted(((r.randint(8, 12), r.randint(17, 22)), (r.randint(19, 23), r.randint(20, 27))),
                       key=lambda p: p[1])[r.randint(0, 1):]:  # fmt: skip
        shade(d, x, y + 1, 9)
        for k in range(7):
            angle = pi + pi * (k + 0.5) / 7 + r.uniform(-0.1, 0.1)
            long = r.uniform(9, 13)
            u, v = float(x), float(y)
            for step in range(int(long)):
                t = step / long
                u += cos(angle)
                v += sin(angle) * 0.8 + t * 0.9
                leaf = max(0, 3 - int(t * 3.4))
                tone = FROND[min(4, 1 + int(3 * (1 - v / 32) + (k < 3)))]
                d.line((u, v - leaf, u, v + leaf // 2), fill=tone if step % 2 else FROND[1])
                d.point((u, v), fill=FROND[4])
    return image


def bush(r, leaves, berry, glint, wide=10, high=7, many=7):
    """A knee-high bush with berries on it."""
    image, d = blank()
    for _ in range(r.randint(1, 2)):
        x, y = r.randint(11, 21), r.randint(17, 27)
        shade(d, x, y, wide)
        for _ in range(46):
            a, q = r.uniform(0, 2 * pi), r.random() ** 0.5
            u, v = x + cos(a) * q * wide, y - high / 2 + sin(a) * q * high / 1.4
            tone = leaves[max(0, min(len(leaves) - 1, int((y - v) / high * 3 + r.uniform(0, 1.6))))]
            d.rectangle((u, v, u + 1, v), fill=tone)
            d.point((u, v + 1), fill=leaves[0])
        for _ in range(many):
            a, q = r.uniform(0, 2 * pi), r.random() ** 0.5
            u, v = int(x + cos(a) * q * wide * 0.8), int(y - high / 2 + sin(a) * q * high / 1.7)
            d.rectangle((u, v, u + 1, v + 1), fill=berry)
            d.point((u, v), fill=glint)
    return image


def bilberry(r):
    return bush(r, LEAF[1:6], "#33407c", "#8ea0dc")


def crowberry(r):
    return bush(r, ["#1c2a24", "#26382a", "#374d31", "#4f663a"], "#17151f", "#6d6a86", 11, 5, 9)


def cloudberry(r):
    image, d = blank()
    for _ in range(r.randint(3, 4)):
        x, y = r.randint(5, 26), r.randint(12, 28)
        shade(d, x, y, 5, 1)
        d.ellipse((x - 5, y - 4, x, y - 1), fill="#3e5a34")
        d.ellipse((x + 1, y - 3, x + 6, y), fill="#4d6c3a")
        d.line((x - 4, y - 3, x - 1, y - 3), fill="#7f9a55")
        d.line((x, y, x, y - 7), fill="#5a7440")
        d.rectangle((x - 1, y - 9, x + 1, y - 7), fill="#e3892d")
        d.point((x - 1, y - 9), fill="#ffd27a")
        d.point((x + 1, y - 7), fill="#a9521f")
    return image


def mushrooms(r, cap, light, spots=False):
    image, d = blank()
    spots_at = sorted(((r.randint(6, 25), r.randint(14, 28)) for _ in range(r.randint(2, 3))), key=lambda p: p[1])
    for x, y in spots_at:
        big = r.randint(3, 5)
        shade(d, x + 1, y, big)
        d.rectangle((x - 1, y - big, x + 1, y - 1), fill="#d9ceb0")
        d.line((x + 1, y - big, x + 1, y - 1), fill="#a3967a")
        d.pieslice((x - big, y - 2 * big, x + big, y - 1), 180, 360, fill=cap, outline="#2a1a16")
        d.line((x - big + 2, y - 2 * big + 2, x - 1, y - 2 * big + 1), fill=light)
        if spots:
            for u, v in ((-2, 2), (1, 1), (2, 3), (-1, 4)):
                d.point((x + u, y - 2 * big + v), fill="#f6efdc")
    return image


def twigs(r):
    image, d = blank()
    shade(d, 16, 23, 12, 3)
    for _ in range(r.randint(5, 7)):
        x, y = r.randint(8, 22), r.randint(17, 26)
        a = r.uniform(-0.5, 0.5)
        long = r.randint(7, 11)
        u, v = x + cos(a) * long, y + sin(a) * long
        d.line((x - long / 2, y - sin(a) * 4 + 1, u, v + 1), fill="#231a18")
        d.line((x - long / 2, y - sin(a) * 4, u, v), fill=r.choice(["#7d6a55", "#94826a", "#6a5140"]), width=r.choice([1, 1, 2]))
        d.line((u, v, u + 3, v - r.randint(1, 3)), fill="#6a5140")
    return image


def flowers(r):
    image, d = blank()
    kinds = [("#f0d14a", "#b98a1e"), ("#eef0e6", "#e0b43c"), ("#7f8fd8", "#3f4b96"), ("#d0567a", "#7e2c4a")]
    own = r.sample(kinds, 2)
    for _ in range(r.randint(8, 13)):
        x, y = r.randint(2, 28), r.randint(6, 29)
        d.line((x, y, x, y - 4), fill=TURF[r.randint(3, 6)])
        petal, eye = r.choice(own)
        d.line((x - 1, y - 5, x + 1, y - 5), fill=petal)
        d.line((x, y - 6, x, y - 4), fill=petal)
        d.point((x, y - 5), fill=eye)
    return image


def tussock(r):
    image, d = blank()
    x, y = r.randint(12, 20), r.randint(18, 27)
    shade(d, x, y, 9)
    for k in range(-7, 8):
        h = r.randint(6, 13) - abs(k) // 2
        tone = TURF[r.randint(5, 10)] if k < 3 else TURF[r.randint(3, 8)]
        d.line((x + k // 2, y, x + k, y - h, x + k + (1 if k > 0 else -1) * r.randint(0, 3), y - h + 2), fill=tone)
    return image


def reeds(r):
    image, d = blank()
    for _ in range(r.randint(6, 9)):
        x, y = r.randint(4, 27), r.randint(22, 30)
        h = r.randint(12, 20)
        lean = r.randint(-2, 2)
        d.line((x, y, x + lean, y - h), fill=r.choice(["#6f7d45", "#8c9554", "#566a3e"]))
        d.line((x, y, x + lean * 3 + r.choice([-4, 4]), y - h // 2), fill="#66763f")
        if r.random() < 0.55:
            d.rectangle((x + lean - 1, y - h - 4, x + lean, y - h), fill="#4d2f1e")
            d.point((x + lean - 1, y - h - 3), fill="#8a5a34")
        d.point((x, y), fill=WATER[1])
    return image


def lilies(r):
    image, d = blank()
    for _ in range(r.randint(3, 5)):
        x, y, k = r.randint(5, 26), r.randint(6, 27), r.randint(3, 5)
        d.ellipse((x - k, y - k // 2, x + k, y + k // 2 + 1), fill=WATER[0])
        d.ellipse((x - k, y - k // 2 - 1, x + k, y + k // 2), fill=r.choice(["#4a7040", "#5d8447", "#3d6040"]))
        d.line((x, y, x + k, y - 1), fill=WATER[1])
        d.line((x - k + 2, y - k // 2, x, y - k // 2 - 1), fill="#8fb061")
        if r.random() < 0.3:
            d.rectangle((x - 1, y - 3, x + 1, y - 1), fill="#f2eee2")
            d.point((x, y - 2), fill="#e6b93c")
    return image


def moss_stone(r):
    image, d = blank()
    for _ in range(r.randint(1, 2)):
        x, y = r.randint(9, 23), r.randint(14, 28)
        rock(d, r, x, y, r.randint(9, 15), r.randint(6, 10), r.choice([-1, 0]))
        tuft(d, r, x - 5, y + 1, r.randint(3, 6), 4)
    return image


def thistle(r):
    image, d = blank()
    for _ in range(r.randint(1, 3)):
        x, y = r.randint(7, 25), r.randint(20, 29)
        shade(d, x, y, 5, 1)
        h = r.randint(9, 14)
        d.line((x, y, x, y - h), fill="#53684a")
        for k in range(2, h - 2, 3):
            d.line((x, y - k, x - 4, y - k - 2), fill="#6f8762")
            d.line((x, y - k - 1, x + 4, y - k - 3), fill="#53684a")
        d.rectangle((x - 1, y - h - 2, x + 1, y - h), fill="#4a5c40")
        d.line((x - 2, y - h - 3, x + 2, y - h - 3), fill="#a04f94")
        d.line((x - 1, y - h - 4, x + 1, y - h - 4), fill="#d58acb")
    return image


def cotton(r):
    image, d = blank()
    for _ in range(r.randint(6, 10)):
        x, y = r.randint(3, 28), r.randint(15, 30)
        h, lean = r.randint(7, 12), r.randint(0, 2)
        d.line((x, y, x + lean, y - h), fill="#7d8a55")
        u, v = x + lean, y - h
        d.rectangle((u - 1, v - 2, u + 1, v), fill="#dfe0d6")
        d.line((u, v - 3, u + 1, v - 3), fill="#f7f6ee")
        d.point((u + 2, v), fill="#b5b7ac")
    return image


def fallen(r):
    image, d = blank()
    for _ in range(r.randint(14, 24)):
        x, y = r.randint(1, 29), r.randint(2, 30)
        d.line((x, y, x + r.randint(0, 2), y - r.randint(0, 1)), fill=RUST[r.randint(1, 5)])
    return image


def nettle(r):
    image, d = blank()
    for x, y in sorted(((r.randint(4, 27), r.randint(16, 29)) for _ in range(r.randint(4, 6))), key=lambda p: p[1]):
        h = r.randint(6, 10)
        d.line((x, y, x, y - h), fill="#2c4a2a")
        for k in range(1, h, 3):
            wide = 2 + (k // 3) % 2
            d.line((x - wide - 1, y - k + 1, x + wide + 1, y - k + 1), fill="#2c4a2a")
            d.line((x - wide, y - k, x + wide, y - k), fill="#4c7a3c")
            d.point((x - wide + 1, y - k), fill="#86ad5a")
    return image


def antler(r):
    image, d = blank()
    shade(d, 16, 24, 11)
    x, y = 6, 24
    line = [(x, y)]
    for _ in range(4):
        x, y = x + 5, y - r.randint(1, 3)
        line.append((x, y))
    d.line(line, fill="#8c7350", width=3)
    d.line([(a, b - 1) for a, b in line], fill="#d8c294")
    for a, b in line[1:]:
        d.line((a, b - 1, a + 2, b - r.randint(5, 8)), fill="#b59c6c")
        d.point((a + 2, b - 7), fill="#efe0b8")
    d.ellipse((4, 22, 8, 26), fill="#8c7350")
    return image


def bones(r):
    image, d = blank()
    shade(d, 16, 23, 11, 3)
    d.ellipse((6, 16, 13, 22), fill="#cfc6a8")
    d.line((8, 21, 4, 24), fill="#cfc6a8", width=3)
    d.rectangle((8, 18, 9, 19), fill="#2a221e")
    d.line((7, 16, 11, 16), fill="#efe8cf")
    for k in range(5):
        a = 15 + k * 3
        d.arc((a, 15, a + 5, 26), 170, 300, fill="#cfc6a8" if k % 2 else "#efe8cf")
    d.line((14, 24, 28, 22), fill="#b3a988")
    return image


def trail():
    side = 48
    sheet = Image.new("RGBA", (side * 4, side))
    for n in range(4):
        r = Random(5200 + n)
        a = np.zeros((side, side, 4), np.uint8)
        for y in range(side):
            for x in range(side):
                d = (((x - 23.5) / 21) ** 2 + ((y - 23.5) / 19) ** 2) ** 0.5
                if d + r.uniform(-0.16, 0.16) < 0.72:
                    a[y, x, :3] = rgb(SOIL[r.choice([2, 3, 3, 3, 4])])
                    a[y, x, 3] = int(105 * min(1, (0.95 - d) * 1.9))
        image = Image.fromarray(a)
        d = ImageDraw.Draw(image)
        for _ in range(4):
            x, y = r.randint(14, 34), r.randint(14, 34)
            d.line((x, y, x + 2, y), fill=(*rgb(SOIL[1]), 170))
        sheet.paste(image, (n * side, 0))
    return sheet


ROWS = [fern, bilberry, crowberry, cloudberry,
        lambda r: mushrooms(r, "#8a5530", "#c98f55"),
        lambda r: mushrooms(r, "#c0302a", "#ee6a50", True),
        twigs, flowers, tussock, reeds, lilies, moss_stone, thistle, cotton, fallen, nettle, antler, bones]  # fmt: skip


def build():
    sheet = Image.new("RGBA", (32 * 4, 32 * len(ROWS)))
    for row, draw in enumerate(ROWS):
        for look in range(4):
            sheet.paste(draw(Random(5000 + row * 10 + look)), (32 * look, 32 * row))
    return {"surface/undergrowth.png": sheet, "surface/trail.png": trail()}
