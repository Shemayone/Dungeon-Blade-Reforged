"""The houses of the village and what stands about in it.

    python3 tools/art/village_art.py

A house has two pictures of its plot side by side, 32 pixels a tile: the
roof with the front wall under its eave, and the rooms with the roof off,
furnished from the plans of data/village.ron. `cottage.png` has the pair
three times, for three households. `props.png` is what stands in the open,
in frames of 64 by 72 like the trees; `fences.png` a rail by which of its
neighbours it joins; `crops.png` a row of four tiles for every crop.
"""
import math
import random
import re
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "godot/art/village"
T = 32
PROPS = "bLlWYqveX"
INK = "#120d14"


def ramp(row):
    return [tuple(bytes.fromhex(c)) + (255,) for c in row.split()]


# From the crevice to where the sun is, as in `grubstake.CLOTH`.
THATCH = {
    "fresh": ramp("1d120f 35200f 543314 754b1c 966625 b58434 cfa34b e4c16e f3dc99"),
    "old": ramp("17120f 2b2118 443525 5c4a33 746044 8d7856 a6926c c0ad87 d6c7a4"),
    "moss": ramp("11130e 1f2416 333a20 4a5029 636632 7f7c41 9b9256 b8ab72 d2c596"),
    "slate": ramp("0d1016 1a2029 2a323d 3b4653 4e5b68 65737e 808d94 9da7aa bcc3c1"),
}
DAUB = ramp("2a1e1a 4b382c 6d5440 8d7154 ab8d69 c4a982 d8c19b e8d6b4 f4e8cd")
WOOD = ramp("120b0b 241411 3a2118 53301f 6d4227 875632 a26e42 bd8a58 d6a876")
EARTH = ramp("17100e 291c16 3b2a1f 4c3828 5e4732 70573e 836a4c 977e5c ac946f")
STONE = ramp("121118 211f28 34323b 48464e 5e5b61 757175 8e8987 a8a29b c3bcb0")
IRON = ramp("0a0910 14131c 23232f 383a49 555866 787c89 a4a8ae d8dad6 f4f4ee")
LINEN = ramp("2a221f 4a3e37 6d5e50 8f7e6a b09e85 cbbb9f e0d3b8 efe5cd fbf5e4")
RED = ramp("16060c 330912 580f1a 7a1822 98262a b83c32 d25b42 e68259 f3ad7f")
BLUE = ramp("0a1219 14232e 203a48 2e5362 416d7b 5a8893 7ba3a8 a0bebd c6d8d2")
GREEN = ramp("0c130c 17240f 263a17 38521f 4e6b2a 68853a 86a04f a7ba6d c8d295")
GOLD = ramp("1f0d0c 432010 704014 a0661e cb922e ebbd4a fbe08a fff0b8 fff8d2")


class Art:
    def __init__(self, w, h, seed=1):
        self.w, self.h = w, h
        self.image = Image.new("RGBA", (w, h))
        self.pen = ImageDraw.Draw(self.image)
        self.r = random.Random(seed)

    def box(self, x, y, w, h, c, edge=None):
        self.pen.rectangle((x, y, x + w - 1, y + h - 1), c, edge)

    def line(self, *pts, c, t=1):
        self.pen.line(pts, c, t)

    def oval(self, x, y, a, b, c, edge=None):
        self.pen.ellipse((x - a, y - b, x + a, y + b), c, edge)

    def poly(self, pts, c, edge=None):
        self.pen.polygon(pts, c, edge)

    def dot(self, x, y, c):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.image.putpixel((int(x), int(y)), c if isinstance(c, tuple) else tuple(bytes.fromhex(c[1:])) + (255,))

    def shade(self, x, y, w, h, a):
        dark = Image.new("RGBA", (w, h), (14, 8, 16, a))
        self.image.alpha_composite(dark, (max(0, x), max(0, y)), (0, 0))

    def plank(self, x, y, w, h, tone=4, up=False, ramp=WOOD):
        """One board with its grain, lit along the top or the left edge."""
        self.box(x, y, w, h, ramp[tone], ramp[max(0, tone - 3)])
        if w > 2 and h > 2:
            if up:
                self.box(x + 1, y + 1, 1, h - 2, ramp[min(8, tone + 2)])
            else:
                self.box(x + 1, y + 1, w - 2, 1, ramp[min(8, tone + 2)])
            for _ in range(w * h // 46):
                if up:
                    self.box(x + 1 + self.r.randrange(w - 2), y + 1 + self.r.randrange(h - 2), 1, min(h - 2, 3 + self.r.randrange(5)), ramp[tone - 1])
                else:
                    self.box(x + 1 + self.r.randrange(w - 2), y + 1 + self.r.randrange(h - 2), min(w - 2, 3 + self.r.randrange(5)), 1, ramp[tone - 1])
        self.clip()

    def clip(self):
        pass

    def paste(self, other, x, y):
        self.image.alpha_composite(other.image if isinstance(other, Art) else other, (x, y))


def smooth(rng, w, h, sx, sy):
    """Noise with grains of about sx by sy pixels, from -1 to 1."""
    gw, gh = w // sx + 3, h // sy + 3
    grid = rng.uniform(-1, 1, (gh, gw))
    y, x = np.mgrid[0:h, 0:w]
    u, v = x / sx, y / sy
    i, j = u.astype(int), v.astype(int)
    a, b = u - i, v - j
    a, b = a * a * (3 - 2 * a), b * b * (3 - 2 * b)
    top = grid[j, i] * (1 - a) + grid[j, i + 1] * a
    low = grid[j + 1, i] * (1 - a) + grid[j + 1, i + 1] * a
    return top * (1 - b) + low * b


def ink(tone, colours):
    c = np.array(colours, np.uint8)
    return c[np.clip(np.rint(tone), 0, 8).astype(int)]


def thatch(w, h, kind, seed, ridge=.36):
    """A hipped roof of straw from in front and above. The far slope is
    short and has the light on it, the near one is long and hangs over the
    wall in a cut eave."""
    rng = np.random.default_rng(seed)
    y, x = np.mgrid[0:h, 0:w].astype(float)
    mid = h * ridge
    hip = min(w * .17, 34)
    d = np.where(y < mid, (mid - y) / mid, (y - mid) / (h - mid))          # 0 at the ridge, 1 at the eave
    side = np.minimum(x, w - 1 - x)
    sag = 1.8 * np.sin(x / w * math.pi * 2.3 + seed) + smooth(rng, w, h, 40, h)
    edge = np.maximum(0, 1 - side / hip)
    # The ends slope in: there the straw runs outwards.
    gable = edge > 1 - d * .98
    straw = smooth(rng, w, h, 2, 15) * .85 + smooth(rng, w, h, 1, 6) * .75 + smooth(rng, w, h, 30, 22) * .6
    lying = smooth(rng, w, h, 13, 2) * .85 + smooth(rng, w, h, 6, 1) * .7
    near = y >= mid
    tone = np.where(near, 5.2 - 1.5 * d, 6.5 - .7 * d) + straw
    courses = ((y - mid + sag) % 17) / 17
    tone += np.where(near & (courses > .86), -1.15, 0) + np.where(near & (courses < .12), .55, 0)
    ends = np.where(x < w / 2, 6.0, 3.3) - .7 * edge + lying
    round_ = np.where(gable, ends, tone)
    ridge_line = np.abs((edge) - (1 - d * .98)) < .05
    round_ = np.where(ridge_line, round_ + np.where(x < w / 2, 1.1, -.6), round_)
    # The roof's outline is eaten a little, and rounded at the corners.
    ragged = rng.integers(0, 3, w)
    ragged_l = rng.integers(0, 2, h)
    corner = lambda a, b, r: (a < r) & (b < r) & ((r - a) ** 2 + (r - b) ** 2 > r * r)
    out = (y >= h - 1 - ragged[None, :]) | (x < ragged_l[:, None]) | (x >= w - ragged_l[:, None])
    for a in (x, w - 1 - x):
        out |= corner(a, y, 10) | corner(a, h - 1 - y, 12)
    solid = ~out
    inner = solid.copy()
    inner[1:] &= solid[:-1]; inner[:-1] &= solid[1:]; inner[:, 1:] &= solid[:, :-1]; inner[:, :-1] &= solid[:, 1:]
    lip = h - y - ragged[None, :]
    round_ = np.where(near & (lip < 5), 6.3 + straw * .6, round_)
    round_ = np.where(near & (lip < 3), 1.6, round_)
    p = ink(round_, THATCH[kind])
    p[solid & ~inner] = THATCH[kind][0]
    p[~solid] = 0
    a = Art(w, h, seed)
    a.image = Image.fromarray(p, "RGBA"); a.pen = ImageDraw.Draw(a.image)
    c = THATCH[kind]
    # The capping, cut in points and pegged with hazel.
    x0, x1, m = int(hip * .86), int(w - hip * .86), int(mid)
    for i in range(x0, x1):
        up, down = 5, 6 + abs((i - x0) % 14 - 7)
        for j in range(m - up, m + down):
            t = 7.2 - (j - m + up) * .24 + (a.r.random() - .5) * 1.7
            a.dot(i, j, c[max(2, min(8, round(t)))])
        a.dot(i, m + down, c[1]); a.dot(i, m - up - 1, c[2])
    for i in range(x0 + 2, x1 - 10, 14):
        a.line(i, m - 3, i + 12, m + 4, c=c[2]); a.line(i, m + 4, i + 12, m - 3, c=c[2])
        a.line(i + 1, m - 3, i + 12, m + 3, c=c[8])
    a.line(x0, m - 4, x1, m - 4, c=c[8]); a.line(x0, m + 5, x1, m + 5, c=c[3])
    if kind == "moss":
        for _ in range(w * h // 700):
            px, py = a.r.randrange(8, w - 10), a.r.randrange(int(h * .5), h - 8)
            for _ in range(16):
                a.dot(px + a.r.gauss(0, 3.4), py + a.r.gauss(0, 1.8), a.r.choice(GREEN[3:7]))
    return a


def slates(w, h, seed, ridge=.36):
    """Split stone, because a thatch over a forge lasts one winter."""
    a, c = Art(w, h, seed), THATCH["slate"]
    m = int(h * ridge)
    a.box(0, 0, w, h, c[1], c[0])
    row = 0
    y = h - 11
    while y > 1:
        near = y > m
        x = -(row % 2) * 7 - a.r.randrange(4)
        while x < w - 1:
            n = 11 + a.r.randrange(7)
            t = (4 if near else 6) + a.r.choice((-1, 0, 0, 0, 1)) - (1 if near and y > h * .75 else 0)
            x0, x1 = max(1, x), min(w - 2, x + n - 1)
            if x1 > x0:
                a.box(x0, y, x1 - x0 + 1, 10, c[t], c[max(0, t - 3)])
                a.box(x0 + 1, y + 1, max(1, x1 - x0 - 1), 1, c[min(8, t + 1)])
                if a.r.random() < .2:
                    a.box(x0 + 2, y + 4, 4, 2, a.r.choice((GREEN[4], GREEN[5], c[t - 1])))
                a.box(x0, y + 9, x1 - x0 + 1, 1, c[0])
            x += n
        y -= 7 if near else 5
        row += 1
    for x in range(0, w, 22):
        a.box(x, m - 4, 22, 9, STONE[6], STONE[1]); a.box(x + 1, m - 3, 20, 2, STONE[8])
    a.box(0, h - 3, w, 3, c[0])
    return a


def wall(w, h, seed, door, span, kind="daub"):
    """The front under the eave: timber and daub on a footing of stone."""
    a = Art(w, h, seed)
    stone = kind == "stone"
    if stone:
        a.box(0, 0, w, h, STONE[1])
        for j in range(0, h, 7):
            x = -a.r.randrange(9)
            while x < w:
                n = 9 + a.r.randrange(9)
                t = a.r.choice((3, 4, 4, 5))
                a.box(x, j, n, 7, STONE[t], STONE[1]); a.box(x + 1, j + 1, n - 2, 1, STONE[t + 2])
                x += n
    elif kind == "planks":
        x = 0
        while x < w:
            n = 7 + a.r.randrange(4)
            a.plank(x, 0, min(n, w - x), h, a.r.choice((3, 4, 4, 5)), True)
            x += n
    else:
        rng = np.random.default_rng(seed)
        a.image = Image.fromarray(ink(6.1 + smooth(rng, w, h, 14, 6) * .9 + smooth(rng, w, h, 2, 2) * .5 - np.mgrid[0:h, 0:w][0] / h * .9, DAUB), "RGBA")
        a.pen = ImageDraw.Draw(a.image)
        for x in range(0, w, 32):             # posts and a brace here and there
            if (x // 32) % 3 == 1:
                a.line(x + 5, h - 6, x + 26, 1, c=WOOD[1], t=5); a.line(x + 5, h - 6, x + 26, 1, c=WOOD[4], t=3)
        for x in [*range(0, w - 6, 32), w - 6]:
            a.plank(x, 0, 6, h, 3, True)
        x = 0
        while x < w:
            n = 8 + a.r.randrange(7)
            a.box(x, h - 6, n, 6, STONE[a.r.choice((4, 5, 5, 6))], STONE[1]); x += n
    for k in range(6):                        # the eave's shadow
        a.shade(0, k, w, 1, 170 - 26 * k)
    dw = span * T
    x = door * T
    if span == 3:                             # the forge stands open
        a.box(x - 4, 0, dw + 8, h, WOOD[1]); a.box(x, 2, dw, h - 2, "#0b070b")
        for k in range(5):
            a.oval(x + dw // 2, h + 4, 40 - 7 * k, 20 - 3 * k, ("#241010", "#43190f", "#6d2a12", "#a04a1a", "#cf7a2c")[k])
        a.plank(x - 5, 0, 7, h, 4, True); a.plank(x + dw - 2, 0, 7, h, 4, True)
        a.plank(x - 5, 0, dw + 10, 5, 4)
    else:
        a.box(x + 2, 1, dw - 4, h - 1, WOOD[1], WOOD[0])
        for i in range(x + 4, x + dw - 4, 6):
            a.plank(i, 3, min(6, x + dw - 4 - i), h - 4, 4 if span == 1 else 3, True)
        for j in (6, h - 8):
            a.box(x + 4, j, dw - 8, 2, IRON[3]); a.box(x + 4, j, dw - 8, 1, IRON[5])
        if span == 2:
            a.box(x + dw // 2 - 1, 3, 2, h - 3, WOOD[0])
            a.box(x + dw // 2 - 5, h // 2, 2, 2, GOLD[5]); a.box(x + dw // 2 + 3, h // 2, 2, 2, GOLD[5])
        else:
            a.box(x + dw - 10, h // 2, 2, 3, GOLD[5])
        a.box(x + 2, h - 2, dw - 4, 2, STONE[6])
    a.box(0, h - 1, w, 1, INK)
    return a


def window(a, x, y, shutter, lit=False):
    a.box(x - 1, y - 1, 16, 14, WOOD[1])
    a.box(x, y, 14, 12, "#1a1522" if not lit else GOLD[4])
    if not lit:
        a.line(x + 2, y + 8, x + 8, y + 1, c=BLUE[4])
    a.box(x + 6, y, 2, 12, WOOD[4]); a.box(x, y + 5, 14, 2, WOOD[4])
    for i in (x - 8, x + 15):
        a.box(i, y - 1, 7, 14, shutter[3], shutter[1]); a.box(i + 1, y, 1, 12, shutter[6])
        a.box(i + 1, y + 2, 5, 1, shutter[5]); a.box(i + 1, y + 9, 5, 1, shutter[5])


def chimney(a, x, y, w=20, h=20):
    a.shade(x + w, y + 6, 6, h, 90)
    a.box(x, y, w, h, STONE[2], INK)
    for j in range(y + 1, y + h - 1, 6):
        i = x + 1 - (j // 6 % 2) * 4
        while i < x + w - 1:
            i0, i1 = max(i, x + 1), min(i + 8, x + w - 1)
            a.box(i0, j, i1 - i0, 5, STONE[a.r.choice((4, 5, 6))]); a.box(i0, j, i1 - i0, 1, STONE[7])
            i += 9
    a.box(x - 2, y - 3, w + 4, 8, STONE[6], INK); a.box(x - 1, y - 2, w + 2, 1, STONE[8])
    a.box(x + 4, y - 1, w - 8, 4, "#0a0709")


def closed(name, w, h, door, span, look, seed):
    W, H, low = w * T, h * T, 27
    a = Art(W, H, seed)
    front = "planks" if name == "barn" else "stone" if name == "forge" else "daub"
    a.paste(wall(W - 8, low, seed, door, span, front), 4, H - low)
    # The door is where the plan has it, so the wall is drawn full width there.
    a.image.paste(wall(W, low, seed, door, span, front).image.crop((door * T - 5, 0, (door + span) * T + 5, low)), (door * T - 5, H - low))
    roof = slates(W, H - low + 6, seed) if name == "forge" else thatch(W, H - low + 6, look, seed)
    shutter = {"fresh": BLUE, "old": RED, "moss": GREEN, "slate": WOOD}[look]
    if name != "barn":
        for n in range(1, w):
            x = n * T
            if n % 3 == 1 and not (door - 1.6) * T < x < (door + span + .4) * T and x < W - 34:
                window(a, x, H - low + 9, shutter)
    a.paste(roof, 0, 0)
    return a, int((H - low + 6) * .36)


# ---- indoors ----------------------------------------------------------------

def floor(w, h, name, door, span, seed):
    W, H = w * T, h * T
    a = Art(W, H, seed)
    rng = np.random.default_rng(seed)
    if name in ("tavern", "longhouse"):
        a.box(0, 0, W, H, WOOD[2])
        for j in range(8, H, 11):
            x = -a.r.randrange(60)
            while x < W:
                n = 46 + a.r.randrange(60)
                a.plank(x, j, n, 11, a.r.choice((2, 3, 3, 3)))
                x += n
    elif name == "forge":
        a.box(0, 0, W, H, STONE[1])
        for j in range(8, H, 13):
            x = -a.r.randrange(12)
            while x < W:
                n = 13 + a.r.randrange(12)
                t = a.r.choice((2, 3, 3, 3, 4))
                a.box(x, j, n, 13, STONE[t], STONE[1]); a.box(x + 1, j + 1, n - 2, 1, STONE[t + 1])
                x += n
        for _ in range(160):
            a.oval(a.r.gauss(3.4 * T, 60), a.r.gauss(1.4 * T, 34), a.r.randrange(1, 5), a.r.randrange(1, 3), (16, 13, 18, 255) if a.r.random() < .5 else STONE[2])
    else:
        a.image = Image.fromarray(ink(3.9 + smooth(rng, W, H, 22, 14) * .8 + smooth(rng, W, H, 3, 2) * .6, EARTH), "RGBA")
        a.pen = ImageDraw.Draw(a.image)
        c = THATCH["fresh"]
        for _ in range(W * H // (34 if name == "barn" else 80)):   # straw underfoot
            x, y, t = a.r.randrange(W), a.r.randrange(8, H), a.r.randrange(3, 8)
            g = a.r.uniform(-1, 1)
            a.line(x, y, x + 5, y + round(3 * g), c=c[t])
    # Walls cut through above the ground, so that everybody is seen.
    top = DAUB if name not in ("barn", "forge") else WOOD if name == "barn" else STONE
    a.box(0, 0, W, 9, top[4], INK); a.box(1, 1, W - 2, 3, top[7]); a.box(1, 6, W - 2, 2, top[2])
    for k in range(5):
        a.shade(4, 9 + k, W - 8, 1, 120 - 22 * k)
    for x in (0, W - 5):
        a.box(x, 0, 5, H, top[5], INK); a.box(x + 1, 1, 2, H - 2, top[7])
    a.box(0, H - 6, W, 6, top[4], INK); a.box(1, H - 5, W - 2, 2, top[7])
    for x in range(0, W, 64):
        a.box(x, 0, 7, 9, WOOD[4], INK); a.box(x + 1, 1, 5, 2, WOOD[7])
    a.box(door * T, H - 7, span * T, 7, STONE[5]); a.box(door * T, H - 7, span * T, 1, STONE[7])
    for x in (door * T - 4, (door + span) * T - 2):
        a.box(x, H - 9, 6, 9, WOOD[4], INK); a.box(x + 1, H - 8, 2, 6, WOOD[7])
    return a


def rug(a, x, y, w, h, c, d):
    a.box(x, y, w, h, c[2], INK); a.box(x + 2, y + 2, w - 4, h - 4, c[4], d[6])
    for j in range(y + 8, y + h - 5, 8):
        for i in range(x + 8 + (j // 8 % 2) * 6, x + w - 6, 12):
            a.line(i - 2, j, i, j - 2, i + 2, j, i, j + 2, i - 2, j, c=d[6])
    for i in range(x + 1, x + w - 1, 3):
        a.box(i, y - 2, 1, 2, d[5]); a.box(i, y + h, 1, 2, d[5])


def bed(a, x, y, kind):
    c = {"1": RED, "2": BLUE, "3": GREEN, "4": GOLD}[kind]
    a.box(x + 4, y + 2, 24, 29, WOOD[3], INK); a.box(x + 5, y + 3, 22, 2, WOOD[6])
    a.box(x + 6, y + 6, 20, 24, LINEN[5])
    a.box(x + 7, y + 6, 18, 9, LINEN[7], LINEN[3]); a.box(x + 9, y + 8, 12, 1, LINEN[8])
    a.box(x + 5, y + 15, 22, 15, c[3], INK); a.box(x + 6, y + 16, 20, 3, c[6]); a.box(x + 6, y + 19, 20, 1, c[2])
    for i in range(x + 9, x + 25, 5):
        a.box(i, y + 21, 1, 8, c[5])
    if kind == "4":
        for j in (18, 22, 26):
            a.box(x + 7, y + j, 18, 4, LINEN[4], LINEN[2])


def table(a, x, y, n, m=1, top=4):
    """Boards on trestles, n tiles by m."""
    a.shade(x + 2, y + m * T - 4, n * T - 2, 5, 110)
    a.box(x + 5, y + m * T - 9, 4, 9, WOOD[2], INK); a.box(x + n * T - 9, y + m * T - 9, 4, 9, WOOD[2], INK)
    h = m * T - 12
    for k in range(3 if m == 1 else 6):
        d = h / (3 if m == 1 else 6)
        a.plank(x + 1, round(y + 4 + k * d), n * T - 2, math.ceil(d) + 1, top + (k == 0))
    a.box(x + 1, y + 4 + h, n * T - 2, 3, WOOD[2], INK)


def mug(a, x, y):
    a.box(x, y, 6, 7, WOOD[5], INK); a.box(x + 1, y + 1, 1, 5, WOOD[7]); a.box(x + 1, y, 4, 2, LINEN[8]); a.box(x + 6, y + 2, 2, 3, WOOD[4])


def loaf(a, x, y):
    a.oval(x, y, 5, 3, GOLD[3], INK); a.line(x - 3, y - 1, x + 2, y - 1, c=GOLD[5]); a.dot(x, y, GOLD[2])


def stool(a, x, y):
    a.shade(x + 8, y + 22, 18, 5, 100)
    for i in (10, 20):
        a.box(x + i, y + 18, 3, 7, WOOD[2], INK)
    a.oval(x + 16, y + 16, 8, 5, WOOD[5], INK); a.oval(x + 15, y + 15, 5, 2, WOOD[7])


def basket(a, x, y, c=None):
    a.shade(x + 6, y + 25, 21, 4, 100)
    a.poly([(x + 6, y + 14), (x + 26, y + 14), (x + 23, y + 27), (x + 9, y + 27)], WOOD[4], INK)
    for j in (17, 20, 23):
        for i in range(8, 25, 4):
            a.box(x + i + (j % 2) * 2, y + j, 2, 2, WOOD[7])
    a.oval(x + 16, y + 14, 10, 4, WOOD[2], INK)
    if c:
        for i, j in ((11, 13), (16, 12), (21, 13), (14, 10), (19, 10)):
            a.oval(x + i, y + j, 3, 3, c[5], c[1]); a.dot(x + i - 1, y + j - 1, c[8])


def sack(a, x, y):
    a.shade(x + 5, y + 25, 24, 5, 110)
    for i, j in ((11, 17), (21, 18), (16, 11)):
        a.oval(x + i, y + j, 7, 9, LINEN[4], INK); a.oval(x + i - 2, y + j - 2, 3, 5, LINEN[6])
        a.box(x + i - 2, y + j - 11, 5, 4, LINEN[5], INK); a.box(x + i - 3, y + j - 8, 7, 1, WOOD[6])


def cask(a, x, y, chalk=True):
    a.shade(x + 3, y + 26, 27, 4, 110)
    a.box(x + 2, y + 24, 28, 4, WOOD[3], INK)
    a.oval(x + 16, y + 14, 13, 12, WOOD[3], INK)
    a.oval(x + 16, y + 14, 10, 9, WOOD[5], WOOD[1])
    for i in (-6, -2, 2, 6):
        a.line(x + 16 + i, y + 6 + abs(i) // 3, x + 16 + i, y + 22 - abs(i) // 3, c=WOOD[3])
    a.oval(x + 16, y + 14, 13, 12, None, IRON[4])
    a.box(x + 15, y + 19, 3, 4, GOLD[4], INK)
    if chalk:
        a.line(x + 11, y + 10, x + 13, y + 13, x + 11, y + 14, c=LINEN[8]); a.line(x + 17, y + 10, x + 20, y + 10, x + 18, y + 14, c=LINEN[8])


def hearth(a, x, y):
    a.box(x + 1, y, 30, 27, STONE[2], INK)
    for i, j in ((1, 0), (11, 0), (21, 0), (1, 7), (23, 7), (1, 14), (23, 14), (1, 21), (23, 21)):
        a.box(x + i, y + j, 10 if j == 0 else 8, 7, STONE[5 if (i + j) % 3 else 6], STONE[1]); a.box(x + i + 1, y + j + 1, 6, 1, STONE[7])
    a.box(x + 9, y + 7, 14, 20, "#0c070a")
    a.line(x + 9, y + 9, x + 22, y + 9, c=IRON[4]); a.line(x + 16, y + 9, x + 16, y + 12, c=IRON[5])
    a.oval(x + 16, y + 15, 5, 4, IRON[2], IRON[0]); a.line(x + 12, y + 13, x + 19, y + 13, c=IRON[5])
    a.box(x + 5, y + 27, 22, 4, STONE[4], STONE[1])


def cupboard(a, x, y):
    a.shade(x + 3, y + 27, 27, 4, 110)
    a.plank(x + 2, y + 4, 28, 8, 5); a.box(x + 2, y + 12, 28, 17, WOOD[3], INK)
    a.plank(x + 3, y + 13, 13, 15, 4, True); a.plank(x + 16, y + 13, 13, 15, 4, True)
    a.box(x + 13, y + 19, 2, 2, GOLD[5]); a.box(x + 17, y + 19, 2, 2, GOLD[5])
    a.oval(x + 16, y + 4, 6, 4, BLUE[6], INK); a.oval(x + 16, y + 4, 3, 2, BLUE[8], BLUE[4])
    a.box(x + 5, y + 1, 4, 6, RED[4], INK); a.box(x + 24, y + 2, 4, 5, LINEN[5], INK)


def lamp(a, x, y):
    a.box(x + 14, y + 12, 4, 12, IRON[3], INK); a.box(x + 9, y + 22, 14, 4, IRON[4], INK)
    a.oval(x + 16, y + 9, 3, 4, GOLD[5], RED[5]); a.box(x + 15, y + 8, 2, 4, GOLD[8])


def loom(a, x, y):
    a.shade(x + 3, y + 27, 27, 4, 110)
    for i in (3, 25):
        a.plank(x + i, y + 1, 5, 28, 5, True)
    a.plank(x + 2, y + 2, 28, 5, 5); a.plank(x + 4, y + 22, 24, 5, 4)
    for i in range(9, 25, 2):
        a.line(x + i, y + 7, x + i, y + 22, c=LINEN[6])
    a.box(x + 8, y + 15, 17, 7, STONE[6]); a.box(x + 8, y + 17, 17, 1, STONE[4]); a.box(x + 8, y + 13, 17, 2, WOOD[6], WOOD[1])


def hay(a, x, y, w, h):
    rng = np.random.default_rng(w * 7 + h)
    W, H = w * T, h * T
    y_, x_ = np.mgrid[0:H, 0:W]
    lump = 5.4 + smooth(rng, W, H, 5, 3) * 1.4 + smooth(rng, W, H, 18, 12) * 1.2 - y_ / H * 1.4
    cut = Image.fromarray(ink(lump, THATCH["fresh"]), "RGBA")
    m = Image.new("L", (W, H)); d = ImageDraw.Draw(m)
    for _ in range(26 * w * h):
        d.ellipse((lambda p, q, r: (p - r, q - r * .7, p + r, q + r * .7))(a.r.randrange(6, W - 5), a.r.randrange(8, H - 6), a.r.randrange(5, 11)), 255)
    a.shade(x + 2, y + H - 5, W - 4, 6, 120)
    a.image.paste(cut, (x, y), m)
    for _ in range(10 * w * h):
        i, j = a.r.randrange(4, W - 6), a.r.randrange(6, H - 5)
        a.line(x + i, y + j, x + i + a.r.randrange(-6, 7), y + j + a.r.randrange(-3, 4), c=THATCH["fresh"][a.r.choice((3, 7, 8))])


def plough(a, x, y, n):
    a.line(x + 4, y + 20, x + n * T - 12, y + 14, c=INK, t=6); a.line(x + 4, y + 20, x + n * T - 12, y + 14, c=WOOD[5], t=4)
    a.line(x + 4, y + 18, x + n * T - 12, y + 12, c=WOOD[7])
    for d in (0, 7):
        a.line(x + 14, y + 19, x + 2, y + 5 + d, c=INK, t=4); a.line(x + 14, y + 19, x + 2, y + 5 + d, c=WOOD[6], t=2)
    a.poly([(x + 20, y + 18), (x + 34, y + 17), (x + 26, y + 29)], IRON[5], INK); a.line(x + 22, y + 19, x + 32, y + 18, c=IRON[7])
    a.oval(x + n * T - 12, y + 20, 7, 7, WOOD[4], INK); a.oval(x + n * T - 12, y + 20, 4, 4, EARTH[4], INK); a.oval(x + n * T - 12, y + 20, 1, 1, IRON[6])


def cow(a, x, y, c):
    """Brown and white, tied by the head and thinking of nothing."""
    a.shade(x + 2, y + 25, 38, 6, 110)
    for i in (8, 14, 28, 33):
        a.box(x + i, y + 18, 4, 11, c[2], INK); a.box(x + i, y + 27, 4, 2, INK)
    a.oval(x + 20, y + 13, 18, 9, c[4], INK)
    a.oval(x + 18, y + 10, 13, 4, c[6])
    for i, j, p, q in ((12, 14, 5, 4), (25, 12, 6, 5), (20, 18, 4, 2)):
        a.oval(x + i, y + j, p, q, LINEN[7])
    a.oval(x + 26, y + 21, 4, 2, RED[7], INK)
    a.line(x + 2, y + 10, x + 1, y + 22, c=INK, t=2); a.oval(x + 1, y + 23, 1, 2, c[2])
    a.poly([(x + 34, y + 5), (x + 43, y + 7), (x + 45, y + 17), (x + 39, y + 19), (x + 33, y + 14)], c[4], INK)
    a.box(x + 39, y + 14, 6, 5, RED[7], INK); a.box(x + 36, y + 7, 4, 6, LINEN[7])
    a.dot(x + 40, y + 10, INK); a.line(x + 33, y + 5, x + 31, y + 1, c=LINEN[6], t=2); a.line(x + 42, y + 6, x + 45, y + 2, c=LINEN[6], t=2)
    a.poly([(x + 32, y + 7), (x + 28, y + 8), (x + 32, y + 10)], c[3], INK)


def rack(a, x, y):
    a.plank(x + 2, y + 3, 28, 5, 5); a.plank(x + 2, y + 22, 28, 5, 3)
    for i, k in ((6, 0), (12, 1), (18, 2), (24, 3)):
        a.line(x + i + 1, y + 5, x + i + 1, y + 27, c=INK, t=3); a.line(x + i + 1, y + 5, x + i + 1, y + 26, c=WOOD[6])
        if k % 2:
            a.box(x + i - 2, y + 6, 8, 4, IRON[5], INK); a.box(x + i - 1, y + 7, 6, 1, IRON[7])
        else:
            a.oval(x + i + 1, y + 10, 3, 4, None, IRON[6])


def fire(a, x, y, hot):
    """The forge itself: a stone hearth two tiles wide under its hood."""
    a.shade(x, y + 58 - 28, 62, 5, 120)
    a.box(x + 1, y, 62, 29, STONE[2], INK)
    for i in range(0, 62, 10):
        a.box(x + 1 + i, y + 21, 10, 8, STONE[4 + i % 3 % 2], STONE[1]); a.box(x + 2 + i, y + 22, 8, 1, STONE[7])
    a.box(x + 4, y + 4, 56, 16, "#120a0c", STONE[1])
    for _ in range(70):
        i, j = a.r.gauss(32, 12), a.r.gauss(13, 3)
        if 6 < i < 58 and 6 < j < 19:
            n = abs(i - 32) / 12 + a.r.random()
            a.box(int(x + i), int(y + j), 3, 2, (GOLD[7], GOLD[5], RED[6], RED[4], RED[2], IRON[1])[min(5, int(n * 2.4))])
    a.box(x + 1, y, 62, 5, STONE[6], INK); a.box(x + 2, y + 1, 60, 1, STONE[8])


def bellows(a, x, y):
    a.poly([(x + 1, y + 14), (x + 10, y + 11), (x + 29, y + 4), (x + 30, y + 26), (x + 10, y + 18)], WOOD[5], INK)
    for i in (15, 19, 23):
        a.line(x + i, y + 9 - (i - 15) // 3, x + i, y + 20 + (i - 15) // 3, c=WOOD[2]); a.line(x + i + 1, y + 9, x + i + 1, y + 20, c=WOOD[7])
    a.box(x, y + 13, 6, 4, IRON[4], INK); a.plank(x + 26, y + 3, 4, 24, 4, True)
    a.box(x + 20, y + 13, 6, 5, RED[3], INK)


def anvil(a, x, y):
    a.shade(x + 5, y + 26, 24, 5, 120)
    a.oval(x + 16, y + 24, 9, 5, WOOD[3], INK); a.box(x + 7, y + 17, 19, 8, WOOD[4], INK); a.box(x + 8, y + 18, 2, 6, WOOD[6])
    a.box(x + 12, y + 13, 9, 6, IRON[3], INK)
    a.poly([(x + 1, y + 8), (x + 8, y + 6), (x + 28, y + 6), (x + 28, y + 13), (x + 9, y + 13)], IRON[4], INK)
    a.box(x + 8, y + 7, 19, 2, IRON[7]); a.line(x + 3, y + 8, x + 8, y + 8, c=IRON[6])
    a.box(x + 17, y + 3, 9, 3, RED[6], RED[2]); a.box(x + 19, y + 4, 5, 1, GOLD[7])


def tub(a, x, y):
    a.shade(x + 5, y + 26, 24, 5, 110)
    a.box(x + 5, y + 12, 22, 16, WOOD[4], INK)
    for i in range(8, 26, 4):
        a.box(x + i, y + 15, 1, 12, WOOD[2])
    a.box(x + 5, y + 21, 22, 2, IRON[4]); a.oval(x + 16, y + 12, 11, 5, WOOD[6], INK); a.oval(x + 16, y + 12, 8, 3, "#141722"); a.line(x + 11, y + 11, x + 17, y + 11, c=IRON[5])


def bench_tools(a, x, y, m):
    a.shade(x + 3, y + m * T - 3, 26, 5, 110)
    a.box(x + 3, y + 2, 26, m * T - 4, WOOD[3], INK)
    for i in (4, 12, 20):
        a.plank(x + i, y + 3, 8, m * T - 6, 5, True)
    for j in range(4):
        for i in range(5):
            a.box(x + 7 + i * 4, y + 10 + j * 5, 1, 4, IRON[6]); a.dot(x + 7 + i * 4, y + 10 + j * 5, IRON[8])
    a.line(x + 9, y + 40, x + 22, y + 48, c=INK, t=3); a.line(x + 9, y + 40, x + 20, y + 47, c=WOOD[7]); a.box(x + 19, y + 44, 7, 8, IRON[5], INK)
    a.oval(x + 12, y + 55, 4, 4, None, IRON[6])


def iron(a, x, y, n):
    a.shade(x + 2, y + 25, n * T - 6, 5, 110)
    for j in range(5):
        a.box(x + 3 + j, y + 9 + j * 4, 34, 3, IRON[4], INK); a.box(x + 4 + j, y + 9 + j * 4, 30, 1, IRON[6 + j % 2])
    for _ in range(26):
        i, j = a.r.randrange(38, 58), a.r.randrange(10, 26)
        c = a.r.choice((IRON, IRON, RED, WOOD))
        a.line(x + i, y + j, x + i + a.r.randrange(-5, 6), y + j + a.r.randrange(-4, 5), c=c[a.r.randrange(4, 7)], t=2)


def grindstone(a, x, y):
    a.shade(x + 4, y + 26, 25, 4, 110)
    for i in (5, 23):
        a.plank(x + i, y + 10, 4, 18, 4, True)
    a.plank(x + 3, y + 14, 26, 4, 5)
    a.oval(x + 16, y + 13, 5, 11, STONE[5], INK); a.oval(x + 14, y + 12, 2, 8, STONE[7]); a.oval(x + 16, y + 13, 1, 2, IRON[2])


def notches(a, x, y):
    """The door-post of the croft, set in from the wall to be read."""
    a.plank(x + 20, y + 1, 9, 30, 5, True)
    for j in (6, 10, 13, 18, 21, 25):
        a.box(x + 20, y + j, 5, 1, INK); a.dot(x + 26, y + j, LINEN[8])


def furnish(a, rows):
    """Draws what the plan has, the far rows first."""
    done = set()
    run = lambda i, j, ch: next((n for n in range(1, 20) if i + n >= len(rows[j]) or rows[j][i + n] != ch), 1)
    for j, row in enumerate(rows):
        for i, ch in enumerate(row):
            if (i, j) in done or ch == ".":
                continue
            x, y, n = i * T, j * T, run(i, j, ch)
            deep = next((m for m in range(1, 9) if j + m >= len(rows) or rows[j + m][i:i + n] != ch * n), 1)
            if ch in "TuE":
                done |= {(i + p, j + q) for p in range(n) for q in range(deep)}
            elif ch in "MFI=":
                done |= {(i + p, j) for p in range(n)}
            if ch in "1234":
                bed(a, x, y, ch)
            elif ch == "T":
                table(a, x, y, n, deep)
                mug(a, x + 9, y + 9); mug(a, x + n * T - 15, y + 12 + (deep > 1) * 14); loaf(a, x + n * T // 2, y + 13 + (deep > 1) * 10)
                if deep > 1:
                    a.oval(x + 18, y + 38, 6, 4, WOOD[6], INK); a.oval(x + 18, y + 38, 4, 2, GOLD[3])
            elif ch == "=":
                table(a, x, y, n, 1, 5)
                a.box(x + 1, y + 19, n * T - 2, 12, WOOD[3], INK)
                for p in range(x + 4, x + n * T - 8, 13):
                    a.plank(p, y + 20, 12, 10, 3, True)
                a.box(x + 70, y + 6, 20, 3, IRON[4], INK)                  # its latch is still on it
                for p in (14, 40, 128, 186):
                    mug(a, x + p, y + 7)
                a.box(x + 150, y + 4, 10, 11, RED[4], INK); a.box(x + 152, y + 5, 2, 8, RED[6]); a.box(x + 159, y + 7, 3, 5, RED[3])
            else:
                {"i": stool, "P": lambda a, x, y: basket(a, x, y, RED if i % 2 else GOLD), "S": sack, "K": cask, "H": hearth, "C": cupboard, "l": lamp, "N": loom,
                 "u": lambda a, x, y: hay(a, x, y, n, deep), "M": lambda a, x, y: plough(a, x, y, n), "G": lambda a, x, y: cow(a, x - 4, y, WOOD if i < 2 else EARTH),
                 "R": rack, "F": lambda a, x, y: fire(a, x, y, True), "B": bellows, "A": anvil, "Q": tub, "E": lambda a, x, y: bench_tools(a, x, y, deep),
                 "I": lambda a, x, y: iron(a, x, y, n), "Z": grindstone, "D": notches}[ch](a, x, y)


def opened(name, w, h, door, span, rows, seed):
    a = floor(w, h, name, door, span, seed)
    if name == "tavern":
        rug(a, 7 * T + 6, 3 * T + 4, 5 * T - 8, 3 * T - 6, RED, GOLD)
    elif name == "longhouse":
        rug(a, 2 * T + 2, 2 * T - 8, 4 * T - 4, 2 * T + 14, BLUE, LINEN)
    elif name == "cottage":
        rug(a, T + 4, T + 14, 3 * T - 8, 2 * T - 16, (RED, GREEN, BLUE)[seed % 3], LINEN)
    furnish(a, rows)
    return a


# ---- in the open ------------------------------------------------------------

PW, PH = 64, 72                               # as the frames of surface/growth.png


def split_logs(a):
    """Split faces at the front of the stack, bark uppermost on each billet.

    The village also places these in blocks of four. Keep the faces inside
    the middle 32 pixels so neighbouring stacks can stand side by side.
    """
    a.oval(32, 65, 17, 4, (17, 12, 21, 120))
    a.oval(32, 65, 14, 3, (17, 12, 21, 167))
    for x, y, w, h, reach, tone in (
        (16, 59, 8, 8, 8, 5), (24, 58, 9, 9, 9, 6), (33, 59, 8, 7, 7, 4),
        (16, 52, 7, 7, 8, 6), (23, 52, 8, 6, 8, 5), (31, 51, 9, 8, 8, 6),
        (19, 45, 9, 7, 7, 5), (28, 44, 9, 8, 8, 6), (24, 39, 8, 6, 7, 5),
    ):
        # The gap separates the long grain from the split face below.
        a.poly([(x, y + 2), (x + reach, y + 2 - reach), (x + w + reach - 3, y - reach),
                (x + w + reach - 1, y + 3 - reach), (x + w + reach - 2, y + h - reach),
                (x + w - 2, y + h)], WOOD[2], INK)
        for i in range(1, w - 2):
            c = WOOD[a.r.choice((tone - 2, tone - 1, tone))] if i > 2 else WOOD[tone + 1]
            a.line(x + i, y + 1, x + i + reach, y + 1 - reach, c=c)
        a.line(x + w, y + 2, x + w + reach - 2, y + 4 - reach, c=WOOD[tone - 2])
        a.line(x + w + 1, y + 2, x + w + 4, y - 1, c=WOOD[tone - 1])
        a.line(x + w + 2, y + 3, x + w + 4, y + 1, c=WOOD[tone - 2])
        a.line(x + w + 4, y - 2, x + w + 5, y - 3, c=WOOD[tone])
        a.line(x + 4, y - 1, x + 7, y - 4, c=WOOD[tone + 1])
        a.line(x + 7, y - 2, x + 9, y - 4, c=WOOD[tone - 2])
        a.dot(x + 7, y - 5, DAUB[5])
        a.dot(x + w + 2, y, WOOD[2])
        peak = x + a.r.randrange(2, w - 2)
        a.poly([(x, y + 2), (x + 2, y), (x + w - 2, y), (x + w, y + 3),
                (peak + 1, y + h), (x + 1, y + h - 2)], WOOD[tone + 1], WOOD[1])
        a.line(x + 1, y + 2, x + 3, y + 1, x + w - 2, y + 1, c=DAUB[6])
        a.line(peak, y + h - 1, peak - 1, y + 3, c=WOOD[tone - 2])
        a.line(x + 1, y + 4, x + 2, y + 3, c=WOOD[8])
        a.line(peak + 1, y + h - 2, peak, y + h - 3, c=WOOD[8])
        a.dot(x + w - 2, y + 4, WOOD[5])
        a.dot(x + 2, y + 2, DAUB[7])


def prop(ch, seed=1):
    """One thing on its tile: the tile is the middle of the bottom."""
    a = Art(PW, PH, seed)
    x, y = 16, 40
    ground = lambda i, j, p, q: a.pen.ellipse((x + i - p, y + j - q, x + i + p, y + j + q), (14, 10, 18, 110))
    if ch == "b":
        ground(16, 27, 16, 4)
        for i in (3, 24):
            a.box(x + i, y + 19, 5, 9, WOOD[2], INK)
        a.box(x - 1, y + 12, 34, 8, WOOD[5], INK); a.box(x, y + 13, 32, 2, WOOD[8]); a.box(x, y + 17, 32, 2, WOOD[3])
        a.oval(x + 31, y + 16, 2, 4, GOLD[4], INK)
    elif ch in "Ll":                          # the lantern on its post, dark and lit
        ground(16, 28, 7, 3)
        a.box(x + 14, y - 14, 5, 43, WOOD[4], INK); a.box(x + 15, y - 13, 1, 41, WOOD[7])
        a.line(x + 16, y - 11, x + 26, y - 11, c=INK, t=4); a.line(x + 16, y - 11, x + 26, y - 11, c=WOOD[5], t=2)
        lit = ch == "l"
        a.box(x + 21, y - 8, 10, 13, IRON[2], INK); a.box(x + 23, y - 5, 6, 8, GOLD[6] if lit else BLUE[3])
        a.box(x + 24, y - 4, 3, 5, GOLD[8] if lit else BLUE[5]); a.box(x + 20, y - 9, 12, 3, IRON[4], INK); a.line(x + 26, y - 11, x + 26, y - 9, c=IRON[6])
    elif ch == "W":
        ground(16, 25, 19, 7)
        a.box(x - 1, y + 8, 34, 18, STONE[4], INK)
        for j in range(0, 18, 6):
            for i in range(-1 + (j % 12) // 2, 33, 9):
                a.box(x + i, y + 8 + j, min(9, 33 - i), 6, STONE[a.r.choice((4, 5, 6))], STONE[1]); a.box(x + i + 1, y + 9 + j, min(7, 31 - i), 1, STONE[7])
        a.oval(x + 16, y + 8, 17, 7, STONE[6], INK); a.oval(x + 16, y + 8, 13, 5, "#0b0c16", STONE[2])
        for i in (0, 28):
            a.box(x + i, y - 22, 5, 30, WOOD[4], INK); a.box(x + i + 1, y - 21, 1, 28, WOOD[7])
        a.box(x + 2, y - 11, 29, 5, WOOD[5], INK); a.box(x + 11, y - 12, 9, 7, LINEN[5], INK)
        for i in (13, 15, 17):
            a.line(x + i, y - 11, x + i, y - 7, c=LINEN[3])
        a.line(x + 16, y - 5, x + 16, y - 1, c=LINEN[6]); a.box(x + 11, y - 1, 11, 8, WOOD[5], INK); a.box(x + 11, y + 2, 11, 1, IRON[6])
        a.poly([(x - 6, y - 17), (x + 1, y - 31), (x + 31, y - 31), (x + 38, y - 17)], THATCH["old"][5], INK)
        for i in range(-3, 36, 3):
            a.line(x + 16 + (i - 16) * .78, y - 29, x + i, y - 18, c=THATCH["old"][a.r.choice((3, 4, 7, 8))])
        a.line(x + 1, y - 30, x + 31, y - 30, c=THATCH["old"][8]); a.line(x - 5, y - 17, x + 37, y - 17, c=THATCH["old"][1])
    elif ch == "Y":
        ground(16, 26, 21, 7)
        c = THATCH["fresh"]
        rng = np.random.default_rng(seed)
        t = 5 + smooth(rng, 44, 52, 3, 5) * 1.2 + smooth(rng, 44, 52, 1, 3) * .8 + np.linspace(1.4, -1.8, 44)[None, :]
        body = Image.fromarray(ink(t, c), "RGBA"); m = Image.new("L", (44, 52)); d = ImageDraw.Draw(m)
        d.ellipse((1, 34, 42, 51), 255); d.polygon([(1, 42), (4, 18), (39, 18), (42, 42)], 255)
        a.image.paste(body, (10, 18), m)
        top = Image.fromarray(ink(t + np.linspace(1.4, -.6, 52)[:, None], THATCH["old"]), "RGBA"); m = Image.new("L", (44, 52))
        ImageDraw.Draw(m).polygon([(0, 24), (8, 10), (21, 0), (24, 0), (36, 10), (43, 24), (30, 27), (14, 27)], 255)
        a.image.paste(top, (10, 16), m); a.pen = ImageDraw.Draw(a.image)
        a.line(10, 40, 24, 43, 40, 43, 53, 40, c=c[1], t=2)
        a.line(31, 11, 31, 20, c=WOOD[2], t=3); a.line(31, 11, 31, 19, c=WOOD[7])
        a.line(17, 30, 31, 20, 45, 30, c=WOOD[3]); a.line(20, 40, 31, 24, 42, 40, c=WOOD[2])
    elif ch == "q":
        split_logs(a)
    elif ch == "v":
        ground(16, 27, 17, 5)
        a.box(x - 1, y + 13, 34, 14, STONE[4], INK); a.box(x - 1, y + 9, 34, 8, STONE[6], INK); a.box(x, y + 10, 32, 1, STONE[8])
        a.box(x + 3, y + 12, 26, 4, BLUE[3], INK); a.box(x + 5, y + 12, 9, 1, BLUE[7]); a.box(x + 20, y + 14, 6, 1, BLUE[6])
        for i in range(4, 29, 5):              # what is left of a border that was cut for somebody
            a.line(x + i, y + 20, x + i + 2, y + 18, x + i + 4, y + 20, x + i + 2, y + 22, x + i, y + 20, c=STONE[2])
        a.box(x, y + 24, 9, 2, GREEN[4]); a.box(x + 22, y + 25, 10, 1, GREEN[5])
    elif ch == "e":
        ground(16, 27, 13, 4)
        a.plank(x + 3, y + 23, 26, 4, 4); a.box(x + 5, y + 26, 3, 3, WOOD[2]); a.box(x + 24, y + 26, 3, 3, WOOD[2])
        c = THATCH["fresh"]
        for k, w in enumerate((11, 12, 12, 11, 10, 8, 5)):
            a.oval(x + 16, y + 20 - k * 3, w, 3, c[5], c[1]); a.line(x + 16 - w + 3, y + 19 - k * 3, x + 15, y + 18 - k * 3, c=c[8])
        a.oval(x + 16, y + 21, 3, 2, INK)
        for i, j in ((29, 8), (3, 3), (25, -4)):
            a.dot(x + i, y + j, GOLD[6]); a.dot(x + i + 1, y + j, INK)
    elif ch == "X":
        ground(16, 28, 7, 3)
        a.box(x + 14, y + 8, 4, 22, WOOD[4], INK)
        a.box(x - 6, y - 7, 44, 4, WOOD[5], INK)
        a.poly([(x + 6, y - 10), (x + 26, y - 10), (x + 27, y + 14), (x + 22, y + 11), (x + 17, y + 16), (x + 12, y + 12), (x + 5, y + 15)], EARTH[4], INK)
        a.poly([(x - 5, y - 9), (x + 8, y - 10), (x + 8, y - 1), (x - 4, y)], EARTH[3], INK); a.poly([(x + 24, y - 10), (x + 37, y - 9), (x + 36, y), (x + 24, y - 1)], EARTH[5], INK)
        a.box(x + 15, y - 9, 2, 22, EARTH[2]); a.box(x + 9, y + 1, 5, 5, RED[4], INK); a.box(x + 18, y - 4, 1, 12, EARTH[7])
        for i in (-8, 37):
            for d in (-3, 0, 3):
                a.line(x + i + (2 if i < 0 else 0), y - 5, x + i + (-3 if i < 0 else 5), y - 5 + d, c=THATCH["fresh"][7])
        a.oval(x + 16, y - 16, 7, 7, LINEN[5], INK); a.box(x + 12, y - 18, 2, 3, INK); a.box(x + 19, y - 18, 2, 3, INK); a.line(x + 12, y - 12, x + 20, y - 13, c=INK)
        a.box(x + 5, y - 23, 23, 3, WOOD[3], INK); a.box(x + 10, y - 30, 13, 8, WOOD[4], INK); a.box(x + 11, y - 29, 3, 6, WOOD[6])
        a.oval(x + 32, y - 13, 5, 4, "#17151f", INK); a.oval(x + 36, y - 17, 3, 3, "#17151f", INK); a.line(x + 39, y - 17, x + 42, y - 16, c=GOLD[4], t=2); a.dot(x + 37, y - 18, LINEN[8]); a.line(x + 28, y - 11, x + 24, y - 8, c="#17151f", t=2)
    elif ch == "K":                           # the bucket that hangs over the alehouse door
        a.box(x + 14, y + 1, 4, 5, IRON[4], INK)
        a.line(x + 9, y + 13, x + 16, y + 4, x + 23, y + 13, c=IRON[6])
        a.poly([(x + 6, y + 13), (x + 26, y + 13), (x + 23, y + 29), (x + 9, y + 29)], WOOD[5], INK)
        for i in (10, 14, 18, 22):
            a.line(x + i, y + 15, x + 16 + (i - 16) * .8, y + 28, c=WOOD[3])
        a.box(x + 7, y + 17, 18, 2, GOLD[4]); a.box(x + 8, y + 25, 16, 2, GOLD[4])
        a.oval(x + 16, y + 12, 10, 3, LINEN[8], INK)
        for i in (9, 14, 19, 23):
            a.oval(x + i, y + 11, 3, 2, LINEN[8])
        a.box(x + 11, y + 14, 2, 5, LINEN[8])
    return a


def cart(seed=1):
    """Two tiles, the shafts on the ground to the right."""
    a = Art(96, PH, seed)
    x, y = 16, 40
    a.pen.ellipse((x - 4, y + 22, x + 58, y + 33), (14, 10, 18, 110))
    for j in (10, 17):
        a.line(x + 36, y + j + 3, x + 70, y + j + 12, c=INK, t=4); a.line(x + 36, y + j + 3, x + 69, y + j + 12, c=WOOD[6], t=2)
    a.box(x - 4, y - 2, 44, 20, WOOD[2], INK)
    for k in range(3):
        a.plank(x - 3, y - 1 + k * 5, 42, 5, 4 + (k == 0))
    a.plank(x - 5, y + 13, 46, 7, 5)
    for i in (-4, 12, 26, 38):
        a.box(x + i, y - 6, 3, 25, WOOD[5], INK)
    a.line(x - 5, y - 6, x + 40, y - 6, c=INK, t=4); a.line(x - 5, y - 6, x + 40, y - 6, c=WOOD[7], t=2)
    for i, j in ((6, -5), (15, -6), (23, -4), (31, -5)):
        a.oval(x + i, y + j, 5, 4, RED[6] if i % 2 else LINEN[7], INK); a.line(x + i, y + j - 4, x + i + 2, y + j - 9, c=GREEN[6], t=2)
    a.oval(x + 16, y + 21, 11, 11, None, INK); a.oval(x + 16, y + 21, 10, 10, None, WOOD[6]); a.oval(x + 16, y + 21, 9, 9, None, WOOD[4]); a.oval(x + 16, y + 21, 8, 8, None, INK)
    for k in range(8):
        t = k * math.pi / 4 + .3
        a.line(x + 16, y + 21, x + 16 + 8 * math.cos(t), y + 21 + 8 * math.sin(t), c=WOOD[6], t=1)
    a.oval(x + 16, y + 21, 3, 3, WOOD[4], INK); a.dot(x + 16, y + 21, IRON[7])
    return a


def fence(mask):
    """Split chestnut. Bits: up, right, down, left."""
    a = Art(T, 48, mask + 5)
    y = 16
    a.pen.ellipse((8, y + 22, 25, y + 29), (14, 10, 18, 90))

    def rail(x0, x1, j):
        a.box(x0, y + j, x1 - x0, 4, WOOD[5], INK); a.box(x0, y + j + 1, x1 - x0, 1, WOOD[8])
    if mask & 1:
        for i in (12, 18):
            a.box(i, y - 12, 3, 24, WOOD[4], INK)
    for j in (6, 15):
        if mask & 8:
            rail(0, 16, j)
        if mask & 2:
            rail(16, 32, j)
    if mask & 4:
        for i in (12, 18):
            a.box(i, y + 14, 3, 18, WOOD[4], INK)
    a.box(12, y - 3, 8, 30, WOOD[4], INK); a.box(13, y - 2, 2, 28, WOOD[7]); a.oval(16, y - 3, 3, 2, WOOD[8], INK)
    a.box(12, y + 8, 8, 2, THATCH["fresh"][6])
    return a


CROPS = "swkot:"


def crop(ch, n):
    """A tile of a row. The furrows run across."""
    a = Art(T, T, 100 + 10 * CROPS.index(ch) + n)
    r = a.r
    rows = (4, 15, 26)
    for j in rows:                            # the ridge the row stands on
        for x in range(T):
            t = r.choice((3, 4, 4, 5)) if ch != ":" else r.choice((2, 3, 3, 4))
            for k in range(3):
                a.dot(x, j + 1 + k + (r.random() < .2), EARTH[max(1, t - k)])
        for x in range(0, T, 2):
            if r.random() < .4:
                a.dot(x, j + 1, EARTH[7])
    if ch == "s":
        for j in rows:
            for x in range(1, T, 3):
                h = 4 + r.randrange(3)
                c = GOLD if r.random() < .5 else THATCH["fresh"]
                a.line(x + r.randrange(2), j + 2, x + r.randrange(-1, 2), j + 2 - h, c=c[r.choice((5, 6, 7)) if c is not GOLD else r.choice((3, 4, 5))])
        for _ in range(3):
            x, y = r.randrange(26), r.randrange(8, 30)
            a.line(x, y, x + 5, y + r.randrange(-1, 2), c=THATCH["fresh"][7])
    elif ch == "w":
        for j in rows:
            for x in range(0, T, 2):
                h = 3 + r.randrange(4)
                a.line(x, j + 2, x + r.randrange(-1, 2), j + 2 - h, c=GREEN[r.choice((5, 6, 6, 7))])
                a.dot(x, j + 2, GREEN[3])
    elif ch == "k":
        for j in rows[::1]:
            for x in (6, 17, 27):
                x += r.randrange(-1, 2)
                a.oval(x, j, 5, 4, GREEN[2], GREEN[0])
                for d in range(7):
                    t = d * .9 + r.random()
                    a.oval(x + 3 * math.cos(t), j - 1 + 2 * math.sin(t), 2, 1, (GREEN if (d + n) % 3 else BLUE)[r.choice((4, 5, 6))])
                a.dot(x, j - 1, GREEN[8]); a.dot(x - 1, j - 2, GREEN[7])
    elif ch == "o":
        # The green stands up or has been bent over; the bulb half shows.
        for j in rows:
            x = r.randrange(2, 5)
            while x < T - 1:
                if r.random() < .88:
                    if r.random() < .7:
                        a.oval(x, j + 2, 2, 1, GOLD[r.choice((3, 4))], EARTH[1]); a.dot(x - 1, j + 1, GOLD[6])
                    for d in r.sample((-4, -2, -1, 1, 2, 4), 3):
                        c = THATCH["old"][6] if r.random() < .3 else GREEN[r.choice((4, 5, 6, 7))]
                        a.line(x, j, x + d, j - r.randrange(2, 6), c=c)
                x += r.randrange(5, 8)
    elif ch == "t":
        # Mostly leaves: here and there a shoulder shows above the soil.
        for j in rows:
            x = r.randrange(3, 7)
            while x < T - 2:
                if r.random() < .9:
                    if r.random() < .4:
                        a.oval(x, j + 2, 2, 1, "#9a4a7c", EARTH[1]); a.dot(x - 1, j + 2, LINEN[6])
                    for d in r.sample((-5, -4, -2, 0, 2, 3, 5), 5):
                        h = r.randrange(3, 6) - abs(d) // 3
                        a.line(x, j + 1, x + d, j + 1 - h, c=GREEN[r.choice((3, 4, 5))])
                        a.oval(x + d, j - h, 1, 1, GREEN[r.choice((4, 5, 6))]); a.dot(x + d, j - h, GREEN[7])
                x += r.randrange(7, 11)
    else:
        for _ in range(5):
            x, y = r.randrange(3, 28), r.choice(rows) + 2
            a.oval(x, y, 2, 1, EARTH[5], EARTH[1]); a.dot(x - 1, y - 1, EARTH[8])
    return a


def flame(n, wide):
    """What moves in a hearth, or over the forge."""
    a = Art(64 if wide else T, T, 7 + n)
    m = 32 if wide else 16
    base = 18 if wide else 26
    for k in range(9 if wide else 4):
        x = m + a.r.gauss(0, 9 if wide else 3)
        h = a.r.randrange(4, 9) if wide else a.r.randrange(6, 12)
        for c, f in ((RED[5], 1.), (GOLD[4], .72), (GOLD[7], .42)):
            w = (4 if wide else 3) * f
            a.poly([(x - w, base), (x - w * .4, base - h * f * .6), (x + a.r.uniform(-1, 1), base - h * f), (x + w * .6, base - h * f * .5), (x + w, base)], c)
    return a


def smoke(n):
    a = Art(64, 96, 3)
    glaze = Image.new("RGBA", (64, 96))
    for k in range(6):
        t = (k + n / 8) / 6
        x = 30 + 14 * t + 4 * math.sin(t * 7 + k)
        y, w = 92 - 84 * t, 3 + 10 * t
        puff = Image.new("RGBA", (64, 96)); d = ImageDraw.Draw(puff)
        d.ellipse((x - w, y - w * .8, x + w, y + w * .8), (206, 204, 206, round(185 * (1 - t) ** 1.3 * min(1, t * 9))))
        d.ellipse((x - w * .6, y - w * .7, x + w * .5, y + w * .2), (232, 230, 226, round(130 * (1 - t) ** 1.3 * min(1, t * 9))))
        glaze.alpha_composite(puff)
    a.image = glaze
    return a


def strip(frames):
    images = [f.image if isinstance(f, Art) else f for f in frames]
    sheet = Image.new("RGBA", (sum(i.width for i in images), images[0].height))
    x = 0
    for i in images:
        sheet.paste(i, (x, 0)); x += i.width
    return sheet


def plans():
    """The houses' plans, from the same file the game reads."""
    text = (ROOT / "data/village.ron").read_text()
    for name, door, span, rows in re.findall(r"(\w+): \(door: (\d+), span: (\d+), rows: \[(.*?)\]\)", text, re.S):
        yield name.lower(), int(door), int(span), re.findall(r'"([^"]*)"', rows)


LOOKS = {"barn": ["old"], "longhouse": ["fresh"], "cottage": ["fresh", "old", "moss"], "croft": ["moss"], "forge": ["slate"], "tavern": ["fresh"]}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, door, span, rows in plans():
        w, h = len(rows[0]), len(rows)
        pair = []
        for k, look in enumerate(LOOKS[name]):
            seed = 20 + 7 * len(name) + k
            a, ridge = closed(name, w, h, door, span, look, seed)
            at = next(((i, r[i]) for r in rows for i in range(w) if r[i] in "HF"), None)
            if at:
                wide = 34 if at[1] == "F" else 20
                chimney(a, at[0] * T + (15 if at[1] == "F" else 6), ridge - 22, wide, 27)
            if name == "tavern":
                sign = prop("K").image.crop((16, 36, 48, 72))
                a.image.alpha_composite(sign, (door * T + 72, h * T - 47))
            pair += [a, opened(name, w, h, door, span, rows, seed)]
        strip(pair).save(OUT / f"{name}.png")
    sheet = strip([prop(ch, n + 1) for n, ch in enumerate(PROPS)])
    sheet.save(OUT / "props.png")
    cart().image.save(OUT / "cart.png")
    strip([fence(m) for m in range(16)]).save(OUT / "fences.png")
    beds = Image.new("RGBA", (4 * T, len(CROPS) * T))
    for j, ch in enumerate(CROPS):
        for n in range(4):
            beds.paste(crop(ch, n).image, (n * T, j * T))
    beds.save(OUT / "crops.png")
    strip([flame(n, False) for n in range(4)]).save(OUT / "hearth.png")
    strip([flame(n, True) for n in range(4)]).save(OUT / "forge_fire.png")
    strip([smoke(n) for n in range(8)]).save(OUT / "smoke.png")


if __name__ == "__main__":
    main()
