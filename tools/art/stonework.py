"""Floors and walls of the maze in the new style: heavy hewn stone, a lit
coping round every room, near black behind it.

One sheet for each set, 8 cells of 32 pixels across:
  rows 0-3    floor, one patch that repeats every 8 by 4 tiles
  row  4      wall seen from the front, repeats every 8 tiles
  row  5      the same with something on it, eight of them
  row  6      the top of a wall
  rows 7-8    copings on the top of a wall, to the open side: north, east,
              south, west, and the corners north-east, south-east,
              south-west, north-west; two looks
  row  9      shadows on the floor: from north, east, south, west, and from
              the corners north-east and north-west
  row  10     door open, door shut, stairs down, stairs up, four scraps
  rows 11-14  bare earth, one patch like the floor

`python3 tools/art/stonework.py` writes godot/art/heroic/masonry.
"""
import math
import sys
import zlib
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

T = 32
W, H = 8 * T, 15 * T
CAP = 9                                   # height of the coping above a face
OUT = Path(__file__).resolve().parents[2] / "godot/art/heroic/masonry"


def ramp(*inks):
    return np.array([[int(h[i:i + 2], 16) for i in (0, 2, 4)] for h in inks], np.uint8)


RAMPS = {
    # near black to the lit edge, the shade cold and the light warm
    "hall": ramp("0b080b", "17111a", "261d25", "3a2c30", "523f3c", "6c5549", "8b6f58", "ad8d69", "cfb283"),
    "bone": ramp("0c0809", "1b1213", "30211e", "4b372d", "6b523f", "8f7253", "b2956c", "d1b98b", "eddcb0"),
    "basalt": ramp("06070b", "0f1118", "1a1d28", "282b38", "393c48", "4f4f57", "6a655f", "8b8069", "b3a27a"),
    "earth": ramp("0d0808", "1a100e", "291a14", "3a261b", "4d3423", "63462d", "7d5b39", "997349", "b58f5f"),
    "red": ramp("120507", "2a090c", "4a0f12", "701718", "9a231d", "c23a25", "e05e35", "f08a50", "f8b878"),
    "gold": ramp("150b05", "2e1808", "52300f", "7d4c16", "a86c1e", "d2932f", "efbb4d", "fbdc80", "fff3bd"),
    "iron": ramp("08090d", "14161d", "232731", "363c48", "4e5663", "6b7480", "909a9f", "b9c0bd", "e2e6db"),
    "wood": ramp("0c0605", "1c0f0a", "301b10", "472a18", "613c21", "7f532e", "9f6e40", "bf8d58", "dcb27c"),
    "fire": ramp("200604", "4a0e06", "86200a", "c24412", "ee7a1e", "fdae3a", "ffd766", "fff0a6", "fffbe0"),
}


def noise(rng, w, h, step):
    """Smooth noise from -1 to 1 that repeats on both sides."""
    gw, gh = max(1, round(w / step)), max(1, round(h / step))
    g = rng.uniform(-1, 1, (gh, gw))
    x, y = np.arange(w) * gw / w, np.arange(h) * gh / h
    x0, y0 = x.astype(int), y.astype(int)
    fx, fy = x - x0, (y - y0)[:, None]
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
    a, b = g[y0 % gh], g[(y0 + 1) % gh]
    top = a[:, x0 % gw] * (1 - fx) + a[:, (x0 + 1) % gw] * fx
    low = b[:, x0 % gw] * (1 - fx) + b[:, (x0 + 1) % gw] * fx
    return top * (1 - fy) + low * fy


def stone(rng, tone, x0, y0, x1, y1, base, relief, chip=.5):
    """One hewn block: a few flat planes, a lit upper edge, a dark foot."""
    h, w = tone.shape
    ys, xs = np.mgrid[y0:y1, x0:x1]
    if ys.size == 0:
        return
    bw, bh = x1 - x0, y1 - y0
    u, v = xs - x0, ys - y0
    ru, rv = bw - 1 - u, bh - 1 - v
    n = 2 + (bw * bh > 260) + (bw * bh > 520)
    px, py = rng.uniform(0, bw, n), rng.uniform(0, bh, n)
    near = ((u[..., None] - px) ** 2 + ((v[..., None] - py) * 1.5) ** 2).argmin(-1)
    planes = rng.uniform(-.42, .42, n) * relief
    t = base + planes[near] - (v / bh - .5) * relief * .7
    t += rng.uniform(-1, 1, t.shape) * relief * .12
    t = np.where(v == 0, t + relief * 1.25, np.where(v == 1, t + relief * .35, t))
    t = np.where((u == 0) & (v > 0), t + relief * .55, t)
    t = np.where(rv == 0, t - relief * 1.3, np.where(rv == 1, t - relief * .4, t))
    t = np.where((ru == 0) & (v > 0), t - relief * .9, t)
    keep = np.ones(t.shape, bool)
    for cu, cv in ((u, v), (ru, v), (u, rv), (ru, rv)):
        keep &= cu + cv >= (1 if rng.random() < .55 else 2)
        if rng.random() < chip * .35:
            r = rng.uniform(2, 4.2)
            keep &= cu * rng.uniform(.6, 1.2) + cv > r
    if rng.random() < chip * .6 and bw > 12:             # a crack from the edge
        cx, cy = rng.uniform(3, bw - 3), 0.
        dx = rng.uniform(-.7, .7)
        for _ in range(int(rng.uniform(.35, .9) * bh)):
            i, j = int(cy), int(cx)
            if 0 <= i < bh and 0 <= j < bw:
                t[i, j] = min(t[i, j], base - relief * 1.8)
                if j + 1 < bw:
                    t[i, j + 1] += relief * .5
            cy += 1
            dx = dx * .7 + rng.uniform(-.9, .9)
            cx += dx
    yy, xx = ys % h, xs % w
    tone[yy, xx] = np.where(keep, t, tone[yy, xx])


def courses(rng, w, heights, lo, hi, base, relief, gap=1, chip=.5, spread=.07):
    """Rows of blocks that go round the patch without a seam."""
    tone = np.full((sum(heights), w), .02)
    y = 0
    for ht in heights:
        cuts = [0]
        while w - cuts[-1] > hi + lo:
            cuts.append(cuts[-1] + int(rng.integers(lo, hi + 1)))
        if w - cuts[-1] > hi:
            cuts.append(cuts[-1] + (w - cuts[-1]) // 2)
        cuts.append(w)
        off = int(rng.integers(0, w))
        for a, b in zip(cuts, cuts[1:]):
            j = int(rng.integers(0, 2))
            stone(rng, tone, a + off, y + (j if ht > 9 else 0), b + off - gap, y + ht - gap, base + rng.uniform(-1, 1) * spread, relief, chip)
        y += ht
    return tone


def flags(rng, w, h, base, relief, cell=16, spread=.05, wear=.03):
    """A floor of broken slabs, each of one to six cells."""
    gw, gh = w // cell, h // cell
    free = np.ones((gh, gw), bool)
    tone = np.full((h, w), .05)
    for gy in range(gh):
        for gx in range(gw):
            if not free[gy, gx]:
                continue
            shapes = [(3, 2), (2, 2), (2, 1), (1, 2), (2, 2), (3, 1)]
            rng.shuffle(shapes)
            for sw, sh in [*shapes, (1, 1)]:
                cells = [((gy + j) % gh, (gx + i) % gw) for j in range(sh) for i in range(sw)]
                if gy + sh <= gh and all(free[c] for c in cells):
                    break
            for c in cells:
                free[c] = False
            nudge = lambda: int(rng.integers(0, 2))
            stone(rng, tone, gx * cell + nudge(), gy * cell + nudge(), (gx + sw) * cell - 1, (gy + sh) * cell - 1,
                  base + rng.uniform(-1, 1) * spread, relief, .8)
    # Trodden and pitted: softer patches, and small holes with a lit lip.
    worn = tone > .2
    tone += np.where(worn, noise(rng, w, h, 11) * wear + noise(rng, w, h, 5) * wear * .8, 0)
    for _ in range(w * h // 170):
        x, y, n = int(rng.integers(0, w)), int(rng.integers(0, h)), int(rng.integers(1, 4))
        for i in range(n):
            if worn[y, (x + i) % w] and worn[(y + 1) % h, (x + i) % w]:
                tone[y, (x + i) % w] -= .13
                tone[(y + 1) % h, (x + i) % w] += .09
    return tone


class Sheet:
    def __init__(self, name, inks):
        self.name, self.inks = name, inks
        self.rng = np.random.default_rng(zlib.crc32(name.encode()))
        self.px = np.zeros((H, W, 4), np.uint8)

    def lay(self, tone, x, y, inks=None, mask=None):
        r = RAMPS[inks or self.inks]
        k = np.clip((tone * len(r)).astype(int), 0, len(r) - 1)
        h, w = tone.shape
        part = self.px[y:y + h, x:x + w]
        m = np.ones(tone.shape, bool) if mask is None else mask
        part[m] = np.dstack([r[k], np.full(k.shape, 255, np.uint8)])[m]

    def art(self, rows, x, y, keys):
        """Small things drawn by hand, a letter for each ink."""
        for j, row in enumerate(rows.strip("\n").split("\n")):
            for i, ch in enumerate(row):
                if ch in keys:
                    r, k = keys[ch]
                    self.px[y + j, x + i] = (*RAMPS[r][k], 255)

    def shape(self, x, y, w, h, inks, draw, light=(-.5, -.85), base=.5, gain=.34, line=True):
        """A small solid drawn large, then lit and inked: `draw` paints its
        height, 0 to 255, on a canvas of eight times the size."""
        k = 8
        im = Image.new("L", (w * k, h * k))
        draw(ImageDraw.Draw(im), k)
        a = np.asarray(im.resize((w, h), Image.BOX)).astype(float) / 255
        on = np.asarray(im.point(lambda p: 255 * (p > 0)).resize((w, h), Image.BOX)) > 110
        b = np.pad(a, 1, mode="edge")
        gx, gy = b[1:-1, 2:] - b[1:-1, :-2], b[2:, 1:-1] - b[:-2, 1:-1]
        tone = base + (gx * light[0] + gy * light[1]) * -gain * 2 + (a - .5) * .22
        self.lay(np.clip(tone, .06, .99), x, y, inks, on)
        if line:
            p = np.pad(on, 1)
            edge = (p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]) & ~on
            self.lay(np.full(on.shape, .02), x, y, inks, edge)

    # -- the parts every set has

    def coping(self, tone_face, tone_top, lip=.72):
        """The front of a wall: a coping, the shade under it, the face."""
        self.lay(tone_top, 0, 4 * T)
        self.lay(tone_face, 0, 4 * T + CAP)
        self.px[5 * T:6 * T] = self.px[4 * T:5 * T]

    def tops(self, base=.17, relief=.05):
        rng = self.rng
        tone = courses(rng, W, [16, 16], 14, 34, base, relief, chip=.9)
        tone += noise(rng, W, T, 9) * .03
        self.lay(tone, 0, 6 * T)

    def rims(self, base=.43, relief=.10, wide=8):
        """The coping along each open side, and in the corners."""
        for look in range(2):
            y = (7 + look) * T
            rng = self.rng
            def band(n):
                t = np.full((n, T), .03)
                at = 0
                cut = int(rng.integers(12, 21))
                for a, b in ((0, cut), (cut, T)):
                    stone(rng, t, a, 0, b - 1, n - 1, base + rng.uniform(-.04, .04), relief, .6)
                t[-1] = .03
                return t
            n = band(wide)[::-1].copy()                  # north: its lit edge is far off
            n[0], n[1] = base + .02, base + .10
            self.lay(n, 0, y)
            e = band(wide).T
            e = e[:, ::-1].copy()                        # stands to the east edge
            e[:, -1], e[:, -2] = base + .22, base + .10
            e[:, 0] = .03
            self.lay(e, T + T - wide, y)
            s = band(wide)
            self.lay(s, 2 * T, y + T - wide)
            w = band(wide).T.copy()
            w[:, 0], w[:, 1] = base + .22, base + .10
            w[:, -1] = .03
            self.lay(w, 3 * T, y)
            for i, (right, low) in enumerate(((1, 0), (1, 1), (0, 1), (0, 0))):
                t = np.full((wide, wide), .03)
                stone(rng, t, 0, 0, wide, wide, base + .04, relief, 0)
                if low:
                    t[0] = .03
                    t[-1] = base + .2
                else:
                    t[-1] = .03
                    t[0] = base + .02
                t[:, 0 if right else -1] = .03
                t[:, -1 if right else 0] = base + .2
                self.lay(t, (4 + i) * T + (T - wide if right else 0), y + (T - wide if low else 0))

    def shadows(self):
        yy, xx = np.mgrid[0:T, 0:T]
        dots = np.array([[0, 2], [3, 1]])[yy % 2, xx % 2] / 4 - .4
        def put(i, d, deep, full):
            step = np.floor(np.clip(1 - d / deep, 0, 1) * 4 + dots) / 4
            cell = self.px[9 * T:10 * T, i * T:(i + 1) * T]
            cell[..., :3] = (8, 4, 10)
            cell[..., 3] = np.clip(step * full, 0, 255)
        put(0, yy, 15, 225)
        put(1, T - 1 - xx, 7, 150)
        put(2, T - 1 - yy, 5, 130)
        put(3, xx, 9, 185)
        put(4, np.hypot(T - 1 - xx, yy * .8), 9, 170)
        put(5, np.hypot(xx, yy * .7), 11, 190)

    def earth(self):
        rng = self.rng
        w, h = W, 4 * T
        tone = .36 + noise(rng, w, h, 26) * .09 + noise(rng, w, h, 7) * .05
        b = noise(rng, w, h, 5)
        tone += (b - np.roll(b, 1, 0)) * .35
        self.lay(tone, 0, 11 * T, "earth")
        for _ in range(46):                               # stones trodden in
            sw, sh = int(rng.integers(3, 9)), int(rng.integers(2, 5))
            x, y = int(rng.integers(0, w - 9)), int(rng.integers(0, h - 6))
            self.shape(x, 11 * T + y, sw + 2, sh + 2, "earth", lambda d, k: (d.ellipse((k, k, (sw + 1) * k, (sh + 1) * k), 120), d.ellipse((2 * k, k, sw * k, sh * k), 255)), base=.52)

    def arch(self, i, inside):
        """A way through the front wall, in cell `i` of row 10."""
        x, y = i * T, 10 * T
        self.px[y:y + T, x:x + T] = self.px[4 * T:5 * T, 0:T]
        rng = self.rng
        yy, xx = np.mgrid[0:T, 0:T]
        c = 15.5
        def within(half, top):
            r = np.hypot(xx - c, (yy - (top + half)))
            return (np.abs(xx - c) <= half) & ((yy >= top + half) | (r <= half + .3))
        outer, inner = within(12.5, 2), within(8.5, 6)
        angle = np.where(yy < 14.5, np.arctan2(yy - 14.5, xx - c), np.where(xx < c, -math.pi, 0))
        part = np.where(yy < 14.5, np.floor((angle + math.pi) / math.pi * 6.99), 20 + yy // 7 + (xx > c) * 9).astype(int)
        shade = rng.uniform(-.05, .05, 64)
        tone = .50 + shade[part % 64] - np.abs(xx - 11) * .006 - np.clip(yy - 14, 0, 20) * .006
        seam = part != np.roll(part, 1, 1)
        seam |= (yy >= 14) & (part != np.roll(part, 1, 0))
        tone = np.where(seam, .06, tone)
        ring = outer & ~inner
        lit = ring & ~np.roll(outer, 1, 0)
        tone = np.where(lit, .74, tone)
        self.lay(tone, x, y, None, ring)
        p = np.pad(outer, 1)
        edge = (p[:-2, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]) & ~outer
        self.lay(np.full((T, T), .02), x, y, None, edge)
        t2, inks = inside(yy, xx, rng)
        self.lay(t2, x, y, inks, inner)
        rim = inner & ~(np.roll(inner, 1, 1) & np.roll(inner, 1, 0))
        self.lay(np.full((T, T), .02), x, y, None, rim)

    def ways(self):
        self.arch(0, lambda y, x, r: (np.where(y > 26, .10 + (y - 26) * .035, .03), None))
        def door(y, x, r):
            plank = (x - 7) // 4
            t = .44 + np.array([.03, -.04, .02, -.03, .05])[plank % 5] - (y - 6) * .006
            t = np.where((x - 7) % 4 == 0, .10, t)
            t = np.where((x - 7) % 4 == 1, t + .10, t)
            t = np.where(((y == 13) | (y == 23)), .12, np.where(((y == 12) | (y == 22)), .55, np.where((y == 11) | (y == 21), .7, t)))
            return t, "wood"
        self.arch(1, door)
        x, y = T, 10 * T
        for j in (11, 21):
            for i in (9, 14, 19):
                self.px[y + j, x + i] = (*RAMPS["iron"][7], 255)
        self.art(".67.\n6..7\n5..6\n.55.", x + 18, y + 15, {str(n): ("gold", n) for n in range(9)})
        def down(y, x, r):
            k = (y - 6) // 4
            t = .40 - k[::-1] * .0 - (5 - k) * .065
            t = np.where((y - 6) % 4 == 0, t + .16, np.where((y - 6) % 4 == 3, .04, t))
            return np.clip(t, .02, 1), None
        self.arch(2, down)
        def up(y, x, r):
            k = (y - 6) // 4
            t = .82 - k * .085
            t = np.where((y - 6) % 4 == 0, t + .12, np.where((y - 6) % 4 == 3, t - .3, t))
            return t, "iron"
        self.arch(3, up)

    def scraps(self):
        """Four things to find on a floor now and then."""
        x, y = 4 * T, 10 * T
        st = {str(n): (self.inks, n) for n in range(9)} | {c: ("bone", n) for n, c in enumerate("abcdefghi")}
        for i, (dx, dy, w, h) in enumerate(((5, 14, 9, 7), (15, 18, 7, 5), (11, 9, 5, 4), (22, 13, 5, 4))):
            self.shape(x + dx, y + dy, w, h, self.inks, lambda d, k: (d.polygon([(k, h * k - k), (2 * k, k), (w * k - 3 * k, k), (w * k - k, h * k - k)], 150), d.polygon([(2 * k, h * k * .6), (3 * k, k), (w * k - 3 * k, k), (w * k * .6, h * k * .6)], 255)), base=.44)
        self.art("""
..aaaa......
.afhhga.....
.ahhhhga....
.agbhbga.aa.
.ahaghga.agga
..agegaaaghba
..afafagfbaa.
...a.agfba...
....afgba....
....aaba.....
""", x + T + 9, y + 11, st)
        self.art("""
.aa......aa..
afga...aagfa.
.agfaaafgfa..
..aafggfaa...
..aagffga....
.afgaaafga...
afga....agfa.
.aa......aa..
""", x + 2 * T + 9, y + 13, st)
        self.art("""
...aa........
..afea...aa..
.afeeda.adda.
.adeedda.aa..
..addda......
...aaa..aaa..
.......afeda.
........aaa..
""", x + 3 * T + 9, y + 12, {c: ("wood", n + 1) for n, c in enumerate("abcdefgh")})

    def save(self):
        OUT.mkdir(parents=True, exist_ok=True)
        Image.fromarray(self.px).save(OUT / f"{self.name}.png")


def base(s, floor, face, top, relief=.10):
    s.lay(floor, 0, 0)
    lit = np.linspace(1.10, .66, T - CAP)[:, None]
    face = face * lit
    face[:2] *= [[.30], [.55]]                            # the shade under the coping
    face[-1] = .02
    s.coping(face, top)
    s.tops()
    s.rims()
    s.shadows()
    s.ways()
    s.scraps()
    s.earth()


def lip(rng, base=.36, relief=.09):
    t = courses(rng, W, [CAP], 16, 30, base, relief, chip=.6)
    t[-3] = np.clip(t[-3] + .10, 0, 1)
    t[-2] = np.where(t[-2] > .1, base + .30, .05)         # the edge that takes the fire
    t[-1] = .02
    return t


def shield(d, k, r=9):
    c = 11 * k
    d.ellipse((c - r * k, c - r * k, c + r * k, c + r * k), 150)
    d.ellipse((c - (r - 1.6) * k, c - (r - 1.6) * k, c + (r - 1.6) * k, c + (r - 1.6) * k), 215)
    d.ellipse((c - 3 * k, c - 3 * k, c + 3 * k, c + 3 * k), 255)


def shield_ranks():
    """Where the warriors lie: big blocks, war gear on the walls."""
    s = Sheet("warriors_rest", "hall")
    r = s.rng
    base(s, flags(r, W, 4 * T, .42, .066), courses(r, W, [12, 11], 17, 38, .56, .11), lip(r))
    y = 5 * T + CAP

    def banner(i, tear):
        x = i * T
        def cloth(d, k):
            d.polygon([(2 * k, 2 * k), (18 * k, 2 * k), (18 * k, 17 * k), (14 * k, (18 + tear) * k), (12 * k, 16 * k), (9 * k, 21 * k), (6 * k, (17 - tear) * k), (2 * k, 19 * k)], 150)
            for f in (4, 9, 14):
                d.polygon([(f * k, 2 * k), ((f + 2.4) * k, 2 * k), ((f + 1.4) * k, 21 * k), (f * k, 20 * k)], 235)
        s.shape(x + 6, y, 20, 22, "red", cloth, base=.44, gain=.3)
        s.shape(x + 4, y - 1, 24, 4, "wood", lambda d, k: d.rounded_rectangle((k, k, 23 * k, 3 * k), k, 255), base=.6)
        g = {str(n): ("gold", n) for n in range(9)}
        s.art("""
...6...
.6.6.6.
..676..
6678766
..565..
.5.5.5.
...4...
""", x + 12, y + 5, g)

    banner(0, 1)
    banner(4, -1)

    def spears(i, inks, boss):
        x = i * T
        for a, b in (((3, 21), (28, -1)), ((28, 21), (3, -1))):
            s.shape(x, y - 2, 32, 25, "wood", lambda d, k: d.line([((a[0]) * k, (a[1] + 2) * k), (b[0] * k, (b[1] + 3) * k)], 255, int(1.7 * k)), base=.6, gain=.2)
            q = 1 if b[0] > a[0] else -1
            s.shape(x, y - 2, 32, 25, "iron", lambda d, k: d.polygon([(b[0] * k, 1 * k), ((b[0] - 2.6 * q) * k, 6 * k), ((b[0] - 5 * q) * k, 6.4 * k), ((b[0] - 3.4 * q) * k, 3 * k)], 230), base=.7)
        s.shape(x + 5, y, 22, 22, inks, shield, base=.52, gain=.5)
        s.shape(x + 12, y + 7, 8, 8, boss, lambda d, k: (d.ellipse((k, k, 7 * k, 7 * k), 170), d.ellipse((2 * k, 2 * k, 5 * k, 5 * k), 255)), base=.6)

    spears(1, "red", "gold")
    spears(5, "iron", "gold")
    skull_on_wall(s, 2, horns=True)
    skull_on_wall(s, 6)
    torch(s, 3)
    niche_dead(s, 7)
    s.save()


def skull_on_wall(s, i, horns=False):
    x, y = i * T, 5 * T + CAP
    k = {str(n): ("bone", n) for n in range(9)} | {"r": ("red", 5)}
    if horns:                                             # a helmet with the head still in it
        s.shape(x + 2, y - 2, 28, 14, "bone", lambda d, k: (d.line([(10 * k, 10 * k), (5 * k, 8 * k), (2.6 * k, 2 * k)], 255, int(2.4 * k)), d.line([(18 * k, 10 * k), (23 * k, 8 * k), (25.4 * k, 2 * k)], 255, int(2.4 * k))), base=.62)
        s.shape(x + 8, y + 2, 16, 11, "iron", lambda d, k: (d.pieslice((k, k, 15 * k, 19 * k), 180, 360, 180), d.rectangle((7 * k, k, 9 * k, 10 * k), 255)), base=.56, gain=.5)
        s.art("""
0055555500
0561661650
0500650050
0500550050
.05521550.
..045540..
..051150..
...0000...
""", x + 11, y + 11, k)
    else:
        s.shape(x + 14, y + 12, 4, 11, "iron", lambda d, k: d.rectangle((k, 0, 3 * k, 11 * k), 220), base=.55)
        s.art("""
...000000...
..06777760..
.0678877760.
.0677777650.
.0600760040.
.0600760040.
.0566226540.
..05666540..
..05252520..
...040404...
""", x + 10, y + 3, k)


def torch(s, i):
    """An iron ring with a burnt-out brand: the light is the looter's."""
    x, y = i * T, 5 * T + CAP
    s.shape(x + 12, y + 2, 8, 19, "wood", lambda d, k: d.polygon([(2.4 * k, k), (5.6 * k, k), (4.8 * k, 18 * k), (3.4 * k, 18 * k)], 230), base=.4)
    s.shape(x + 10, y + 8, 12, 5, "iron", lambda d, k: d.rounded_rectangle((k, k, 11 * k, 4 * k), k, 240), base=.6)
    s.lay(np.full((4, 4), .06), x + 14, y + 2, "wood")
    yy, xx = np.mgrid[0:7, 0:16]
    soot = (np.abs(xx - 7.5) < 3 + yy * .5) & ((xx + yy) % 2 == 0)
    s.lay(np.full((7, 16), .05), x + 8, y - 4, None, soot)


def niche_dead(s, i):
    """A bed cut in the wall, and who lies in it."""
    x, y = i * T, 5 * T + CAP
    yy, xx = np.mgrid[0:15, 0:28]
    hole = (yy > 0) & (yy < 14) & (xx > 0) & (xx < 27)
    s.lay(np.where(yy < 3, .02, .06), x + 2, y + 4, None, hole)
    s.lay(np.full((1, 26), .72), x + 3, y + 18)
    k = {str(n): ("bone", n) for n in range(9)} | {"r": ("red", 3), "R": ("red", 4), "q": ("red", 2)}
    s.art("""
..0000....................
.066670...0000000.........
06777760.0rRRrRRr0000000..
0607067600rRrrRrrRRrRRrr00
05666650qrrqrrqrrRrrRrrR50
.05250.0qqrqqrqqrqqrqqrq40
..000..0000000000000000000
""", x + 3, y + 11, k)


def ossuary():
    """Walls laid of the dead themselves, dark between, on a stone foot."""
    s = Sheet("ossuary", "bone")
    r = s.rng
    face = np.full((T - CAP, W), .03)
    base(s, flags(r, W, 4 * T, .40, .066, spread=.05), face + .02, lip(r, .34))
    skull = """
..00000..
.0677760.
067887760
067777650
060676040
060575040
056626540
.0555540.
.0424240.
"""
    small = """
.00000.
0677760
0777750
0606040
0566540
.02420.
"""
    for row in (4, 5):
        y = row * T + CAP
        for x in range(0, W, 9):                          # thigh bones, ends out
            pass
        for j in range(2):
            off = 0 if j == 0 else 4
            for n in range(29):
                x = (n * 9 + off - 2) % (W + 4) - 2
                dark = int(r.integers(0, 3)) + j
                k = {str(q): ("bone", max(0, min(8, q - dark if q else 0))) for q in range(9)}
                art = skull if j else skull
                yy = y + 1 + j * 9 + int(r.integers(0, 2))
                for v, line in enumerate(art.strip("\n").split("\n")):
                    for u, ch in enumerate(line):
                        if ch in k and yy + v < y + 20:
                            self_x = (x + u) % W
                            s.px[yy + v, self_x] = (*RAMPS["bone"][k[ch][1]], 255)
        foot = courses(r, W, [4], 14, 34, .34, .10, chip=.3)
        s.lay(foot, 0, y + T - CAP - 4)
        s.px[y, :] = (*RAMPS["bone"][0], 255)
    y = 5 * T + CAP

    def shelf(i, what):
        x = i * T
        s.lay(np.full((20, 24), .03), x + 4, y + 1)
        for a, b, w, h in ((3, 0, 3, 21), (26, 0, 3, 21)):
            t = np.full((h, w), .03)
            stone(r, t, 0, 0, w, h, .5, .1, 0)
            s.lay(t, x + a, y + b)
        s.lay(np.array([[.75] * 20, [.4] * 20]), x + 6, y + 19)
        what(x + 6, y + 3)

    def urn(x, y):
        s.shape(x + 3, y, 14, 17, "red", lambda d, k: (d.rectangle((5 * k, k, 9 * k, 4 * k), 170), d.ellipse((k, 3 * k, 13 * k, 14 * k), 200), d.ellipse((3 * k, 4 * k, 9 * k, 10 * k), 255), d.rectangle((4 * k, 13 * k, 10 * k, 16 * k), 160)), base=.40, gain=.5)
        s.art("6.6.6.6.6\n.5.5.5.5.", x + 6, y + 7, {str(n): ("gold", n) for n in range(9)})

    def king(x, y):
        s.art("""
...6...6...6...
...7.6.7.6.7...
...76787876 ...
...56665665....
..00000000000..
.0677788777760.
.0678888777650.
.0677777776650.
.0600067000640.
.0600067000540.
.0560066005540.
..06661166540..
..05666655540..
...052525240...
...042424230...
""", x + 2, y + 1, {str(n): ("bone", n) for n in range(9)})
        g = {str(n): ("gold", n) for n in range(9)}
        s.art("...6...6...6...\n...7.6.7.6.7...\n...76787876....\n...56665665....", x + 2, y + 1, g)

    def candles(x, y):
        for dx, top in ((2, 8), (8, 4), (14, 9)):
            s.shape(x + dx, y + top, 5, 16 - top, "bone", lambda d, k: d.rectangle((k, k, 4 * k, 20 * k), 230), base=.66)
        s.art(".5.\n575\n686\n.6.", x + 9, y, {str(n): ("fire", n) for n in range(9)})

    def ribs(x, y):
        s.art("""
.........78.........
..00000..78..00000..
.0677776578567776 0.
06600000.78.0000066.
0600677765785677760.
.06760000780000676..
.0600677657856776 0.
..0676000780006760..
...00677657856760...
.....0600780060.....
.........78.........
....00677887760.....
...0677766667760....
...0660.67.0660.....
""", x, y + 1, {str(n): ("bone", max(0, n - 1)) for n in range(9)})

    shelf(0, urn)
    shelf(1, king)
    shelf(2, candles)
    shelf(4, ribs)
    shelf(5, king)
    shelf(6, urn)
    torch(s, 3)
    niche_dead(s, 7)
    s.save()


def old_stone():
    """The oldest halls, and the Wyrm's: black slabs cut by nobody known."""
    s = Sheet("old_stone", "basalt")
    r = s.rng
    base(s, flags(r, W, 4 * T, .45, .062, cell=32, spread=.045, wear=.05), courses(r, W, [23], 24, 44, .53, .11, chip=1.), lip(r, .36))
    y = 5 * T + CAP

    def cut(i, lines, inks=None):
        """Lines cut into the stone: dark, with a lit lower lip."""
        x = i * T
        im = Image.new("L", (T * 6, (T - CAP) * 6))
        lines(ImageDraw.Draw(im), 6)
        on = np.asarray(im.resize((T, T - CAP), Image.BOX)) > 120
        low = np.roll(on, 1, 0) & ~on
        s.lay(np.full(on.shape, .74), x, y, None, low)
        s.lay(np.full(on.shape, .06), x, y, inks, on)

    def coil(d, k):
        pts = []
        for n in range(90):
            a = n / 89 * 4.6 * math.pi
            q = 1.4 + n / 89 * 8.6
            pts.append(((16 + math.cos(a) * q * 1.25) * k, (11.5 + math.sin(a) * q) * k))
        d.line(pts, 255, int(1.5 * k))

    def snake(d, k):
        pts = [((2 + n * 28 / 60) * k, (12 + math.sin(n / 60 * 5.4 * math.pi) * 6) * k) for n in range(61)]
        d.line(pts, 255, int(1.7 * k))

    def eye(d, k):
        d.arc((4 * k, 2 * k, 28 * k, 26 * k), 205, 335, 255, int(1.5 * k))
        d.arc((4 * k, -3 * k, 28 * k, 21 * k), 25, 155, 255, int(1.5 * k))
        d.ellipse((13 * k, 7 * k, 19 * k, 16 * k), 255)

    cut(0, coil)
    cut(1, snake)
    cut(4, eye)
    cut(5, coil)
    s.px[y + 11, 4 * T + 15] = s.px[y + 10, 4 * T + 16] = (*RAMPS["fire"][5], 255)

    def fang(i):                                          # a serpent's head, jaws wide, out of the stone
        x = i * T
        def head(d, k):
            d.polygon([(3 * k, 8 * k), (7 * k, 2 * k), (12 * k, 1 * k), (16 * k, 1 * k), (21 * k, 2 * k), (25 * k, 8 * k), (22 * k, 11 * k), (19 * k, 20 * k), (9 * k, 20 * k), (6 * k, 11 * k)], 150)
            d.polygon([(7 * k, 7 * k), (10 * k, 3 * k), (18 * k, 3 * k), (21 * k, 7 * k), (16 * k, 9 * k), (12 * k, 9 * k)], 245)
        s.shape(x + 2, y, 28, 22, "basalt", head, base=.58, gain=.6)
        s.lay(np.full((7, 10), .0), x + 11, y + 11)
        s.art("55......55\n.5......5.", x + 11, y + 6, {"5": ("fire", 5)})
        s.art("880....088\n.7......7.\n.6......6.\n....rr....\n....rr....\n...r..r...", x + 11, y + 11, {str(n): ("bone", n) for n in range(9)} | {"r": ("red", 5)})

    fang(2)
    fang(6)
    torch(s, 3)
    niche_dead(s, 7)
    s.save()


def niche_wall():
    """The shelves of the dead, their grey stone turned to the colour of
    the galleries."""
    old = Image.open(OUT.parents[1] / "structures/niche_wall.png").convert("RGBA")
    a = np.asarray(old).astype(float)
    grey = a[..., :3] @ (.3, .59, .11) / 255
    r = RAMPS["bone"]
    out = np.asarray(old).copy()
    out[..., :3] = r[np.clip((grey * .92 * len(r)).astype(int), 0, len(r) - 1)]
    (OUT.parent / "structures").mkdir(exist_ok=True)
    Image.fromarray(out).save(OUT.parent / "structures/niche_wall.png")


SETS = {"warriors_rest": shield_ranks, "ossuary": ossuary, "old_stone": old_stone}

if __name__ == "__main__":
    for name in sys.argv[1:] or SETS:
        SETS[name]()
    if not sys.argv[1:]:
        niche_wall()
