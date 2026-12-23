"""What stands rooted in the open country: living trees, thorn, hedge and
bare rock, for the ground of the country's hexagons (rust ground.rs).

surface/growth.png  eight looks across and a kind to a row, frames of 64 by
72 with the tile it stands on at the middle of the foot: oak, pine, thorn,
dead tree, hedge, crag. They stand taller than their tile and lean over the
ones behind.
"""

from math import cos, pi, sin
from random import Random

import numpy as np
from PIL import Image, ImageDraw

from moor import SOIL, rock, tuft

W, H = 64, 72
FOOT = H - 6
KINDS = ["oak", "pine", "thorn", "dead", "hedge", "crag"]
INK = (20, 22, 24, 255)
LEAF = ["#1a2622", "#233228", "#2f422d", "#3e5432", "#536838", "#6d7d41", "#8d954d"]
RUST = ["#2a1f1d", "#402a20", "#5e3b24", "#7d5029", "#9c6a31", "#b98740", "#d0a757"]
NEEDLE = ["#141f24", "#1b2c2d", "#243c36", "#2f4e40", "#40634b", "#577b58", "#76966a"]
BLACK = ["#1b2024", "#252e2c", "#313d33", "#414f3a", "#566344", "#6f7a50", "#8c9560"]


def rgb(colour):
    return tuple(bytes.fromhex(colour[1:]))


def leaves(image, blobs, ramp, r, speck=None):
    """Heaps of leaves lit from the upper left, the lower ones in front."""
    a = np.array(image)
    y, x = np.mgrid[0:H, 0:W]
    grit = np.array([[r.uniform(-1, 1) for _ in range(W)] for _ in range(H)])
    whole = np.zeros((H, W), bool)
    tones = np.array([rgb(c) for c in ramp])
    for cx, cy, rx, ry in sorted(blobs, key=lambda b: b[1]):
        ragged = 1 + 0.14 * grit
        d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2
        on = d < ragged
        light = 0.52 - ((x - cx) / rx * 0.24 + (y - cy) / ry * 0.36) + grit * 0.09
        # Each heap throws the one behind it into shade.
        light = np.where(d > 0.8, light - 0.14, light)
        k = np.clip((light * len(ramp)).astype(int), 0, len(ramp) - 1)
        a[on, :3] = tones[k][on]
        a[on, 3] = 255
        whole |= on
    if speck:
        for _ in range(9):
            u, v = r.randrange(W), r.randrange(H)
            if whole[v, u]:
                a[v, u, :3] = rgb(speck)
    return Image.fromarray(a)


def inked(image):
    """One dark pixel round everything that is not shadow."""
    a = np.array(image)
    a[:, [0, -1]] = a[[0, -1]] = 0
    solid = a[..., 3] > 200
    grown = solid.copy()
    for axis, step in ((0, 1), (0, -1), (1, 1), (1, -1)):
        grown |= np.roll(solid, step, axis)
    a[grown & ~solid] = INK
    return Image.fromarray(a)


def frame(r, rx, ry=5):
    image = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(image)
    d.ellipse((32 - rx, FOOT - ry, 34 + rx, FOOT + ry - 1), fill=(13, 17, 22, 120))
    return image, d


def trunk(d, top, half, lean=0):
    d.polygon([(32 - half - 2, FOOT), (32 - half + lean, top), (32 + half + lean, top),
               (32 + half + 2, FOOT)], fill=SOIL[2])  # fmt: skip
    d.line((32 - half - 1, FOOT - 1, 32 - half + lean, top), fill=SOIL[4])
    d.line((32 + half, FOOT - 1, 32 + half + lean, top), fill=SOIL[0])
    for x in (-half - 4, half + 4):
        d.line((32, FOOT - 3, 32 + x, FOOT + 1), fill=SOIL[2], width=2)


def oak(n):
    r = Random(8100 + n)
    image, d = frame(r, 19)
    trunk(d, 44, 3, r.randint(-1, 1))
    d.line((32, 52, 21, 42), fill=SOIL[2], width=3)
    d.line((33, 51, 44, 42), fill=SOIL[1], width=3)
    blobs = [(32, 34, 21, 16)]
    for k in range(9):
        t = k / 9 * 2 * pi + r.uniform(-0.2, 0.2)
        size = r.uniform(7, 10)
        blobs.append((32 + cos(t) * r.uniform(13, 18), 33 + sin(t) * r.uniform(9, 14), size, size * 0.82))
    blobs += [(26 + r.randint(-2, 2), 27, 9, 7), (37, 37 + r.randint(-2, 2), 9, 7)]
    return inked(leaves(image, blobs, RUST if n == 7 else LEAF, r, "#c9a35a"))


def pine(n):
    r = Random(8200 + n)
    image, d = frame(r, 13, 4)
    trunk(d, 46, 2)
    high = r.randint(2, 10)
    a = np.array(image)
    tones = [rgb(c) for c in NEEDLE]
    y = high
    tiers = 6
    deep = (56 - high) / tiers
    for tier in range(tiers):
        wide = 4 + (tier + 1) * 2.6 + r.uniform(-1, 1)
        for row in range(int(deep * 1.5)):
            v = int(y + row)
            half = wide * (0.25 + 0.75 * row / (deep * 1.5))
            for x in range(int(32 - half), int(33 + half)):
                ragged = r.random()
                if abs(x - 32) > half - 2 and ragged < 0.45:
                    continue
                light = 4.4 - (x - 32) / half * 1.3 - row / (deep * 1.5) * 2.4 + r.uniform(-0.8, 0.8)
                if 0 <= v < H:
                    a[v, x] = (*tones[int(min(6, max(0, light)))], 255)
        y += deep
    return inked(Image.fromarray(a))


def thorn(n):
    r = Random(8300 + n)
    image, d = frame(r, 15, 4)
    for x in (-8, -2, 5, 9):
        d.line((32, FOOT, 32 + x, FOOT - 13), fill=SOIL[1], width=2)
    blobs = [(32 + r.randint(-10, 10), FOOT - r.randint(8, 19), r.uniform(6, 9), r.uniform(5, 7)) for _ in range(6)]
    blobs.append((32, FOOT - 11, 12, 9))
    return inked(leaves(image, blobs, BLACK, r, "#dfac83" if n % 2 else "#7c4a5a"))


def dead(n):
    r = Random(8400 + n)
    image, d = frame(r, 14, 4)
    trunk(d, 42, 2, r.randint(-2, 2))

    def limb(x, y, angle, long, wide):
        u, v = x + cos(angle) * long, y + sin(angle) * long
        d.line((x, y, u, v), fill=SOIL[3 if wide > 1 else 2], width=wide)
        if wide > 1:
            d.line((x - 1, y, u - 1, v), fill=SOIL[5])
        if long > 5:
            for turn in (r.uniform(-0.8, -0.35), r.uniform(0.35, 0.8)):
                limb(u, v, angle + turn, long * r.uniform(0.6, 0.78), max(1, wide - 1))

    for angle in (-2.3, -1.6, -0.8):
        limb(32, 44, angle + r.uniform(-0.2, 0.2), r.uniform(11, 15), 3)
    return inked(image)


def hedge(n):
    r = Random(8500 + n)
    image, d = frame(r, 19, 5)
    blobs = [(32, FOOT - 11, 18, 11)]
    for x in (-13, -5, 4, 12):
        blobs.append((32 + x, FOOT - r.randint(12, 19), r.uniform(6, 8), r.uniform(5, 7)))
        blobs.append((32 + x + 2, FOOT - r.randint(5, 8), r.uniform(6, 8), 5))
    image = inked(leaves(image, blobs, LEAF[:6], r, "#b0563c"))
    d = ImageDraw.Draw(image)
    for x in (18, 27, 39, 46):
        tuft(d, r, x, FOOT + 1, r.randint(2, 5), 5)
    return image


def crag(n):
    r = Random(8600 + n)
    image, d = frame(r, 21, 6)
    # A leaning stack of slabs, the tallest at the back.
    for x, y, w, h, light in ((25, 54, 25, 40, 0), (41, 58, 23, 32, -1), (20, 63, 20, 22, 0),
                              (37, FOOT, 27, 20, 1)):  # fmt: skip
        rock(d, r, x + r.randint(-3, 3), y, w + r.randint(-3, 3), h + r.randint(-6, 6), light, n % 2 == 0)
    for x in (14, 47):
        rock(d, r, x, FOOT + 3, 9, 6, -1)
        tuft(d, r, x + 5, FOOT + 4, 4, 5)
    return inked(image)


def growth():
    sheet = Image.new("RGBA", (W * 8, H * len(KINDS)))
    for row, draw in enumerate((oak, pine, thorn, dead, hedge, crag)):
        for n in range(8):
            sheet.paste(draw(n), (n * W, row * H))
    return sheet


def build():
    return {"surface/growth.png": growth()}


if __name__ == "__main__":
    growth().save("/tmp/growth.png")
