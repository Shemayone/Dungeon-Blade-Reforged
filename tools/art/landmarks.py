"""The Counting Stones and the Toll Tower on the ground of the open country
(rust landmarks.rs).

surface/circle.png  fourteen frames of 64 by 96 in a row, the tile it stands
on at the middle of the foot: the twelve stones from the north round by the
east, the one in the middle, and the soft earth before the one that is none.
surface/tower.png  the tower of data/landmarks.ron, a frame of the same size
for every tile of its plan, row by row, with the floor in a second block
under it and four frames of the fire on its hearth in a last row. Each wall
is painted knowing its neighbours, so that the tiles join.
"""

import re
from math import pi, sin
from pathlib import Path
from random import Random

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter

from moor import SOIL, STONE, TURF, tuft

ROOT = Path(__file__).resolve().parents[2]
W, H = 64, 96
TILE = 32
LEFT, TOP = (W - TILE) // 2, H - TILE
# How far a wall stands up from its tile, in pixels, by the digit of the plan.
HIGH = [0, 9, 20, 33, 47, 62]
INK = (20, 22, 24, 255)


def rgb(colour):
    return tuple(bytes.fromhex(colour[1:]))


GREY = np.array([rgb(c) for c in STONE], "f4")
# The tower is of a colder, later stone than the ring.
ASHLAR = GREY * np.array([0.93, 0.98, 1.08]) + np.array([0, 2, 6])


def tones(light, ramp):
    """Light from 0 to 1 as one of the steps of a ramp."""
    k = np.clip((light * len(ramp)).astype(int), 0, len(ramp) - 1)
    return np.clip(ramp[k], 0, 255)


def inked(image):
    """One dark pixel round everything solid, inside the frame."""
    a = np.array(image)
    solid = a[..., 3] > 200
    grown = np.zeros_like(solid)
    grown[1:] |= solid[:-1]
    grown[:-1] |= solid[1:]
    grown[:, 1:] |= solid[:, :-1]
    grown[:, :-1] |= solid[:, 1:]
    a[grown & ~solid] = INK
    return Image.fromarray(a)


# ---- the ring


def stone(n, high, wide, lean):
    """A tall slab, set on end and weathered, lit from the upper left."""
    r = Random(9100 + n)
    rng = np.random.default_rng(9100 + n)
    y, x = np.mgrid[0:H, 0:W].astype("f4")
    foot = H - 8
    up = (foot - y) / high
    middle = 32 + lean * up
    # Broad at the foot, with a shoulder on one side.
    side = 1 if n % 2 else -1
    wave = np.interp(np.arange(H), range(0, H + 8, 8), rng.uniform(-1.6, 1.6, H // 8 + 1))[:, None]
    half = wide / 2 * (1.06 - 0.26 * up**2) + wave
    top = high * (1 - 0.13 * np.clip((x - middle) * side / wide + 0.5, 0, 1) ** 1.5)
    top = top + np.repeat(rng.uniform(-1, 1, W // 4), 4)[None, :]
    on = (abs(x - middle) < half) & (foot - y < top) & (y <= foot + 2 - abs(x - middle) * 0.18)
    u = (x - middle) / np.maximum(half, 1)
    grit = gaussian_filter(rng.normal(0, 1, (H, W)), (2.6, 0.8))
    grit /= grit.std()
    light = 0.60 - u * 0.17 + up * 0.10 + grit * 0.045
    light = np.where(u > 0.45, light - 0.20, light)  # the narrow side, in shade
    light = np.where(top - (foot - y) < 3, light + 0.16, light)
    light = np.where(foot - y < 5, light - 0.14, light)
    a = np.zeros((H, W, 4), "u1")
    a[on, :3] = tones(light, GREY)[on]
    a[on, 3] = 255
    # Lichen on the side that never dries.
    patch = gaussian_filter(rng.normal(0, 1, (H, W)), 2.2)
    moss = on & (patch / patch.std() + up * 0.5 - u * 0.5 > 1.25)
    a[moss, :3] = tones(light - 0.02, np.array([rgb(c) for c in TURF[1:11]], "f4"))[moss]
    image = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(image)
    d.ellipse((32 - wide * 0.6, foot - 5, 34 + wide * 0.95, foot + 5), fill=(13, 17, 22, 120))
    body = Image.fromarray(a)
    b = ImageDraw.Draw(body)
    for _ in range(3):  # cracks
        u0, v0 = 32 + r.randint(-wide // 4, wide // 4), foot - r.randint(8, high - 10)
        path = [(u0, v0)]
        for _ in range(r.randint(2, 4)):
            u0, v0 = u0 + r.randint(-2, 2), v0 + r.randint(3, 5)
            path.append((u0, v0))
        b.line(path, fill=STONE[2])
        b.line([(p + 1, q) for p, q in path], fill=STONE[6])
    b.bitmap((0, 0), Image.fromarray((~on * 255).astype("u1")), fill=(0, 0, 0, 0))
    image.alpha_composite(inked(body))
    d = ImageDraw.Draw(image)
    for k in range(7):
        tuft(d, r, 32 - wide // 2 - 2 + k * (wide + 5) // 6, foot + 3, r.randint(4, 7), r.randint(4, 7))
    return image


def king():
    """The one in the middle, with a hollow worn in its top."""
    image = stone(40, 80, 25, 0)
    d = ImageDraw.Draw(image)
    foot = H - 8
    # Rings and cups down the face of it.
    for x, y, size in ((29, foot - 56, 5), (33, foot - 42, 4), (28, foot - 30, 3)):
        d.ellipse((x - size, y - size, x + size, y + size), outline=STONE[2])
        d.arc((x - size + 1, y - size + 1, x + size + 1, y + size + 1), 20, 160, fill=STONE[8])
        d.ellipse((x - 1, y - 1, x + 1, y + 1), fill=STONE[2])
    return image


def soft_earth():
    rng = np.random.default_rng(9)
    y, x = np.mgrid[0:H, 0:W]
    ragged = gaussian_filter(rng.normal(0, 1, (H, W)), 1.6)
    ragged /= ragged.std()
    d = ((x - 32) / 13) ** 2 + ((y - (H - 15)) / 9) ** 2 + ragged * 0.12
    a = np.zeros((H, W, 4), "u1")
    light = 0.44 + rng.normal(0, 0.09, (H, W)) - (y - (H - 15)) * 0.012
    a[..., :3] = tones(light, np.array([rgb(c) for c in SOIL], "f4"))
    a[..., 3] = np.where(d < 0.72, 255, np.where(d < 1, 150, 0))
    image = Image.fromarray(a)
    # The dent, the size of a silver.
    ImageDraw.Draw(image).ellipse((29, H - 18, 35, H - 14), fill=SOIL[0], outline=SOIL[1])
    return image


def circle():
    sheet = Image.new("RGBA", (W * 14, H))
    r = Random(77)
    for n in range(12):
        drawn = stone(n, r.randint(52, 68), r.randint(17, 23), r.randint(-4, 4))
        sheet.paste(drawn, (n * W, 0))
    sheet.paste(king(), (12 * W, 0))
    sheet.paste(soft_earth(), (13 * W, 0))
    return sheet


# ---- the tower


def plan():
    source = re.sub(r"//.*", "", (ROOT / "data/landmarks.ron").read_text())
    rows = re.search(r"\btower: \[(.*?)\]", source, re.S)[1]
    return re.findall(r'"([^"]+)"', rows)


def height(rows, x, y):
    if 0 <= y < len(rows) and 0 <= x < len(rows[0]) and rows[y][x].isdigit():
        return HIGH[int(rows[y][x])]
    return 0


def masonry(x, y, course=8, block=15):
    """How light a wall is at a pixel of it, by the course and the block."""
    row = y // course
    shift = (row % 2) * block // 2 + (row * 5) % 4
    column = (x + shift) // block
    seam = (y % course == 0) | ((x + shift) % block == 0)
    lit = (y % course == 1) | ((x + shift) % block == 1)
    tone = ((row * 7 + column * 13) * 37 % 11 - 5) / 5 * 0.05
    return tone - 0.24 * seam + 0.08 * lit


def wall(rows, x, y, ragged):
    """One tile of wall: the broken top of it, and the face to the south."""
    high = height(rows, x, y)
    a = np.zeros((H, W, 4), "u1")
    rng = np.random.default_rng(x * 31 + y * 7 + 5)
    py, px = np.mgrid[0:H, 0:TILE]
    across = x * TILE + px
    # The break in the top runs on from tile to tile.
    west, east = height(rows, x - 1, y), height(rows, x + 1, y)
    lip = high + ragged[across]
    t = px / TILE
    if west and west != high:
        lip = lip + (west - high) * 0.5 * np.clip(1 - t * 2, 0, 1)
    if east and east != high:
        lip = lip + (east - high) * 0.5 * np.clip(t * 2 - 1, 0, 1)
    lip = np.round(np.maximum(lip, 4) / 4) * 4
    face = (H - 1 - py < lip) & (py < H)
    cap = ~face & (H - 1 - py < lip + TILE)
    below = height(rows, x, y + 1)
    if below:
        # The next tile of wall covers the face up to its own height.
        cap &= H - 1 - py < lip + TILE
    grit = rng.normal(0, 0.035, (H, TILE))
    rise = H - 1 - py
    light = 0.47 + masonry(across, 400 - rise) + grit + rise / 62 * 0.06
    light = np.where(rise < 5, light - 0.12, light)
    light = np.where(lip - rise < 2, light + 0.12, light)
    # Damp has run down it.
    streak = np.repeat(rng.uniform(0, 1, TILE // 4), 4)[None, :] > 0.74
    light = light - 0.07 * (streak & (rise > lip * 0.35))
    top = 0.70 + masonry(across, y * TILE + py - TOP + 200, 11, 13) * 0.8 + grit
    picture = np.where(face[..., None], tones(light, ASHLAR), tones(top, ASHLAR))
    on = face | cap
    a[:, LEFT : LEFT + TILE][on, :3] = picture[on]
    a[:, LEFT : LEFT + TILE][on, 3] = 255
    # Moss on the top of what is low, and grass in the joints.
    moss = gaussian_filter(rng.normal(0, 1, (H, TILE)), 2)
    moss = cap & (moss / moss.std() > (0.7 if high < 30 else 1.5))
    green = np.array([rgb(c) for c in TURF[2:9]], "f4")
    a[:, LEFT : LEFT + TILE][moss, :3] = tones(0.5 + rng.normal(0, 0.12, (H, TILE)), green)[moss]
    # An outline only where the wall ends.
    solid = a[..., 3] > 0
    edge = np.zeros_like(solid)
    edge[1:] |= solid[1:] & ~solid[:-1]
    edge[-1] |= solid[-1]
    if below:
        edge[-1] = False
    if height(rows, x, y - 1):
        # What is behind runs on under it.
        edge[:] = False
        behind = height(rows, x, y - 1)
        if behind < high:
            edge[1:] |= solid[1:] & ~solid[:-1]
    left, right = LEFT, LEFT + TILE - 1
    own = H - 1 - np.arange(H)
    if west < high:
        edge[:, left] |= solid[:, left] & (own >= (west + (TILE if west else 0)) * bool(west))
    if east < high:
        edge[:, right] |= solid[:, right] & (own >= (east + (TILE if east else 0)) * bool(east))
    a[edge] = INK
    # The lip between face and top.
    for k in range(TILE):
        v = H - 1 - int(lip[0, k] if lip.ndim == 2 else lip[k])
        if 0 <= v < H and a[v, LEFT + k, 3]:
            a[v, LEFT + k, :3] = rgb(STONE[2])
    return Image.fromarray(a)


def stair(rows, x, y):
    """Steps up to the west, along the wall behind."""
    first = x
    while rows[y][first - 1] == "S":
        first -= 1
    count = 1
    while rows[y][first + count] == "S":
        count += 1
    image = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(image)
    steps = count * 4
    for k in range(4):
        n = (x - first) * 4 + k  # 0 at the top
        high = 6 + (steps - 1 - n) * 5
        l = LEFT + k * 8
        f = H - 1 - high
        d.rectangle((l, f, l + 7, H - 2), fill=tuple(int(v) for v in ASHLAR[4 - (k % 2)]))
        d.rectangle((l, f - 20, l + 7, f), fill=tuple(int(v) for v in ASHLAR[7]))
        d.line((l, f - 20, l + 7, f - 20), fill=tuple(int(v) for v in ASHLAR[8]))
        d.line((l, f, l + 7, f), fill=STONE[2])
        d.line((l + 7, f - 20, l + 7, H - 2), fill=STONE[2])
        for v in range(f + 7, H - 2, 8):
            d.line((l, v, l + 6, v), fill=tuple(int(c) for c in ASHLAR[2]))
        # Worn in the middle, where everybody trod.
        d.line((l + 1, f - 10, l + 6, f - 10), fill=tuple(int(c) for c in ASHLAR[6]))
    d.line((LEFT, H - 1, LEFT + TILE - 1, H - 1), fill=INK)
    return image


def low(n):
    """What fell, grown over."""
    r = Random(9300 + n)
    image = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(image)
    d.ellipse((14, H - 17, 52, H - 3), fill=(13, 17, 22, 110))
    body = Image.new("RGBA", (W, H))
    b = ImageDraw.Draw(body)
    ramp = [tuple(int(v) for v in c) for c in ASHLAR]
    blocks = [(r.randint(17, 41), H - r.randint(17, 23)) for _ in range(4)]
    blocks += [(r.randint(16, 40), H - r.randint(5, 13)) for _ in range(5)]
    for x, y in sorted(blocks, key=lambda p: p[1]):
        w, h, t = r.randint(8, 13), r.randint(5, 8), r.randint(3, 5)
        s = r.randint(-2, 2)
        b.polygon([(x, y - h), (x + s, y - h - t), (x + w + s, y - h - t), (x + w, y - h)], fill=ramp[7], outline=INK)
        b.rectangle((x, y - h, x + w, y), fill=ramp[r.choice((4, 5))], outline=INK)
        b.line((x + 1, y - h + 1, x + w - 1, y - h + 1), fill=ramp[6])
        if r.random() < 0.5:
            b.line((x + s + 2, y - h - t + 1, x + w - 3, y - h - t + 1), fill=TURF[r.randint(4, 7)], width=2)
    image.alpha_composite(inked(body))
    d = ImageDraw.Draw(image)
    for _ in range(6):
        tuft(d, r, r.randint(15, 49), H - r.randint(3, 6), r.randint(4, 7), r.randint(3, 6))
    return image


def hearth():
    """A ring of black stones round a heap of ash, on a flat slab."""
    r = Random(9400)
    image = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(image)
    ramp = [tuple(int(v) for v in c) for c in ASHLAR]
    d.polygon([(17, H - 5), (20, H - 27), (45, H - 28), (48, H - 6)], fill=ramp[6], outline=INK)
    d.line((21, H - 26, 44, H - 27), fill=ramp[8])
    d.ellipse((21, H - 24, 43, H - 8), fill=(34, 31, 31))
    for _ in range(90):
        x, y = r.gauss(32, 4.5), r.gauss(H - 16, 2.6)
        d.point((x, y), fill=r.choice(((92, 89, 86), (120, 116, 110), (66, 62, 60), (146, 141, 132))))
    for a in ((25, H - 13, 38, H - 18), (28, H - 19, 39, H - 13)):
        d.line(a, fill=(28, 22, 20), width=3)
        d.line((a[0], a[1] - 1, a[2], a[3] - 1), fill=(74, 58, 48))
    for k in range(11):
        t = k / 11 * 2 * pi
        x, y = 32 + sin(t + pi / 2) * 12, H - 16 + sin(t) * 8
        s = r.choice((3, 4))
        d.ellipse((x - s, y - s, x + s, y + s - 1), fill=ramp[2], outline=INK)
        d.line((x - s + 2, y - s + 1, x + s - 2, y - s + 1), fill=ramp[4])
    return image


def fire(n):
    r = Random(9500 + n)
    a = np.zeros((H, W, 4), "u1")
    y, x = np.mgrid[0:H, 0:W].astype("f4")
    foot = H - 13
    for colour, wide, high in (((176, 52, 22), 8.5, 25), ((230, 112, 30), 6.4, 19), ((250, 196, 84), 4.0, 12),
                               ((255, 240, 190), 2.0, 6)):  # fmt: skip
        up = (foot - y) / (high + sin(n * pi / 2 + wide) * 3)
        sway = np.sin(up * 3.2 + n * pi / 2) * 2.6 * up
        half = wide * np.sqrt(np.clip(1 - up, 0, 1)) * (0.72 + 0.28 * np.cos(up * 9 + n * pi / 2 + wide))
        on = (up >= 0) & (up < 1) & (abs(x - 32 - sway) < half)
        a[on] = (*colour, 255)
    for _ in range(4):
        u, v = 32 + r.randint(-7, 7), foot - r.randint(20, 34)
        a[v, u] = (250, 170, 70, 255)
    return Image.fromarray(a)


def floor(rows, x, y):
    """Flags with grass coming up between them, fewer toward the open side."""
    r = Random(x * 91 + y * 17)
    image = Image.new("RGBA", (W, H))
    d = ImageDraw.Draw(image)
    ramp = [tuple(int(v) for v in c) for c in ASHLAR]
    gone = max(0, y - 4) * 0.24 + (0.12 if x in (0, len(rows[0]) - 1) else 0)
    for by in range(2):
        for bx in range(2):
            if r.random() < gone:
                continue
            l, t = LEFT + bx * 16, TOP + by * 16
            shade = r.choice((4, 5, 5, 5, 6))
            d.rectangle((l + 1, t + 1, l + 14, t + 14), fill=ramp[shade])
            d.line((l + 1, t + 1, l + 14, t + 1), fill=ramp[shade + 1])
            d.line((l + 1, t + 1, l + 1, t + 14), fill=ramp[shade + 1])
            d.line((l + 1, t + 15, l + 15, t + 15), fill=ramp[2])
            d.line((l + 15, t + 1, l + 15, t + 15), fill=ramp[2])
            for _ in range(9):
                d.point((l + r.randint(2, 13), t + r.randint(2, 13)), fill=ramp[shade + r.choice((-1, 1))])
            if r.random() < 0.3:
                u = l + r.randint(4, 11)
                d.line((u, t + 1, u + r.randint(-3, 3), t + 8, u + r.randint(-3, 3), t + 14), fill=ramp[2])
    for _ in range(int(3 + gone * 8)):
        u, v = LEFT + r.randint(2, 29), TOP + r.randint(6, 31)
        d.line((u, v, u + r.randint(-1, 1), v - r.randint(2, 4)), fill=TURF[r.randint(4, 8)])
    a = np.array(image)
    a[..., :3] = (a[..., :3] * 0.82).astype("u1")  # it lies in the shade of the walls
    return Image.fromarray(a)


def tower():
    rows = plan()
    wide, high = len(rows[0]), len(rows)
    sheet = Image.new("RGBA", (W * wide, H * (high * 2 + 1)))
    rng = np.random.default_rng(12)
    ragged = np.repeat(rng.integers(-1, 2, wide * 4), 8) * 4
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c.isdigit():
                piece = wall(rows, x, y, ragged)
            elif c == "S":
                piece = stair(rows, x, y)
            elif c == "r":
                piece = low(y * wide + x)
            elif c == "h":
                piece = hearth()
            else:
                piece = Image.new("RGBA", (W, H))
            sheet.paste(piece, (x * W, y * H))
            sheet.paste(floor(rows, x, y), (x * W, (high + y) * H))
    for n in range(4):
        sheet.paste(fire(n), (n * W, high * 2 * H))
    return sheet


def build():
    return {"surface/circle.png": circle(), "surface/tower.png": tower()}


def preview(path):
    """Both as they stand in the game, on plain grass."""
    ground = Image.open(ROOT / "godot/art/surface/moor.png").convert("RGBA")
    page = Image.new("RGBA", (32 * 34, 32 * 20), (64, 74, 52, 255))
    for v in range(0, page.height, ground.height):
        for u in range(0, page.width, ground.width):
            page.paste(ground, (u, v))
    ring, keep = circle(), tower()

    def put(sheet, frame, x, y):
        l, t = frame[0] * W, frame[1] * H
        page.alpha_composite(sheet.crop((l, t, l + W, t + H)), (x * 32 - 16, y * 32 + 32 - H))

    spots = [(0, -7), (4, -6), (6, -4), (7, 0), (6, 4), (4, 6), (0, 7), (-4, 6), (-6, 4), (-7, 0), (-6, -4), (-4, -6)]
    put(ring, (13, 0), 9 + 5, 11 + 3)
    for y, x, n in sorted([(y, x, n) for n, (x, y) in enumerate(spots)] + [(0, 0, 12)]):
        put(ring, (n, 0), 9 + x, 11 + y)
    rows = plan()
    for block in (len(rows), 0):
        for y in range(len(rows)):
            for x in range(len(rows[0])):
                put(keep, (x, block + y), 21 + x, 7 + y)
                if block == 0 and rows[y][x] == "h":
                    put(keep, (1, len(rows) * 2), 21 + x, 7 + y)
    page.save(path)


if __name__ == "__main__":
    preview("/tmp/landmarks.png")
