"""What stands rooted in the open country: living trees, thorn, hedge and
bare rock, for the ground of the country's hexagons (rust ground.rs).

surface/growth.png  eight looks across and a kind to a row, frames of 64 by
72 with the tile it stands on at the middle of the foot, in the order of
`Growth`: oak, pine, thorn, dead tree, hedge, birch, old pine, willow, rowan,
young pine, fallen trunk, boulder, stump, and after them crag. They stand
taller than their tile and lean over the ones behind.
surface/crag.png  rock that goes on over many tiles: sixteen rows, one for
every way it goes on (N, E, S, W are bits 0 to 3), and across them the four by
four tiles after which its beds repeat, in frames of 32 by 56 that end at the
foot of the tile.
"""

from math import cos, pi, sin
from random import Random

import numpy as np
from PIL import Image, ImageDraw

from moor import SOIL, STONE, TURF, noise, rock, tuft

W, H = 64, 72
FOOT = H - 6
KINDS = ["oak", "pine", "thorn", "dead", "hedge", "birch", "fir", "willow", "rowan", "young", "log",
         "boulder", "stump", "crag"]
INK = (20, 22, 24, 255)
LEAF = ["#1a2622", "#233228", "#2f422d", "#3e5432", "#536838", "#6d7d41", "#8d954d"]
RUST = ["#2a1f1d", "#402a20", "#5e3b24", "#7d5029", "#9c6a31", "#b98740", "#d0a757"]
NEEDLE = ["#141f24", "#1b2c2d", "#243c36", "#2f4e40", "#40634b", "#577b58", "#76966a"]
PALE = ["#2c3626", "#43512d", "#5e6d35", "#7d883f", "#9da04a", "#bcb659", "#d8cd74"]
GOLD = ["#4a3620", "#6d4d24", "#94692a", "#b98a34", "#d6a944", "#e9c65f", "#f5dd8a"]
SILVER = ["#25302d", "#36463d", "#4c5f4d", "#66795e", "#839473", "#a3ae88", "#c3c8a2"]
BARK = ["#3a3a3c", "#8f8f88", "#c9c7ba", "#ecebdd"]
SNOW = ["#7f8a97", "#aab4bd", "#cbd3d7"]
RED = ["#4a2a20", "#7a4229", "#a55c35", "#c67b48"]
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


def birch(n):
    """A white stem, often two, and a thin crown that hangs."""
    r = Random(8700 + n)
    image, d = frame(r, 13, 4)
    stems = [(r.randint(-1, 1), 16)] if n % 3 else [(-5, 20), (5, 15)]
    for lean, top in stems:
        d.line((32, FOOT, 32 + lean, top), fill=BARK[1], width=4)
        d.line((31, FOOT, 31 + lean, top), fill=BARK[3], width=2)
        for v in range(top + 4, FOOT, 5):
            u = 32 + lean * (FOOT - v) / (FOOT - top)
            d.line((u - r.randint(0, 2), v, u + r.randint(0, 1), v), fill=BARK[0])
    d.line((29, FOOT, 35, FOOT), fill=BARK[0])
    blobs = []
    for lean, top in stems:
        for k in range(8):
            v = top - 6 + k * 4 + r.randint(-1, 1)
            wide = 4 + 9 * sin(min(1, (k + 1) / 5) * pi / 2)
            blobs.append((32 + lean + r.uniform(-wide, wide), v, r.uniform(5, 7), r.uniform(4, 6)))
        blobs.append((32 + lean, top + 2, 8, 9))
    return inked(leaves(image, blobs, GOLD if n in (2, 6) else PALE, r, "#f0e59a"))


def fir(n):
    """An old pine: a red stem, bare for most of its height, and a flat crown."""
    r = Random(8800 + n)
    image, d = frame(r, 13, 4)
    lean = r.randint(-4, 4)
    d.line((32, FOOT, 32 + lean, 20), fill=RED[0], width=6)
    d.line((32, FOOT, 32 + lean, 20), fill=RED[1], width=4)
    d.line((31, FOOT - 16, 31 + lean, 20), fill=RED[3], width=2)
    d.line((31, FOOT, 31, FOOT - 14), fill=SOIL[4])
    for _ in range(3):
        v, side = r.randint(28, 46), r.choice((-1, 1))
        u = 32 + lean * (FOOT - v) / (FOOT - 20)
        d.line((u, v, u + side * r.randint(5, 9), v - r.randint(1, 4)), fill=RED[0], width=1)
    for side in (-1, 1):
        d.line((32 + lean, 27, 32 + lean + side * 12, 18), fill=RED[1], width=2)
    blobs = [(32 + lean, 12, 13, 7)]
    for k in range(7):
        blobs.append((32 + lean + (k - 3) * 5 + r.randint(-1, 1), 14 + abs(k - 3) + r.randint(-4, 3),
                      r.uniform(5, 8), r.uniform(4, 5)))  # fmt: skip
    return inked(leaves(image, blobs, NEEDLE, r))


def willow(n):
    """Low and wide, its withies hanging to the ground."""
    r = Random(8900 + n)
    image, d = frame(r, 18, 4)
    trunk(d, 46, 3, r.randint(-2, 2))
    blobs = [(32, 36, 19, 13)]
    for k in range(7):
        blobs.append((32 + (k - 3) * 6 + r.randint(-1, 1), 33 + abs(k - 3) * 2 + r.randint(-3, 1), 7, 8))
    image = leaves(image, blobs, SILVER, r, "#dfe0b0")
    d = ImageDraw.Draw(image)
    for _ in range(60):
        u = r.randint(10, 54)
        v = r.randint(34, 42) + abs(u - 32) // 6
        long = r.randint(5, 13)
        d.line((u, v, u + r.randint(-1, 1), min(FOOT, v + long)), fill=SILVER[r.randint(1, 5)])
    return inked(image)


def rowan(n):
    """A small tree with more berries than leaves."""
    r = Random(9000 + n)
    image, d = frame(r, 12, 4)
    trunk(d, 40, 1, r.randint(-2, 2))
    d.line((32, 50, 25, 40), fill=SOIL[2], width=2)
    d.line((32, 48, 40, 38), fill=SOIL[1], width=2)
    blobs = [(32 + r.randint(-8, 8), r.randint(28, 40), r.uniform(6, 8), r.uniform(5, 7)) for _ in range(7)]
    blobs.append((32, 33, 12, 9))
    image = leaves(image, blobs, RUST if n == 5 else LEAF, r)
    a = np.array(image)
    for _ in range(13):
        u, v = r.randint(20, 44), r.randint(25, 44)
        if a[v, u, 3] == 255 and a[v + 2, u + 1, 3] == 255:
            for du, dv, c in ((0, 0, "#d8452f"), (1, 0, "#b32d25"), (0, 1, "#b32d25"), (1, 1, "#7d1f20"), (0, -1, "#f07a4c")):
                a[v + dv, u + du, :3] = rgb(c)
    return inked(Image.fromarray(a))


def young(n):
    """A pine no higher than whoever walks by it."""
    r = Random(9100 + n)
    image, _ = frame(r, 9, 3)
    high = FOOT - r.randint(17, 29)
    a = np.array(image)
    tones = [rgb(c) for c in NEEDLE]
    for v in range(high, FOOT - 1):
        down = (v - high) / (FOOT - high)
        half = 1 + down * 9 * (0.72 + 0.28 * ((v - high) % 6) / 5)
        for x in range(int(32 - half), int(33 + half)):
            if abs(x - 32) > half - 1.5 and r.random() < 0.4:
                continue
            light = 5.2 - (x - 32) / half * 1.2 - ((v - high) % 6) / 6 * 2.2 + r.uniform(-0.8, 0.8)
            a[v, x] = (*tones[int(min(6, max(0, light)))], 255)
    return inked(Image.fromarray(a))


def log(n):
    """A trunk on the ground, mossed over on top."""
    r = Random(9200 + n)
    image, d = frame(r, 25, 5)
    y, slope = FOOT - 7, r.randint(-3, 3)
    left, right = 9 + r.randint(0, 5), 55 - r.randint(0, 6)
    white = n in (3, 6)
    tones = [BARK[0], BARK[1], BARK[2], BARK[3]] if white else [SOIL[0], SOIL[1], SOIL[2], SOIL[4]]
    for k in range(10):
        t = tones[3 if k < 2 else 2 if k < 5 else 1 if k < 8 else 0]
        d.line((left, y - 5 + k - slope, right, y - 5 + k + slope), fill=t)
    for _ in range(14):
        x = r.randint(left + 2, right - 9)
        v = y + r.randint(-4, 3) + slope * (2 * (x - left) / (right - left) - 1)
        d.line((x, v, x + r.randint(3, 7), v), fill=tones[r.randint(0, 1)])
    d.ellipse((left - 4, y - 5 - slope, left + 3, y + 5 - slope), fill="#c39a63", outline=SOIL[1])
    d.ellipse((left - 2, y - 2 - slope, left + 1, y + 2 - slope), outline="#8a5f35")
    for x in (left + r.randint(12, 18), right - r.randint(6, 14)):
        d.line((x, y - 4, x + r.randint(-4, 4), y - r.randint(11, 17)), fill=tones[1], width=2)
    for _ in range(26):
        x = r.randint(left + 5, right - 3)
        v = y - 5 + slope * (2 * (x - left) / (right - left) - 1)
        if (x // 7 + n) % 3:
            d.line((x, v - 1, x + 2, v + r.randint(-1, 2)), fill=TURF[r.randint(4, 8)])
    if n % 2:
        for x in (left + 9, left + 13, right - 10):
            d.ellipse((x, y + 1, x + 5, y + 3), fill="#d8b98a")
            d.line((x, y + 3, x + 5, y + 3), fill="#8a5f35")
    image = inked(image)
    d = ImageDraw.Draw(image)
    for x in (left + 4, 30, right - 3):
        tuft(d, r, x, FOOT + 1, r.randint(2, 5), 5)
    return image


def boulder(n):
    """A stone the ice left, by itself, with moss on its shoulder."""
    r = Random(9300 + n)
    image, d = frame(r, 17, 5)
    wide, high = r.randint(24, 34), r.randint(17, 30)
    rock(d, r, 32, FOOT, wide, high, r.choice([-1, 0, 0, 1]))
    if n % 3 == 0:
        rock(d, r, 32 + wide // 2, FOOT + 2, 13, 10, -1)
    if n % 3 == 1:
        rock(d, r, 31 - wide // 2, FOOT + 3, 10, 7, 0)
    image = inked(image)
    d = ImageDraw.Draw(image)
    for _ in range(5):
        tuft(d, r, 32 + r.randint(-wide // 2, wide // 2), FOOT + r.randint(0, 3), r.randint(2, 6), 5)
    return image


def stump(n):
    r = Random(9400 + n)
    image, d = frame(r, 12, 4)
    top = FOOT - r.randint(8, 14)
    d.polygon([(22, FOOT + 1), (25, top), (39, top), (43, FOOT + 1), (36, FOOT - 1), (31, FOOT + 2), (27, FOOT - 1)],
              fill=SOIL[2])  # fmt: skip
    for x in (27, 30, 35, 38):
        d.line((x, top + 3, x - 1, FOOT - 1), fill=SOIL[0 if x > 32 else 4])
    if n % 3 == 2:
        # It was snapped off, not felled.
        d.polygon([(25, top), (27, top - 9), (30, top - 3), (33, top - 12), (36, top - 2), (39, top - 6), (39, top)],
                  fill="#b98a52")  # fmt: skip
        d.line((33, top - 11, 33, top), fill="#8a5f35")
    else:
        d.ellipse((24, top - 4, 40, top + 4), fill="#b98a52" if n % 2 else "#8e7a5a")
        d.ellipse((28, top - 2, 36, top + 2), outline="#8a5f35" if n % 2 else "#6a5a42")
    for _ in range(8):
        x, v = r.randint(23, 40), r.randint(top - 1, FOOT)
        d.line((x, v, x + 2, v), fill=TURF[r.randint(3, 8)])
    return inked(image)


def crags():
    """The top of the rock lies most of a tile above the ground: what it
    drops to in the south is a face, and on the other sides a lit lip.
    Three sets side by side: the rock that stands on the ground, the paler
    rock on top of that, and the highest, where snow lies all year."""
    sets = [crag_set(k) for k in range(3)]
    sheet = Image.new("RGBA", (sets[0].width * 3, sets[0].height))
    for k, part in enumerate(sets):
        sheet.paste(part, (k * part.width, 0))
    return sheet


def bend(x, open_west, open_east, reach=22, off=17):
    """How far a corner of the rock is taken off in a column of a tile."""
    t = min(x if open_west else 99, 31 - x if open_east else 99)
    return 0 if t >= reach else round(off * (1 - t / reach) ** 1.8)


def crag_set(height):
    tall, side = 56, 128
    r = Random(8650)
    slow, fast = noise(r, (side, side), 26), noise(r, (side, side), 7)
    tones = [rgb(c) for c in STONE]
    grass = [rgb(c) for c in TURF]
    top = np.zeros((side, side, 3), np.uint8)
    for y in range(side):
        for x in range(side):
            # Beds of stone, tilted, with cracks where one goes under the next.
            h = slow(x, y) * 1.5 + fast(x, y) * 0.7
            bed = (h * 2.2) % 1
            k = 4.6 + height * 0.8 + h * 0.9 - (1.9 if bed < 0.12 else 0) + (0.9 if bed > 0.86 else 0) + r.uniform(-0.6, 0.6)
            top[y, x] = tones[int(min(9, max(2, k)))]
            if height < 2 and slow(x, y) - fast(x, y) * 0.5 > 0.42 and r.random() < 0.7:
                top[y, x] = grass[r.randint(3, 6)]
            # Snow in the hollows, and blown off what stands up.
            if height == 2 and slow(x, y) * 1.2 + fast(x, y) * 0.8 < 0.1 + r.uniform(-0.06, 0.06):
                top[y, x] = rgb(SNOW[2 if fast(x, y) < 0.1 else 1])
                if slow(x, y - 1) * 1.2 + fast(x, y - 1) * 0.8 >= 0.1:
                    top[y, x] = rgb(SNOW[0])
    sheet = Image.new("RGBA", (32 * 16, tall * 16))
    for mask in range(16):
        n, e, s_, w = (bool(mask >> k & 1) for k in range(4))
        for look in range(16):
            r = Random(8660 + mask * 16 + look)
            a = np.zeros((tall, 32, 4), np.uint8)
            u, v = look % 4 * 32, look // 4 * 32
            a[4:36, :, :3] = np.roll(top, (-v, -u), (0, 1))[:32, :32]
            a[4:36, :, 3] = 255
            image = Image.fromarray(a)
            d = ImageDraw.Draw(image)
            if not s_:
                # The face: broken ribs of rock, darker the lower they go.
                lips, foots, deep = [], [], []
                lip, foot, shade = 32.0, tall - 3, r.uniform(-0.6, 0.8)
                for x in range(33):
                    if r.random() < 0.16:
                        shade = r.uniform(-1, 1)
                    lip = min(36, max(28, lip + r.choice([-1, 0, 0, 0, 1]) + (r.choice([-3, 3]) if r.random() < 0.1 else 0)))
                    foot = min(tall - 2, max(tall - 7, foot + r.choice([-1, 0, 0, 1])))
                    up = bend(min(x, 31), not w, not e)
                    lips.append(int(lip) - up)
                    foots.append(int(foot) - up)
                    deep.append(shade)
                for x in range(32):
                    turn = deep[x + 1] - deep[x]
                    for y in range(lips[x], foots[x] + 1):
                        down = (y - lips[x]) / (foots[x] - lips[x] + 1)
                        k = 4.4 + height * 0.5 + deep[x] - down * 2 + fast((x * 3 + look * 32) % side, (y * 2) % side) + r.uniform(-0.5, 0.5)
                        if turn and 0.12 < down:
                            k = 1 if turn < 0 else k + 1.4
                        if y == lips[x]:
                            k = 7.6
                        d.point((x, y), fill=STONE[int(min(8, max(1, k)))])
                        if height == 2 and y - lips[x] < 2 + deep[x]:
                            d.point((x, y), fill=SNOW[1])
                    if lips[x] < 28:
                        # The corner of the top that the face has cut off.
                        d.line((x, foots[x] + 1, x, tall), fill=(0, 0, 0, 0))
                for x in range(1, 30):
                    if r.random() < 0.14:
                        y = r.randint(lips[x] + 3, foots[x] - 2)
                        d.line((x, y, x + r.randint(2, 4), y), fill=STONE[7])
                        d.line((x, y + 1, x + 3, y + 1), fill=STONE[1])
                        if r.random() < 0.4:
                            d.line((x, y - 1, x + 2, y - 1), fill=TURF[r.randint(4, 7)])
                for _ in range(3):
                    x = r.randint(3, 28)
                    rock(d, r, x, tall - 1 - bend(x, not w, not e), r.randint(5, 11), r.randint(3, 7), r.choice([-1, 0]))
            a = np.array(image)
            # Worn edges where it ends.
            wear, across = [2], [2]
            for _ in range(tall):
                wear.append(min(4, max(0, wear[-1] + r.choice([-1, 0, 0, 1]))))
                across.append(min(6, max(0, across[-1] + r.choice([-1, 0, 0, 1]))))
            low = tall if not s_ else 36
            for y in range(4, low):
                if not w:
                    a[y, : wear[y]] = 0
                    a[y, wear[y], :3] = tones[7] if y < 36 else tones[4]
                if not e:
                    a[y, 32 - wear[-1 - y] :] = 0
                    a[y, 31 - wear[-1 - y], :3] = tones[1]
            if not n:
                for x in range(32):
                    cut = 4 + across[x] + bend(x, not w, not e)
                    a[:cut, x] = 0
                    if a[cut, x, 3]:
                        a[cut, x, :3] = tones[8]
                        a[cut + 1, x, :3] = tones[6]
            # Ink against the grass, never against more rock.
            solid = a[..., 3] > 0
            ink = np.zeros_like(solid)
            ink[1:] |= solid[:-1] & ~solid[1:]
            ink[:-1] |= solid[1:] & ~solid[:-1]
            ink[:, 1:] |= solid[:, :-1] & ~solid[:, 1:]
            ink[:, :-1] |= solid[:, 1:] & ~solid[:, :-1]
            if n:
                ink[:5] = False
            if s_:
                ink[36:] = False
            a[ink] = INK
            sheet.paste(Image.fromarray(a), (look * 32, mask * tall))
    return sheet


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
    for row, draw in enumerate((oak, pine, thorn, dead, hedge, birch, fir, willow, rowan, young, log, boulder, stump, crag)):
        for n in range(8):
            sheet.paste(draw(n), (n * W, row * H))
    return sheet


def build():
    return {"surface/growth.png": growth(), "surface/crag.png": crags()}


if __name__ == "__main__":
    growth().save("/tmp/growth.png")
