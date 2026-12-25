"""The small places of the open country (rust spots.rs), for
`surface/spots.png`: a frame of 64 by 96 for each, in the order of
`Spot::ALL`, with the tile it stands on at the middle of the foot. The second
row is the same under the pointer.

Rebuild with `ONLY=spots python3 tools/art/build.py --extra`.
"""

from math import cos, pi, sin
from random import Random

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter

from landmarks import inked, rgb, stone

W, H = 64, 96
FOOT = H - 8


def ramp(*colours):
    return np.array([rgb(c) for c in colours], "f4")


ROCK = ramp("#2c3035", "#41474c", "#585e61", "#737876", "#90948c", "#aeb0a2")
BARK = ramp("#231a14", "#36281d", "#4c3a28", "#665036", "#836a48", "#a08760")
WOOD = ramp("#2b1d13", "#45301f", "#62452b", "#82603b", "#a37e50", "#c39d69")
TURF = ramp("#1d2a1c", "#2b3d24", "#3c532d", "#516a37", "#6b8343", "#8a9c56")
SOOT = ramp("#121112", "#1d1b1b", "#2a2727", "#393433", "#4a4441", "#5e5750")
PEAT = ramp("#17100c", "#241912", "#33241a", "#453224", "#584231", "#6d543f")
HAY = ramp("#4a3616", "#6b5020", "#8d6c2c", "#ae8a3b", "#cba850", "#e2c670")
SAND = ramp("#5c5238", "#7c704c", "#9a8d62", "#b7aa7c", "#cfc496", "#e4dbb4")
LEAF = ramp("#1f3320", "#2d4a27", "#406330", "#587c3a", "#759548", "#96ac5c")
WATER = ramp("#1a3440", "#24485a", "#326074", "#4a7c8d", "#7ba6ad", "#b8d2cc")


class Sheet:
    """One frame, painted from back to front with masks and light."""

    def __init__(self, seed):
        self.a = np.zeros((H, W, 4), "u1")
        self.rng = np.random.default_rng(seed)
        self.r = Random(seed)
        self.y, self.x = np.mgrid[0:H, 0:W].astype("f4")

    def shadow(self, wide, high=7, x=34, y=FOOT, dark=95):
        on = ((self.x - x) / wide) ** 2 + ((self.y - y) / high) ** 2 < 1
        on &= self.a[..., 3] == 0
        self.a[on] = (13, 17, 22, dark)

    def grain(self, wide, high):
        g = gaussian_filter(self.rng.normal(0, 1, (H, W)), (high, wide))
        return g / g.std()

    def fill(self, on, light, colours):
        k = np.clip((light * len(colours)).astype(int), 0, len(colours) - 1)
        self.a[on, :3] = colours[k][on]
        self.a[on, 3] = 255

    def shape(self, points, colours, light=0.55, grain=(1.2, 1.2), rough=0.05, slope=0.2, down=0.15):
        """A polygon, brighter to the upper left."""
        m = Image.new("L", (W, H))
        ImageDraw.Draw(m).polygon(points, fill=255)
        on = np.array(m) > 0
        if not on.any():
            return on
        ys, xs = np.nonzero(on)
        u = (self.x - xs.min()) / max(xs.max() - xs.min(), 1) - 0.5
        v = (self.y - ys.min()) / max(ys.max() - ys.min(), 1) - 0.5
        self.fill(on, light - u * slope - v * down + self.grain(*grain) * rough, colours)
        return on

    def ball(self, cx, cy, rx, ry, colours, light=0.55, rough=0.06, grain=(1, 1), over=None):
        """Something round, lit from the upper left."""
        u, v = (self.x - cx) / rx, (self.y - cy) / ry
        on = u**2 + v**2 < 1
        if over is not None:
            on &= over
        self.fill(on, light - u * 0.2 - v * 0.28 + self.grain(*grain) * rough, colours)
        return on

    def outline(self):
        """Ink round what is there so far."""
        self.a = np.array(inked(Image.fromarray(self.a)))

    def draw(self):
        image = Image.fromarray(self.a)
        return image, ImageDraw.Draw(image)

    def take(self, image):
        self.a = np.array(image)

    def logs(self, sticks, colours=WOOD, thick=3):
        """Round sticks: ink, body and a light along the top."""
        image, d = self.draw()
        for x, y, u, v in sticks:
            d.line((x, y, u, v), fill="#17120f", width=thick + 2)
            d.line((x, y, u, v), fill=tuple(int(c) for c in colours[2]), width=thick)
            d.line((x, y - 1, u, v - 1), fill=tuple(int(c) for c in colours[4]), width=1)
        self.take(image)

    def dots(self, spots):
        image, d = self.draw()
        for x, y, colour in spots:
            d.point((x, y), fill=colour)
        self.take(image)

    def tufts(self, places, colours=TURF):
        image, d = self.draw()
        for x, y in places:
            for n in range(4):
                lean = self.r.randint(-2, 2)
                c = tuple(int(v) for v in colours[self.r.randint(2, 5)])
                d.line((x + n - 2, y, x + n - 2 + lean, y - self.r.randint(3, 6)), fill=c)
        self.take(image)


def rocks(s, places, colours=ROCK, light=0.55):
    for x, y, rx, ry in places:
        s.ball(x, y, rx + 1, ry + 1, ramp("#17191b"), light)
        s.ball(x, y, rx, ry, colours, light + s.r.uniform(-0.06, 0.06), 0.05)


def ring(n, cx, cy, rx, ry, size, r):
    """Stones in a ring, the far ones first."""
    out = []
    for k in range(n):
        t = 2 * pi * k / n
        out.append((cx + cos(t) * rx, cy + sin(t) * ry, size + r.uniform(-0.6, 0.8), size * 0.75))
    return sorted(out, key=lambda p: p[1])


def old_camp():
    s = Sheet(11)
    s.shadow(28, 8, 32, 84, 70)
    # The bracken bed under what is left of the canvas.
    s.shape([(4, 80), (14, 72), (34, 73), (32, 84), (8, 87)], HAY, 0.36, (2, 0.7), 0.1)
    s.shape([(5, 74), (18, 45), (33, 71), (24, 66), (15, 69)], SAND, 0.42, (1, 3), 0.09, 0.4)
    s.shape([(20, 47), (31, 62), (27, 66), (24, 58)], SAND, 0.26, (1, 2), 0.05)
    s.outline()
    s.logs([(18, 42, 20, 82)], thick=2)
    s.logs([(8, 86, 26, 80)], thick=2)
    s.ball(46, 83, 9, 5, SOOT, 0.35, 0.12)
    rocks(s, ring(9, 46, 83, 11, 6, 2.8, s.r), SOOT + 28)
    s.logs([(42, 84, 51, 81)], SOOT, 2)
    s.tufts([(6, 90), (30, 89), (60, 78)])
    return s


def hide():
    s = Sheet(12)
    s.shadow(28, 8, 33, 86)
    s.shape([(10, 85), (13, 52), (53, 50), (57, 84)], PEAT, 0.12)
    s.logs([(10, 86, 13, 48), (55, 86, 52, 46), (9, 52, 56, 49)])
    image, d = s.draw()
    for row in range(8):
        y = 48 + row * 4.6
        if row == 3:
            continue
        for n in range(17):
            x = 10 + n * 2.8 + s.r.uniform(-1, 1)
            c = LEAF[s.r.randint(1, 5)] if s.r.random() < 0.8 else HAY[s.r.randint(1, 3)]
            d.line((x, y, x - s.r.randint(-3, 4), y + s.r.randint(5, 8)), fill="#141b14", width=3)
            d.line((x, y, x - s.r.randint(-3, 4), y + s.r.randint(4, 6)),
                   fill=tuple(int(v) for v in c), width=2)
    s.take(image)
    s.logs([(8, 62, 57, 60)], thick=2)
    s.tufts([(8, 89), (30, 90), (54, 89)])
    return s


def charcoal():
    s = Sheet(13)
    s.ball(32, 82, 31, 10, SOOT, 0.22, 0.13)
    s.a[(s.a[..., 3] > 0), 3] = 170
    body = s.ball(30, 79, 24, 30, SOOT, 0.5, 0.09, (1.5, 1), s.y < 84)
    turf = body & (s.y < 70 + s.grain(3, 1) * 3)
    s.fill(turf, 0.42 - (s.x - 30) / 90 - (s.y - 60) / 90 + s.grain(1, 1) * 0.08, TURF * 0.8)
    s.outline()
    s.ball(30, 51, 6, 3, SOOT, 0.05)
    # Raked open: the clamp shows what it was built of.
    s.shape([(36, 84), (39, 68), (50, 71), (56, 85)], SOOT, 0.08)
    s.logs([(41, 82, 52, 76), (40, 78, 50, 72), (44, 85, 57, 82)], SOOT, 3)
    s.logs([(6, 88, 22, 86), (8, 91, 24, 89)], WOOD, 3)
    s.dots([(s.r.randint(2, 61), s.r.randint(80, 92), "#0f0e0e") for _ in range(26)])
    return s


def trunk(s, cx, wide, top, colours=BARK, flare=1.5):
    """A thick old bole from its roots up to the crown."""
    up = (FOOT - s.y) / (FOOT - top)
    half = wide / 2 * (1 + (flare - 1) * np.clip(1 - up * 4, 0, 1) ** 2)
    on = (abs(s.x - cx) < half) & (s.y >= top) & (s.y < FOOT + 1 - abs(s.x - cx) * 0.12)
    u = (s.x - cx) / half
    ridges = s.grain(0.7, 5) * 0.11
    s.fill(on, 0.52 - u * 0.24 + ridges, colours)
    return on


def crown(s, balls, colours=LEAF):
    for x, y, r in balls:
        s.ball(x, y, r + 1, r * 0.85 + 1, ramp("#121c14"))
    for x, y, r in balls:
        s.ball(x, y, r, r * 0.85, colours, 0.5, 0.12, (1.1, 0.9))


def bee_tree():
    s = Sheet(14)
    s.shadow(26, 7, 36, 87)
    crown(s, [(14, 24, 13), (50, 23, 13), (32, 13, 13)])
    trunk(s, 32, 22, 22)
    s.logs([(25, 34, 14, 25), (39, 33, 50, 24)], BARK, 5)
    s.outline()
    crown(s, [(22, 15, 10), (42, 16, 11), (32, 24, 8)])
    # The split, with the comb shining in it.
    s.shape([(31, 47), (35, 51), (35, 66), (32, 71), (28, 64), (28, 52)], PEAT, 0.02)
    s.shape([(31, 51), (33, 54), (33, 63), (31, 66), (30, 58)], HAY, 0.62, (0.7, 0.7), 0.16)
    s.dots([(32, 72 + n, "#c98f2e") for n in range(5)] + [(31, 73, "#e8b850")])
    bees = [(20, 50), (24, 58), (41, 47), (44, 56), (38, 43), (22, 66), (47, 63), (40, 70), (17, 58)]
    s.dots([(x, y, "#1a1410") for x, y in bees] + [(x + 1, y, "#e3b341") for x, y in bees])
    s.tufts([(14, 90), (50, 89)])
    return s


def hollow_oak():
    s = Sheet(15)
    s.shadow(30, 8, 35, 87)
    crown(s, [(9, 26, 10), (55, 22, 10), (32, 10, 11), (20, 16, 10), (45, 14, 10)], LEAF * 0.92)
    trunk(s, 32, 36, 26, BARK + 8, 1.45)
    s.logs([(20, 36, 9, 26), (44, 35, 55, 24), (32, 30, 32, 16)], BARK, 7)
    s.outline()
    crown(s, [(14, 18, 8), (50, 15, 8)])
    s.shape([(31, 48), (39, 56), (41, 86), (24, 87), (25, 58)], PEAT, 0.03, rough=0.02)
    s.shape([(27, 84), (32, 80), (39, 83), (40, 87), (26, 88)], HAY, 0.3, (1, 0.6), 0.12)
    image, d = s.draw()
    d.line([(31, 47), (39, 55), (42, 86)], fill="#a08760", width=1)
    s.take(image)
    s.tufts([(8, 90), (56, 89), (46, 91)])
    return s


def den():
    s = Sheet(16)
    s.shadow(31, 8, 33, 86)
    s.ball(32, 86, 31, 36, PEAT, 0.62, 0.1, (1.4, 1), s.y < 89)
    top = (s.a[..., 3] == 255) & (s.y < 64 + s.grain(3, 1) * 3)
    s.fill(top, 0.55 - (s.x - 32) / 110 - (s.y - 55) / 80 + s.grain(1, 1) * 0.09, TURF)
    s.outline()
    s.ball(31, 82, 15, 15, SOOT, 0.02, 0.01, over=s.y < 88)
    s.logs([(14, 72, 24, 65), (24, 65, 38, 64), (38, 64, 48, 74), (44, 66, 53, 84), (17, 69, 9, 84)], BARK, 3)
    bone = "#d8cfb4"
    image, d = s.draw()
    for x, y, u, v in ((8, 90, 15, 88), (46, 91, 53, 89), (22, 92, 27, 91)):
        d.line((x, y + 1, u, v + 1), fill="#1c1713", width=2)
        d.line((x, y, u, v), fill=bone, width=1)
        d.point([(x, y - 1), (u, v + 1)], fill=bone)
    s.take(image)
    return s


def coins(s, places):
    s.dots([(x, y + 1, "#2a2418") for x, y in places])
    s.dots([(x, y, s.r.choice(["#d9d6c4", "#c9a24a", "#b87a48"])) for x, y in places])
    s.dots([(x + 1, y, "#8f8a78") for x, y in places])


def boundary():
    s = Sheet(17)
    s.take(stone(21, 40, 21, 3))
    s.shadow(20, 6, 36, 88)
    image, d = s.draw()
    d.line((34, 52, 32, 84), fill="#23272b", width=1)
    d.line((35, 52, 33, 84), fill="#9ea198", width=1)
    # Two marks that nobody can read any more.
    d.line([(26, 66), (29, 61), (29, 70), (26, 66)], fill="#2a2e32")
    d.line([(37, 62), (41, 62), (39, 69)], fill="#2a2e32")
    s.take(image)
    coins(s, [(30, 47), (34, 47), (38, 49), (24, 89), (43, 90)])
    s.tufts([(20, 90), (46, 90)])
    return s


def peat():
    s = Sheet(18)
    s.shape([(2, 78), (38, 70), (42, 82), (6, 92)], PEAT, 0.3, (3, 0.7), 0.08)
    s.shape([(7, 82), (36, 75), (38, 81), (10, 89)], WATER, 0.18, (3, 0.6), 0.09)
    s.shape([(2, 78), (38, 70), (38, 74), (4, 82)], PEAT, 0.55, (0.8, 1), 0.08)
    s.outline()
    for row in range(5):
        for n in range(4 - row // 2):
            x, y = 37 + n * 6 + row * 1.6, 86 - row * 5
            s.shape([(x, y), (x + 5, y - 1), (x + 6, y + 3), (x, y + 4)], ramp("#120d0a"))
            s.shape([(x, y), (x + 4, y - 1), (x + 5, y + 2), (x, y + 3)], PEAT,
                    0.6 + s.r.uniform(-0.12, 0.1), rough=0.08)
    s.outline()
    s.logs([(30, 56, 25, 82)], WOOD, 2)
    s.shape([(22, 78), (28, 79), (27, 88), (22, 86)], ROCK, 0.6)
    s.tufts([(4, 76), (14, 73), (24, 71), (58, 92)])
    return s


def bothy():
    s = Sheet(19)
    s.shadow(31, 9, 33, 86)
    wall = s.shape([(5, 88), (7, 62), (57, 62), (59, 88)], PEAT + 14, 0.55, (4, 0.6), 0.12)
    s.fill(wall & (s.grain(2, 1) > 1.0), 0.45 + s.grain(1, 1) * 0.05, TURF)
    s.outline()
    s.shape([(24, 88), (25, 66), (40, 66), (41, 88)], SOOT, 0.03, rough=0.02)
    s.logs([(24, 88, 25, 65), (41, 88, 40, 65), (22, 65, 43, 65)], WOOD, 2)
    roof = s.shape([(0, 66), (12, 40), (52, 38), (63, 65), (45, 62), (20, 63)], TURF, 0.6, (1.2, 0.8), 0.1, 0.25, 0.35)
    s.outline()
    image, d = s.draw()
    for n in range(46):
        x, y = s.r.randint(4, 60), s.r.randint(42, 64)
        if roof[y, x]:
            c = tuple(int(v) for v in TURF[s.r.randint(2, 5)])
            d.line((x, y, x + s.r.randint(-1, 1), y - 3), fill=c)
    d.line([(12, 40), (32, 41), (52, 38)], fill="#9cab66")
    s.take(image)
    s.logs([(48, 86, 60, 84), (47, 89, 61, 88), (50, 83, 60, 81)], WOOD, 3)
    return s


def fold():
    s = Sheet(20)
    s.shadow(31, 11, 32, 82, 60)
    r = s.r
    back = [p for p in ring(22, 32, 76, 27, 12, 4.2, r) if p[1] < 78]
    front = [p for p in ring(22, 32, 76, 27, 12, 4.4, r) if p[1] >= 78 and not 24 < p[0] < 42]
    for k in range(3):
        rocks(s, [(x + r.uniform(-1, 1), y - k * 5, a, b) for x, y, a, b in back], light=0.46 + k * 0.05)
    s.ball(32, 80, 20, 6, TURF, 0.42, 0.1)
    for k in range(3):
        rocks(s, [(x + r.uniform(-1, 1), y - k * 5, a, b) for x, y, a, b in front], light=0.5 + k * 0.07)
    s.logs([(23, 90, 23, 72)], WOOD, 2)
    s.dots([(r.randint(6, 58), r.randint(62, 76), "#d9d4c2") for _ in range(9)])
    s.tufts([(28, 84), (36, 82), (6, 92)])
    return s


def spring():
    s = Sheet(21)
    # A thorn over it with rags on.
    s.logs([(46, 74, 44, 52), (44, 58, 33, 44), (44, 56, 55, 42), (44, 52, 45, 36)], BARK, 2)
    crown(s, [(33, 41, 8), (54, 40, 8), (44, 33, 9)], LEAF * 0.95)
    s.ball(28, 81, 23, 10, SOOT, 0.2)
    s.ball(28, 81, 19, 8, SAND, 0.45, 0.1)
    s.ball(28, 82, 17, 6.5, WATER, 0.5, 0.1, (2, 0.6))
    image, d = s.draw()
    for rx, ry in ((4, 1.6), (9, 3.4)):
        d.arc((28 - rx, 81 - ry, 28 + rx, 81 + ry), 150, 390, fill="#dfeee6")
    for x, y, c in ((38, 48, "#b8402f"), (49, 47, "#d9d0b6"), (57, 48, "#4a6f9c"), (42, 42, "#c79a3d")):
        d.line((x, y, x, y + 6), fill="#1b1716", width=3)
        d.line((x, y, x + 1, y + 5), fill=c, width=2)
    s.take(image)
    rocks(s, [p for p in ring(13, 28, 82, 22, 9, 3.6, s.r) if p[1] < 80 or p[0] < 12 or p[0] > 40])
    s.shape([(20, 89), (32, 89), (38, 95), (24, 95)], WATER, 0.5, (0.6, 2), 0.1)
    rocks(s, [(15, 90, 4, 3), (40, 90, 4, 3)])
    return s


def overhang():
    s = Sheet(22)
    s.shadow(31, 9, 33, 86)
    s.shape([(3, 88), (2, 50), (12, 28), (34, 20), (56, 30), (63, 52), (60, 88)], ROCK, 0.55, (2, 1.4), 0.1, 0.3, 0.3)
    s.outline()
    s.shape([(12, 88), (13, 66), (26, 57), (46, 56), (56, 66), (55, 88)], SOOT, 0.1, rough=0.04, down=-0.25)
    s.shape([(13, 86), (22, 81), (48, 80), (55, 86), (52, 90), (14, 90)], SAND, 0.32, (2, 0.6), 0.08)
    # The soot of other people's fires up the lip of it.
    lip = s.shape([(18, 63), (28, 48), (42, 46), (50, 60), (44, 57), (27, 58)], SOOT, 0.4, rough=0.12)
    s.a[lip, 3] = 255
    image, d = s.draw()
    for line in ([(8, 60), (13, 47), (11, 38)], [(44, 40), (50, 32)], [(24, 36), (31, 31), (33, 24)]):
        d.line(line, fill="#2c3035")
    s.take(image)
    rocks(s, ring(7, 33, 84, 6, 3, 1.8, s.r), SOOT + 30)
    s.tufts([(20, 27), (30, 22), (48, 28), (5, 90), (60, 90)])
    return s


def cart():
    s = Sheet(23)
    s.ball(33, 85, 30, 8, PEAT, 0.2, 0.1, (2, 0.6))
    s.a[s.a[..., 3] > 0, 3] = 190
    s.logs([(22, 66, 4, 40), (30, 63, 13, 36)], WOOD, 2)
    s.shape([(20, 66), (50, 52), (60, 62), (30, 80)], WOOD, 0.45, (5, 0.7), 0.13)
    s.shape([(20, 66), (30, 80), (30, 86), (19, 73)], WOOD, 0.3, (3, 0.7), 0.1)
    s.shape([(30, 80), (60, 62), (60, 70), (31, 87)], WOOD, 0.55, (4, 0.6), 0.12)
    s.outline()
    image, d = s.draw()
    for t in (0.25, 0.5, 0.75):
        d.line((20 + 30 * t, 66 - 14 * t, 30 + 30 * t, 80 - 18 * t), fill="#2b1d13")
    # The near wheel, in to its axle.
    for k in range(6):
        t = pi * k / 5
        d.line((44, 84, 44 + cos(t) * 12, 84 - sin(t) * 14), fill="#2b1d13", width=3)
        d.line((44, 84, 44 + cos(t) * 12, 84 - sin(t) * 14), fill="#82603b", width=1)
    d.arc((30, 69, 58, 99), 180, 360, fill="#17120f", width=5)
    d.arc((31, 70, 57, 98), 182, 358, fill="#7a5a38", width=3)
    d.arc((31, 70, 57, 98), 190, 290, fill="#b08a5a", width=1)
    s.take(image)
    s.a[86:, :, :][s.a[86:, :, 3] == 255] = (*[int(v) for v in PEAT[1]], 255)
    s.tufts([(10, 90), (20, 92), (58, 91), (35, 92)], LEAF)
    return s


def weir():
    s = Sheet(24)
    s.shadow(28, 7, 32, 84, 70)
    stakes = [(8, 60), (18, 57), (46, 57), (56, 61)]
    s.logs([(x, y, x + 1, 84) for x, y in stakes], WOOD, 2)
    basket = s.shape([(6, 76), (18, 66), (42, 68), (57, 76), (42, 85), (18, 87)], HAY * 0.82, 0.5, (0.6, 3), 0.08, 0.15, 0.4)
    s.outline()
    image, d = s.draw()
    for x in range(8, 57, 4):
        col = np.nonzero(basket[:, x])[0]
        if len(col):
            d.line((x, col.min(), x - 1, col.max()), fill="#4a3616")
            d.point((x + 1, col.min() + 2), fill="#e2c670")
    d.line([(8, 76), (30, 73), (56, 76)], fill="#c9a852")
    d.line([(10, 80), (30, 80), (52, 80)], fill="#4a3616")
    d.ellipse((3, 69, 14, 84), fill="#1c140c", outline="#8d6c2c")
    s.take(image)
    s.logs([(x, y + 6, x + 1, 90) for x, y in ((13, 62), (51, 64))], WOOD, 2)
    s.dots([(s.r.randint(10, 54), s.r.randint(84, 90), "#7ba6ad") for _ in range(14)])
    return s


def boat():
    s = Sheet(25)
    s.shadow(31, 8, 33, 86)
    s.shape([(2, 84), (10, 68), (30, 58), (50, 62), (62, 78), (60, 86), (30, 90)], WOOD * 0.86, 0.55, (5, 0.8), 0.11, 0.15, 0.35)
    s.outline()
    image, d = s.draw()
    for k, bend in enumerate((62, 68, 74, 80)):
        d.line([(6 + k, bend + 12 - k * 2), (30, bend + 3 - k), (58 + k // 2, bend + 10 - k)], fill="#2b1d13")
    d.line([(9, 69), (30, 58), (50, 62), (61, 78)], fill="#b08a5a")
    d.polygon([(36, 68), (43, 66), (46, 72), (41, 76), (37, 73)], fill="#120d0a", outline="#2b1d13")
    d.line((37, 74, 44, 67), fill="#82603b")
    s.take(image)
    s.logs([(4, 90, 34, 93)], WOOD, 2)
    s.tufts([(52, 91), (16, 91), (60, 88)], LEAF)
    return s


def haystack():
    s = Sheet(26)
    s.shadow(30, 8, 34, 86)
    up = (FOOT - s.y) / 60
    half = np.where(up < 0.55, 24 + up * 6, 27.3 * np.sqrt(np.clip(1 - ((up - 0.55) / 0.5) ** 2, 0, 1)))
    on = (abs(s.x - 32) < half) & (s.y < FOOT + 1) & (up < 1.05)
    s.fill(on, 0.6 - (s.x - 32) / 95 + up * 0.12 + s.grain(0.7, 3) * 0.1, HAY)
    s.outline()
    s.shape([(32, 88), (34, 66), (44, 60), (53, 70), (54, 87)], HAY, 0.2, (0.8, 2), 0.1)
    s.logs([(32, 34, 32, 20)], WOOD, 2)
    image, d = s.draw()
    for y in (44, 54):
        w = 19 if y == 44 else 26
        d.line([(32 - w, y + 4), (32, y + 7), (32 + w, y + 3)], fill="#5b4419")
    for x in (10, 22, 53):
        d.line((x, 50, x, 63), fill="#5b4419")
        d.rectangle((x - 2, 63, x + 2, 66), fill="#737876", outline="#2c3035")
    for _ in range(40):
        x, y = s.r.randint(4, 60), s.r.randint(84, 92)
        d.line((x, y, x + s.r.randint(-4, 4), y + s.r.randint(-1, 1)), fill=s.r.choice(["#cba850", "#8d6c2c", "#ae8a3b"]))
    s.take(image)
    return s


def shrine():
    s = Sheet(27)
    s.shadow(16, 5, 35, 88)
    s.logs([(32, 88, 32, 58)], WOOD, 5)
    s.shape([(20, 60), (20, 38), (44, 38), (44, 60)], WOOD, 0.5, (0.7, 4), 0.1)
    s.outline()
    s.shape([(24, 57), (24, 42), (40, 42), (40, 57)], SOOT, 0.05, rough=0.02)
    s.ball(32, 50, 5, 7, SAND * 0.8, 0.55, 0.05)
    s.shape([(13, 41), (32, 24), (51, 41), (47, 43), (32, 31), (17, 43)], BARK, 0.62, (2, 0.8), 0.12)
    s.outline()
    image, d = s.draw()
    d.point([(30, 49), (34, 49)], fill="#1c1713")
    d.line((31, 53, 33, 53), fill="#4a3c28")
    d.line((25, 57, 39, 57), fill="#a37e50")
    s.take(image)
    coins(s, [(26, 56), (37, 56), (29, 90), (38, 89)])
    s.logs([(22, 66, 32, 62), (42, 66, 32, 62)], WOOD, 2)
    s.dots([(22, 34, "#8a9c56"), (42, 35, "#8a9c56"), (27, 30, "#6b8343"), (28, 30, "#8a9c56")])
    s.tufts([(25, 90), (40, 91)])
    return s


def offerings():
    s = Sheet(28)
    s.ball(32, 86, 30, 7, WATER, 0.2, 0.1, (3, 0.6))
    s.a[s.a[..., 3] > 0, 3] = 150
    for cx, top, wide in ((13, 46, 10), (51, 50, 9), (32, 36, 12)):
        up = (FOOT - s.y) / (FOOT - top)
        on = (abs(s.x - cx - up * 1.5) < wide / 2) & (s.y > top - (s.x - cx) * 0.3) & (s.y < FOOT)
        s.fill(on, 0.5 - (s.x - cx) / wide * 0.4 + s.grain(0.6, 4) * 0.1, WOOD * 0.75 + 8)
    s.outline()
    image, d = s.draw()
    for cx, top in ((14, 52), (52, 56), (33, 43)):
        d.line([(cx - 3, top + 1), (cx - 1, top)], fill="#120d0a", width=1)
        d.line([(cx + 1, top), (cx + 3, top + 1)], fill="#120d0a", width=1)
        d.point([(cx - 2, top + 2), (cx + 2, top + 2)], fill="#120d0a")
        d.line((cx, top + 1, cx, top + 5), fill="#b0905c")
        d.ellipse((cx - 2, top + 7, cx + 2, top + 11), fill="#120d0a")
    # A buckle, a comb, a small shoe.
    d.line((28, 60, 27, 66), fill="#8a7a58")
    d.rectangle((25, 66, 29, 70), outline="#c9a24a")
    d.line((16, 68, 17, 73), fill="#8a7a58")
    d.rectangle((14, 73, 20, 75), fill="#d8cfb4")
    d.line([(14, 77), (14, 76), (16, 77), (16, 76), (18, 77), (18, 76), (20, 77)], fill="#d8cfb4")
    d.line((49, 71, 49, 75), fill="#8a7a58")
    d.polygon([(47, 75), (50, 75), (50, 78), (55, 79), (55, 81), (47, 81)], fill="#7a4a2c", outline="#1c1310")
    s.take(image)
    s.tufts([(5, 90), (22, 91), (42, 90), (60, 89)], LEAF)
    return s


def scarecrow():
    s = Sheet(29)
    s.shadow(15, 5, 35, 88)
    s.logs([(32, 89, 32, 34)], WOOD, 4)
    s.logs([(7, 47, 57, 44)], WOOD, 3)
    # A coat on it, with straw at the cuffs and the hem.
    cloth = ramp("#2a2126", "#3b2e33", "#503e41", "#675150", "#80685f", "#9a8172")
    s.shape([(13, 43), (26, 40), (38, 39), (51, 41), (52, 50), (41, 52), (44, 73), (37, 70), (32, 75), (27, 71), (21, 74), (24, 53), (13, 52)],
            cloth, 0.55, (1, 4), 0.1, 0.1, 0.3)
    s.outline()
    image, d = s.draw()
    r = s.r
    for x, y in ((11, 47), (54, 45)):
        for _ in range(9):
            away = -1 if x < 32 else 1
            d.line((x, y + r.randint(-2, 2), x + away * r.randint(3, 7), y + r.randint(-2, 6)), fill=r.choice(["#cba850", "#8d6c2c", "#e2c670"]))
    for x in range(23, 43, 3):
        d.line((x, 71, x + r.randint(-2, 2), 77 + r.randint(0, 3)), fill=r.choice(["#cba850", "#ae8a3b"]))
    d.line((32, 42, 32, 68), fill="#2a2126")
    d.rectangle((25, 58, 30, 63), fill="#7d6a3c", outline="#2a2126")
    s.take(image)
    # A turnip for a head, and a hat.
    s.ball(32, 31, 8, 8, SAND, 0.58, 0.06)
    s.shape([(20, 26), (45, 25), (47, 28), (18, 29)], BARK, 0.5, (3, 0.6), 0.08)
    s.shape([(25, 26), (27, 15), (37, 14), (40, 25)], BARK, 0.62, (1, 1), 0.1, 0.2)
    s.outline()
    image, d = s.draw()
    d.rectangle((28, 30, 29, 32), fill="#1c1713")
    d.rectangle((35, 30, 36, 32), fill="#1c1713")
    d.line([(28, 36), (31, 37), (36, 36)], fill="#5c3d2a")
    d.line((26, 24, 39, 23), fill="#8a3a2c", width=2)
    # The crow.
    d.polygon([(46, 41), (47, 35), (51, 32), (54, 34), (53, 38), (57, 43), (50, 42)], fill="#1a1c24", outline="#0b0c10")
    d.line((54, 34, 57, 35), fill="#5e5750")
    d.point((52, 34), fill="#c9ccd2")
    d.line((49, 38, 52, 41), fill="#343947")
    s.take(image)
    s.tufts([(26, 91), (39, 90)])
    return s


def plough():
    s = Sheet(30)
    s.ball(34, 86, 29, 6, PEAT, 0.3, 0.12, (3, 0.6))
    s.a[s.a[..., 3] > 0, 3] = 210
    # The beam, the two handles, and the wheel under the front of it.
    s.logs([(58, 70, 20, 66)], WOOD, 4)
    s.logs([(27, 84, 5, 50), (32, 82, 12, 46)], WOOD, 3)
    s.logs([(30, 68, 33, 84), (42, 69, 40, 82)], WOOD, 3)
    s.shape([(24, 86), (34, 74), (45, 80), (54, 88), (36, 90)], ROCK, 0.62, (3, 0.7), 0.1, 0.3, 0.3)
    s.outline()
    image, d = s.draw()
    d.ellipse((50, 72, 63, 88), outline="#17120f", width=4)
    d.ellipse((51, 73, 62, 87), outline="#82603b", width=2)
    d.line((56, 74, 56, 86), fill="#62452b")
    d.line((51, 80, 62, 80), fill="#62452b")
    d.line([(28, 85), (40, 80), (52, 87)], fill="#aeb0a2")
    # The traces, let fall.
    d.line([(20, 66), (16, 72), (19, 78), (12, 84), (15, 90)], fill="#a37e50")
    d.line([(9, 55), (13, 54)], fill="#c39d69")
    s.take(image)
    for x, y, a, b in ((14, 88, 5, 3), (47, 91, 6, 3), (30, 92, 5, 2)):
        s.ball(x, y, a, b, PEAT, 0.6, 0.12)
    s.tufts([(4, 91), (60, 92)])
    return s


def pitfall():
    s = Sheet(31)
    s.ball(32, 79, 29, 13, PEAT, 0.5, 0.12, (2, 0.8))
    s.shape([(9, 80), (17, 70), (38, 68), (55, 76), (52, 86), (30, 90), (13, 87)], SOOT, 0.12, rough=0.05, down=-0.2)
    s.logs([(20, 88, 21, 76), (29, 89, 29, 74), (39, 88, 38, 75)], WOOD, 2)
    image, d = s.draw()
    for x, y in ((21, 74), (29, 72), (38, 73)):
        d.polygon([(x - 1, y + 4), (x, y), (x + 1, y + 4)], fill="#c39d69")
    s.take(image)
    # What is left of the cover, over the far half and the right side.
    s.logs([(6, 74, 48, 66), (10, 70, 56, 70), (43, 90, 58, 68), (36, 91, 52, 66)], BARK, 2)
    s.shape([(38, 68), (52, 64), (62, 74), (59, 86), (46, 91), (44, 80)], TURF, 0.5, (1.4, 1), 0.16)
    s.shape([(5, 73), (18, 64), (36, 64), (34, 69), (17, 71), (9, 79)], TURF, 0.58, (1.4, 1), 0.16)
    s.outline()
    s.logs([(46, 84, 58, 72), (22, 67, 34, 62)], BARK, 2)
    s.tufts([(52, 66), (12, 66), (58, 86), (30, 64), (6, 88)], LEAF)
    return s


def windfall():
    s = Sheet(32)
    s.shadow(31, 8, 33, 87)
    # The trunk goes off behind; the plate of the roots stands on edge.
    s.shape([(34, 60), (62, 50), (63, 62), (40, 74)], BARK, 0.5, (6, 0.8), 0.12, 0.2)
    s.outline()
    s.shape([(4, 86), (3, 60), (9, 38), (22, 26), (37, 28), (49, 42), (53, 64), (50, 86), (38, 88)], PEAT, 0.56, (1.6, 1.6), 0.14, 0.15, 0.3)
    s.outline()
    s.shape([(12, 89), (14, 74), (25, 67), (38, 70), (43, 88)], SOOT, 0.08, rough=0.03, down=-0.2)
    image, d = s.draw()
    r = s.r
    # Roots out of the earth, all round from the middle.
    for k in range(17):
        t = 2 * pi * k / 17 + r.uniform(-0.15, 0.15)
        if 0.9 < t < 2.2:
            continue
        x, y = 27 + cos(t) * 9, 52 + sin(t) * 9
        far = r.uniform(17, 27)
        mid = (27 + cos(t + 0.12) * far * 0.7, 52 + sin(t + 0.12) * far * 0.8)
        end = (27 + cos(t - 0.1) * far, 52 + sin(t - 0.1) * far * 1.12)
        d.line([(x, y), mid, end], fill="#231a14", width=4)
        d.line([(x, y), mid, end], fill=r.choice(["#665036", "#836a48", "#4c3a28"]), width=2)
    s.take(image)
    s.ball(27, 52, 9, 9, BARK, 0.62, 0.12)
    rocks(s, [(13, 60, 4, 3), (41, 50, 3, 3), (20, 36, 3, 2)])
    s.shape([(8, 40), (22, 25), (38, 27), (47, 38), (36, 33), (22, 31)], TURF, 0.6, (2, 0.8), 0.14)
    s.tufts([(12, 34), (24, 25), (34, 26), (44, 35), (4, 90), (50, 90)], LEAF)
    return s


def landing():
    s = Sheet(33)
    s.logs([(19, 40, 19, 28), (41, 40, 41, 28)], BARK, 3)
    s.logs([(15, 72, 15, 60), (46, 72, 46, 60), (11, 94, 11, 84), (50, 94, 50, 84)], BARK, 4)
    s.shape([(12, 91), (19, 34), (41, 34), (49, 91)], WOOD, 0.62, (6, 0.6), 0.13)
    s.outline()
    image, d = s.draw()
    y, n = 37.0, 0
    while y < 90:
        half = 11 + (y - 34) * 7.5 / 57
        d.line((30 - half, y, 30 + half, y), fill="#2b1d13")
        d.line((31 - half, y + 1, 29 + half, y + 1), fill="#c39d69" if n % 3 else "#a37e50")
        if n == 5:
            d.polygon([(27, y + 1), (30 + half, y + 1), (30 + half, y + 4), (29, y + 4)], fill="#1a3440")
        y, n = y + 4 + n * 0.22, n + 1
    d.ellipse((41, 70, 48, 77), outline="#2c3035", width=2)
    d.arc((41, 70, 48, 77), 120, 300, fill="#90948c")
    d.line([(44, 77), (41, 82), (36, 81), (33, 85), (38, 87)], fill="#e2c670")
    s.take(image)
    s.dots([(s.r.choice([9, 10, 13, 52, 53, 48]), s.r.randint(88, 94), "#7ba6ad") for _ in range(8)])
    return s


def eyrie():
    s = Sheet(34)
    s.shadow(27, 8, 35, 87)
    s.shape([(8, 88), (11, 66), (15, 48), (24, 40), (44, 40), (52, 52), (57, 72), (59, 88)], ROCK, 0.55, (1.2, 3), 0.12, 0.35, 0.35)
    s.outline()
    image, d = s.draw()
    r = s.r
    for line in ([(22, 86), (25, 70), (22, 56)], [(44, 84), (42, 70), (47, 58)], [(33, 88), (34, 76)]):
        d.line(line, fill="#2c3035")
    # White down one side.
    for _ in range(26):
        x = r.randint(38, 49)
        y = r.randint(42, 64)
        d.line((x, y, x + r.randint(-1, 1), y + r.randint(3, 9)), fill=r.choice(["#cfc8b4", "#e4dfcf", "#aeb0a2"]))
    # Sticks, laid any way they would go.
    for k in range(90):
        x, y = min(46, max(16, r.gauss(31, 9))), min(38, max(28, r.gauss(33, 3)))
        long, up = r.uniform(5, 13), r.uniform(-4, 4)
        c = r.choice(["#36281d", "#4c3a28", "#665036", "#836a48", "#a08760"] if k > 30 else ["#231a14", "#36281d"])
        d.line((x - long / 2, y + up / 2, x + long / 2, y - up / 2), fill=c, width=2 if k < 40 else 1)
    d.ellipse((18, 24, 45, 32), fill="#231a14")
    for _ in range(22):
        x = r.randint(17, 44)
        d.line((x, 31 + r.randint(-1, 2), x + r.randint(-6, 6), 29 + r.randint(-1, 3)), fill=r.choice(["#836a48", "#a08760", "#665036"]))
    d.ellipse((24, 25, 29, 30), fill="#d9d0b6", outline="#5c5238")
    d.ellipse((30, 26, 35, 31), fill="#e4dbc4", outline="#5c5238")
    d.point([(39, 27), (40, 28)], fill="#ffe37a")
    s.take(image)
    rocks(s, [(7, 89, 5, 3), (58, 90, 4, 3), (49, 91, 4, 2)])
    s.tufts([(14, 90), (54, 88), (20, 50)])
    return s


FRAMES = [
    old_camp, hide, charcoal, bee_tree, hollow_oak, den, boundary, peat, bothy,
    fold, spring, overhang, cart, weir, boat, haystack, shrine, offerings,
    scarecrow, plough, pitfall, windfall, landing, eyrie,
]


def build():
    sheet = Image.new("RGBA", (W * len(FRAMES), H * 2))
    for n, paint in enumerate(FRAMES):
        s = paint()
        s.outline()
        sheet.paste(Image.fromarray(s.a), (W * n, 0))
        lit = s.a.copy()
        solid = lit[..., 3] == 255
        lit[solid, :3] = np.clip(lit[solid, :3].astype("f4") * 1.25 + 8, 0, 255).astype("u1")
        sheet.paste(Image.fromarray(lit), (W * n, H))
    return {"surface/spots.png": sheet}
