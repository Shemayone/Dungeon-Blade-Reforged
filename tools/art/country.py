"""The country round the camp as a drawn map: the land, and the marks that
stand on it.

    ONLY=country python3 tools/art/build.py --extra

It reads the hexagons, the road and the places from data/country.ron, so
that the picture is of the country the rules walk through. Woods, ranges,
hills and reeds are small drawings seen from the side, set thickly over
all of their hexagons; nothing of the grid is in the picture. Needs scipy.

The same drawing is the ground that is walked on, hexagon by hexagon
(rust/dungeon_core/src/ground.rs), so building it also writes

data/country_ground.png  what lies under every other pixel of land.png:
           the place of its letter in LETTERS, 16 more where a copse
           stands, 32 more where a pool of the marsh lies.
data/country_ways.ron    the rivers and the road as lines, in tiles.

land.png   1896x1037: hexagon (q, r) has its middle at x = 48 + 72q,
           y = 42 + 83r, and 41 lower in the odd columns.
marks.png  six by four frames of 96x90, the hexagon's middle at (48, 48):
           the camp, the fields of the region in their order, one of each
           kind of field for the lands beyond (cairns, barrows, maze,
           deep), the town the camp may become, a lone cairn, two and
           three, the village on the road, and the camp with its palisade.
tombs.png  six by two frames like them: the nine lone tombs, in the order
           of `Tomb` in rust/dungeon_core/src/wayside.rs, then three blanks.
landmarks.png  two frames like them: the stone circle and the tower, in the
           order of `Landmark` in rust/dungeon_core/src/landmarks.rs.
houses.png  six by two frames like them: the kept houses, in the order of
           `Delve` in rust/dungeon_core/src/delves.rs.
"""

from __future__ import annotations

import math
import random
import re
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt, gaussian_filter, zoom

DATA = Path(__file__).resolve().parents[2] / "data" / "country.ron"
STEP_X, STEP_Y, LOWER = 72, 83, 41
LEFT, TOP = 48, 42
FRAME = (96, 90)
INK = (24, 22, 18)


def read_country():
    """The rows, the road, the camp and the fields of data/country.ron."""
    source = re.sub(r"//.*", "", DATA.read_text())

    def part(name):
        return re.search(rf"\b{name}: (\[.*?\]|\(.*?\)),\n", source, re.S)[1]

    def places(name):
        return [(int(q), int(r)) for q, r in re.findall(r"\((\d+), (\d+)\)", part(name))]

    rows = re.findall(r'"(\w[^"]*|\.[^"]*)"', part("rows"))
    return rows, places("road"), places("camp")[0], places("fields")


def middle(q, r, dx=0, dy=0):
    return (LEFT + q * STEP_X + dx, TOP + r * STEP_Y + (LOWER if q % 2 else 0) + dy)


# ---- shared drawing


def tones(value, ramp):
    n = len(ramp)
    return np.array(ramp)[np.clip((np.clip(value, 0, 0.99) * n).astype(int), 0, n - 1)]


def outlined(colour, mask, ink=INK):
    """A picture of the mask with one dark pixel round it."""
    h, w = mask.shape
    out = np.zeros((h + 2, w + 2, 4), "u1")
    m = np.pad(mask, 1)
    out[1:-1, 1:-1, :3] = colour
    out[..., 3] = m * 255
    edge = ~m & (np.roll(m, 1, 0) | np.roll(m, -1, 0) | np.roll(m, 1, 1) | np.roll(m, -1, 1))
    out[edge] = (*ink, 255)
    return Image.fromarray(out)


def melt(image, rng, over):
    """Thins the foot of a picture out, so that ranges run together."""
    a = np.array(image)
    h = a.shape[0]
    keep = np.clip((h - np.arange(h)) / over, 0, 1)[:, None]
    a[..., 3] = (a[..., 3] * (rng.random(a.shape[:2]) < keep)).astype("u1")
    return Image.fromarray(a)


def noise(cell, seed, w, h):
    grid = np.random.default_rng(seed).random((h // cell + 3, w // cell + 3)).astype("f4")
    return zoom(grid, cell, order=3)[:h, :w]


def tinted(image, share):
    """The same drawing a little darker (0) or lighter and yellower (1)."""
    a = np.array(image).astype("f4")
    f = 0.74 + min(1.0, max(0.0, share)) * 0.56
    a[..., :3] *= np.array((f * (0.96 + share * 0.1), f, f * (1.04 - share * 0.12)), "f4")
    return Image.fromarray(np.clip(a, 0, 255).astype("u1"))


def spline(points, step=2.0):
    points = [points[0], *points, points[-1]]
    out = []
    for i in range(1, len(points) - 2):
        a, b, e, f = (np.array(p, float) for p in points[i - 1 : i + 3])
        k = max(2, int(np.hypot(*(e - b)) / step))
        for t in np.arange(k) / k:
            out.append(
                0.5
                * (
                    2 * b
                    + (e - a) * t
                    + (2 * a - 5 * b + 4 * e - f) * t * t
                    + (3 * b - a - 3 * e + f) * t**3
                )
            )
    out.append(np.array(points[-1], float))
    return np.array(out)


def wander(points, seed, sway=5):
    """A line through the points that never runs quite straight."""
    line = spline(points)
    g = np.random.default_rng(seed)
    n = len(line)
    k = np.arange(n)
    off = sum(
        np.sin(k * 2 * math.pi / length + g.random() * 6) * a
        for length, a in ((26, 0.45), (43, 0.7), (71, 0.8))
    )
    off = off * sway * np.minimum(1, np.minimum(k, n - 1 - k) / 14)
    along = np.gradient(line, axis=0)
    along /= np.maximum(1e-6, np.hypot(along[:, 0], along[:, 1]))[:, None]
    return line + np.stack([-along[:, 1], along[:, 0]], -1) * off[:, None]


# ---- what grows and stands on the land

GREEN = [(25, 36, 20), (38, 54, 26), (55, 74, 33), (77, 97, 42), (104, 121, 54)]
OAK = [(29, 35, 18), (46, 54, 24), (66, 75, 31), (91, 98, 40), (120, 122, 54)]
AUTUMN = [(54, 26, 14), (92, 44, 20), (134, 68, 28), (170, 96, 40), (198, 132, 62)]
PINE = [(17, 30, 27), (25, 43, 36), (36, 59, 47), (50, 78, 58), (70, 99, 70)]
ROCK = [(39, 38, 40), (55, 54, 56), (77, 75, 75), (104, 101, 97), (134, 130, 122), (163, 158, 147)]
SNOW = [(120, 134, 142), (160, 173, 177), (205, 212, 209), (232, 234, 226)]
HILL = [(52, 48, 30), (70, 65, 38), (91, 85, 49), (113, 105, 62), (135, 125, 76)]


def oak(ramp, seed):
    g = random.Random(seed)
    w, h = 17, 19
    y, x = np.mgrid[0:h, 0:w]
    mask = np.zeros((h, w), bool)
    light = np.zeros((h, w))
    crowns = [(8, 8, 6)] + [
        (8 + g.uniform(-4.5, 4.5), 7 + g.uniform(-3.5, 3.5), g.uniform(3, 4.4)) for _ in range(5)
    ]
    for bx, by, r in sorted(crowns, key=lambda b: -b[2] + b[1] * 0.2):
        on = np.hypot(x - bx, y - by) < r
        mask |= on
        light = np.where(on, 0.5 - ((x - bx) * 0.32 + (y - by) * 0.5) / r * 0.62, light)
    light = light + np.random.default_rng(seed).normal(0, 0.09, (h, w))
    colour = tones(light, ramp)
    trunk = np.zeros_like(mask)
    trunk[13:18, 7:10] = True
    trunk &= ~mask
    colour[trunk] = (58, 40, 26)
    return outlined(colour, mask | trunk)


def pine(seed):
    g = random.Random(seed)
    w, h = 13, 22
    y, x = np.mgrid[0:h, 0:w]
    mask = np.zeros((h, w), bool)
    light = np.zeros((h, w))
    for i in range(19):
        tier = (i % 6) / 6
        half = 0.6 + i * 0.24 + tier * 1.7
        on = (y == i) & (abs(x - 6 + g.uniform(-0.4, 0.4)) <= half)
        mask |= on
        light = np.where(on, 0.62 - (x - 6) / 7 * 0.45 - tier * 0.28, light)
    light = light + np.random.default_rng(seed).normal(0, 0.07, (h, w))
    colour = tones(light, PINE)
    trunk = np.zeros_like(mask)
    trunk[19:22, 5:8] = True
    colour[trunk] = (48, 34, 24)
    return outlined(colour, mask | trunk)


def bare_tree(seed):
    g = random.Random(seed)
    image = Image.new("RGBA", (19, 21))
    d = ImageDraw.Draw(image)

    def limb(x, y, angle, length, depth):
        to = (x + math.cos(angle) * length, y + math.sin(angle) * length)
        colour = (38, 30, 24, 255) if depth < 2 else (66, 54, 42, 255)
        d.line([(x, y), to], fill=colour, width=2 if depth == 0 else 1)
        if depth < 3:
            for turn in (-0.6, 0.55):
                limb(*to, angle + turn + g.uniform(-0.2, 0.2), length * 0.7, depth + 1)

    limb(9, 20, -1.57, 7, 0)
    return image


def mountain(seed, snow=True, size=1.0):
    g = random.Random(seed)
    rng = np.random.default_rng(seed)
    w = int(74 * size * g.uniform(0.85, 1.15))
    h = int(66 * size * g.uniform(0.85, 1.2))
    y, x = np.mgrid[0:h, 0:w].astype("f4")
    down = np.arange(h)

    def jag(amp):
        a = np.zeros(h)
        for p in (17, 9, 4):
            knots = np.arange(0, h + p, p)
            a += np.interp(down, knots, rng.normal(0, amp * p / 17, len(knots)))
        return a

    peak = w * g.uniform(0.4, 0.58)
    t = down / h
    left = peak - (peak - 1) * t**1.12 + jag(3) * np.minimum(1, t * 4)
    right = peak + (w - peak - 1) * t**1.08 + jag(3) * np.minimum(1, t * 4)
    left[0], right[0] = peak - 1, peak + 1
    ridge = peak + np.cumsum(rng.normal(0.12, 0.75, h)) + jag(2.4) * np.minimum(1, t * 3)
    mask = (x >= left[:, None]) & (x <= right[:, None])
    side = x - ridge[:, None]
    light = np.where(side < 0, 0.76, 0.27)
    # Spurs run out and down from the ridge, lit on their left.
    for k in range(6):
        y0 = int(h * g.uniform(0.12, 0.7))
        slope = g.uniform(0.35, 0.8) * (-1 if k % 2 else 1)
        run = ridge[y0] + np.cumsum(np.full(h, slope) + rng.normal(0, 0.5, h))
        spur = np.zeros(h)
        spur[y0:] = run[: h - y0]
        dx = x - spur[:, None]
        below = down[:, None] - y0
        wide = np.minimum(9, 2 + below * 0.4)
        light = np.where((below >= 0) & (dx >= 0) & (dx < wide), light - 0.24, light)
        light = np.where((below >= 0) & (dx < 0) & (dx > -wide * 0.7), light + 0.16, light)
    light += rng.normal(0, 0.04, (h, w))
    light += gaussian_filter(rng.normal(0, 1, (h, w)), (3, 1)) * 0.35
    light -= np.clip(y / h - 0.72, 0, 1) * 0.35
    colour = tones(light, ROCK)
    if snow:
        line = h * g.uniform(0.26, 0.42) + gaussian_filter(rng.normal(0, 1, w), 1.3) * 9
        on = y < line[None, :] + np.where(side < 0, 4, -3)
        colour = np.where(on[..., None], tones(light, SNOW), colour)
    return melt(outlined(colour, mask), rng, 11)


def hill(seed):
    g = random.Random(seed)
    rng = np.random.default_rng(seed)
    w, h = g.randrange(38, 58), g.randrange(14, 22)
    y, x = np.mgrid[0:h, 0:w].astype("f4")
    across = np.arange(w)
    peak = g.uniform(0.38, 0.6) * w
    rise = np.where(across < peak, across / peak, (w - 1 - across) / (w - 1 - peak))
    top = h - 1 - np.sin(rise * 1.57) ** 1.25 * (h - 2) + gaussian_filter(rng.normal(0, 1, w), 2)
    light = 0.72 - (x - peak) / w * 0.95 - (y - top[None, :]) / h * 0.12
    for _ in range(7):
        x0 = peak + g.uniform(-2, w * 0.42)
        fall = y - (np.interp(x0, across, top) + 1)
        dx = x - (x0 + fall * g.uniform(0.2, 0.9))
        light = np.where((fall >= 0) & (fall < h * 0.6) & (abs(dx) < 0.8), light - 0.26, light)
    light += rng.normal(0, 0.04, (h, w))
    return melt(outlined(tones(light, HILL), y >= top[None, :]), rng, 7)


def tuft(seed, colours):
    g = random.Random(seed)
    image = Image.new("RGBA", (17, 13))
    d = ImageDraw.Draw(image)
    for _ in range(g.randrange(5, 9)):
        a = -1.57 + g.uniform(-0.95, 0.95)
        length = g.uniform(5, 11)
        foot = (8 + g.uniform(-2, 2), 12)
        d.line(
            [foot, (8 + math.cos(a) * length, 12 + math.sin(a) * length)],
            fill=(*g.choice(colours), 255),
        )
    return image


def heather(seed):
    g = random.Random(seed)
    image = Image.new("RGBA", (18, 8))
    d = ImageDraw.Draw(image)
    for _ in range(16):
        x, y = g.randrange(18), g.randrange(8)
        colour = g.choice([(97, 68, 74), (120, 82, 86), (70, 66, 40), (82, 80, 46)])
        d.line([(x, y), (x + 1, y)], fill=(*colour, 255))
    return image


def boulder(seed):
    g = random.Random(seed)
    w, h = g.randrange(5, 11), g.randrange(4, 8)
    y, x = np.mgrid[0:h, 0:w]
    mask = ((x - w / 2 + 0.5) / (w / 2)) ** 2 + ((y - h + 1) / h) ** 2 <= 1
    return outlined(tones((0.8 - x / w * 0.6) * np.ones((h, w)), ROCK), mask)


def strip_field(seed):
    """A ploughed strip."""
    g = random.Random(seed)
    w, h, lean = g.randrange(30, 46), g.randrange(18, 26), 8
    image = Image.new("RGBA", (w + 10, h))
    d = ImageDraw.Draw(image)
    earth, furrow = g.choice(
        [
            ((150, 130, 66), (122, 103, 52)),
            ((112, 118, 58), (92, 98, 48)),
            ((116, 86, 54), (94, 68, 44)),
            ((136, 128, 76), (108, 102, 58)),
        ]
    )
    d.polygon(
        [(lean, 0), (w + lean, 0), (w, h - 1), (0, h - 1)],
        fill=(*earth, 255),
        outline=(40, 42, 24, 255),
    )
    for k in range(3, w, 4):
        d.line([(lean + k, 2), (k, h - 3)], fill=(*furrow, 255))
    return image


# ---- the small things that tell one stretch of a kind of ground from another


def blot(w, h, seed, ragged=3.0):
    """A patch with a worn edge, as a mask and how deep in it a pixel is."""
    y, x = np.mgrid[0:h, 0:w].astype("f4")
    far = np.hypot((x - w / 2 + 0.5) / (w / 2), (y - h / 2 + 0.5) / (h / 2))
    far = far + (noise(6, seed, w, h) - 0.5) * ragged * 0.3
    return far < 0.88, far


def dabs(w, h, seed, colours, share):
    """A patch of low growth: short strokes, thinning out at its edge."""
    g = random.Random(seed)
    mask, far = blot(w, h, seed)
    image = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(image)
    for _ in range(int(w * h * share)):
        x, y = g.randrange(w), g.randrange(h)
        if mask[y, x] and g.random() > far[y, x] ** 3:
            run = g.choice([0, 1, 1, 2])
            d.line([(x, y), (min(w - 1, x + run), y)], fill=(*g.choice(colours), 255))
    return image


LING = [(92, 62, 74), (112, 74, 86), (134, 92, 102), (72, 58, 48), (84, 78, 46)]
BRACKEN = [(110, 68, 34), (134, 86, 42), (90, 58, 32), (150, 104, 54), (84, 78, 42)]
GORSE = [(58, 70, 34), (74, 84, 38), (176, 150, 54), (204, 178, 72), (46, 56, 28)]
SEDGE = [(116, 112, 62), (134, 128, 74), (92, 92, 50), (76, 80, 44)]
MEADOW = [(196, 186, 150), (178, 160, 78), (150, 104, 118), (122, 134, 66), (98, 114, 52)]


def tarn(seed):
    """A small dark pool with a pale rim."""
    g = random.Random(seed)
    w, h = g.randrange(16, 32), g.randrange(7, 13)
    mask, far = blot(w, h, seed, 1.8)
    colour = np.where((far < 0.5)[..., None], (49, 82, 88), (64, 101, 104)).astype("f4")
    colour[far > 0.72] = (92, 130, 126)
    image = outlined(colour, mask, (27, 31, 24))
    d = ImageDraw.Draw(image)
    x = w // 2 - g.randrange(1, 4)
    d.line([(x, h // 2), (x + 4, h // 2)], fill=(112, 150, 142, 255))
    return image


def peat_cutting(seed):
    """Black steps cut in the moor, with turves set up to dry beside them."""
    g = random.Random(seed)
    image = Image.new("RGBA", (36, 20))
    d = ImageDraw.Draw(image)
    for k in range(3):
        x, y = 2 + k * 3, 4 + k * 4
        long = g.randrange(15, 20)
        d.rectangle([x, y, x + long, y + 3], fill=(38, 30, 24, 255))
        d.line([(x, y), (x + long, y)], fill=(74, 58, 40, 255))
        d.line([(x, y + 3), (x + long, y + 3)], fill=(24, 20, 17, 255))
    for k in range(3):
        x, y = 25 + (k % 2) * 5, 7 + k * 4
        d.polygon([(x, y + 3), (x + 2, y - 1), (x + 4, y + 3)], fill=(86, 62, 42, 255))
        d.line([(x + 2, y - 1), (x + 4, y + 3)], fill=(40, 30, 22, 255))
    return image


def thorn(seed):
    """A tree the wind has pushed over, by itself."""
    g = random.Random(seed)
    image = Image.new("RGBA", (22, 17))
    d = ImageDraw.Draw(image)
    d.line([(7, 16), (8, 11), (11, 8)], fill=(48, 36, 28, 255), width=2)
    for _ in range(26):
        x = 11 + g.gauss(1.5, 3.6)
        y = 6 - (x - 8) * 0.12 + g.gauss(0, 1.6)
        d.ellipse([x - 1, y - 1, x + 1, y + 1], fill=(*g.choice([OAK[1], OAK[2], GREEN[1]]), 255))
    for _ in range(9):
        x = 11 + g.gauss(0, 3.2)
        d.point((x, 4.5 - (x - 8) * 0.12 + g.random() * 2), fill=(*OAK[3], 255))
    return image


def standing_stone(seed):
    g = random.Random(seed)
    w, h = g.randrange(4, 7), g.randrange(9, 14)
    y, x = np.mgrid[0:h, 0:w]
    mask = y >= np.array([g.randrange(0, 3) for _ in range(w)])[None, :]
    return outlined(tones((0.85 - x / w * 0.6) * np.ones((h, w)), ROCK), mask)


def scree(seed):
    g = random.Random(seed)
    image = Image.new("RGBA", (34, 18))
    for _ in range(g.randrange(7, 12)):
        stone = boulder(g.randrange(999))
        stone = stone.resize((max(3, stone.width * 2 // 3), max(3, stone.height * 2 // 3)), 0)
        x = int(np.clip(g.gauss(13, 6), 0, 25))
        y = int(np.clip(g.gauss(8, 3), 0, 12))
        image.paste(stone, (x, y), stone)
    return image


def sheep(seed):
    g = random.Random(seed)
    image = Image.new("RGBA", (30, 16))
    d = ImageDraw.Draw(image)
    for _ in range(g.randrange(3, 7)):
        x, y = g.randrange(1, 24), g.randrange(1, 12)
        d.rectangle([x, y, x + 4, y + 2], fill=(196, 188, 168, 255), outline=(60, 56, 46, 255))
        d.point((x + (5 if g.random() < 0.5 else -1), y + 1), fill=(40, 36, 32, 255))
        d.line([(x + 1, y), (x + 3, y)], fill=(224, 218, 200, 255))
    return image


def haycocks(seed):
    g = random.Random(seed)
    image = Image.new("RGBA", (34, 16))
    d = ImageDraw.Draw(image)
    for k in range(g.randrange(2, 5)):
        x, y = 1 + k * 8, 5 + g.randrange(0, 5)
        d.ellipse([x, y - 4, x + 7, y + 4], fill=(150, 124, 60, 255), outline=(66, 52, 28, 255))
        d.rectangle([x, y + 2, x + 7, y + 5], fill=(0, 0, 0, 0))
        d.line([(x, y + 2), (x + 7, y + 2)], fill=(66, 52, 28, 255))
        d.line([(x + 2, y - 2), (x + 3, y + 1)], fill=(188, 162, 90, 255))
    return image


def hedge(seed):
    """A row of bushes, no two of a size."""
    g = random.Random(seed)
    w, lean = g.randrange(34, 60), g.choice([-0.3, -0.12, 0.1, 0.26])
    h = 14 + int(abs(lean) * w)
    y, x = np.mgrid[0:h, 0:w].astype("f4")
    mask, light = np.zeros((h, w), bool), np.zeros((h, w), "f4")
    at = 4.0
    while at < w - 5:
        r = g.uniform(2.2, 4.4)
        foot = h - 5 - (at * lean if lean > 0 else (w - at) * -lean)
        on = np.hypot(x - at, (y - foot + r * 0.4) * 1.15) < r
        mask |= on
        light = np.where(on, 0.52 - ((x - at) * 0.3 + (y - foot + r * 0.4) * 0.6) / r * 0.6, light)
        at += r * g.uniform(1.1, 1.7) + (g.random() < 0.12) * 5
    light = light + np.random.default_rng(seed).normal(0, 0.09, (h, w))
    return outlined(tones(light, GREEN), mask)


def orchard(seed):
    g = random.Random(seed)
    image = Image.new("RGBA", (44, 28))
    small = [oak(GREEN, 70 + i).resize((11, 12), 0) for i in range(3)]
    for row in range(3):
        for k in range(4):
            tree = g.choice(small)
            image.paste(tree, (k * 10 + row * 1, row * 8), tree)
    return image


def reed_bed(seed):
    g = random.Random(seed)
    image = Image.new("RGBA", (34, 20))
    d = ImageDraw.Draw(image)
    for _ in range(46):
        x = int(np.clip(g.gauss(17, 7), 1, 32))
        foot = 19 - int(abs(x - 17) * 0.16) - g.randrange(0, 5)
        tall = g.randrange(6, 13)
        colour = g.choice([(58, 72, 40), (84, 94, 52), (116, 116, 66), (44, 56, 34)])
        d.line([(x, foot), (x + g.choice([0, 0, 1]), foot - tall)], fill=(*colour, 255))
        if g.random() < 0.3:
            d.line([(x, foot - tall - 1), (x, foot - tall + 1)], fill=(92, 62, 38, 255))
    return image


def cotton(seed):
    """Bog cotton: white heads over dark moss."""
    g = random.Random(seed)
    image = dabs(28, 14, seed, [(58, 74, 44), (72, 88, 50), (50, 62, 42)], 0.32)
    d = ImageDraw.Draw(image)
    for _ in range(13):
        x, y = int(np.clip(g.gauss(14, 5), 1, 26)), int(np.clip(g.gauss(7, 2.6), 1, 11))
        d.line([(x, y), (x, y + 2)], fill=(96, 100, 62, 255))
        d.point((x, y), fill=(214, 212, 196, 255))
    return image


BIRCH = [(48, 52, 26), (78, 84, 36), (112, 114, 48), (146, 138, 60), (180, 164, 82)]


def birch(seed):
    g = random.Random(seed)
    w, h = 13, 21
    y, x = np.mgrid[0:h, 0:w]
    mask, light = np.zeros((h, w), bool), np.zeros((h, w))
    for k in range(6):
        by = 4 + k * 1.9
        bx, r = 6 + g.uniform(-1.6, 1.6), 1.5 + min(k, 6 - k) * 0.75 + g.uniform(0, 0.6)
        on = np.hypot(x - bx, y - by) < r
        mask |= on
        light = np.where(on, 0.56 - ((x - bx) * 0.3 + (y - by) * 0.4) / r * 0.55, light)
    light = light + np.random.default_rng(seed).normal(0, 0.1, (h, w))
    colour = tones(light, BIRCH)
    trunk = np.zeros_like(mask)
    trunk[8:20, 6] = True
    show = trunk & (~mask | (np.random.default_rng(seed + 9).random((h, w)) < 0.4))
    colour[show] = (196, 192, 178)
    return outlined(colour, mask | trunk)


def grown_over(land, free, from_place, downs, w, h):
    """What the kinds of ground hold beside their trees and rocks. Low
    growth, which lies under everything, and what stands up. It has dice of
    its own, so the rest of the drawing is not moved by it."""
    g = random.Random(909)
    wet, dry = noise(70, 91, w, h), noise(58, 92, w, h)
    low, up = [], []
    ling = [dabs(g.randrange(40, 78), g.randrange(16, 30), 100 + i, LING, 0.5) for i in range(9)]
    fern = [dabs(g.randrange(26, 52), g.randrange(12, 22), 120 + i, BRACKEN, 0.5) for i in range(7)]
    gorse = [dabs(g.randrange(18, 34), g.randrange(9, 15), 140 + i, GORSE, 0.62) for i in range(6)]
    sedge = [dabs(g.randrange(34, 66), g.randrange(12, 22), 160 + i, SEDGE, 0.34) for i in range(7)]
    bloom = [dabs(g.randrange(30, 56), g.randrange(12, 22), 180 + i, MEADOW, 0.16) for i in range(7)]
    moss = [cotton(200 + i) for i in range(6)]
    tarns = [tarn(210 + i) for i in range(7)]
    cuttings = [peat_cutting(i) for i in range(4)]
    thorns = [thorn(i) for i in range(6)]
    menhirs = [standing_stone(i) for i in range(5)]
    screes = [scree(i) for i in range(6)]
    flocks = [sheep(i) for i in range(6)]
    hay = [haycocks(i) for i in range(5)]
    hedges = [hedge(i) for i in range(10)]
    orchards = [orchard(i) for i in range(3)]
    beds = [reed_bed(i) for i in range(7)]
    birches = [birch(i) for i in range(7)]
    dead = [bare_tree(60 + i) for i in range(4)]

    def spread(step_x, step_y, choose):
        for j, y in enumerate(np.arange(0, h + 30, step_y)):
            for x in np.arange((j % 2) * step_x / 2, w + 20, step_x):
                px = x + g.uniform(-0.5, 0.5) * step_x
                py = y + g.uniform(-0.5, 0.5) * step_y
                xi, yi = int(np.clip(px, 0, w - 1)), int(np.clip(py, 0, h - 1))
                choose(chr(land[yi, xi]), free[yi, xi], from_place[yi, xi], xi, yi, px, py)

    def growth(letter, clear, place, x, y, px, py):
        what = None
        if letter == ".":
            if wet[y, x] > 0.56:
                what = g.choice(ling)
            elif wet[y, x] < 0.34:
                what = g.choice(sedge)
            elif dry[y, x] > 0.6:
                what = g.choice(fern)
        elif letter == "H":
            what = g.choice(gorse if dry[y, x] > 0.52 else fern if wet[y, x] > 0.5 else ling)
        elif letter in "ga":
            what = g.choice(bloom + (gorse if letter == "g" and dry[y, x] > 0.66 else bloom))
        elif letter == "m":
            what = g.choice(moss + sedge)
        if what is not None and clear > what.width * 0.36 and place > 30:
            low.append((py, px, what))

    def things(letter, clear, place, x, y, px, py):
        if clear < 14 or place < 46:
            return
        roll = g.random()
        if letter == ".":
            if roll < 0.16 and clear > 22:
                low.append((py, px, g.choice(tarns)))
            elif roll < 0.22 and wet[y, x] > 0.5:
                low.append((py, px, g.choice(cuttings)))
            elif roll < 0.36:
                up.append((py, px, g.choice(thorns)))
            elif roll < 0.42:
                up.append((py, px, g.choice(menhirs)))
            elif roll < 0.50:
                up.append((py, px, g.choice(flocks)))
        elif letter == "H":
            if roll < 0.34:
                low.append((py, px, g.choice(screes)))
            elif roll < 0.44:
                up.append((py, px, g.choice(flocks + thorns)))
            elif roll < 0.50:
                low.append((py, px, g.choice(tarns)))
        elif letter == "g":
            if roll < 0.20:
                up.append((py, px, g.choice(flocks)))
            elif roll < 0.42:
                up.append((py, px, g.choice(hedges)))
            elif roll < 0.54:
                up.append((py, px, g.choice(birches)))
            elif roll < 0.62:
                up.append((py, px, g.choice(hay)))
            elif roll < 0.67:
                up.append((py, px, g.choice(orchards)))
        elif letter == "a":
            if roll < 0.14:
                up.append((py, px, g.choice(hedges)))
            elif roll < 0.40:
                up.append((py, px, g.choice(hay)))
        elif letter == "m":
            if roll < 0.45:
                up.append((py, px, g.choice(beds)))
            elif roll < 0.56:
                up.append((py, px, g.choice(dead)))
            elif roll < 0.64:
                up.append((py, px, g.choice(birches)))

    def in_the_wood(letter, clear, place, x, y, px, py):
        if letter in "FP" and clear > 9 and place > 46:
            edge = downs[y, x]
            if edge > 0.7 and g.random() < 0.55:
                up.append((py, px, g.choice(birches)))
            elif g.random() < 0.05:
                up.append((py, px, g.choice(dead)))
        elif letter in ".gm" and 3 < clear < 11 and place > 34 and g.random() < 0.34:
            # Along the water and the road.
            up.append((py, px, g.choice(beds) if letter == "m" else g.choice(birches[:3])))

    spread(44, 20, growth)
    spread(62, 40, things)
    spread(15, 12, in_the_wood)
    return sorted(low, key=lambda s: s[0]), up


# ---- the land

GROUND = {
    ".": [(88, 86, 52), (98, 95, 57), (109, 104, 63)],
    "g": [(84, 96, 48), (95, 107, 53), (107, 118, 60)],
    "a": [(98, 102, 50), (108, 111, 55), (120, 121, 62)],
    "m": [(66, 79, 58), (75, 89, 64), (85, 98, 68)],
    "F": [(48, 60, 32), (54, 67, 35), (61, 74, 39)],
    "P": [(40, 55, 40), (46, 61, 44), (52, 68, 48)],
    "H": [(92, 86, 56), (104, 96, 62), (116, 107, 69)],
    "M": [(80, 78, 68), (90, 87, 75), (102, 98, 84)],
    "L": [(66, 79, 58), (75, 89, 64), (85, 98, 68)],
}

# Each water by the points it runs through (a hexagon, and how far from its
# middle), its seed, its sway, and its width at the head and at the foot.
RIVERS = [
    ([(22, 5, 20, 20), (21, 6, 10, 0), (20, 7, -10, 10), (19, 7, 0, 20), (17, 7, 20, 20),
      (16, 8, 0, 50), (15, 9, 20, -10), (15, 10, -6, 0), (14, 11, 30, 0), (14, 12, 20, 20)], 3, 5, 4, 9),
    ([(23, 3, 0, -30), (22, 4, 20, 0), (22, 5, 30, -10)], 4, 5, 2, 5),
    ([(25, 4, 0, 0), (24, 5, 0, -20)], 14, 5, 2, 4),
    ([(24, 7, 10, 10), (23, 6, 20, 10), (24, 6, -10, 0)], 15, 5, 2, 4),
    ([(20, 4, 20, 0), (21, 5, 0, 10), (21, 6, 10, 0)], 16, 5, 2, 4),
    ([(20, 2, 10, 20), (20, 3, 38, 30), (20, 4, 20, 0)], 17, 5, 1, 2),
    ([(6, 1, 20, 20), (6, 2, 20, 30), (6, 3, 38, 20), (6, 5, 20, -10), (7, 6, -20, -10),
      (6, 7, 20, 0), (6, 8, -10, 0), (5, 9, 10, 0), (5, 10, 20, 0), (5, 12, 0, 0)], 5, 5, 2, 7),
    ([(8, 2, 0, 30), (7, 3, 10, -20), (6, 3, 38, 20)], 6, 5, 1, 3),
    ([(9, 4, 0, 20), (8, 5, 0, 0), (7, 5, 0, 20), (7, 6, -20, -10)], 7, 5, 1, 4),
    ([(3, 5, 0, 0), (4, 6, 0, 10), (5, 6, 0, 40), (6, 7, 20, 0)], 8, 5, 1, 4),
    ([(12, 6, -10, 20), (12, 7, 20, 30), (13, 8, 0, -10), (14, 9, -30, 10), (15, 10, -6, 0)], 9, 4, 1, 4),
]  # fmt: skip


# The ground as the game walks it: 360 tiles from one hexagon to the next.
LETTERS = ".gamFPHML"
TILES = 360


def write_ground(land, copses, pools, rivers, road):
    kinds = np.zeros_like(land)
    for i, letter in enumerate(LETTERS):
        kinds[land == ord(letter)] = i
    wooded = copses & np.isin(land, [ord(k) for k in ".gHm"])
    kinds = (kinds + 16 * wooded + 32 * pools).astype("u1")[1::2, 1::2]
    image = Image.fromarray(kinds)
    palette = []
    for i in range(64):
        colour = GROUND[LETTERS[min(i % 16, len(LETTERS) - 1)]][1]
        colour = (52, 86, 92) if i >= 32 or i % 16 == 8 else colour
        palette += [int(v * (0.6 if 16 <= i < 32 else 1)) for v in colour]
    image.putpalette(palette)
    image.save(DATA.with_name("country_ground.png"), optimize=True)

    def tiles(line):
        points = [line[0], *line[2:-1:2], line[-1]]
        return ", ".join(
            f"({round((x - LEFT) * TILES / STEP_X)}, {round((y - TOP) * TILES / STEP_Y)})"
            for x, y in points
        )

    text = "// Written by tools/art/country.py. Change RIVERS there, or the road in\n"
    text += "// data/country.ron, and build the map again.\n(\n    rivers: [\n"
    for head, foot, line in rivers:
        text += f"        (head: {head}, foot: {foot}, line: [{tiles(line)}]),\n"
    text += f"    ],\n    road: [{tiles(road)}],\n)\n"
    DATA.with_name("country_ways.ron").write_text(text)


def draw_land(rows, road, camp, fields):
    columns = len(rows[0])
    w, h = columns * STEP_X + 24, len(rows) * STEP_Y + LOWER
    rng = np.random.default_rng(11)
    g = random.Random(11)
    yy, xx = np.mgrid[0:h, 0:w].astype("f4")

    # The kind of ground under every pixel, its borders worn ragged.
    wx = xx + (noise(40, 1, w, h) - 0.5) * 70 + (noise(11, 2, w, h) - 0.5) * 18
    wy = yy + (noise(40, 3, w, h) - 0.5) * 70 + (noise(11, 4, w, h) - 0.5) * 18
    near_q = np.round((wx - LEFT) / STEP_X)
    best = np.full((h, w), 1e9, "f4")
    at_q, at_r = np.zeros((h, w), "i4"), np.zeros((h, w), "i4")
    for d in (-1, 0, 1):
        q = near_q + d
        low = np.where(q % 2 == 1, LOWER, 0)
        r = np.round((wy - TOP - low) / STEP_Y)
        far = (wx - LEFT - q * STEP_X) ** 2 + (wy - TOP - low - r * STEP_Y) ** 2
        closer = far < best
        best = np.where(closer, far, best)
        at_q = np.where(closer, q, at_q).astype("i4")
        at_r = np.where(closer, r, at_r).astype("i4")
    letters = np.array([[ord(k) for k in row] for row in rows], "u1")
    land = letters[np.clip(at_r, 0, len(rows) - 1), np.clip(at_q, 0, columns - 1)]

    # Flat colours in three tones, broken by dabs of the pen.
    grain = noise(26, 5, w, h) * 0.55 + noise(7, 6, w, h) * 0.3
    tone = np.digitize(grain + rng.random((h, w)).astype("f4") * 0.2, [0.44, 0.62])
    image = np.zeros((h, w, 3), "f4")
    for letter, ramp in GROUND.items():
        on = land == ord(letter)
        image[on] = np.array(ramp, "f4")[tone[on]]
    image = np.stack([gaussian_filter(image[..., i], 3) for i in range(3)], -1)
    image = image * (0.93 + 0.07 * tone[..., None]) + (rng.random((h, w, 1)) - 0.5) * 7
    canvas = Image.fromarray(np.clip(image, 0, 255).astype("u1"))
    d = ImageDraw.Draw(canvas)
    for _ in range(9000):
        x, y = g.randrange(w), g.randrange(h)
        f = g.choice([0.86, 0.9, 1.1, 1.14])
        colour = tuple(int(min(255, v * f)) for v in canvas.getpixel((x, y)))
        d.line([(x, y), (x + g.randrange(2, 7), y + g.choice([0, 0, 1, -1]))], fill=colour)

    def stroke(draw, line, head, foot, fill):
        for i, (x, y) in enumerate(line):
            half = (head + (foot - head) * i / len(line)) / 2
            draw.ellipse([x - half, y - half, x + half, y + half], fill=fill)

    # Rivers, the mere and the pools of the marsh.
    layer = Image.new("L", (w, h))
    rivers = []
    for points, seed, sway, head, foot in RIVERS:
        line = wander([middle(*p) for p in points], seed, sway)
        rivers.append((head, foot, line))
        stroke(ImageDraw.Draw(layer), line, head, foot, 255)
    water = (np.array(layer) > 0) | (land == ord("L"))
    pools = (noise(17, 8, w, h) > 0.80) & (land == ord("m"))
    water |= pools
    deep, shore = distance_transform_edt(water), distance_transform_edt(~water)
    a = np.array(canvas).astype("f4")
    bank = (shore > 0) & (shore < 4.5)
    a[bank] = a[bank] * 0.72 + np.array((52, 60, 38)) * 0.28
    shallow = np.where((deep > 2.2)[..., None], (64, 101, 104), (92, 130, 126))
    a = np.where(water[..., None], np.where((deep > 7)[..., None], (49, 82, 88), shallow), a)
    a[(shore > 0) & (shore <= 1.5)] = (27, 31, 24)
    canvas = Image.fromarray(np.clip(a, 0, 255).astype("u1"))
    d = ImageDraw.Draw(canvas)
    for _ in range(9000):
        x, y, long = g.randrange(w - 9), g.randrange(h), g.randrange(3, 9)
        if deep[y, x] > 2 and deep[y, x + long] > 2:
            light = g.random() < 0.55
            d.line([(x, y), (x + long, y)], fill=(112, 150, 142) if light else (40, 70, 78))

    # The road, with planks where it meets water.
    last = road[-1]
    turns = [(0, 0), (14, 10), (18, -8), (-10, 14), (6, 0), (8, -12), (0, 0), (-16, 22), (4, 8)]
    points = [middle(*p, *turns[i % len(turns)]) for i, p in enumerate([camp, *road])]
    road_line = wander([*points, middle(last[0], last[1] + 1, 6, 20)], 21, 3)
    stroke(d, road_line, 7, 7, (47, 36, 24))
    stroke(d, road_line, 4.6, 4.6, (150, 112, 70))
    trodden = np.zeros((h, w), bool)
    for i, (x, y) in enumerate(road_line):
        if i % 3 == 0:
            d.point((x + g.randrange(-2, 3), y + g.randrange(-1, 2)), fill=(108, 78, 48))
        if 0 <= x < w and 0 <= y < h:
            trodden[int(y), int(x)] = True
            if water[int(y), int(x)]:
                d.line([(x, y - 5), (x, y + 5)], fill=(120, 84, 50) if i % 2 else (74, 50, 32))

    # What stands on it, kept off the water, the road and the places.
    free = distance_transform_edt(~(trodden | water))
    from_place = np.full((h, w), 1e9, "f4")
    for q, r in [camp, *fields]:
        x, y = middle(q, r)
        from_place = np.minimum(from_place, np.hypot(xx - x, (yy - y) * 1.15))
    dry = [(54, 56, 28), (70, 70, 34), (118, 112, 60), (44, 44, 24)]
    reed = [(40, 52, 32), (58, 72, 40), (104, 108, 62), (126, 116, 64)]
    oaks = [oak(GREEN if i % 3 else OAK, i) for i in range(18)]
    oaks += [oak(AUTUMN, 40), oak(AUTUMN, 41), bare_tree(5)]
    pines = [pine(i) for i in range(16)] + [oak(GREEN, 60), bare_tree(9)]
    sizes = [1.5, 0.8, 1.2, 0.75, 1.35, 0.9, 1.0, 1.6, 0.7, 1.1, 0.85, 1.25, 0.7, 1.0]
    peaks = [mountain(i, True, size) for i, size in enumerate(sizes)]
    low_peaks = [mountain(30 + i, i % 3 == 0, 0.8) for i in range(10)]
    hills = [hill(i) for i in range(14)]
    tufts = [tuft(i, dry) for i in range(8)]
    reeds = [tuft(20 + i, reed) for i in range(8)]
    stones = [boulder(i) for i in range(6)]
    heaths = [heather(i) for i in range(6)]
    strips = [strip_field(i) for i in range(14)]
    copses = noise(48, 77, w, h) * 0.75 + noise(17, 78, w, h) * 0.25
    copses = copses - np.where(land == ord("."), 0.05, 0)
    downs = noise(90, 50, w, h)
    write_ground(land, copses > 0.70, pools, rivers, road_line)
    low, standing = grown_over(land, free, from_place, downs, w, h)

    def scatter(step_x, step_y, kinds, choose, jitter=0.45):
        for j, y in enumerate(np.arange(0, h + 60, step_y)):
            for x in np.arange((j % 2) * step_x / 2 - 10, w + 20, step_x):
                px = x + g.uniform(-jitter, jitter) * step_x
                py = y + g.uniform(-jitter, jitter) * step_y
                xi, yi = int(np.clip(px, 0, w - 1)), int(np.clip(py, 0, h - 1))
                letter = chr(land[yi, xi])
                if letter not in kinds:
                    continue
                what = choose(letter, free[yi, xi], from_place[yi, xi], xi, yi)
                if what is not None:
                    standing.append((py, px, what))

    # A wood is lighter in one place and darker in another.
    stands = noise(64, 93, w, h) * 0.7 + noise(23, 94, w, h) * 0.3

    def tree(letter, clear, place, x, y):
        if clear < 9 or place < 40 + g.uniform(0, 8):
            return None
        what = g.choice(pines if letter == "P" or g.random() < 0.06 else oaks)
        return tinted(what, stands[y, x])

    def copse(letter, clear, place, x, y):
        if clear < 10 or place < 46 or copses[y, x] <= 0.70:
            return None
        return g.choice(pines if y < 470 else oaks)

    def grass(letter, clear, place, x, y):
        if clear > 8 and place > 34:
            return g.choice(tufts * 3 + stones + heaths * (3 if letter == "." else 0))
        return None

    scatter(11, 8.5, "FP", tree)
    scatter(12, 9, ".gHm", copse)
    scatter(46, 27, "M", lambda _, clear, place, x, y: None if place < 62 or clear < 12
            else g.choice(peaks if y < 215 else low_peaks), 0.32)  # fmt: skip
    scatter(38, 19, "H", lambda _, clear, place, x, y: None if place < 46 or clear < 14
            else g.choice(hills))  # fmt: skip
    scatter(52, 34, ".", lambda _, clear, place, x, y: g.choice(hills)
            if clear > 18 and place > 56 and downs[y, x] > 0.62 else None)  # fmt: skip
    scatter(30, 24, ".g", grass)
    scatter(19, 14, "m", lambda _, clear, place, x, y: g.choice(reeds)
            if clear > 4 and place > 36 else None)  # fmt: skip
    scatter(46, 27, "a", lambda _, clear, place, x, y: g.choice(strips + oaks[:4])
            if clear > 30 and place > 52 else None, 0.1)  # fmt: skip
    standing.sort(key=lambda s: s[0])
    canvas = canvas.convert("RGBA")
    for y, x, what in low + standing:
        canvas.paste(what, (int(x - what.width / 2), int(y - what.height)), what)

    # A little less colour, and a little warmer.
    a = np.array(canvas.convert("RGB")).astype("f4")
    grey = a.mean(-1, keepdims=True)
    a = (grey + (a - grey) * 0.9) * np.array((1.0, 0.97, 0.95), "f4")
    return Image.fromarray(a.astype("u1"))


# ---- the marks

TURF = [(36, 40, 23), (52, 58, 30), (70, 76, 38), (91, 96, 48), (114, 117, 62)]
DARK = [(27, 26, 28), (42, 38, 38), (58, 52, 48), (76, 68, 58), (96, 86, 70)]
CANVAS = ((132, 130, 136), (88, 86, 96), (170, 166, 166))
RED = ((150, 52, 40), (104, 32, 26), (196, 90, 60))
OCHRE = ((160, 126, 76), (112, 84, 50), (192, 160, 104))
THATCH = ((176, 146, 88), (134, 104, 60), (104, 78, 44))
SLATE = ((112, 122, 128), (76, 84, 92), (54, 60, 68))


def put(image, what, x, y):
    image.alpha_composite(what, (int(x - what.width / 2), int(y - what.height)))


def shade(image, x, y, rx, ry):
    layer = Image.new("RGBA", image.size)
    ImageDraw.Draw(layer).ellipse([x - rx, y - ry, x + rx, y + ry], fill=(14, 16, 10, 95))
    image.alpha_composite(layer)


def worn_ground(rx, ry, colour, seed, thin=200):
    """An empty frame with a ragged patch of bare ground in it."""
    rng = np.random.default_rng(seed)
    w, h = FRAME
    y, x = np.mgrid[0:h, 0:w]
    ragged = gaussian_filter(rng.normal(0, 1, (h, w)), 4) * 3.2
    on = ((x - 48) / rx) ** 2 + ((y - 52) / ry) ** 2 + ragged * 0.35 < 1
    a = np.zeros((h, w, 4), "u1")
    earth = np.clip(np.array(colour) + rng.normal(0, 5, (h, w, 1)), 0, 255)
    a[on, :3] = earth[on]
    a[on, 3] = np.where(rng.random(on.sum()) < 0.8, thin, thin * 0.6)
    return Image.fromarray(a)


def mound(w, h, seed, ramp=TURF, door=True, glow=None):
    rng = np.random.default_rng(seed)
    y, x = np.mgrid[0:h, 0:w].astype("f4")
    u = (x - w / 2 + 0.5) / (w / 2)
    top = h * (1 - np.sqrt(np.clip(1 - u * u, 0, 1)) ** 0.9)
    light = 0.62 - u * 0.38 - y / h * 0.12 + rng.normal(0, 0.06, (h, w))
    image = outlined(tones(light, ramp), (y >= top) & (abs(u) < 1))
    if door:
        d = ImageDraw.Draw(image)
        half, high = max(3, int(w * 0.2)) // 2, max(4, int(h * 0.5))
        cx = w // 2 + 1
        d.rectangle([cx - half - 2, h - high - 1, cx + half + 2, h], fill=(118, 113, 104))
        d.rectangle(
            [cx - half - 3, h - high - 3, cx + half + 3, h - high - 1],
            fill=(146, 141, 128),
            outline=INK,
        )
        d.rectangle([cx - half, h - high + 1, cx + half, h], fill=glow or (9, 8, 9))
        if glow:
            d.rectangle([cx - half, h - high + 1, cx + half, h - high // 2], fill=(70, 16, 12))
    return image


def cairn(w, h, seed):
    g = random.Random(seed)
    image = Image.new("RGBA", (w + 2, h + 2))
    d = ImageDraw.Draw(image)
    for row in range(max(2, h // 4)):
        y = h - 1 - row * 4
        half = (w / 2) * (1 - row * 4 / h * 0.85)
        x = w / 2 - half
        while x < w / 2 + half - 2:
            size = g.randrange(4, 7)
            stone = ROCK[max(1, min(4, int(4.6 - x / w * 3 + g.random() * 0.7)))]
            d.ellipse([x, y - 4, x + size, y], fill=stone, outline=INK)
            x += size - 1
    return image


def tent(w, h, cloth):
    lit, dark, seam = cloth
    image = Image.new("RGBA", (w + 3, h + 3))
    d = ImageDraw.Draw(image)
    m = w * 0.45
    d.polygon([(1, h), (m, 2), (w, h)], fill=dark, outline=INK)
    d.polygon([(2, h - 1), (m, 4), (m - 1, h - 1)], fill=lit)
    d.polygon([(m - 2, h), (m, h * 0.45), (m + 3, h)], fill=(16, 13, 13))
    d.line([(m, 3), (w - 1, h - 1)], fill=seam)
    d.point((m, 0), fill=(250, 195, 110))
    d.point((m, 1), fill=(92, 70, 44))
    return image


def house(w, h, roof):
    lit, slope, seam = roof
    image = Image.new("RGBA", (w + 3, h + 7))
    d = ImageDraw.Draw(image)
    half = h // 2
    d.rectangle([2, half + 3, w, h + 5], fill=(150, 132, 102), outline=INK)
    d.line([(w - 1, half + 5), (w - 1, h + 4)], fill=(104, 88, 66))
    eaves = [(0, half + 4), (4, 1), (w - 2, 1), (w + 2, half + 4)]
    d.polygon(eaves, fill=slope, outline=INK)
    for x in range(4, w - 1, 3):
        d.line([(x, 3), (x - 1, half + 2)], fill=seam)
    d.line([(5, 2), (w - 3, 2)], fill=lit)
    d.rectangle([w // 2 - 1, h, w // 2 + 1, h + 5], fill=(48, 32, 22))
    d.point((5, h + 1), fill=(250, 195, 110))
    return image


def ring_of(count, gap=(1.35, 1.8)):
    """Points of the fence round the camp, but for its gate."""
    for k in range(count):
        a = k / count * math.tau
        if not gap[0] < a < gap[1]:
            yield 48 + math.cos(a) * 41, 52 + math.sin(a) * 27, math.sin(a) >= 0


def camp_mark(fenced=False):
    """The camp: a half ring of tents about the red alehouse, open to the
    south, with the bog at its back. `fenced` is once the palisade stands."""
    image = worn_ground(41, 28, (98, 72, 46), 1)
    d = ImageDraw.Draw(image)
    if fenced:
        for x, y, front in ring_of(40):
            if not front:
                d.rectangle([x - 1, y - 9, x + 1, y], fill=(106, 76, 48), outline=INK)
    else:
        for x, y, w in [(20, 27, 13), (37, 21, 17), (59, 23, 14), (75, 30, 12)]:
            d.ellipse([x - w / 2, y - 3, x + w / 2, y + 3], fill=(44, 62, 62), outline=(58, 66, 40))
            d.line([(x - w / 4, y - 1), (x + 1, y - 1)], fill=(92, 120, 116))
            for k in (-1, 1):
                d.line([(x + k * w / 2, y + 2), (x + k * w / 2, y - 4)], fill=(120, 116, 64))
    tents = [
        (30, 44, 20, 14, CANVAS),
        (52, 41, 24, 17, RED),
        (70, 49, 18, 13, OCHRE),
        (24, 59, 19, 14, OCHRE),
        (66, 65, 21, 15, CANVAS),
        (40, 70, 18, 12, CANVAS),
    ]
    if not fenced:
        tents += [
            (11, 50, 12, 9, CANVAS),
            (86, 60, 12, 9, OCHRE),
            (20, 74, 12, 9, OCHRE),
            (81, 76, 13, 9, CANVAS),
        ]
    for x, y, w, h, cloth in tents:
        if w > 13:  # the small ones stand out on the grass
            shade(image, x, y, w / 2 + 2, 3)
        put(image, tent(w, h, cloth), x, y)
    d = ImageDraw.Draw(image)
    d.ellipse([43, 53, 52, 58], fill=(50, 40, 34), outline=INK)
    d.polygon([(45, 55), (47, 47), (50, 55)], fill=(250, 150, 50))
    d.polygon([(46, 55), (48, 51), (49, 55)], fill=(255, 236, 150))
    if fenced:
        for x, y, front in ring_of(40):
            if front:
                d.rectangle([x - 1, y - 8, x + 1, y + 1], fill=(128, 92, 56), outline=INK)
    return image


def town_mark():
    """The town the camp becomes when the line is ended: walled, roofed."""
    image = worn_ground(43, 29, (112, 92, 56), 4)
    d = ImageDraw.Draw(image)

    def wall(front):
        for x, y, ahead in ring_of(56, (1.4, 1.75)):
            if ahead == front:
                d.rectangle([x - 2, y - 8, x + 2, y + 1], fill=(124, 120, 112))
                d.line([(x - 2, y - 8), (x + 1, y - 8)], fill=(156, 152, 142))
                d.line([(x - 2, y + 1), (x + 2, y + 1)], fill=INK)

    wall(False)
    houses = [
        (30, 40, 17, 12, THATCH),
        (66, 39, 18, 12, SLATE),
        (22, 54, 16, 11, SLATE),
        (74, 54, 16, 11, THATCH),
        (32, 68, 18, 12, THATCH),
        (65, 69, 18, 12, SLATE),
        (49, 53, 22, 16, SLATE),
    ]
    for x, y, w, h, roof in houses:
        shade(image, x + 2, y, w / 2 + 2, 3)
        put(image, house(w, h, roof), x, y)
    d = ImageDraw.Draw(image)
    wall(True)
    return image


def village_mark():
    """The village on the road: thatch, a forge, and strips to the north."""
    image = worn_ground(40, 26, (104, 96, 54), 9, 215)
    d = ImageDraw.Draw(image)
    strips = [(12, 30, (150, 128, 66)), (30, 27, (74, 96, 52)), (48, 26, (112, 82, 50)), (66, 29, (140, 146, 72))]
    for x, y, earth in strips:
        d.polygon([(x + 3, y - 7), (x + 19, y - 7), (x + 17, y + 7), (x, y + 7)], fill=earth)
        for k in range(4):
            line = tuple(int(v * 0.74) for v in earth)
            d.line([(x + 6 + k * 4, y - 6), (x + 3 + k * 4, y + 6)], fill=line)
        d.line([(x, y + 8), (x + 17, y + 8)], fill=(40, 58, 34))
    # The street goes through it, as the road does.
    d.line([(8, 60), (34, 56), (62, 57), (90, 53)], fill=(150, 124, 80), width=4)
    houses = [
        (22, 49, 19, 12, THATCH),
        (46, 48, 21, 13, THATCH),
        (71, 47, 17, 11, SLATE),
        (30, 71, 16, 11, THATCH),
        (63, 72, 17, 11, THATCH),
    ]
    for x, y, w, h, roof in houses:
        shade(image, x + 2, y, w / 2 + 2, 3)
        put(image, house(w, h, roof), x, y)
    d = ImageDraw.Draw(image)
    d.ellipse([43, 61, 51, 65], fill=(74, 108, 116), outline=(52, 70, 54))
    for k, (x, y) in enumerate([(73, 31), (75, 27), (78, 23), (82, 20)]):    # the forge is lit
        d.ellipse([x - 2 - k, y - 1 - k, x + 2 + k, y + 2], fill=(176, 172, 164, 150 - 30 * k))
    return image


def field_mark(kind, seed, thin=200):
    """A burial ground: what stands on it, by its kind."""
    g = random.Random(seed)
    earth = {
        "cairns": (86, 84, 52),
        "barrows": (78, 80, 44),
        "maze": (70, 70, 44),
        "deep": (58, 48, 40),
    }[kind]
    image = worn_ground(40, 30, earth, seed, thin)
    great = kind in ("maze", "deep")
    want, apart = (14, 14) if kind == "cairns" else (12, 13)
    spots = [(48.0, 62.0, 1.0)] if great else []
    for _ in range(4000):
        x, y = g.uniform(13, 83), g.uniform(27, 78)
        if ((x - 48) / 37) ** 2 + ((y - 53) / 27) ** 2 > 1:
            continue
        if great and math.hypot((x - 48) * 0.75, (y - 54) * 1.1) < 24:
            continue
        if all(math.hypot((x - a) * 0.8, (y - b) * 1.25) > apart for a, b, _ in spots):
            spots.append((x, y, g.random() ** 2))
        if len(spots) == want:
            break
    for n, (x, y, size) in enumerate(sorted(spots, key=lambda s: s[1])):
        if kind == "cairns":
            w = int(10 + 8 * size)
            what = cairn(w, int(w * 0.8), seed * 50 + n)
        else:
            middle_one = great and (x, y) == (48.0, 62.0)
            w = 42 if middle_one else int(15 + 9 * size)
            what = mound(
                w,
                int(w * 0.58),
                seed * 50 + n,
                DARK if kind == "deep" else TURF,
                middle_one or size > 0.4 or n % 3 == 0,
                (190, 58, 30) if kind == "deep" else None,
            )
        shade(image, x + 2, y, w / 2 + 1, 3)
        put(image, what, min(max(x, what.width / 2 + 1), FRAME[0] - what.width / 2 - 1), y)
    return image


def lone_mark(count):
    """A cairn or a few on the open moor, with no camp's trail to them."""
    image = Image.new("RGBA", FRAME)
    spots = {
        1: [(48, 58, 21)],
        2: [(36, 51, 16), (61, 63, 19)],
        3: [(31, 48, 14), (48, 58, 18), (69, 67, 15)],
    }[count]
    for n, (x, y, w) in enumerate(spots):
        shade(image, x + 3, y, w / 2 + 3, 4)
        put(image, cairn(w, int(w * 0.85), 900 + count * 10 + n), x, y)
    return image


# The kinds of the region's twelve fields, as data/region.ron has them.
KINDS = ["cairns", "cairns", "barrows", "barrows", "cairns", "barrows", "cairns", "barrows",
         "maze", "barrows", "maze", "deep"]  # fmt: skip


def draw_marks():
    frames = [camp_mark()]
    frames += [field_mark(kind, i) for i, kind in enumerate(KINDS)]
    # These stand in woods and among peaks that were drawn without them.
    frames += [
        field_mark(kind, 20 + i, 255)
        for i, kind in enumerate(["cairns", "barrows", "maze", "deep"])
    ]
    frames.append(town_mark())
    frames += [lone_mark(count) for count in (1, 2, 3)]
    frames.append(village_mark())
    frames.append(camp_mark(fenced=True))
    w, h = FRAME
    sheet = Image.new("RGBA", (w * 6, h * 4))
    for i, frame in enumerate(frames):
        sheet.paste(frame, (i % 6 * w, i // 6 * h))
    a = np.array(sheet).astype("f4")
    a[..., :3] *= 0.95
    return Image.fromarray(a.astype("u1"))


# ---- the lone tombs


def standing(d, x, y, w, h):
    lit = [(x - w / 2, y), (x - w / 2 + 1, y - h + 2), (x, y - h), (x + w / 2 - 1, y - h + 1)]
    d.polygon([*lit, (x + w / 2, y)], fill=(124, 120, 112), outline=INK)
    d.line([(x + w / 2 - 2, y - 1), (x + w / 2 - 2, y - h + 3)], fill=(72, 70, 70))


def long_howe():
    """A barrow like a barn, with two rows of stones to its door."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 57, 41, 7)
    put(image, mound(76, 25, 5, door=False), 48, 57)
    d = ImageDraw.Draw(image)
    d.polygon([(43, 57), (45, 47), (54, 47), (57, 57)], fill=(66, 52, 36), outline=INK)
    for n in range(3):
        standing(d, 41 - n * 3, 62 + n * 6, 5, 8 + n)
        standing(d, 58 + n * 3, 62 + n * 6, 5, 8 + n)
    return image


def leaning_table():
    """Four stones and a fallen roof before a low rise."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 46, 34, 6)
    put(image, mound(64, 17, 21, door=False), 48, 46)
    shade(image, 50, 66, 25, 5)
    d = ImageDraw.Draw(image)
    d.rectangle([34, 48, 62, 64], fill=(14, 12, 12))
    for x, h in ((31, 20), (42, 17), (55, 18), (65, 22)):
        standing(d, x, 66, 8, h)
    slab = [(21, 47), (27, 38), (70, 33), (77, 41), (70, 46), (29, 52)]
    d.polygon(slab, fill=(140, 136, 126), outline=INK)
    d.line([(29, 50), (70, 44)], fill=(82, 80, 79), width=2)
    return image


def reed_ring():
    """A round hill in standing water with stones set about it."""
    image = worn_ground(42, 27, (44, 62, 62), 33, 210)
    d = ImageDraw.Draw(image)
    ring = [k / 11 * 2 * math.pi + 0.2 for k in range(11)]
    for a in (a for a in ring if math.sin(a) < 0):
        standing(d, 48 + math.cos(a) * 36, 52 + math.sin(a) * 19, 6, 12)
    shade(image, 50, 57, 24, 6)
    put(image, mound(44, 26, 8), 48, 58)
    d = ImageDraw.Draw(image)
    for a in (a for a in ring if math.sin(a) >= 0):
        standing(d, 48 + math.cos(a) * 36, 54 + math.sin(a) * 19, 6, 12)
    return image


def shut_door():
    """A doorway in a hill, walled up twice."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 62, 32, 7)
    image.alpha_composite(mound(62, 42, 12, door=False), (15, 21))
    d = ImageDraw.Draw(image)
    d.rectangle([38, 41, 58, 63], fill=(116, 112, 104), outline=INK)
    d.rectangle([35, 36, 61, 41], fill=(150, 145, 132), outline=INK)
    for row in range(5):
        for x in range(41 + row % 2 * 2, 55, 5):
            d.rectangle([x, 44 + row * 4, x + 3, 46 + row * 4], fill=(82, 76, 70))
    standing(d, 28, 68, 7, 16)
    standing(d, 68, 68, 7, 18)
    return image


def coin_well():
    """Silver round the dip in the crown of the hill."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 59, 35, 9)
    d = ImageDraw.Draw(image)
    for x, y in ((12, 46), (24, 37), (72, 37), (84, 46)):
        standing(d, x, y, 7, 12)
    put(image, mound(66, 32, 81, door=False), 48, 61)
    d.ellipse((30, 30, 66, 45), fill=TURF[1], outline=INK)
    d.ellipse((32, 29, 64, 42), fill=TURF[4], outline=INK)
    d.ellipse((36, 31, 60, 39), fill=(14, 12, 12))
    d.arc((36, 31, 60, 39), 185, 345, fill=ROCK[2], width=2)
    for x, y in ((33, 39), (39, 43), (46, 41), (53, 44), (61, 40), (58, 31)):
        d.ellipse((x - 3, y - 2, x + 3, y + 2), fill=SNOW[1], outline=INK)
        d.line((x - 1, y - 1, x + 1, y - 1), fill=SNOW[3])
    for x, y in ((16, 62), (29, 70), (67, 70), (80, 62)):
        standing(d, x, y, 8, 13)
    return image


def split_howe():
    """The trees lean away from a crack that parts even the turf."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 60, 41, 7)
    put(image, mound(80, 28, 82, door=False), 48, 60)
    for side in (-1, 1):
        tree = pine(82 + side).rotate(-24 * side, expand=True)
        put(image, tree, 48 + side * 15, 41)
        put(image, oak(OAK, 86 + side), 48 + side * 28, 45)
    d = ImageDraw.Draw(image)
    crack = [(46, 32), (41, 43), (47, 49), (38, 60), (45, 70)]
    d.line(crack, fill=ROCK[5], width=3)
    d.polygon([*crack, (46, 61), (55, 48), (48, 42), (51, 35)], fill=(12, 11, 10))
    for k in range(3):
        for side in (-1, 1):
            standing(d, 46 + side * (13 + 4 * k), 60 + 6 * k, 6, 8 + k)
    return image


def upside_down_hill():
    """Square terraces with steps down the middle."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 65, 41, 7)
    d = ImageDraw.Draw(image)
    g = random.Random(86)
    for i in range(4):
        x, y = 9 + 7 * i, 66 - 9 * i
        d.polygon([(x, y), (x + 5, y - 12), (91 - x, y - 12), (96 - x, y)], fill=INK)
        for j in range(1, 12):
            edge = x + 1 + j // 2
            for u in range(edge, 97 - edge):
                light = 3 - (u > 44) - (u > 69 - 3 * i) + (j > 9)
                d.point((u, y - j), fill=TURF[min(4, int(light + g.uniform(-0.2, 1.1)))])
    doorway(d, 48, 47, 13, 11)
    for i in range(6):
        x, y = 41 - i, 47 + i * 4
        d.rectangle((x, y, 96 - x, y + 3), fill=ROCK[3], outline=INK)
        d.line((x + 1, y + 1, 95 - x, y + 1), fill=ROCK[5])
    for x in (24, 72):
        standing(d, x, 69, 7, 15)
    return image


def king_on_the_post():
    """Four stones before the crowned seat."""
    image = worn_ground(39, 23, (52, 62, 48), 83)
    shade(image, 50, 60, 35, 7)
    put(image, mound(64, 37, 84, door=False), 48, 60)
    d = ImageDraw.Draw(image)
    d.ellipse((26, 53, 70, 67), fill=(16, 14, 14), outline=INK)
    d.rectangle((42, 42, 54, 61), fill=ROCK[3], outline=INK)
    d.rectangle((43, 43, 46, 59), fill=ROCK[4])
    d.rectangle((38, 40, 58, 45), fill=ROCK[5], outline=INK)
    d.polygon([(39, 40), (37, 30), (44, 35), (48, 26), (52, 35), (59, 30), (57, 40)],
              fill=(196, 160, 72), outline=INK)
    for x, y in ((19, 62), (32, 72), (64, 72), (77, 62)):
        standing(d, x, y, 9, 20)
    return image


def long_drop():
    """Four cuts in the lintel above a leaded door between two bare stones."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 66, 37, 7)
    put(image, mound(66, 48, 85, DARK, door=False), 48, 66)
    d = ImageDraw.Draw(image)
    for x in (21, 75):
        stone(d, x, 69, 10, 28, SNOW[1], ROCK[3])
    d.rectangle((33, 36, 63, 66), fill=ROCK[4], outline=INK)
    d.rectangle((37, 40, 59, 66), fill=SLATE[2], outline=INK)
    for y in (46, 56):
        d.rectangle((39, y, 57, y + 3), fill=SLATE[0], outline=INK)
    d.line((48, 41, 48, 65), fill=INK)
    d.rectangle((30, 30, 66, 40), fill=ROCK[5], outline=INK)
    for x in (36, 44, 52, 60):
        d.line([(x - 2, 33), (x, 37), (x + 2, 33)], fill=INK, width=2)
    return image


def draw_tombs():
    w, h = FRAME
    tombs = (long_howe, leaning_table, reed_ring, shut_door, coin_well, split_howe,
             upside_down_hill, king_on_the_post, long_drop)
    sheet = Image.new("RGBA", (w * 6, h * 2))
    for i, draw in enumerate(tombs):
        sheet.paste(draw(), (i % 6 * w, i // 6 * h))
    a = np.array(sheet).astype("f4")
    a[..., :3] *= 0.95
    return Image.fromarray(a.astype("u1"))


def counting_stones():
    """Twelve in a ring and a taller one in the middle."""
    image = worn_ground(32, 18, (84, 86, 48), 9)
    at = [(48 + np.cos(k / 6 * np.pi + 0.1) * 33, 52 + np.sin(k / 6 * np.pi + 0.1) * 18, 13 + k % 3 * 2) for k in range(12)]
    for x, y, high in sorted([*at, (48, 54, 23)], key=lambda p: p[1]):
        shade(image, x + 3, y, 5, 2)
        standing(ImageDraw.Draw(image), x, y, 6, high)
    return image


def toll_tower():
    """Three walls, broken off at the top, and the fourth in the grass."""
    image = Image.new("RGBA", FRAME)
    shade(image, 52, 65, 27, 6)
    d = ImageDraw.Draw(image)
    # The inside of the back wall, between the two that stand.
    back = [(36, 58), (36, 27), (41, 22), (45, 29), (49, 26), (53, 33), (60, 31), (60, 58)]
    d.polygon(back, fill=(70, 69, 72), outline=INK)
    for y in range(34, 58, 5):
        d.line([(37, y), (59, y)], fill=(56, 55, 59))
    d.rectangle([45, 36, 48, 42], fill=(18, 18, 18))
    d.polygon([(30, 64), (30, 25), (36, 22), (37, 58), (36, 64)], fill=(126, 122, 114), outline=INK)
    d.polygon([(60, 58), (60, 32), (66, 38), (67, 64), (61, 64)], fill=(104, 101, 97), outline=INK)
    for y in range(31, 62, 5):
        d.line([(31, y), (35, y)], fill=(94, 91, 86))
        if y > 40:
            d.line([(62, y), (65, y)], fill=(78, 76, 74))
    for x, y in ((40, 65), (46, 68), (53, 66), (71, 66), (75, 63), (25, 66)):
        d.polygon([(x - 3, y), (x - 2, y - 4), (x + 2, y - 5), (x + 4, y)], fill=(124, 120, 112), outline=INK)
    # Somebody has had a fire there.
    d.line([(48, 58), (47, 52), (49, 45), (47, 38), (50, 30), (49, 21), (52, 13)], fill=(150, 148, 144, 130), width=2)
    d.polygon([(45, 60), (47, 55), (48, 57), (50, 53), (52, 60)], fill=(226, 120, 40))
    d.line([(48, 59), (49, 57)], fill=(250, 210, 110))
    return image


def draw_landmarks():
    w, h = FRAME
    sheet = Image.new("RGBA", (w * 2, h))
    for i, draw in enumerate((counting_stones, toll_tower)):
        sheet.paste(draw(), (i * w, 0))
    a = np.array(sheet).astype("f4")
    a[..., :3] *= 0.95
    return Image.fromarray(a.astype("u1"))


# ---- the kept houses


def stone(d, x, y, w, h, lit=(124, 120, 112), dark=(72, 70, 70)):
    side = [(x - w / 2, y), (x - w / 2 + 1, y - h + 2), (x, y - h), (x + w / 2 - 1, y - h + 1)]
    d.polygon([*side, (x + w / 2, y)], fill=lit, outline=INK)
    d.line([(x + w / 2 - 2, y - 1), (x + w / 2 - 2, y - h + 3)], fill=dark)


def doorway(d, x, y, w, h, frame=(150, 145, 132)):
    """A black way in with a lintel over it, its sill at y."""
    d.rectangle([x - w / 2, y - h, x + w / 2, y], fill=(14, 12, 12), outline=INK)
    d.rectangle([x - w / 2 - 2, y - h - 4, x + w / 2 + 2, y - h], fill=frame, outline=INK)


def reckoning_house():
    """A hill cut off level, and two stones of one height."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 58, 33, 6)
    d = ImageDraw.Draw(image)
    d.polygon([(16, 58), (25, 38), (71, 38), (80, 58)], fill=(74, 84, 46), outline=INK)
    d.polygon([(25, 38), (71, 38), (73, 43), (23, 43)], fill=(108, 116, 66))
    d.line([(20, 51), (76, 51)], fill=(56, 62, 38))
    doorway(d, 48, 58, 9, 10)
    for x in (24, 72):
        stone(d, x, 71, 8, 23)
        d.rectangle([x - 5, 46, x + 5, 49], fill=(150, 145, 132), outline=INK)
    return image


def otter_weirs():
    """A wet hill with a stream that goes into it."""
    image = worn_ground(40, 26, (46, 62, 50), 61, 190)
    shade(image, 52, 50, 28, 6)
    image.alpha_composite(mound(52, 30, 62, door=False), (26, 22))
    d = ImageDraw.Draw(image)
    d.polygon([(43, 52), (44, 41), (52, 38), (60, 41), (61, 52)], fill=(12, 16, 18), outline=INK)
    bed = [(44, 52), (60, 52), (56, 60), (42, 66), (34, 74), (28, 86), (10, 86), (17, 72), (30, 62), (42, 57)]
    d.polygon(bed, fill=(52, 82, 94))
    for k, x in enumerate((50, 44, 32, 22)):
        y = (55, 62, 68, 79)[k]
        d.line([(x - 5, y), (x + 5, y - 1)], fill=(142, 172, 176))
    for x, y in ((30, 60), (59, 64), (38, 76), (12, 71)):
        d.ellipse([x - 4, y - 3, x + 4, y + 2], fill=(112, 112, 104), outline=INK)
    # One of those who live there, on the bank.
    d.line([(66, 65), (73, 62), (77, 64)], fill=(74, 48, 30), width=3)
    d.point((78, 62), fill=(74, 48, 30))
    return image


def round_hearth():
    """A hill like a loaf in a ring of stones, with a breath of smoke."""
    image = worn_ground(36, 25, (92, 86, 46), 63)
    d = ImageDraw.Draw(image)
    ring = [k / 12 * 2 * math.pi + 0.26 for k in range(12)]
    for a in (a for a in ring if math.sin(a) < 0):
        stone(d, 48 + math.cos(a) * 34, 56 + math.sin(a) * 20, 5, 7)
    shade(image, 50, 62, 25, 5)
    put(image, mound(48, 32, 64, door=False), 48, 63)
    d = ImageDraw.Draw(image)
    d.polygon([(40, 63), (41, 53), (48, 49), (55, 53), (56, 63)], fill=(26, 14, 10), outline=INK)
    d.polygon([(43, 63), (45, 57), (48, 54), (51, 57), (53, 63)], fill=(196, 92, 34))
    d.line([(47, 33), (46, 27), (49, 20), (47, 13), (50, 6)], fill=(170, 166, 158, 120), width=3)
    for a in (a for a in ring if math.sin(a) >= 0 and abs(math.cos(a)) > 0.3):
        stone(d, 48 + math.cos(a) * 34, 58 + math.sin(a) * 20, 5, 7)
    return image


def blind_workings():
    """Spoil with grass on it, and a timbered hole that has fallen in."""
    image = worn_ground(38, 26, (96, 84, 62), 65, 200)
    for x, y, w, h in ((24, 48, 34, 22), (72, 46, 38, 25), (76, 70, 26, 14)):
        shade(image, x + 3, y, w / 2 + 2, 4)
        d = ImageDraw.Draw(image)
        d.polygon([(x - w / 2, y), (x - w / 6, y - h), (x + w / 7, y - h + 2), (x + w / 2, y)], fill=(122, 108, 84), outline=INK)
        d.polygon([(x + w / 7, y - h + 2), (x + w / 2, y), (x + 2, y)], fill=(86, 76, 62))
        for k in range(5):
            d.point((x - w / 4 + k * 4, y - 3 - k % 3 * 4), fill=(66, 58, 48))
    d = ImageDraw.Draw(image)
    d.ellipse([28, 50, 64, 72], fill=(68, 56, 42), outline=INK)
    d.ellipse([33, 54, 60, 70], fill=(10, 8, 8))
    d.line([(30, 60), (52, 47)], fill=(128, 92, 54), width=3)
    d.line([(61, 66), (52, 47)], fill=(104, 74, 44), width=3)
    d.line([(38, 70), (57, 58)], fill=(112, 80, 48), width=2)
    return image


def nine_pipes():
    """A hill with nine mouths, each lower than the last."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 64, 38, 7)
    put(image, mound(76, 44, 67, door=False), 48, 65)
    d = ImageDraw.Draw(image)
    for k in range(9):
        x, top = 23 + k * 6, 36 + k * 2.3
        d.rectangle([x - 2, top, x + 2, 63], fill=(136, 130, 116), outline=INK)
        d.ellipse([x - 2, top - 2, x + 2, top + 3], fill=(10, 9, 9))
    for k in range(3):
        y = 14 + k * 7
        d.arc([52 + k * 4, y, 88, y + 9], 190, 330, fill=(206, 204, 190, 150))
    return image


def nine_doors():
    """A gate, and a gate behind it, and one behind that."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 72, 36, 6)
    image.alpha_composite(mound(70, 54, 69, door=False), (13, 14))
    d = ImageDraw.Draw(image)
    for y, w, h, tone in ((42, 14, 13, 0.75), (55, 21, 16, 0.88), (72, 30, 20, 1.0)):
        lit = tuple(int(c * tone) for c in (146, 140, 128))
        d.rectangle([48 - w, y - h, 48 + w, y], fill=lit, outline=INK)
        for row in range(1, h // 5 + 1):
            d.line([(49 - w, y - row * 5), (47 + w, y - row * 5)], fill=tuple(int(c * 0.72) for c in lit))
        d.rectangle([48 - w / 3, y - h * 0.68, 48 + w / 3, y], fill=(14, 12, 12), outline=INK)
    return image


def long_tally():
    """A straight bank with a nick for each of something."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 64, 42, 6)
    d = ImageDraw.Draw(image)
    d.polygon([(5, 63), (10, 45), (86, 37), (92, 56), (88, 59)], fill=(82, 90, 50), outline=INK)
    d.polygon([(10, 45), (86, 37), (87, 42), (9, 50)], fill=(118, 124, 70))
    for k in range(13):
        x = 13 + k * 5.7
        y = 45 - k * 0.6
        deep = 15 if k % 5 == 4 else 9
        d.polygon([(x - 2, y - 1), (x + 2, y - 1), (x, y + deep)], fill=(38, 34, 26))
    doorway(d, 83, 60, 7, 9)
    return image


def hushed_house():
    """A low mound under pines, and nothing moving."""
    image = worn_ground(38, 27, (58, 56, 38), 71, 190)

    def pine(x, y, h):
        shade(image, x + 2, y, h / 5, 2)
        d = ImageDraw.Draw(image)
        d.line([(x, y), (x, y - 5)], fill=(60, 42, 30), width=2)
        for k in range(3):
            w, top = h * (0.27 - k * 0.06), y - 4 - k * h * 0.26
            d.polygon([(x - w, top), (x + w, top), (x, top - h * 0.42)], fill=(30 + k * 7, 48 + k * 9, 36 + k * 5), outline=INK)

    for x, y, h in ((18, 45, 32), (36, 36, 30), (60, 35, 33), (79, 46, 34)):
        pine(x, y, h)
    shade(image, 50, 62, 25, 5)
    put(image, mound(48, 22, 72, door=False), 48, 62)
    d = ImageDraw.Draw(image)
    d.rectangle([37, 50, 59, 53], fill=(150, 145, 132), outline=INK)
    d.rectangle([41, 53, 55, 62], fill=(14, 12, 12), outline=INK)
    for x, y, h in ((12, 72, 34), (84, 73, 36)):
        pine(x, y, h)
    return image


def long_muster():
    """Stones in twos that have marched up to a hill."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 40, 32, 6)
    put(image, mound(62, 30, 73, door=False), 48, 40)
    d = ImageDraw.Draw(image)
    doorway(d, 48, 40, 9, 11)
    d.polygon([(44, 42), (52, 42), (66, 84), (30, 84)], fill=(104, 92, 60, 150))
    for n in range(5):
        for side in (-1, 1):
            stone(d, 48 + side * (9 + n * 4), 46 + n * 9, 4 + n * 0.8, 9 + n * 2.4)
    return image


def linen_house():
    """A ring of pale stones round a hill with a path wound about it."""
    image = worn_ground(38, 26, (74, 78, 46), 75)
    pale = ((214, 210, 196), (150, 146, 136))
    d = ImageDraw.Draw(image)
    ring = [k / 14 * 2 * math.pi + 0.22 for k in range(14)]
    for a in (a for a in ring if math.sin(a) < 0):
        stone(d, 48 + math.cos(a) * 37, 55 + math.sin(a) * 21, 5, 9, *pale)
    shade(image, 50, 63, 27, 5)
    put(image, mound(52, 36, 76, door=False), 48, 64)
    d = ImageDraw.Draw(image)
    turn = [k / 40 * 4 * math.pi + 0.9 for k in range(41)]
    path = [(48 + math.cos(a) * (24 - k * 0.5), 53 - k * 0.45 + math.sin(a) * (9 - k * 0.18)) for k, a in enumerate(turn)]
    for (ax, ay), (bx, by), a in zip(path, path[1:], turn):
        if math.sin(a) > -0.15:
            d.line([(ax, ay), (bx, by)], fill=(196, 188, 160), width=2)
    doorway(d, 48, 64, 7, 8, pale[0])
    for a in (a for a in ring if math.sin(a) >= 0 and abs(math.cos(a)) > 0.25):
        stone(d, 48 + math.cos(a) * 37, 57 + math.sin(a) * 21, 5, 9, *pale)
    return image


def weeping_walk():
    """A dark hill, and wet stones round it, and water before the door."""
    image = worn_ground(40, 27, (44, 50, 54), 77, 210)
    dark = ((88, 94, 100), (50, 54, 62))
    d = ImageDraw.Draw(image)
    ring = [k / 9 * 2 * math.pi + 0.35 for k in range(9)]
    for a in (a for a in ring if math.sin(a) < 0):
        stone(d, 48 + math.cos(a) * 38, 54 + math.sin(a) * 21, 7, 17, *dark)
    shade(image, 50, 61, 28, 6)
    put(image, mound(54, 40, 78, DARK, door=False), 48, 62)
    d = ImageDraw.Draw(image)
    doorway(d, 48, 62, 9, 12, dark[0])
    d.ellipse([30, 63, 66, 75], fill=(38, 56, 68), outline=(24, 32, 40))
    d.line([(38, 68), (47, 67)], fill=(120, 146, 156))
    d.line([(50, 71), (59, 70)], fill=(96, 122, 134))
    for a in (a for a in ring if math.sin(a) >= 0 and abs(math.cos(a)) > 0.45):
        x, y = 48 + math.cos(a) * 38, 57 + math.sin(a) * 21
        stone(d, x, y, 7, 17, *dark)
        d.line([(x - 1, y - 14), (x - 1, y - 3)], fill=(150, 170, 178))
    return image


def low_court():
    """A great hill in two steps, with the drive of a palace."""
    image = Image.new("RGBA", FRAME)
    shade(image, 50, 58, 42, 8)
    image.alpha_composite(mound(84, 40, 79, door=False), (6, 17))
    image.alpha_composite(mound(52, 30, 80, door=False), (22, 6))
    d = ImageDraw.Draw(image)
    for k in range(9):
        x = 14 + k * 8.5
        d.rectangle([x - 3, 50 + abs(k - 4) * 0.4, x + 3, 57], fill=(120, 116, 106), outline=INK)
    d.polygon([(41, 58), (55, 58), (68, 87), (28, 87)], fill=(128, 118, 92), outline=INK)
    for y in (64, 71, 79):
        d.line([(40 - (y - 58) * 0.42, y), (56 + (y - 58) * 0.42, y)], fill=(92, 84, 66))
    d.rectangle([34, 36, 62, 41], fill=(168, 160, 138), outline=INK)
    d.polygon([(36, 36), (39, 30), (43, 34), (48, 27), (53, 34), (57, 30), (60, 36)], fill=(196, 160, 72), outline=INK)
    for x in (37, 59):
        d.rectangle([x - 3, 41, x + 3, 58], fill=(146, 140, 124), outline=INK)
    d.rectangle([40, 41, 56, 58], fill=(12, 10, 12), outline=INK)
    return image


def draw_houses():
    w, h = FRAME
    houses = (reckoning_house, otter_weirs, round_hearth, blind_workings, nine_pipes, nine_doors,
              long_tally, hushed_house, long_muster, linen_house, weeping_walk, low_court)  # fmt: skip
    sheet = Image.new("RGBA", (w * 6, h * 2))
    for i, draw in enumerate(houses):
        sheet.paste(draw(), (i % 6 * w, i // 6 * h))
    a = np.array(sheet).astype("f4")
    a[..., :3] *= 0.95
    return Image.fromarray(a.astype("u1"))


def build():
    return {
        "country/houses.png": draw_houses(),
        "country/landmarks.png": draw_landmarks(),
        "country/land.png": draw_land(*read_country()),
        "country/marks.png": draw_marks(),
        "country/tombs.png": draw_tombs(),
    }
