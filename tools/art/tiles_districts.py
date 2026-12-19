"""District tilesets for the maze under the barrow field.

Every district gets a 15-frame strip of 32x32 tiles in exactly the layout of
godot/art/spr_wall_tileset.png, so the game can swap a district's look
without code changes:

     0-3  floor variants (any variant must sit next to any other)
     4-6  horizontal wall faces (top and bottom edges of a room)
       7  left wall column (also the top-left corner)
       8  right wall column (also the top-right corner)
       9  bottom-left corner: column on top, wall face below
      10  bottom-right corner
      11  stairs down (an opening in a wall face)
      12  stairs up
      13  open doorway
      14  closed doorway

Joining rules, as in the crypt set: faces run left to right and every face
variant shares one course layout, so a brick that crosses a tile edge has
the same shape and shade in every variant. Columns do the same top to
bottom. A corner copies rows 0-7 of the column and rows 8-31 of a plain
face, so it continues both. Floors keep their joints on the top and left
edges (or share one wrap-around texture), so variants tile in any order.

Also godot/art/tiles/special.png (opaque floor tiles, see SPECIAL) and
godot/art/tiles/special_overlay.png (transparent blood, scorch and crack
decals that sit on any district floor).

Everything is drawn procedurally with fixed seeds, so builds are
deterministic.

    cd tools/art && ONLY=tiles_districts python3 build.py --extra
    python3 tools/art/tiles_districts.py      # preview in /tmp/look
"""

from __future__ import annotations

import math
import random
import zlib

from PIL import Image

S = 32

RGBA = tuple


# --------------------------------------------------------------------------
# Small drawing kit
# --------------------------------------------------------------------------

def C(h: str, a: int = 255) -> RGBA:
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


def ramp(*hs: str) -> list:
    return [C(h) for h in hs]


def lerp(a: RGBA, b: RGBA, t: float) -> RGBA:
    t = max(0.0, min(1.0, t))
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3)) + (255,)


def rng_for(*parts) -> random.Random:
    return random.Random(zlib.crc32("|".join(map(str, parts)).encode()))


def pick(r: list, i: int) -> RGBA:
    return r[max(0, min(len(r) - 1, i))]


class T:
    """A 32x32 tile with a few drawing helpers."""

    def __init__(self, fill: RGBA | None = None):
        self.im = Image.new("RGBA", (S, S), fill or (0, 0, 0, 0))
        self.p = self.im.load()

    def copy(self) -> "T":
        t = T()
        t.im = self.im.copy()
        t.p = t.im.load()
        return t

    def put(self, x: int, y: int, c: RGBA, wrap: bool = False) -> None:
        if wrap:
            x %= S
            y %= S
        elif not (0 <= x < S and 0 <= y < S):
            return
        self.p[x, y] = c if len(c) == 4 else tuple(c) + (255,)

    def get(self, x: int, y: int) -> RGBA:
        return self.p[x % S, y % S]

    def mix(self, x: int, y: int, c: RGBA, a: float, wrap: bool = False) -> None:
        if wrap:
            x %= S
            y %= S
        elif not (0 <= x < S and 0 <= y < S):
            return
        old = self.p[x, y]
        if old[3] == 0:
            self.p[x, y] = tuple(c[:3]) + (int(255 * a),)
            return
        self.p[x, y] = lerp(old, c, a)[:3] + (old[3],)

    def rect(self, x0: int, y0: int, x1: int, y1: int, c: RGBA, wrap: bool = False) -> None:
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                self.put(x, y, c, wrap)

    def shade(self, x: int, y: int, f: float) -> None:
        if 0 <= x < S and 0 <= y < S:
            r, g, b, a = self.p[x, y]
            self.p[x, y] = (min(255, int(r * f)), min(255, int(g * f)), min(255, int(b * f)), a)

    def stamp(self, art: str, pal: dict, x0: int, y0: int, wrap: bool = False) -> None:
        rows = [r.strip() for r in art.strip("\n").splitlines() if r.strip()]
        for y, row in enumerate(rows):
            for x, ch in enumerate(row):
                if ch != ".":
                    self.put(x0 + x, y0 + y, pal[ch], wrap)

    def paste_rows(self, other: "T", y0: int, y1: int) -> None:
        for y in range(y0, y1 + 1):
            for x in range(S):
                self.p[x, y] = other.p[x, y]


def noise(seed, octaves=((4, 1.0), (8, 0.5), (16, 0.25))) -> list:
    """Value noise that wraps on both axes, values 0..1."""
    rng = rng_for("noise", seed)
    out = [[0.0] * S for _ in range(S)]
    total = 0.0
    for n, amp in octaves:
        g = [[rng.random() for _ in range(n)] for _ in range(n)]
        cs = S / n
        for y in range(S):
            fy = y / cs
            iy = int(fy)
            ty = fy - iy
            ty = ty * ty * (3 - 2 * ty)
            for x in range(S):
                fx = x / cs
                ix = int(fx)
                tx = fx - ix
                tx = tx * tx * (3 - 2 * tx)
                a = g[iy % n][ix % n]
                b = g[iy % n][(ix + 1) % n]
                c = g[(iy + 1) % n][ix % n]
                d = g[(iy + 1) % n][(ix + 1) % n]
                v = (a * (1 - tx) + b * tx) * (1 - ty) + (c * (1 - tx) + d * tx) * ty
                out[y][x] += v * amp
        total += amp
    lo = min(min(r) for r in out)
    hi = max(max(r) for r in out)
    return [[(v - lo) / (hi - lo) for v in r] for r in out]


def block(t: T, x: int, y: int, w: int, h: int, rp: list, base: int, rng: random.Random,
          rough: float = 0.12, bevel: bool = True, chip: float = 0.0,
          mortar: RGBA | None = None, wrap: bool = False, light_left: bool = False) -> None:
    """A beveled stone: lit top edge, shaded bottom and right edges."""
    for yy in range(h):
        for xx in range(w):
            i = base
            if bevel:
                if yy == 0:
                    i += 1
                elif yy == h - 1:
                    i -= 1
                elif xx == w - 1:
                    i -= 1
                elif light_left and xx == 0:
                    i += 1
            r = rng.random()
            if r < rough / 2:
                i -= 1
            elif r < rough:
                i += 1
            t.put(x + xx, y + yy, pick(rp, i), wrap)
    if chip and mortar:
        for cx, cy in ((x, y), (x + w - 1, y), (x, y + h - 1), (x + w - 1, y + h - 1)):
            if rng.random() < chip:
                t.put(cx, cy, mortar, wrap)


def run_layout(rng: random.Random, lengths: tuple) -> list:
    """Splits one 32-pixel course into stones that wrap around: returns
    (start, length) pairs, each length including one pixel of mortar."""
    off = rng.randrange(S)
    segs = []
    pos = 0
    lo, hi = min(lengths), max(lengths)
    while pos < S:
        rem = S - pos
        if rem <= hi:
            L = rem
        else:
            opts = [L for L in lengths if rem - L >= lo]
            L = rng.choice(opts) if opts else rem
        segs.append(((off + pos) % S, L))
        pos += L
    return segs


def crack(t: T, rng: random.Random, x: int, y: int, steps: int, col: RGBA,
          box=(1, 1, 30, 30), dx_bias: int = 0, dy_bias: int = 1) -> list:
    pts = []
    for _ in range(steps):
        if box[0] <= x <= box[2] and box[1] <= y <= box[3]:
            t.put(x, y, col)
            pts.append((x, y))
        x += rng.choice((-1, 0, 1, dx_bias))
        y += rng.choice((0, 1, dy_bias, -1 if dy_bias == 0 else 1))
    return pts


def dist_mask(mask: set, k: float) -> set:
    out = set()
    r = int(math.ceil(k))
    for (x, y) in mask:
        for dy in range(-r, r + 1):
            for dx in range(-r, r + 1):
                if dx * dx + dy * dy <= k * k + 0.01:
                    out.add((x + dx, y + dy))
    return out


def arch_mask(shape: str, width: int, top: int, bottom: int = 31) -> tuple:
    """Opening of an arch centred on the tile. Returns (mask, spring_y, cx)."""
    left = 16 - width // 2
    right = left + width - 1
    cx = (left + right) / 2
    r = width / 2
    mask = set()
    if shape == "flat":
        for y in range(top, bottom + 1):
            for x in range(left, right + 1):
                mask.add((x, y))
        return mask, top, cx
    if shape == "round":
        ys = top + r
        for y in range(top, bottom + 1):
            for x in range(left, right + 1):
                if y + 0.5 >= ys or (x - cx) ** 2 + (y + 0.5 - ys) ** 2 <= r * r:
                    mask.add((x, y))
        return mask, ys, cx
    # pointed: the overlap of two circles
    R = width * 0.85
    rise = math.sqrt(R * R - (R - r) ** 2)
    ys = top + rise
    c1 = right + 0.5 - R
    c2 = left - 0.5 + R
    for y in range(top, bottom + 1):
        for x in range(left, right + 1):
            px, py = x + 0.5, y + 0.5
            if py >= ys or ((px - c1) ** 2 + (py - ys) ** 2 <= R * R
                            and (px - c2) ** 2 + (py - ys) ** 2 <= R * R):
                mask.add((x, y))
    return mask, ys, cx


# Shared door-and-stairs colours.
WOOD = ramp("2a1a0e", "3c2814", "52361c", "6a4626", "805832")
IRON = ramp("1c1c20", "34363c", "5a5e66", "8a8e96")
BLACK = C("0a0a0c")
SKY = ramp("3c5a6e", "6e96aa", "a6cad6", "d6eef2")


# --------------------------------------------------------------------------
# Base district
# --------------------------------------------------------------------------

class District:
    name = "crypt"
    mortar = C("1e1c1c")
    stone = ramp("37373c", "4a4a50", "5e5e64", "747479", "8a8a8f", "a2a2a6")
    cap = None
    bases = (2, 2, 3)
    face_rows = [(0, 3), (4, 3), (8, 3), (12, 3), (16, 3), (20, 3), (24, 3), (28, 3)]
    face_lengths = (6, 7, 8, 9, 10, 12)
    face_rough = 0.10
    face_chip = 0.25
    col_cols = [(0, 3), (4, 3), (8, 3), (12, 3), (16, 3), (20, 3), (24, 3), (28, 3)]
    col_lengths = (8, 10, 12, 14)
    col_rough = 0.08
    col_bases = (2, 3, 3)
    col_stone = None
    # floors
    joint = C("2a2a2e")
    floor_ramp = ramp("4a4a4f", "58585d", "66666b", "737378", "828287")
    floor_bases = (2, 2, 2, 1, 3)
    floor_rough = 0.06
    # openings
    trim = None
    arch_shape = "round"
    arch_width = 14
    arch_top = 7
    frame = 2.4
    floor_glimpse = None
    door_bands = IRON

    # ---- helpers
    def rng(self, *k) -> random.Random:
        return rng_for(self.name, *k)

    def _face_layout(self) -> list:
        r = self.rng("face-layout")
        fixed = self.rng("face-fixed")
        bricks = []
        for ci, (y, h) in enumerate(self.face_rows):
            for (x, L) in run_layout(r, self.face_lengths):
                bricks.append(dict(x=x, y=y, w=L - 1, h=h, course=ci,
                                   cross=x + L - 1 > S, fbase=fixed.choice(self.bases)))
        return bricks

    def _col_layout(self) -> list:
        r = self.rng("col-layout")
        fixed = self.rng("col-fixed")
        bricks = []
        for ci, (x, w) in enumerate(self.col_cols):
            for (y, L) in run_layout(r, self.col_lengths):
                bricks.append(dict(x=x, y=y, w=w, h=L - 1, course=ci,
                                   cross=y + L - 1 > S, fbase=fixed.choice(self.col_bases)))
        return bricks

    # ---- faces
    def face_blocks(self, key) -> T:
        t = T(self.mortar)
        vr = self.rng("face", key)
        for b in self._face_layout():
            base = b["fbase"] if b["cross"] else vr.choice(self.bases)
            rp = self.cap if (self.cap and b["course"] == 0) else self.stone
            block(t, b["x"], b["y"], b["w"], b["h"], rp, base, vr, self.face_rough,
                  chip=self.face_chip, mortar=self.mortar, wrap=True)
        self.face_common(t, key)
        return t

    def face_common(self, t: T, key) -> None:
        """Decoration every face shares (bands, stains)."""

    def face_decor(self, t: T, v: int) -> None:
        pass

    def face(self, v: int) -> T:
        t = self.face_blocks(v)
        self.face_decor(t, v)
        return t

    def face_plain(self) -> T:
        return self.face_blocks("plain")

    # ---- columns
    def column_blocks(self) -> T:
        t = T(self.mortar)
        vr = self.rng("col")
        rp = self.col_stone or self.stone
        for b in self._col_layout():
            base = b["fbase"] if b["cross"] else vr.choice(self.col_bases)
            block(t, b["x"], b["y"], b["w"], b["h"], rp, base, vr, self.col_rough,
                  chip=0.1, mortar=self.mortar, wrap=True, light_left=True)
        return t

    def column_decor(self, t: T, side: str) -> None:
        pass

    def column_edge(self, t: T, side: str) -> None:
        """Dark lip on the side that faces the floor, light lip on the other."""
        inner = S - 1 if side == "L" else 0
        for y in range(S):
            t.put(inner, y, self.mortar)
            t.shade(inner + (-1 if side == "L" else 1), y, 0.8)

    def column(self, side: str) -> T:
        t = self.column_blocks()
        self.column_decor(t, side)
        self.column_edge(t, side)
        return t

    def corner(self, side: str) -> T:
        t = self.face_plain()
        col = self.column(side)
        t.paste_rows(col, 0, 7)
        self.corner_seam(t, side)
        return t

    def corner_seam(self, t: T, side: str) -> None:
        for x in range(S):
            t.shade(x, 7, 0.75)

    # ---- floors
    def floor_flags(self, v: int) -> list:
        return [(1, 1, 15, 15), (17, 1, 15, 15), (1, 17, 15, 15), (17, 17, 15, 15)]

    def floor(self, v: int) -> T:
        t = T(self.joint)
        r = self.rng("floor", v)
        for (x, y, w, h) in self.floor_flags(v):
            block(t, x, y, w, h, self.floor_ramp, r.choice(self.floor_bases), r,
                  self.floor_rough, chip=0.3, mortar=self.joint, light_left=True)
        self.floor_decor(t, v, r)
        return t

    def floor_decor(self, t: T, v: int, r: random.Random) -> None:
        pass

    # ---- openings
    def opening_mask(self):
        return arch_mask(self.arch_shape, self.arch_width, self.arch_top)

    def draw_frame(self, t: T, mask: set, ys: float, cx: float) -> None:
        trim = self.trim or self.stone
        ring = {p for p in dist_mask(mask, self.frame) if p not in mask}
        outer = {p for p in dist_mask(mask, self.frame + 1) if p not in mask and p not in ring}
        for (x, y) in outer:
            if 0 <= x < S and 0 <= y < S:
                t.put(x, y, self.mortar)
        r = self.rng("frame")
        for (x, y) in ring:
            if not (0 <= x < S and 0 <= y < S):
                continue
            if y + 0.5 < ys:
                a = math.atan2(ys - (y + 0.5), (x + 0.5) - cx)
                seg = int(a / (math.pi / 7))
                i = 3 if seg % 2 else 2
                if seg == 3:
                    i = 4
            else:
                seg = int((y - ys) // 6)
                i = 3 if seg % 2 else 2
                if (y - int(ys)) % 6 == 5:
                    i = 1
            d = min(abs(x - mx) + abs(y - my) for (mx, my) in mask if abs(mx - x) < 4 and abs(my - y) < 4)
            if d <= 1:
                i -= 1
            t.put(x, y, pick(trim, i + (1 if r.random() < 0.08 else 0)))

    def stairs_down(self, t: T, mask: set, ys: float) -> None:
        top = min(y for _, y in mask)
        for (x, y) in mask:
            t.put(x, y, BLACK)
        step_c = pick(self.trim or self.stone, 2)
        for k in range(6):
            yb = 31 - 3 * k
            fade = k / 6
            for (x, y) in mask:
                xs = sorted(xx for xx, yy in mask if yy == y)
                if not xs:
                    continue
                l, rr = xs[0] + k // 2, xs[-1] - k // 2
                if not (l <= x <= rr):
                    continue
                if y == yb - 2:
                    t.put(x, y, lerp(step_c, BLACK, fade + 0.05))
                elif yb - 1 <= y <= yb:
                    t.put(x, y, lerp(lerp(step_c, BLACK, 0.55), BLACK, fade))
        for (x, y) in mask:
            if y < top + 3:
                t.put(x, y, BLACK)

    def stairs_up(self, t: T, mask: set, ys: float) -> None:
        top = min(y for _, y in mask)
        bot = 31
        glow = self.glow_up()
        for (x, y) in mask:
            f = (y - top) / max(1, bot - top)
            t.put(x, y, lerp(glow[-1], glow[0], f * 1.1))
        step_c = pick(self.trim or self.stone, 3)
        for k in range(7):
            yb = 31 - 3 * k
            if yb - 2 < top + 3:
                break
            light = k / 7
            for (x, y) in mask:
                if y == yb - 2:
                    t.put(x, y, lerp(step_c, glow[-1], light * 0.7))
                elif yb - 1 <= y <= yb:
                    t.put(x, y, lerp(lerp(step_c, BLACK, 0.45), glow[1], light * 0.6))

    def glow_up(self) -> list:
        return SKY

    def door_closed(self, t: T, mask: set, ys: float) -> None:
        xs = [x for x, _ in mask]
        l, rr = min(xs), max(xs)
        mid = (l + rr) / 2
        top = min(y for _, y in mask)
        wood = self.door_wood()
        r = self.rng("door")
        for (x, y) in mask:
            plank = (x - l) // 3
            i = 2 + (plank % 2)
            if (x - l) % 3 == 0:
                i = 1
            if r.random() < 0.08:
                i -= 1
            t.put(x, y, pick(wood, i))
        for (x, y) in mask:
            if abs(x + 0.5 - (mid + 0.5)) < 0.6:
                t.put(x, y, wood[0])
        for by in (int(ys) + 2, 26):
            for x in range(l, rr + 1):
                if (x, by) in mask:
                    t.put(x, by, self.door_bands[1])
                    if (x - l) % 3 == 1:
                        t.put(x, by, self.door_bands[2])
        hx = int(mid)
        for (x, y) in ((hx - 2, 19), (hx + 3, 19)):
            t.put(x, y, self.door_bands[3])
            t.put(x, y + 1, self.door_bands[1])
        # shadow under the arch
        for (x, y) in mask:
            if (x, y - 1) not in mask or (x - 1, y) not in mask:
                t.shade(x, y, 0.6)

    def door_wood(self) -> list:
        return WOOD

    def door_open(self, t: T, mask: set, ys: float) -> None:
        top = min(y for _, y in mask)
        xs = [x for x, _ in mask]
        l, rr = min(xs), max(xs)
        fl = self.floor_glimpse or self.floor_ramp
        for (x, y) in mask:
            f = (y - top) / (31 - top)
            t.put(x, y, lerp(BLACK, C("1a1816"), f))
        # a glimpse of floor beyond, converging away from the viewer
        for y in range(26, 32):
            k = y - 26
            for x in range(l + 2 + (5 - k) // 2, rr - 1 - (5 - k) // 2):
                if (x, y) in mask:
                    t.put(x, y, lerp(BLACK, pick(fl, 2), 0.25 + k * 0.1))
            if y % 2 == 0:
                for x in range(l, rr + 1):
                    if (x, y) in mask and t.get(x, y) != BLACK:
                        t.shade(x, y, 0.8)
        # leaves swung back against the jambs
        wood = self.door_wood()
        for (x, y) in mask:
            if x in (l, l + 1, rr - 1, rr) and y > ys - 2:
                edge = x in (l + 1, rr - 1)
                t.put(x, y, pick(wood, 3 if edge else 1))
        for (x, y) in mask:
            if x in (l, rr) and y in (int(ys) + 2, 26):
                t.put(x, y, IRON[2])

    def opening(self, kind: str) -> T:
        t = self.face_plain()
        mask, ys, cx = self.opening_mask()
        self.draw_frame(t, mask, ys, cx)
        getattr(self, kind)(t, mask, ys)
        self.opening_decor(t, kind, mask, ys)
        return t

    def opening_decor(self, t: T, kind: str, mask: set, ys: float) -> None:
        pass

    # ---- whole strip
    def frames(self) -> list:
        return ([self.floor(v) for v in range(4)]
                + [self.face(v) for v in range(3)]
                + [self.column("L"), self.column("R"), self.corner("L"), self.corner("R")]
                + [self.opening(k) for k in ("stairs_down", "stairs_up", "door_open", "door_closed")])


# --------------------------------------------------------------------------
# Ossuary: bones and skulls in mortar, dusty pale floor
# --------------------------------------------------------------------------

BONE = ramp("4e463a", "6e6450", "968c6e", "bcb194", "dcd3b8", "f0ebd7")


class Ossuary(District):
    name = "ossuary"
    mortar = C("231c17")
    stone = ramp("3e3830", "544c40", "6a6052", "807666", "968c7a", "aaa08c")
    cap = BONE
    bases = (2, 3, 3)
    face_rows = [(0, 3)]
    face_lengths = (8, 10, 12)
    trim = ramp("4e463a", "6e6450", "8e846a", "aaa086", "c6bca0", "dcd3b8")
    joint = C("6a6052")
    floor_ramp = ramp("7e7464", "8e8472", "9c927e", "aaa08a", "b8ae98")
    floor_rough = 0.14
    arch_top = 9

    BPAL = {"J": BONE[5], "I": BONE[4], "i": BONE[2], "d": BONE[1], "k": C("16110e"), "m": C("231c17")}

    SKULL = """
        .IJJJI.
        IJJJJJI
        IJJJJIi
        IkkIkki
        IkkJkki
        .iIkIi.
        .iIiIi.
    """
    SKULL_JAW = """
        .IJJJI.
        IJJJJJI
        IJJJJIi
        IkkIkki
        IkkJkki
        .iIkIi.
        .dkkkd.
    """
    SKULL_TILT = """
        ..IJJI.
        .IJJJJI
        IJJJJIi
        IkkJkkI
        iIkkIkk
        .iIkIi.
        ..iIii.
    """
    SKULL_GONE = """
        .ddddd.
        dkkkkkd
        dkkkkkd
        dkkkkkd
        dkkkkkd
        .dkkkd.
        ..ddd..
    """
    BONE_H = """
        JI...........IJ
        IJJJJJJJJJJJJJI
        iIiiiiiiiiiiiIi
    """
    KNOB = """
        IJI
        JIi
        .i.
    """

    def face_common(self, t: T, key) -> None:
        r = self.rng("bones", key)
        fixed = self.rng("bones-fixed")
        # long bones laid flat under the ledge
        t.rect(0, 3, 31, 3, C("16110e"))
        for x0 in (0, 16):
            t.stamp(self.BONE_H, self.BPAL, x0, 4)
        # skull row (period 8, never crosses a tile edge)
        for x0 in (0, 8, 16, 24):
            t.stamp(self.SKULL, self.BPAL, x0, 8)
        # two rows of bone ends
        for row, y0 in enumerate((16, 19)):
            for x0 in range(0, 32, 4):
                t.stamp(self.KNOB, self.BPAL, x0 + 2 * row, y0, wrap=True)
        # second skull row, offset by half a skull; the one across the edge is fixed
        for x0 in (4, 12, 20, 28):
            t.stamp(self.SKULL, self.BPAL, x0, 23, wrap=True)
        # bone shafts at the foot
        for x0 in (8, 24):
            t.stamp(self.BONE_H, self.BPAL, x0, 30, wrap=True)
        # dust settled on every ledge
        for y in (7, 15, 22):
            for x in range(S):
                if r.random() < 0.35:
                    t.put(x, y, C("4a4034"))
        del fixed

    def face_decor(self, t: T, v: int) -> None:
        r = self.rng("skulls", v)
        alts = {0: [(8, 2, self.SKULL_JAW), (23, 12, self.SKULL_TILT)],
                1: [(8, 16, self.SKULL_GONE), (23, 20, self.SKULL_JAW), (8, 0, self.SKULL_TILT)],
                2: [(23, 4, self.SKULL_GONE), (8, 24, self.SKULL_JAW)]}[v]
        for (y0, x0, art) in alts:
            t.rect(x0, y0, x0 + 6, y0 + 6, self.mortar)
            t.stamp(art, self.BPAL, x0, y0)
        # dim a few skulls so the rows do not look stamped
        for x0 in (0, 8, 16, 24):
            if r.random() < 0.4:
                for y in range(8, 15):
                    for x in range(x0, x0 + 7):
                        t.shade(x, y, 0.85)
        if v == 2:
            # cobweb in the top corner
            for i in range(7):
                t.mix(31 - i, 3 + i // 2, C("c8c4b8"), 0.5)
                t.mix(31 - i // 2, 3 + i, C("c8c4b8"), 0.5)
                t.mix(28 - i // 3, 3 + i // 3 + 2, C("c8c4b8"), 0.3)

    def column_blocks(self) -> T:
        t = T(self.mortar)
        art = """
            IJi
            JJi
            IJi
            .J.
            .J.
            .J.
            .J.
            .I.
            .I.
            .I.
            .I.
            .i.
            IJi
            JIi
            .i.
        """
        for n, x0 in enumerate(range(0, 32, 4)):
            t.stamp(art, self.BPAL, x0 + 1, (n % 2) * 8, wrap=True)
            t.stamp(art, self.BPAL, x0 + 1, (n % 2) * 8 + 16, wrap=True)
        r = self.rng("colbones")
        for y in range(S):
            for x in range(S):
                if t.get(x, y) != self.mortar and r.random() < 0.08:
                    t.shade(x, y, 0.85)
        return t

    def column_decor(self, t: T, side: str) -> None:
        # a skull set into the column every tile
        x0 = 13
        t.rect(x0 - 1, 11, x0 + 7, 19, self.mortar)
        t.stamp(self.SKULL, self.BPAL, x0, 12)

    def floor_flags(self, v: int) -> list:
        return [[(1, 1, 18, 13), (20, 1, 12, 13), (1, 15, 11, 17), (13, 15, 19, 17)],
                [(1, 1, 13, 15), (15, 1, 17, 15), (1, 17, 20, 15), (22, 17, 10, 15)],
                [(1, 1, 31, 12), (1, 14, 15, 18), (17, 14, 15, 18)],
                [(1, 1, 15, 15), (17, 1, 15, 15), (1, 17, 15, 15), (17, 17, 15, 15)]][v]

    def floor_decor(self, t: T, v: int, r: random.Random) -> None:
        dust = C("c4baa4")
        for _ in range(60):
            t.mix(r.randrange(2, 30), r.randrange(2, 30), dust, 0.45)
        frags = [(5, 6), (22, 20), (12, 24), (25, 7)]
        for i, (x, y) in enumerate(frags[: 1 + v % 3]):
            x += r.randrange(-2, 3)
            y += r.randrange(-2, 3)
            if r.random() < 0.5:
                t.put(x, y, BONE[4]); t.put(x + 1, y, BONE[3]); t.put(x + 2, y, BONE[3])
                t.put(x + 1, y + 1, BONE[0]); t.put(x + 2, y + 1, BONE[0]); t.put(x + 3, y, BONE[4])
            else:
                t.put(x, y, BONE[3]); t.put(x + 1, y + 1, BONE[3]); t.put(x + 1, y + 2, BONE[0])
        if v == 1:
            # a tooth and a finger bone
            t.put(9, 27, BONE[5]); t.put(9, 28, BONE[2])
        if v == 2:
            crack(t, r, 8, 3, 10, C("6a6052"), box=(2, 2, 29, 12), dy_bias=0, dx_bias=1)

    def opening_decor(self, t: T, kind: str, mask: set, ys: float) -> None:
        # a skull keystone and two more down the jambs
        t.rect(11, 0, 19, 7, self.mortar)
        t.stamp(self.SKULL, self.BPAL, 12, 1)
        if kind.startswith("door"):
            return
        for x0 in (3, 22):
            t.rect(x0 - 1, 12, x0 + 7, 20, self.mortar)
            t.stamp(self.SKULL, self.BPAL, x0, 13)


# --------------------------------------------------------------------------
# Kin vaults: neat dressed stone, carved lintels, darker floor
# --------------------------------------------------------------------------

class KinVaults(District):
    name = "kin_vaults"
    mortar = C("1c1915")
    stone = ramp("3a352f", "4e4840", "625a50", "766d60", "898072", "9c9384")
    cap = ramp("4a443c", "5e574d", "736a5e", "887e70", "9c9284", "b0a798")
    bases = (2, 2, 3)
    face_rows = [(0, 7), (8, 7), (16, 7), (24, 7)]
    face_lengths = (13, 15, 16, 17, 19)
    face_rough = 0.05
    face_chip = 0.12
    col_cols = [(0, 10), (11, 10), (22, 10)]
    col_lengths = (10, 12, 16)
    col_rough = 0.04
    joint = C("15130f")
    floor_ramp = ramp("2e2a27", "37332f", "403b36", "49443e", "544e47")
    floor_rough = 0.05
    arch_shape = "flat"
    arch_width = 12
    arch_top = 12
    frame = 2.0
    floor_glimpse = ramp("2e2a27", "37332f", "403b36", "49443e")

    def face_common(self, t: T, key) -> None:
        # carved lintel band: a chain of lozenges between two incised lines
        groove = self.stone[0]
        for x in range(S):
            t.put(x, 0, self.cap[5])
            t.put(x, 1, groove)
            t.put(x, 2, self.cap[4])
            t.put(x, 5, groove)
            t.put(x, 6, self.cap[1])
            k = x % 8
            d = abs(k - 3.5)
            for y in (2, 3, 4):
                dy = abs(y - 3)
                if d + dy in (1.5, 2.5) and not (d == 3.5):
                    t.put(x, y, groove if y <= 3 else self.cap[5])
                elif d + dy < 1.5:
                    t.put(x, y, self.cap[5])
                elif y != 2:
                    t.put(x, y, self.cap[3])
            if k == 7:
                t.put(x, 3, groove)
        # the lintel overhangs: a shadow line beneath
        for x in range(S):
            t.put(x, 7, C("100e0b"))
            t.shade(x, 8, 0.8)

    def face_decor(self, t: T, v: int) -> None:
        r = self.rng("vault", v)
        if v == 1:
            # a sealed burial niche with an inscribed slab
            x0, y0, x1, y1 = 7, 10, 24, 28
            t.rect(x0 - 1, y0 - 1, x1 + 1, y1 + 1, self.mortar)
            t.rect(x0, y0, x1, y1, self.stone[3])
            t.rect(x0, y0, x1, y0, self.stone[5])
            t.rect(x0, y0, x0, y1, self.stone[4])
            t.rect(x1, y0, x1, y1, self.stone[1])
            t.rect(x0, y1, x1, y1, self.stone[1])
            for y in (13, 16, 19, 22):
                x = x0 + 3
                while x < x1 - 3:
                    n = r.randrange(1, 4)
                    for i in range(n):
                        if x + i < x1 - 2:
                            t.put(x + i, y, self.stone[0])
                            t.put(x + i, y + 1, self.stone[4])
                    x += n + 1
            # bronze rings to pull the slab
            for x in (x0 + 2, x1 - 2):
                t.put(x, 25, C("8c5a19")); t.put(x, 26, C("cd9628"))
        elif v == 2:
            # a small arched niche holding a cinerary urn
            mask, ys, cx = arch_mask("round", 12, 10, 28)
            for (x, y) in mask:
                t.put(x, y, C("14110e"))
            for (x, y) in mask:
                if (x, y - 1) not in mask:
                    t.put(x, y - 1, self.stone[5])
                if (x + 1, y) not in mask:
                    t.put(x + 1, y, self.stone[4])
            for x in range(9, 23):
                t.put(x, 29, self.stone[5])
                t.put(x, 30, self.stone[1])
            urn = """
                ..kk..
                .kddk.
                .eccd.
                kebccd
                kebccd
                .ebcd.
                ..kk..
                .kddk.
            """
            t.stamp(urn, {"k": C("3a2414"), "d": C("6e4626"), "c": C("8c5a32"),
                          "b": C("b07a44"), "e": C("4e321c")}, 13, 20)
            # soot from old offering lamps above the niche
            for y in range(8, 11):
                for x in range(12, 21):
                    t.shade(x, y, 0.85 + abs(x - 16) * 0.03)
        del r

    def opening_decor(self, t: T, kind: str, mask: set, ys: float) -> None:
        xs = [x for x, _ in mask]
        l, rr = min(xs), max(xs)
        top = min(y for _, y in mask)
        x0, x1, y0, y1 = l - 5, rr + 5, top - 6, top - 1
        t.rect(x0 - 1, y0 - 1, x1 + 1, y1 + 1, self.mortar)
        t.rect(x0, y0, x1, y1, self.cap[3])
        t.rect(x0, y0, x1, y0, self.cap[5])
        t.rect(x0, y1, x1, y1, self.cap[1])
        t.rect(x1, y0, x1, y1, self.cap[1])
        # carved: a sun disc flanked by running lines
        for x in range(x0 + 2, x1 - 1):
            if abs(x - 15.5) > 3:
                t.put(x, y0 + 2, self.stone[0])
                t.put(x, y0 + 3, self.cap[5])
        for (dx, dy) in ((-1, -1), (0, -1), (1, -1), (-2, 0), (2, 0), (-1, 1), (0, 1), (1, 1)):
            t.put(16 + dx, y0 + 2 + dy, self.stone[0])
        t.put(16, y0 + 2, C("cd9628"))
        for x in range(x0, x1 + 1):
            t.shade(x, y1 + 2, 0.7)
        # dressed jambs
        for y in range(top, S):
            for x in (l - 2, rr + 2):
                t.put(x, y, self.cap[4] if x < 16 else self.cap[2])
            for x in (l - 3, rr + 3):
                t.put(x, y, self.mortar)

    def floor_flags(self, v: int) -> list:
        return [[(1, 1, 15, 15), (17, 1, 15, 15), (1, 17, 15, 15), (17, 17, 15, 15)],
                [(1, 1, 31, 15), (1, 17, 15, 15), (17, 17, 15, 15)],
                [(1, 1, 15, 31), (17, 1, 15, 15), (17, 17, 15, 15)],
                [(1, 1, 15, 15), (17, 1, 15, 15), (1, 17, 31, 15)]][v]

    def floor_decor(self, t: T, v: int, r: random.Random) -> None:
        if v == 1:
            # a worn inscription across the long slab
            for x in range(6, 27, 2):
                if r.random() < 0.7:
                    t.put(x, 8, self.floor_ramp[0])
                    t.put(x, 9, self.floor_ramp[4])
        if v == 3:
            crack(t, r, 20, 18, 9, self.joint, box=(18, 18, 30, 30))
        for _ in range(8):
            t.put(r.randrange(2, 30), r.randrange(2, 30), self.floor_ramp[4])


# --------------------------------------------------------------------------
# Keepers' quarters: plaster and timber, plank and earth floors
# --------------------------------------------------------------------------

TIMBER = ramp("24170c", "3a2614", "50361c", "684826", "7e5a32")


class KeepersQuarters(District):
    name = "keepers_quarters"
    mortar = C("2a2018")
    plaster = ramp("6e6452", "8a7f68", "a69a7e", "bcb092", "cec3a6", "ddd3b8")
    stone = plaster
    earth = ramp("4a3826", "5a4530", "6a523a", "7a6046")
    planks = ramp("3e2a18", "543a22", "6a4a2c", "7e5a36", "926a40")
    trim = TIMBER
    arch_shape = "flat"
    arch_width = 14
    arch_top = 9
    frame = 2.0
    floor_glimpse = ramp("3e2a18", "543a22", "6a4a2c", "7e5a36")

    def plaster_wall(self, t: T, key, y0: int, y1: int, wrap_noise="plaster") -> None:
        n = noise(("kq", wrap_noise), ((4, 1.0), (16, 0.6)))
        r = self.rng("plaster", key)
        for y in range(y0, y1 + 1):
            for x in range(S):
                v = n[y][x]
                i = 3 + (1 if v > 0.7 else 0) - (1 if v < 0.3 else 0)
                if r.random() < 0.06:
                    i -= 1
                t.put(x, y, pick(self.plaster, i))
        # damp stains climbing from the floor
        for y in range(max(y0, 20), y1 + 1):
            for x in range(S):
                if n[(y * 3) % S][x] > 0.45 + (31 - y) * 0.02:
                    t.shade(x, y, 0.88)

    def beam(self, t: T, y0: int, y1: int, r: random.Random, x0: int = 0, x1: int = 31) -> None:
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                i = 2
                if y == y0:
                    i = 3
                elif y == y1:
                    i = 1
                elif (x * 7 + y * 3) % 11 == 0:
                    i = 1
                t.put(x, y, TIMBER[i])
        # grain
        for x in range(x0, x1 + 1):
            if (x + y0) % 9 < 3:
                t.put(x, (y0 + y1) // 2, TIMBER[1])

    def post(self, t: T, x0: int, x1: int, y0: int, y1: int) -> None:
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                i = 2
                if x == x0:
                    i = 3
                elif x == x1:
                    i = 1
                elif (y * 5 + x) % 13 == 0:
                    i = 1
                t.put(x, y, TIMBER[i])
            if y % 7 == 3:
                t.put((x0 + x1) // 2, y, TIMBER[1])
        for y in range(y0, y1 + 1):
            t.shade(x1 + 1, y, 0.8)

    def face_blocks(self, key) -> T:
        t = T(self.mortar)
        r = self.rng("kq-face", key)
        self.plaster_wall(t, key, 0, 31)
        self.beam(t, 0, 4, r)
        for x in range(S):
            t.shade(x, 5, 0.75)
        self.beam(t, 27, 31, r)
        for x in range(S):
            t.shade(x, 26, 0.85)
        # wooden pegs in the beams
        for x in (5, 21):
            t.put(x, 2, TIMBER[0]); t.put(x, 29, TIMBER[0])
        return t

    def face_decor(self, t: T, v: int) -> None:
        r = self.rng("kq", v)
        if v in (0, 1):
            self.post(t, 14, 17, 5, 26)
        if v == 1:
            # diagonal brace from post to sill
            for i in range(14):
                for w in range(3):
                    t.put(13 - i - w, 13 + i, TIMBER[2 if w == 1 else (3 if w == 0 else 1)])
            # a crack in the plaster
            crack(t, r, 25, 7, 14, self.plaster[1], box=(19, 6, 30, 25))
        if v == 0:
            # plaster fallen off, the rubble-stone wall showing behind
            patch = set()
            for y in range(10, 24):
                for x in range(20, 31):
                    if (x - 25) ** 2 / 20 + (y - 17) ** 2 / 36 < 1 + 0.25 * math.sin(x * 2.1 + y):
                        patch.add((x, y))
            stones = ramp("3a3632", "4e4a44", "625d56", "77716a")
            for (x, y) in patch:
                row = (y - 10) // 3
                joint = (y - 10) % 3 == 2 or (x + row * 3) % 6 == 0
                t.put(x, y, self.mortar if joint else stones[1 + (x // 6 + row) % 3])
            for (x, y) in patch:
                if (x, y - 1) not in patch:
                    t.put(x, y - 1, self.plaster[5])
                if (x - 1, y) not in patch:
                    t.put(x - 1, y, self.plaster[1])
                if (x, y + 1) not in patch:
                    t.put(x, y + 1, self.plaster[1])
        if v == 2:
            # a shelf with crockery and a hanging ladle
            self.post(t, 3, 5, 5, 26)
            self.beam(t, 15, 16, r, 6, 27)
            for x in range(6, 28):
                t.shade(x, 17, 0.75)
            jar = {"a": C("6e3723"), "b": C("a55a37"), "c": C("cd8c5a"), "k": C("1a1412")}
            t.stamp("""
                .kk.
                kcbk
                kbak
                kbak
                .aa.
            """, jar, 9, 10)
            t.stamp("""
                .kkk.
                kcccb
                kbbba
                .aaa.
            """, jar, 16, 11)
            t.stamp("""
                k..
                kc.
                kbk
            """, jar, 23, 12)
            # a bunch of drying herbs on a peg
            t.put(24, 17, TIMBER[0])
            for (x, y) in ((23, 18), (24, 18), (25, 18), (22, 19), (24, 19), (26, 19), (23, 20),
                           (25, 20), (22, 21), (26, 21), (24, 21)):
                t.put(x, y, C("5a6e34") if (x + y) % 2 else C("3e4e26"))
            t.put(24, 22, C("6e5a2e"))

    def column_blocks(self) -> T:
        t = T(self.mortar)
        n = noise(("kq", "col"), ((4, 1.0), (16, 0.6)))
        r = self.rng("kq-col")
        for y in range(S):
            for x in range(S):
                v = n[y][x]
                i = 3 + (1 if v > 0.7 else 0) - (1 if v < 0.3 else 0)
                if r.random() < 0.05:
                    i -= 1
                t.put(x, y, pick(self.plaster, i))
        # the wall top: a timber plate down the middle
        for y in range(S):
            for x in range(11, 21):
                i = 2
                if x == 11:
                    i = 3
                elif x == 20:
                    i = 1
                elif (y * 3 + x * 5) % 17 == 0:
                    i = 1
                t.put(x, y, TIMBER[i])
            t.shade(21, y, 0.8)
            t.shade(10, y, 0.9)
        # plate joints
        for y in (5, 21):
            for x in range(11, 21):
                t.put(x, y, TIMBER[0])
        return t

    def corner(self, side: str) -> T:
        t = super().corner(side)
        return t

    def floor(self, v: int) -> T:
        t = T()
        r = self.rng("kq-floor", v)
        en = noise(("kq", "earth"), ((8, 1.0), (16, 0.5)))
        gn = noise(("kq", "grain"), ((4, 1.0), (16, 0.4)))
        # packed earth under everything
        for y in range(S):
            for x in range(S):
                e = en[y][x]
                t.put(x, y, pick(self.earth, int(e * 2.6) + (1 if r.random() < 0.08 else 0)))
        boards = [(0, 0), (8, 16), (16, 0), (24, 16)]  # (top row, joint x)
        # broken-out stretches: (board, x from, x to), always inside the tile
        gaps = {0: [], 1: [], 2: [], 3: [(2, 7, 21)]}[v]
        for bi, (y0, jx) in enumerate(boards):
            base = 2 if bi % 2 else 3
            for y in range(y0, y0 + 8):
                for x in range(S):
                    i = base
                    if y == y0:
                        i = 0
                    elif y == y0 + 1:
                        i = base + 1
                    elif y == y0 + 7:
                        i = base - 1
                    elif y - y0 in (3, 5) and gn[(y0 * 3 + y) % S][x] > 0.55:
                        i = base - 1
                    t.put(x, y, pick(self.planks, i))
                if y != y0:
                    t.put(jx, y, self.planks[0])
            for nx in (jx + 2, (jx + 30) % 32):
                t.put(nx, y0 + 2, C("2a2a2e"))
                t.put(nx, y0 + 6, C("2a2a2e"))
            for (gb, gx0, gx1) in gaps:
                if gb != bi:
                    continue
                for x in range(gx0, gx1 + 1):
                    # splintered ends
                    lo = y0 + (1 + (x * 7) % 3 if x in (gx0, gx0 + 1, gx1 - 1, gx1) else 0)
                    for y in range(lo, y0 + 8):
                        t.put(x, y, pick(self.earth, int(en[y][x] * 2.6)))
                    t.put(x, y0 + 8, self.planks[0]) if y0 + 8 < S else None
                for x in range(gx0, gx1 + 1):
                    t.put(x, y0 + 1, lerp(t.get(x, y0 + 1), BLACK, 0.4))
        if v == 1:
            # one newer board, paler, nailed in later
            for y in range(17, 24):
                for x in range(5, 27):
                    t.put(x, y, lerp(t.get(x, y), C("a07a4a"), 0.3))
            for x in (5, 26):
                for y in range(17, 24):
                    t.put(x, y, self.planks[0])
        if v == 2:
            # a knot and a dark spill soaked into the boards
            t.put(9, 11, self.planks[0]); t.put(10, 11, self.planks[1]); t.put(9, 12, self.planks[1])
            for y in range(17, 24):
                for x in range(17, 28):
                    if (x - 22) ** 2 + (y - 20) ** 2 * 2.2 < 18:
                        t.shade(x, y, 0.78)
        if v == 3:
            for _ in range(6):
                x, y = r.randrange(4, 19), r.randrange(18, 23)
                t.put(x, y, C("6e6a62"))
        return t

    def opening_decor(self, t: T, kind: str, mask: set, ys: float) -> None:
        # timber jambs and a heavy lintel instead of a stone arch
        xs = [x for x, _ in mask]
        l, rr = min(xs), max(xs)
        top = min(y for _, y in mask)
        r = self.rng("kq-door")
        self.beam(t, top - 4, top - 1, r, l - 3, rr + 3)
        for x in range(l - 3, rr + 4):
            t.shade(x, top, 0.7) if (x, top) in mask else None
        self.post(t, l - 3, l - 1, top, 31)
        self.post(t, rr + 1, rr + 3, top, 31)

    def draw_frame(self, t, mask, ys, cx):
        pass


# --------------------------------------------------------------------------
# Drowned halls: wet dark stone, algae, puddled floors
# --------------------------------------------------------------------------

ALGAE = ramp("16301e", "1e4628", "2e5e30", "3c783c", "5e9a48")
WATER = ramp("101e28", "16303e", "1e4254", "2e5c70", "5a8c9e", "9ccad6")


class DrownedHalls(District):
    name = "drowned_halls"
    mortar = C("0e1416")
    stone = ramp("1a2224", "232e30", "2c3a3c", "374848", "445858", "566c6a")
    cap = ramp("1e2a2a", "283838", "334646", "405656", "4e6666", "647e7a")
    bases = (2, 2, 3, 1)
    face_rows = [(0, 3), (4, 3), (8, 3), (12, 3), (16, 3), (20, 3), (24, 3), (28, 3)]
    face_lengths = (5, 7, 8, 9, 11)
    face_rough = 0.14
    face_chip = 0.3
    col_bases = (1, 2, 2, 3)
    joint = C("0e1416")
    floor_ramp = ramp("1e2628", "273234", "303c3e", "3a4848", "465656")
    floor_rough = 0.12
    trim = ramp("1e2828", "2a3838", "364848", "445858", "526868", "687e7c")
    floor_glimpse = WATER

    def face_common(self, t: T, key) -> None:
        r = self.rng("wet", key)
        # wet sheen on the top edges
        for y in range(S):
            for x in range(S):
                if t.get(x, y) != self.mortar and t.get(x, y - 1) == self.mortar and r.random() < 0.22:
                    t.put(x, y, C("6e8e90"))
        # tide line: the lower courses are stained darker and greener
        for y in range(22, S):
            for x in range(S):
                c = t.get(x, y)
                t.put(x, y, lerp(c, C("13261c"), 0.35 if y > 24 else 0.18))
        for x in range(S):
            if r.random() < 0.7:
                t.put(x, 22, ALGAE[2] if r.random() < 0.5 else ALGAE[1])
        # algae in the mortar
        for y in (3, 7, 11):
            for x in range(S):
                if t.get(x, y) == self.mortar and r.random() < 0.5 - y * 0.03:
                    t.put(x, y, ALGAE[1])

    def drips(self, t: T, r: random.Random, density: float, maxlen: int) -> None:
        for x in range(S):
            if r.random() < density:
                L = r.randrange(2, maxlen)
                for y in range(0, L):
                    t.put(x, y, pick(ALGAE, 4 - (y * 4) // max(1, L)))
                if r.random() < 0.4:
                    t.put(x, L + 1, C("8cbcc4"))

    def face_decor(self, t: T, v: int) -> None:
        r = self.rng("drown", v)
        if v == 0:
            self.drips(t, r, 0.35, 9)
        elif v == 1:
            self.drips(t, r, 0.8, 18)
        else:
            self.drips(t, r, 0.2, 6)
            # water seeping out of a joint and running down the face
            x = 19
            for y in range(9, S):
                t.put(x, y, WATER[3] if y % 3 else WATER[4])
                t.put(x + 1, y, lerp(t.get(x + 1, y), WATER[2], 0.5))
                if y in (14, 23):
                    x -= 1
            for y in range(6, 9):
                t.put(20, y, ALGAE[3])
            for xx in range(x - 3, x + 4):
                t.put(xx, 31, lerp(t.get(xx, 31), WATER[3], 0.6))

    def column_decor(self, t: T, side: str) -> None:
        r = self.rng("drown-col", side)
        for x in range(S):
            if r.random() < 0.3:
                y0 = r.randrange(S)
                for y in range(y0, y0 + r.randrange(3, 10)):
                    t.put(x, y, pick(ALGAE, 1 + (y - y0) % 3), wrap=True)
            if r.random() < 0.12:
                t.put(x, r.randrange(S), C("6e8e90"))

    def puddle(self, t: T, cx: float, cy: float, rx: float, ry: float, r: random.Random) -> None:
        pts = set()
        for y in range(2, 30):
            for x in range(2, 30):
                d = ((x + 0.5 - cx) / rx) ** 2 + ((y + 0.5 - cy) / ry) ** 2
                wob = 0.15 * math.sin(x * 1.3 + y * 0.9 + cx)
                if d < 1 + wob:
                    pts.add((x, y))
        for (x, y) in pts:
            # still water: mostly the dark of the ceiling, a little of the stone below
            t.put(x, y, lerp(t.get(x, y), WATER[1], 0.75))
        for (x, y) in pts:
            if (x, y - 1) not in pts:
                t.put(x, y, lerp(t.get(x, y), BLACK, 0.3))
            elif (x, y + 1) not in pts:
                t.put(x, y, lerp(t.get(x, y), WATER[3], 0.6))
        # one soft reflection streak
        ys = int(cy - ry * 0.2)
        xs = sorted(x for (x, y) in pts if y == ys)
        if len(xs) > 4:
            for x in xs[1:max(2, len(xs) // 2)]:
                t.put(x, ys, lerp(t.get(x, ys), WATER[4], 0.6))
            t.put(xs[1], ys, WATER[5])

    def floor_decor(self, t: T, v: int, r: random.Random) -> None:
        for y in range(S):
            for x in range(S):
                if t.get(x, y) == self.joint and r.random() < 0.35:
                    t.put(x, y, ALGAE[0] if r.random() < 0.6 else ALGAE[1])
        if v == 0:
            self.puddle(t, 10, 22, 4.5, 2.5, r)
        elif v == 1:
            self.puddle(t, 16, 15, 10, 6.5, r)
        elif v == 2:
            self.puddle(t, 8, 9, 4, 2.5, r)
            self.puddle(t, 22, 23, 6, 3.5, r)
        else:
            self.puddle(t, 20, 10, 7, 4, r)
            for _ in range(8):
                t.put(r.randrange(3, 14), r.randrange(18, 29), ALGAE[2])
        # wet glints on the stone
        for _ in range(8):
            t.put(r.randrange(1, 31), r.randrange(1, 31), C("56706e"))

    def stairs_down(self, t: T, mask: set, ys: float) -> None:
        super().stairs_down(t, mask, ys)
        # the steps run down into black water
        for (x, y) in mask:
            if 22 <= y <= 25:
                t.put(x, y, WATER[0] if y > 22 else WATER[2])
        xs = sorted(x for x, y in mask if y == 22)
        for x in xs[2:-2:3]:
            t.put(x, 22, WATER[4])

    def opening_decor(self, t: T, kind: str, mask: set, ys: float) -> None:
        r = self.rng("drown-op", kind)
        for x in range(S):
            if (x, 8) not in mask and r.random() < 0.35:
                for y in range(0, r.randrange(2, 7)):
                    if (x, y) not in mask:
                        t.put(x, y, pick(ALGAE, 4 - y))


# --------------------------------------------------------------------------
# Shrine: smooth dark basalt, faint purple painted bands, inlaid floor
# --------------------------------------------------------------------------

PURPLE = ramp("2a1838", "3e2052", "55306c", "6e4488", "8c62a6")


class Shrine(District):
    name = "shrine"
    mortar = C("0c0b10")
    stone = ramp("17151c", "1e1c24", "25222c", "2d2a35", "36323f", "45404e")
    cap = ramp("1e1c24", "26232d", "2f2b37", "3a3644", "4a4554", "5e5868")
    bases = (2, 2, 3)
    face_rows = [(0, 7), (8, 15), (24, 7)]
    face_lengths = (15, 16, 17, 21)
    face_rough = 0.03
    face_chip = 0.0
    col_cols = [(0, 15), (16, 16)]
    col_lengths = (16, 15, 17)
    col_rough = 0.02
    joint = C("100e14")
    floor_ramp = ramp("1a1820", "211e28", "28252f", "302c38", "3a3644")
    floor_rough = 0.0
    trim = ramp("1e1c24", "2a2632", "36323f", "45404e", "56506a", "6e6884")
    arch_shape = "pointed"
    arch_width = 14
    arch_top = 6
    floor_glimpse = ramp("1a1820", "211e28", "28252f", "302c38")

    door_bands = [PURPLE[0], PURPLE[1], PURPLE[3], PURPLE[4]]

    def glow_up(self):
        return ramp("2a2440", "4e4670", "8a80b0", "c6bce0")

    def door_wood(self) -> list:
        return ramp("100e14", "1a1720", "24202c", "2e2a38", "3a3546")

    def face_common(self, t: T, key) -> None:
        r = self.rng("sheen", key)
        # polished: a soft diagonal sheen on each block
        for y in range(S):
            for x in range(S):
                c = t.get(x, y)
                if c == self.mortar:
                    continue
                if (x + y) % 23 in (0, 1) and y > 8:
                    t.put(x, y, lerp(c, C("5a5468"), 0.35))
        # painted bands, faded: a wide one with a lozenge chain, a thin one below
        for x in range(S):
            for y in range(11, 16):
                t.mix(x, y, PURPLE[1], 0.55)
            t.mix(x, 11, PURPLE[3], 0.5)
            t.mix(x, 15, PURPLE[3], 0.5)
            k = x % 8
            d = abs(k - 3.5)
            for y in range(12, 15):
                if abs(y - 13) + d <= 2.6 and abs(y - 13) + d >= 1.4:
                    t.mix(x, y, PURPLE[4], 0.55)
            if k in (3, 4):
                t.mix(x, 13, PURPLE[2], 0.6)
            t.mix(x, 27, PURPLE[2], 0.45)
            t.mix(x, 28, PURPLE[2], 0.35)
            t.mix(x, 3, PURPLE[2], 0.35)
        # flaking paint
        for _ in range(14):
            x, y = r.randrange(S), r.choice((11, 12, 13, 14, 15, 27, 28))
            t.put(x, y, self.stone[2])

    def face_decor(self, t: T, v: int) -> None:
        r = self.rng("shrine", v)
        if v == 1:
            # a faded painted sigil: a crescent over a closed circle
            cx, cy = 16, 21
            for y in range(17, 31):
                for x in range(9, 24):
                    d = math.hypot(x - cx, y - cy)
                    if 3.2 <= d <= 4.4:
                        t.mix(x, y, PURPLE[4], 0.55)
                    d2 = math.hypot(x - cx, y - (cy - 3))
                    if 5.5 <= d2 <= 6.6 and y < cy - 3 and math.hypot(x - cx, y - (cy - 5)) > 6.2:
                        t.mix(x, y, PURPLE[3], 0.6)
            t.mix(cx, cy, PURPLE[4], 0.7)
        elif v == 2:
            # a shallow niche holding a candle stub, and old wax runs
            t.rect(12, 17, 19, 29, C("0a090e"))
            for x in range(12, 20):
                t.put(x, 17, self.stone[0])
            for y in range(17, 30):
                t.put(12, y, self.stone[0])
            t.rect(15, 24, 16, 28, C("cdc3a5"))
            t.put(15, 24, C("f0ebd7"))
            t.put(16, 23, C("1a1412"))
            t.put(16, 22, C("faaa32"))
            t.put(16, 21, C("fff096"))
            for y in range(18, 29):
                for x in range(13, 19):
                    d = math.hypot(x - 16, y - 22)
                    if d < 5:
                        t.mix(x, y, C("6e4a32"), 0.25 * (1 - d / 5))
            for y in range(29, 31):
                t.put(14, y, C("cdc3a5")); t.put(17, y + 1, C("cdc3a5"))
        del r

    def column_decor(self, t: T, side: str) -> None:
        # a painted stripe running along the wall top
        for y in range(S):
            for x in (14, 15, 16, 17):
                t.mix(x, y, PURPLE[1], 0.5)
            t.mix(13, y, PURPLE[3], 0.4)
            t.mix(18, y, PURPLE[3], 0.4)
            if y % 8 in (3, 4):
                t.mix(15, y, PURPLE[4], 0.5)
                t.mix(16, y, PURPLE[4], 0.5)

    def floor(self, v: int) -> T:
        t = T()
        r = self.rng("shrine-floor", v)
        for y in range(S):
            for x in range(S):
                # polished slab with a long soft reflection
                s = (x + 2 * y) % 40
                c = self.floor_ramp[2] if s > 4 else self.floor_ramp[3]
                t.put(x, y, c)
        for i in range(S):
            t.put(i, 0, self.joint)
            t.put(0, i, self.joint)
        inlay = ramp("3e3a4e", "564f6c", "6e6788")
        # diamond lattice, meets the neighbours at the edge midpoints
        for y in range(S):
            for x in range(S):
                d = abs(x - 15.5) + abs(y - 15.5)
                if 15.5 <= d < 16.5:
                    t.put(x, y, inlay[2] if y < 16 else inlay[1])
                elif 16.5 <= d < 17.5:
                    t.put(x, y, C("121016"))
        motif = v
        cx, cy = 15.5, 15.5
        for y in range(S):
            for x in range(S):
                d = math.hypot(x - cx, y - cy)
                if motif == 0 and 3.5 <= d <= 4.6:
                    t.mix(x, y, PURPLE[2], 0.7)
                if motif == 1 and (abs(x - cx) + abs(y - cy) <= 3.5 and
                                   (abs(x - cx) < 1 or abs(y - cy) < 1)):
                    t.put(x, y, inlay[1])
                if motif == 3 and 5.5 <= d <= 6.6:
                    t.mix(x, y, PURPLE[2], 0.6)
        if motif == 0:
            t.put(15, 15, PURPLE[4]); t.put(16, 16, PURPLE[4]); t.put(15, 16, PURPLE[3]); t.put(16, 15, PURPLE[3])
        if motif == 2:
            crack(t, r, 6, 20, 12, C("0e0c12"), box=(2, 17, 14, 29), dx_bias=1)
        if motif == 3:
            for (x, y) in ((15, 15), (16, 16), (15, 16), (16, 15)):
                t.put(x, y, inlay[2])
        for _ in range(4):
            x, y = r.randrange(3, 29), r.randrange(3, 29)
            t.mix(x, y, C("8a84a0"), 0.5)
        return t

    def opening_decor(self, t: T, kind: str, mask: set, ys: float) -> None:
        ring = {p for p in dist_mask(mask, self.frame + 1.2) if p not in dist_mask(mask, self.frame + 0.3)}
        for (x, y) in ring:
            t.mix(x, y, PURPLE[3], 0.55)


# --------------------------------------------------------------------------
# Warriors' rest: heavy ashlar, faded banners and shields
# --------------------------------------------------------------------------

BANNER = ramp("3c1414", "561c1a", "702a24", "86403a", "9a5a4e")


class WarriorsRest(District):
    name = "warriors_rest"
    mortar = C("1a1613")
    stone = ramp("3a332e", "4c443d", "5e554c", "70665b", "82776a", "958a7c")
    cap = ramp("443c36", "574e46", "6a6056", "7d7266", "908476", "a49888")
    bases = (2, 2, 3, 1)
    face_rows = [(0, 7), (8, 11), (20, 11)]
    face_lengths = (14, 16, 18, 20)
    face_rough = 0.18
    face_chip = 0.45
    col_cols = [(0, 15), (16, 16)]
    col_lengths = (10, 11, 14)
    col_rough = 0.15
    joint = C("2a2420")
    floor_ramp = ramp("4a433c", "564e46", "625950", "6e655a", "7c7266")
    floor_rough = 0.1
    trim = ramp("443c36", "574e46", "6a6056", "7d7266", "908476", "a49888")

    def face_common(self, t: T, key) -> None:
        r = self.rng("chisel", key)
        # tooled faces: short horizontal chisel strokes
        for _ in range(40):
            x, y = r.randrange(S), r.randrange(9, 31)
            if t.get(x, y) != self.mortar and t.get(x + 1, y) != self.mortar:
                t.shade(x, y, 0.85)
                t.shade(x + 1, y, 0.85)
        # iron pegs in the cap for hanging things
        for x in (8, 24):
            t.put(x, 5, IRON[2]); t.put(x, 6, IRON[0])

    def face_decor(self, t: T, v: int) -> None:
        r = self.rng("war", v)
        if v == 1:
            # a faded banner hanging from a pole
            for x in range(7, 26):
                t.put(x, 5, TIMBER[3] if x not in (7, 25) else IRON[2])
                t.put(x, 6, TIMBER[1])
            bottoms = {}
            for x in range(9, 24):
                bottoms[x] = 25 + (2 if x in (15, 16, 17) else 0) - abs(x - 16) // 3 + r.randrange(0, 2)
            for x in range(9, 24):
                for y in range(7, bottoms[x] + 1):
                    i = 2
                    if (x - 9) % 4 == 3:
                        i = 1
                    elif (x - 9) % 4 == 1:
                        i = 3
                    if x in (9, 23):
                        i = 0
                    c = pick(BANNER, i)
                    c = lerp(c, self.stone[3], 0.15 + 0.15 * (y - 7) / 20)
                    t.put(x, y, c)
                t.put(x, bottoms[x] + 1, self.mortar)
            # emblem: a pale chevron over a star, faded thread
            emb = C("b4a07a")
            for i in range(5):
                t.mix(16 - i, 12 + i, emb, 0.7)
                t.mix(16 + i, 12 + i, emb, 0.7)
                t.mix(16 - i, 13 + i, emb, 0.5)
                t.mix(16 + i, 13 + i, emb, 0.5)
            for (dx, dy) in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
                t.mix(16 + dx, 20 + dy, emb, 0.7)
            # moth holes and tears
            for _ in range(7):
                x, y = r.randrange(10, 23), r.randrange(9, 24)
                t.put(x, y, self.stone[1])
            for y in range(7, 26):
                t.shade(24, y, 0.7)
        elif v == 2:
            # two spears crossed behind a round shield
            for i in range(26):
                for (x, y) in ((4 + i, 29 - i), (27 - i, 29 - i)):
                    t.put(x, y, TIMBER[3] if i % 5 else TIMBER[1])
                    t.put(x, y + 1, TIMBER[1])
            for (x, y) in ((29, 3), (30, 2), (28, 3), (29, 2), (2, 3), (1, 2), (3, 3), (2, 2)):
                t.put(x, y, IRON[2])
            t.put(30, 2, IRON[3]); t.put(1, 2, IRON[3])
            cx, cy = 15.5, 17.5
            for y in range(S):
                for x in range(S):
                    d = math.hypot(x - cx, y - cy)
                    if d <= 7.6:
                        if d > 6.5:
                            c = IRON[1] if y > cy else IRON[2]
                        else:
                            quarter = (x < cx) != (y < cy)
                            c = BANNER[2] if quarter else C("a0906c")
                            c = lerp(c, self.stone[3], 0.25)
                            if (x + y * 3) % 7 == 0:
                                c = lerp(c, TIMBER[2], 0.5)
                        t.put(x, y, c)
                    elif d <= 8.6 and y > cy:
                        t.shade(x + 1, y + 1, 0.7)
            for (x, y) in ((15, 17), (16, 17), (15, 18), (16, 18)):
                t.put(x, y, IRON[3] if (x, y) == (15, 17) else IRON[2])
            # a dent and a sword cut
            for i in range(4):
                t.put(10 + i, 13 + i, self.stone[0])

    def floor_flags(self, v: int) -> list:
        return [[(1, 1, 15, 15), (17, 1, 15, 15), (1, 17, 15, 15), (17, 17, 15, 15)],
                [(1, 1, 31, 15), (1, 17, 15, 15), (17, 17, 15, 15)],
                [(1, 1, 15, 15), (17, 1, 15, 15), (1, 17, 31, 15)],
                [(1, 1, 15, 31), (17, 1, 15, 31)]][v]

    def floor_decor(self, t: T, v: int, r: random.Random) -> None:
        # worn smooth where generations of mourners walked: each flag dished
        for (fx, fy, fw, fh) in self.floor_flags(v):
            cx, cy = fx + fw / 2, fy + fh / 2
            for y in range(fy + 1, fy + fh - 1):
                for x in range(fx + 1, fx + fw - 1):
                    d = math.hypot((x + 0.5 - cx) / (fw / 2), (y + 0.5 - cy) / (fh / 2))
                    if d < 0.8:
                        t.put(x, y, lerp(t.get(x, y), self.floor_ramp[4], 0.22 * (1 - d / 0.8)))
        for _ in range(14):
            x, y = r.randrange(2, 30), r.randrange(2, 30)
            t.put(x, y, self.floor_ramp[0])
        if v == 2:
            crack(t, r, 5, 18, 12, self.joint, box=(2, 18, 30, 30), dx_bias=1, dy_bias=0)
        if v == 3:
            # a dropped arrowhead
            t.put(22, 22, IRON[2]); t.put(23, 21, IRON[3]); t.put(21, 23, TIMBER[2]); t.put(20, 24, TIMBER[2])

    def opening_decor(self, t: T, kind: str, mask: set, ys: float) -> None:
        # a small shield on the keystone
        t.stamp("""
            .kkk.
            kRrRk
            kRRRk
            .kRk.
            ..k..
        """, {"k": IRON[0], "R": BANNER[3], "r": IRON[3]}, 14, 0)


# --------------------------------------------------------------------------
# King's row: grand pale stone, gold trim, large fine flagstones
# --------------------------------------------------------------------------

GOLD = ramp("5a3c10", "8c5a19", "b4821e", "cd9628", "e6be4a", "fad764")


class KingsRow(District):
    name = "kings_row"
    mortar = C("5e5848")
    stone = ramp("8a8270", "a29a86", "b6ae98", "c8c0aa", "d8d1bc", "e8e2d0")
    cap = ramp("8a8270", "a29a86", "b6ae98", "c8c0aa", "d8d1bc", "e8e2d0")
    bases = (2, 3, 3)
    face_rows = [(0, 7), (8, 11), (20, 11)]
    face_lengths = (15, 16, 17, 21)
    face_rough = 0.03
    face_chip = 0.05
    col_cols = [(0, 31)]
    col_lengths = (16,)
    col_rough = 0.02
    joint = C("7a7260")
    floor_ramp = ramp("a29a86", "b0a892", "bcb49e", "c8c0aa", "d4ccb6")
    floor_rough = 0.0
    trim = ramp("8a8270", "a29a86", "c2baa4", "d8d1bc", "e8e2d0", "f4f0e4")
    door_bands = [GOLD[0], GOLD[1], GOLD[3], GOLD[5]]

    def door_wood(self) -> list:
        return ramp("22100c", "341a12", "48241a", "5c3022", "703c2a")

    def face_common(self, t: T, key) -> None:
        # the frieze: gold fillets above and below a row of carved dentils
        for x in range(S):
            t.put(x, 0, GOLD[3])
            t.put(x, 1, GOLD[5] if x % 2 else GOLD[4])
            t.put(x, 2, self.stone[4])
            k = x % 4
            t.put(x, 3, self.stone[5] if k < 2 else self.stone[1])
            t.put(x, 4, self.stone[3] if k < 2 else self.stone[0])
            t.put(x, 5, GOLD[3])
            t.put(x, 6, GOLD[1])
            t.put(x, 7, C("3e3828"))
        # faint veining in the marble
        n = noise(("kr", "vein"), ((4, 1.0), (8, 0.5)))
        for y in range(8, S):
            for x in range(S):
                if abs(n[y][x] - 0.5) < 0.02 and t.get(x, y) != self.mortar:
                    t.shade(x, y, 0.9)

    def face_decor(self, t: T, v: int) -> None:
        if v == 1:
            # gold-framed relief panel with a crown
            x0, y0, x1, y1 = 7, 10, 24, 29
            t.rect(x0, y0, x1, y1, GOLD[2])
            t.rect(x0, y0, x1, y0, GOLD[5])
            t.rect(x0, y0, x0, y1, GOLD[4])
            t.rect(x0 + 1, y0 + 1, x1 - 1, y1 - 1, self.stone[2])
            t.rect(x0 + 1, y0 + 1, x1 - 1, y0 + 1, self.stone[0])
            t.rect(x0 + 1, y0 + 1, x0 + 1, y1 - 1, self.stone[0])
            crown = """
                .h..h..h.
                .hh.h.hh.
                hHhhHhhHh
                hHHHHHHHh
                hdddddddh
                hHHHHHHHh
                .ddddddd.
            """
            t.stamp(crown, {"h": self.stone[5], "H": self.stone[4], "d": self.stone[1]}, 12, 15)
            t.put(13, 19, GOLD[5]); t.put(16, 19, GOLD[5]); t.put(19, 19, GOLD[5])
        elif v == 2:
            # a fluted pilaster with a gilded capital
            for y in range(8, S):
                for x in range(10, 22):
                    k = (x - 10) % 3
                    c = self.stone[5] if k == 0 else (self.stone[3] if k == 1 else self.stone[1])
                    t.put(x, y, c)
                t.shade(22, y, 0.75)
            for x in range(9, 23):
                t.put(x, 8, GOLD[5]); t.put(x, 9, GOLD[3]); t.put(x, 10, GOLD[1])
                t.put(x, 11, self.stone[5])
                t.put(x, 29, self.stone[5]); t.put(x, 30, GOLD[3]); t.put(x, 31, GOLD[1])

    def column_blocks(self) -> T:
        t = T()
        for y in range(S):
            for x in range(S):
                c = self.stone[3]
                if (x * 3 + y) % 37 == 0:
                    c = self.stone[2]
                t.put(x, y, c)
        for y in range(S):
            t.put(0, y, self.stone[5])
            t.put(1, y, self.stone[4])
        # block joints every half tile, and a gold strip along the wall top
        for x in range(S):
            t.put(x, 15, self.mortar)
            t.put(x, 31, self.mortar)
            t.put(x, 16, self.stone[5])
            t.put(x, 0, self.stone[5])
        for y in range(S):
            t.put(15, y, GOLD[3] if y % 4 else GOLD[5])
            t.put(16, y, GOLD[1])
        return t

    def floor(self, v: int) -> T:
        t = T()
        r = self.rng("kr-floor", v)
        n = noise(("kr-floor", v), ((4, 1.0), (8, 0.4)))
        for y in range(S):
            for x in range(S):
                i = 2 + (1 if n[y][x] > 0.72 else 0) - (1 if n[y][x] < 0.22 else 0)
                t.put(x, y, self.floor_ramp[i])
                # veins: thin contour lines, faint
                if abs(n[y][x] - 0.47) < 0.012:
                    t.put(x, y, self.floor_ramp[1])
        for i in range(S):
            t.put(i, 0, self.joint)
            t.put(0, i, self.joint)
            t.put(i, 1, self.floor_ramp[4])
            t.put(1, i, self.floor_ramp[4])
        # gold studs where four slabs meet (each tile draws its share)
        for (x, y) in ((0, 0), (1, 0), (31, 0), (0, 1), (0, 31)):
            t.put(x, y, GOLD[4] if (x, y) == (0, 0) else GOLD[2])
        if v == 1:
            crack(t, r, 20, 5, 9, self.floor_ramp[0], box=(3, 3, 30, 30))
        if v == 3:
            # an inlaid gold rosette
            for y in range(S):
                for x in range(S):
                    d = math.hypot(x - 16, y - 16)
                    a = math.atan2(y - 16, x - 16)
                    if 2.5 < d < 5.5 + 1.2 * math.cos(a * 4) and d < 6.5:
                        if abs(d - (4 + 1.2 * math.cos(a * 4))) < 0.7:
                            t.put(x, y, GOLD[3])
            t.put(16, 16, GOLD[5]); t.put(15, 16, GOLD[2]); t.put(16, 15, GOLD[4])
        return t

    def opening_decor(self, t: T, kind: str, mask: set, ys: float) -> None:
        ring = {p for p in dist_mask(mask, self.frame + 0.2) if p not in dist_mask(mask, self.frame - 0.8)}
        for (x, y) in ring:
            if 0 <= x < S and 0 <= y < S and (x, y) not in mask:
                t.put(x, y, GOLD[3] if y < ys else GOLD[2])
        t.stamp("""
            .GGG.
            GoOoG
            .GOG.
        """, {"G": GOLD[5], "O": GOLD[3], "o": GOLD[1]}, 14, 2)


# --------------------------------------------------------------------------
# Old diggings: rough rock, timber props, dirt floors, ladders
# --------------------------------------------------------------------------

ROCK = ramp("201a15", "2e261f", "3e342a", "4e4236", "605242", "726250")
DIRT = ramp("2e2318", "3c2e20", "4a3a29", "584633", "68543e")
PEBBLE = ramp("3a3630", "56524a", "6e6a62", "8a857c")


def emboss(t: T, n: list, rp: list, r: random.Random, offset: int = 0, crev: float = 0.03) -> None:
    for y in range(S):
        for x in range(S):
            v = n[y][x]
            up = n[(y - 1) % S][x]
            left = n[y][(x - 1) % S]
            g = (v - up) * 9 + (v - left) * 4
            i = 2 + int(round(g * 1.4)) + offset
            if v < 0.25:
                i -= 1
            if abs(v - 0.42) < crev or abs(v - 0.68) < crev * 0.8:
                i = 0
            if r.random() < 0.02:
                i += r.choice((-1, 1))
            t.put(x, y, pick(rp, i))


class OldDiggings(District):
    name = "old_diggings"
    mortar = C("140f0c")
    stone = ROCK
    joint = C("2e2318")
    floor_ramp = DIRT
    trim = TIMBER
    arch_shape = "flat"
    arch_width = 14
    arch_top = 9
    frame = 1.0
    floor_glimpse = DIRT

    def face_blocks(self, key) -> T:
        t = T(self.mortar)
        n = noise(("od", "face"), ((4, 1.0), (8, 0.55), (16, 0.15)))
        r = self.rng("od-face", key)
        emboss(t, n, ROCK, r, offset=1)
        # an overhang: the top of the cut is darker
        for y in range(4):
            for x in range(S):
                t.shade(x, y, 0.65 + y * 0.08)
        for y in range(26, S):
            for x in range(S):
                t.put(x, y, lerp(t.get(x, y), DIRT[1], (y - 25) * 0.1))
        return t

    def face_decor(self, t: T, v: int) -> None:
        r = self.rng("od", v)
        if v == 1:
            # a timber prop: two posts and a cap piece wedged in
            for (x0, x1) in ((4, 7), (24, 27)):
                for y in range(6, S):
                    for x in range(x0, x1 + 1):
                        i = 3 if x == x0 else (1 if x == x1 else 2)
                        if (y * 7 + x) % 9 == 0:
                            i = 1
                        t.put(x, y, TIMBER[i])
                    t.shade(x1 + 1, y, 0.65)
            for y in range(3, 7):
                for x in range(2, 30):
                    i = 3 if y == 3 else (1 if y == 6 else 2)
                    if (x * 5 + y) % 11 == 0:
                        i = 1
                    t.put(x, y, TIMBER[i])
            for x in range(2, 30):
                t.shade(x, 7, 0.6)
            # wedges
            for (x, y) in ((8, 7), (23, 7)):
                t.put(x, y, TIMBER[3]); t.put(x, y + 1, TIMBER[2])
        elif v == 2:
            # pick marks and a dull green-copper vein
            for _ in range(9):
                x, y = r.randrange(3, 28), r.randrange(6, 26)
                for i in range(3):
                    t.put(x + i, y + i // 2, ROCK[0])
                    t.put(x + i, y + i // 2 + 1, ROCK[4])
            x, y = 2, 20
            for _ in range(30):
                t.put(x, y, C("3c6a4a") if r.random() < 0.6 else C("6e8a3c"))
                t.put(x, y + 1, C("2a3e30"))
                x += 1
                y += r.choice((-1, 0, 0, 1)) if 12 < y < 26 else (1 if y <= 12 else -1)
            # a tallow candle stuck on a ledge
            t.put(20, 12, C("cdc3a5")); t.put(20, 13, C("cdc3a5")); t.put(20, 11, C("faaa32"))
            for x in range(18, 23):
                t.put(x, 14, ROCK[4])
        else:
            # loose stones lodged in the face
            for _ in range(5):
                x, y = r.randrange(3, 27), r.randrange(6, 24)
                t.stamp("""
                    .bc.
                    abbc
                    .aa.
                """, {"a": PEBBLE[0], "b": PEBBLE[2], "c": PEBBLE[3]}, x, y)

    def column_blocks(self) -> T:
        t = T()
        n = noise(("od", "col"), ((4, 1.0), (8, 0.55), (16, 0.15)))
        emboss(t, n, ROCK, self.rng("od-col"), offset=1)
        return t

    def column_decor(self, t: T, side: str) -> None:
        # a squared timber sill along the cut
        x0 = 24 if side == "L" else 3
        for y in range(S):
            for x in range(x0, x0 + 5):
                i = 3 if x == x0 else (1 if x == x0 + 4 else 2)
                if (y * 3 + x) % 10 == 0:
                    i = 1
                t.put(x, y, TIMBER[i])
            t.shade(x0 - 1, y, 0.6)
        for y in (7, 23):
            for x in range(x0, x0 + 5):
                t.put(x, y, TIMBER[0])

    def corner_seam(self, t: T, side: str) -> None:
        for x in range(S):
            t.shade(x, 7, 0.6)
            t.shade(x, 8, 0.8)

    def floor(self, v: int) -> T:
        t = T()
        r = self.rng("od-floor", v)
        n = noise(("od", "dirt"), ((4, 1.0), (8, 0.6), (32, 0.12)))
        for y in range(S):
            for x in range(S):
                val = n[y][x]
                up = n[(y - 1) % S][x]
                i = 1 + int(val * 2.6) + (1 if val - up > 0.05 else 0) - (1 if val - up < -0.05 else 0)
                if r.random() < 0.05:
                    i += r.choice((-1, 1))
                t.put(x, y, pick(DIRT, i))
        # rubble and pebbles, kept off the tile edges
        count = {0: 4, 1: 7, 2: 3, 3: 12}[v]
        for _ in range(count):
            x, y = r.randrange(2, 28), r.randrange(2, 28)
            if r.random() < 0.3:
                t.stamp("""
                    .bc.
                    abbc
                    kaak
                """, {"a": PEBBLE[0], "b": PEBBLE[2], "c": PEBBLE[3], "k": DIRT[0]}, x, y)
            else:
                t.put(x, y, PEBBLE[2]); t.put(x + 1, y, PEBBLE[1]); t.put(x, y + 1, DIRT[0])
        if v == 2:
            # a damp hollow where water collects
            for y in range(8, 24):
                for x in range(8, 26):
                    d = ((x - 17) / 8) ** 2 + ((y - 16) / 6) ** 2
                    if d < 1:
                        t.shade(x, y, 0.8 + 0.2 * d)
        if v == 1:
            # a broken pick handle
            for i in range(7):
                t.put(6 + i, 22 - i // 2, TIMBER[3])
                t.put(6 + i, 23 - i // 2, TIMBER[1])
        return t

    def opening(self, kind: str) -> T:
        t = self.face_plain()
        r = self.rng("od-open", kind)
        # a ragged hole in the rock
        mask = set()
        for y in range(8, S):
            for x in range(6, 26):
                rad = 9.5 + 1.2 * math.sin(y * 1.7 + x * 0.3)
                if y > 17 or math.hypot(x - 15.5, (y - 17.5) * 1.05) < rad:
                    if 7 + (y * 5) % 3 // 2 <= x <= 24 - (y * 7) % 3 // 2:
                        mask.add((x, y))
        rim = {p for p in dist_mask(mask, 1.0) if p not in mask}
        for (x, y) in rim:
            t.put(x, y, ROCK[0])
        getattr(self, "od_" + kind)(t, mask, r)
        return t

    def _props(self, t: T, top: int = 9) -> None:
        for (x0, x1) in ((4, 7), (24, 27)):
            for y in range(top, S):
                for x in range(x0, x1 + 1):
                    i = 3 if x == x0 else (1 if x == x1 else 2)
                    if (y * 7 + x) % 9 == 0:
                        i = 1
                    t.put(x, y, TIMBER[i])
        for y in range(top - 4, top):
            for x in range(3, 29):
                i = 3 if y == top - 4 else (1 if y == top - 1 else 2)
                t.put(x, y, TIMBER[i])
        for x in range(3, 29):
            t.shade(x, top, 0.5)

    def od_stairs_down(self, t: T, mask: set, r) -> None:
        # a dug slope falling away into the dark, a ladder top showing
        for (x, y) in mask:
            f = (y - 8) / 23
            t.put(x, y, lerp(BLACK, DIRT[2], max(0.0, f - 0.25) * 1.3))
            if (y % 4 == 0 and f > 0.45):
                t.put(x, y, lerp(BLACK, DIRT[3], f - 0.3))
        for x in (12, 19):
            for y in range(14, S):
                t.put(x, y, lerp(BLACK, TIMBER[3], (y - 14) / 17))
        for y in range(16, S, 4):
            for x in range(13, 19):
                t.put(x, y, lerp(BLACK, TIMBER[4], (y - 14) / 17))
        self._props(t, 10)

    def od_stairs_up(self, t: T, mask: set, r) -> None:
        # a ladder up a shaft toward daylight
        glow = SKY
        for (x, y) in mask:
            f = (y - 8) / 23
            t.put(x, y, lerp(glow[2], ROCK[1], min(1.0, f * 1.4)))
        for x in (11, 20):
            for y in range(8, S):
                t.put(x, y, TIMBER[3])
                t.put(x + 1, y, TIMBER[1])
        for y in range(10, S, 4):
            for x in range(12, 20):
                t.put(x, y, TIMBER[4] if y < 20 else TIMBER[3])
                t.put(x, y + 1, TIMBER[1])
        self._props(t, 10)

    def od_door_open(self, t: T, mask: set, r) -> None:
        for (x, y) in mask:
            f = (y - 8) / 23
            t.put(x, y, lerp(BLACK, DIRT[1], max(0.0, f - 0.55) * 1.6))
        self._props(t, 10)

    def od_door_closed(self, t: T, mask: set, r) -> None:
        for (x, y) in mask:
            if 8 <= x <= 23 and y >= 10:
                plank = (x - 8) // 4
                i = 2 + plank % 2
                if (x - 8) % 4 == 0:
                    i = 0
                if r.random() < 0.1:
                    i -= 1
                t.put(x, y, pick(TIMBER, i))
            else:
                t.put(x, y, BLACK)
        for y in (13, 25):
            for x in range(8, 24):
                t.put(x, y, TIMBER[1])
                t.put(x, y + 1, TIMBER[4])
        for i in range(10):
            t.put(9 + i, 24 - i, TIMBER[4])
        t.put(20, 19, IRON[3]); t.put(20, 20, IRON[1])
        self._props(t, 10)


# --------------------------------------------------------------------------
# The deep: black-green stone, carved eyes, faintly glowing cracks
# --------------------------------------------------------------------------

DEEP_GLOW = ramp("173a2c", "1e5a42", "2e8a60", "5ac48a", "a0f0c0")


class TheDeep(District):
    name = "the_deep"
    mortar = C("050807")
    stone = ramp("0c1210", "121a17", "18231e", "1f2d26", "283a30", "33493c")
    cap = ramp("0e1513", "151f1b", "1c2923", "24352d", "2e4438", "3a5646")
    bases = (2, 2, 3, 1)
    face_rows = [(0, 7), (8, 11), (20, 11)]
    face_lengths = (11, 13, 16, 19)
    face_rough = 0.1
    face_chip = 0.3
    col_cols = [(0, 10), (11, 10), (22, 10)]
    col_lengths = (13, 19, 16)
    col_rough = 0.08
    joint = C("060908")
    floor_ramp = ramp("0e1412", "141c18", "1a241f", "202c26", "28362e")

    def floor_flags(self, v: int) -> list:
        return [[(1, 1, 20, 13), (22, 1, 10, 13), (1, 15, 11, 17), (13, 15, 19, 17)],
                [(1, 1, 12, 18), (14, 1, 18, 18), (1, 20, 31, 12)],
                [(1, 1, 31, 31)],
                [(1, 1, 15, 15), (17, 1, 15, 31), (1, 17, 15, 15)]][v]
    floor_rough = 0.08
    trim = ramp("0e1513", "151f1b", "1c2923", "24352d", "2e4438", "3a5646")
    arch_shape = "pointed"
    arch_width = 14
    arch_top = 6
    floor_glimpse = ramp("0e1412", "141c18", "1a241f", "202c26")

    door_bands = [C("050807"), C("0c1210"), DEEP_GLOW[0], DEEP_GLOW[2]]

    def glow_up(self):
        return ramp("16241e", "2a4036", "4e6a5c", "7e9a8a")

    def door_wood(self) -> list:
        return ramp("0a100e", "141e1a", "1c2a24", "24362e", "2e4438")

    def face_common(self, t: T, key) -> None:
        # worn spiral grooves on the cap stones, older than the barrows
        for x in range(S):
            k = x % 8
            if k in (1, 2, 3, 4, 5):
                t.put(x, 2, self.stone[0])
            if k in (1, 5):
                t.put(x, 3, self.stone[0])
                t.put(x, 4, self.stone[0])
            if k in (3,):
                t.put(x, 4, self.stone[0])
            t.put(x, 5, self.cap[4] if k in (1, 2, 3, 4, 5) else self.cap[2])
        r = self.rng("slime", key)
        for _ in range(20):
            x, y = r.randrange(S), r.randrange(8, S)
            t.mix(x, y, C("2a4a36"), 0.5)

    def eye(self, t: T, cx: float, cy: float, hw: float, hh: float, glow: float) -> None:
        for y in range(int(cy - hh) - 2, int(cy + hh) + 3):
            for x in range(int(cx - hw) - 2, int(cx + hw) + 3):
                u = (x + 0.5 - cx) / hw
                if abs(u) > 1:
                    continue
                half = hh * (1 - u * u)
                dy = y + 0.5 - cy
                if abs(dy) <= half:
                    t.put(x, y, C("2e3a2e"))
                    d = math.hypot((x + 0.5 - cx) / (hh * 0.9), dy / (hh * 0.9))
                    if d < 0.95:
                        t.put(x, y, lerp(DEEP_GLOW[0], DEEP_GLOW[1], glow))
                    if abs(x + 0.5 - cx) < 0.9 and abs(dy) < hh * 0.8:
                        t.put(x, y, BLACK)
                elif abs(dy) <= half + 1.2:
                    t.put(x, y, self.stone[0])
                    if dy > 0:
                        t.put(x, y + 1, self.stone[4])
        # a glint in the pupil
        t.put(int(cx) + 1, int(cy - hh * 0.4), lerp(DEEP_GLOW[3], DEEP_GLOW[4], glow))

    def face_decor(self, t: T, v: int) -> None:
        r = self.rng("deep", v)
        if v == 0:
            # one great carved eye, lids heavy
            self.eye(t, 16, 19, 10, 4.2, 0.9)
            for i in range(-3, 4):
                x = 16 + i * 3
                t.put(x, 12 - abs(i) // 2, self.stone[0])
                t.put(x, 13 - abs(i) // 2, self.stone[0])
            for x in range(6, 27):
                t.put(x, 26, self.stone[0]) if (x % 3) else None
        elif v == 1:
            # tendrils carved across the blocks
            for k in range(3):
                x, y = 4 + k * 10, 30
                for i in range(26):
                    t.put(x, y, self.stone[0])
                    t.put(x + 1, y, self.stone[4])
                    y -= 1
                    x += round(math.sin((i + k * 3) * 0.45))
                    if y < 9:
                        break
            t.mix(15, 18, DEEP_GLOW[1], 0.7)
        else:
            # a cluster of small eyes, one half-open
            for (cx, cy, g) in ((9, 14, 0.5), (23, 13, 0.6), (16, 24, 0.8), (6, 27, 0.3)):
                self.eye(t, cx, cy, 4.5, 2.0, g)
            for x in range(22, 27):
                t.put(x, 13, self.stone[2])
        # seeping glow from the deepest joints
        for _ in range(6):
            x, y = r.randrange(S), r.choice((19, 31))
            if t.get(x, y) == self.mortar:
                t.put(x, y, DEEP_GLOW[0])

    def column_decor(self, t: T, side: str) -> None:
        # runnels cut down the wall top, with glow pooled in them
        for x in (10, 21):
            for y in range(S):
                t.put(x, y, BLACK)
                if y % 6 in (2, 3):
                    t.put(x, y, DEEP_GLOW[0])
        # a single small eye watching from the stone
        self.eye(t, 16, 16, 3.5, 1.6, 0.6)

    def floor(self, v: int) -> T:
        t = super().floor(v)
        r = self.rng("deep-floor", v)
        starts = {0: [], 1: [(20, 3)], 2: [(4, 6), (27, 18)], 3: [(9, 15)]}[v]
        steps = {0: 0, 1: 26, 2: 22, 3: 34}[v]
        for (x, y) in starts:
            dxb = -1 if x > 16 else 1
            pts = crack(t, r, x, y, steps, BLACK, box=(2, 2, 29, 29), dx_bias=dxb, dy_bias=1)
            for n, (px, py) in enumerate(pts):
                if n % 3 == 1:
                    t.put(px, py, DEEP_GLOW[1])
                for (dx, dy) in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    if (px + dx, py + dy) not in pts:
                        t.mix(px + dx, py + dy, DEEP_GLOW[0], 0.35)
            if len(pts) > 10:
                px, py = pts[len(pts) // 2]
                t.put(px, py, DEEP_GLOW[2])
        if v == 0:
            # an old carved ring, nearly worn away
            for a in range(0, 360, 12):
                x = 16 + round(5 * math.cos(math.radians(a)))
                y = 16 + round(5 * math.sin(math.radians(a)))
                t.put(x, y, self.floor_ramp[0])
        return t

    def stairs_down(self, t: T, mask: set, ys: float) -> None:
        super().stairs_down(t, mask, ys)
        # green light welling up from far below
        top = min(y for _, y in mask)
        for (x, y) in mask:
            f = 1 - abs(y - (top + 8)) / 8
            if f > 0 and t.get(x, y) == BLACK:
                t.put(x, y, lerp(BLACK, DEEP_GLOW[1], f * 0.6))

    def opening_decor(self, t: T, kind: str, mask: set, ys: float) -> None:
        self.eye(t, 16, 2.6, 5.5, 1.8, 0.8 if kind == "stairs_down" else 0.4)


# --------------------------------------------------------------------------
# Special floor tiles
# --------------------------------------------------------------------------

CRYPT_FLAG = ramp("4a4a4f", "58585d", "66666b", "737378", "828287")
CRYPT_JOINT = C("2a2a2e")
BLOOD = ramp("3a0608", "5a0a0f", "78191a", "962824")

SPECIAL = ("water_shallow_a", "water_shallow_b", "water_deep_a", "water_deep_b", "causeway",
           "mud", "dirt", "rubble_floor", "blood_stain", "scorch_mark", "collapsed_floor", "hole")


def crypt_flags(key) -> T:
    t = T(CRYPT_JOINT)
    r = rng_for("special-flags", key)
    for (x, y, w, h) in ((1, 1, 15, 15), (17, 1, 15, 15), (1, 17, 15, 15), (17, 17, 15, 15)):
        block(t, x, y, w, h, CRYPT_FLAG, r.choice((2, 2, 1, 3)), r, 0.06, chip=0.3,
              mortar=CRYPT_JOINT, light_left=True)
    return t


def water(deep: bool, phase: float) -> T:
    """Open water. phase 0 / 0.5 are the two ripple frames."""
    t = T()
    n = noise("water-bed" if not deep else "water-deep", ((4, 1.0), (8, 0.4)))
    if deep:
        rp = ramp("0c1a2a", "112438", "162e46", "1c3a54", "2e5670", "5e8ea8")
    else:
        rp = ramp("24403e", "2c4e4c", "345a56", "3e6862", "5a8a82", "9cc8c0")
    r = rng_for("water", deep)
    for y in range(S):
        for x in range(S):
            v = n[y][x]
            # slow light bands drift across the two frames
            band = math.sin((x + y) * math.tau / 32 + phase * math.pi) * 0.12
            t.put(x, y, pick(rp, 1 + int((v + band) * 2.4)))
    if not deep:
        # pebbles on the bed, seen through the water
        for _ in range(7):
            x, y = r.randrange(S), r.randrange(S)
            t.put(x, y, C("4e6258"), wrap=True)
            t.put(x + 1, y, C("44564e"), wrap=True)
            t.put(x, y + 1, C("223a38"), wrap=True)
    # wavelets: short bright crests with a dark trough under them; the second
    # frame moves each one along and changes its length
    count = 7 if deep else 10
    for i in range(count):
        x = r.randrange(S)
        y = r.randrange(S)
        L = r.randrange(3, 7)
        if phase:
            x += 2
            L = max(2, L + r.choice((-2, -1, 1)))
        for k in range(L):
            edge = k in (0, L - 1)
            t.put(x + k, y, rp[4] if edge else rp[5], wrap=True)
            t.put(x + k, y + 1, rp[0] if not edge else rp[1], wrap=True)
    return t


def special_tiles() -> list:
    out = []
    out += [water(False, 0.0), water(False, 0.5), water(True, 0.0), water(True, 0.5)]

    # causeway: big set stones with water lapping at the corners
    t = water(True, 0.25)
    r = rng_for("causeway")
    stones = ramp("38403e", "4a5250", "5a6260", "6a7270", "7c8482")
    for (x, y, w, h) in ((1, 1, 18, 14), (20, 1, 12, 14), (1, 16, 11, 16), (13, 16, 19, 16)):
        block(t, x, y, w, h, stones, r.choice((2, 2, 3)), r, 0.12, chip=0.9, mortar=C("142c42"))
    for (x, y) in ((0, 0), (1, 0), (0, 1), (31, 0), (30, 0), (31, 1), (0, 31), (1, 31), (0, 30),
                   (31, 31), (30, 31), (31, 30)):
        t.put(x, y, C("142c42"))
    for x in range(S):
        if r.random() < 0.3:
            t.put(x, 15, C("1e4628"))
    for _ in range(14):
        t.put(r.randrange(2, 30), r.randrange(2, 30), C("2e5e30"))
    out.append(t)

    # mud: dark, glossy, with footprints
    t = T()
    n = noise("mud", ((4, 1.0), (8, 0.6), (16, 0.3)))
    mud = ramp("241a12", "2e2218", "3a2c1e", "463626", "5a4a38", "7e6c56")
    r = rng_for("mud")
    for y in range(S):
        for x in range(S):
            v = n[y][x]
            up = n[(y - 1) % S][x]
            i = 1 + int(v * 2.4) + (1 if v - up > 0.05 else 0)
            t.put(x, y, pick(mud, i))
            if v - up > 0.11:
                t.put(x, y, mud[4])
    for (x, y) in ((9, 8), (20, 20)):
        for dy in range(5):
            for dx in range(3):
                if not (dy == 0 and dx != 1):
                    t.put(x + dx, y + dy, mud[0])
        t.put(x + 1, y + 6, mud[0]); t.put(x, y + 6, mud[0])
    out.append(t)

    # dirt
    t = T()
    n = noise("dirt", ((4, 1.0), (8, 0.7), (32, 0.3)))
    r = rng_for("dirt")
    for y in range(S):
        for x in range(S):
            v = n[y][x]
            up = n[(y - 1) % S][x]
            i = 1 + int(v * 2.6) + (1 if v - up > 0.04 else 0) - (1 if v - up < -0.04 else 0)
            if r.random() < 0.1:
                i += r.choice((-1, 1))
            t.put(x, y, pick(DIRT, i))
    for _ in range(8):
        x, y = r.randrange(S), r.randrange(S)
        t.put(x, y, PEBBLE[2], wrap=True)
        t.put(x, y + 1, DIRT[0], wrap=True)
    out.append(t)

    # rubble: broken stones heaped on dirt
    t = out[-1].copy()
    r = rng_for("rubble")
    for _ in range(16):
        x, y = r.randrange(S), r.randrange(S)
        w, h = r.randrange(3, 7), r.randrange(2, 5)
        base = r.choice((1, 2, 2, 3))
        for yy in range(h + 1):
            for xx in range(w + 1):
                if (xx, yy) in ((0, 0), (w, 0)):
                    continue
                if yy == h:
                    t.put(x + xx, y + yy, DIRT[0], wrap=True)
                    continue
                i = base + (1 if yy == 0 else 0) - (1 if xx == w - 1 else 0)
                t.put(x + xx, y + yy, pick(PEBBLE + [C("a29e94")], i), wrap=True)
    out.append(t)

    # blood on crypt flagstones
    t = crypt_flags("blood")
    r = rng_for("blood")
    blood_overlay(t, r)
    out.append(t)

    # scorch mark
    t = crypt_flags("scorch")
    scorch_overlay(t, rng_for("scorch"))
    out.append(t)

    # collapsed floor: cracked, sagging, about to fall
    t = crypt_flags("collapse")
    collapse_overlay(t, rng_for("collapse"))
    out.append(t)

    # hole: the floor has gone, broken flag edges around a black drop
    t = crypt_flags("hole")
    r = rng_for("hole")
    pit = set()
    for y in range(S):
        for x in range(S):
            a = math.atan2(y - 15.5, x - 15.5)
            rad = 11 + 1.8 * math.sin(a * 5 + 1) + 1.0 * math.sin(a * 9)
            if math.hypot(x - 15.5, (y - 15.5) * 1.1) < rad:
                pit.add((x, y))
    for (x, y) in pit:
        t.put(x, y, C("060606"))
    for (x, y) in pit:
        if (x, y - 1) not in pit:
            for k in range(1, 4):
                if (x, y + k) in pit:
                    t.put(x, y + k, lerp(C("3a3632"), C("060606"), k / 4))
        if (x, y + 1) not in pit:
            t.put(x, y + 1, CRYPT_FLAG[4])
    for (x, y) in {p for p in dist_mask(pit, 1.0) if p not in pit}:
        if 0 <= x < S and 0 <= y < S and y < 16:
            t.put(x, y, CRYPT_FLAG[0])
    for _ in range(4):
        x, y = r.randrange(6, 24), r.randrange(10, 24)
        if (x, y) in pit:
            t.put(x, y, C("1e1c1a")); t.put(x + 1, y, C("141210"))
    out.append(t)
    return out


def blood_overlay(t: T, r: random.Random) -> None:
    for y in range(4, 28):
        for x in range(4, 28):
            d = math.hypot(x - 15, (y - 16) * 1.2)
            edge = 7 + 2.2 * math.sin(math.atan2(y - 16, x - 15) * 4 + 0.5)
            if d < edge:
                c = BLOOD[1] if d < edge - 2 else BLOOD[2]
                if d < 3:
                    c = BLOOD[0]
                t.put(x, y, c)
    for _ in range(14):
        a = r.random() * math.tau
        d = r.uniform(9, 13)
        x, y = int(15 + math.cos(a) * d), int(16 + math.sin(a) * d)
        if 1 <= x < 31 and 1 <= y < 31:
            t.put(x, y, BLOOD[2])
            if r.random() < 0.5:
                t.put(x + 1, y, BLOOD[1])
    # drag smear
    for i in range(9):
        for w in range(3):
            t.put(20 + i, 20 + i // 2 + w, BLOOD[1] if w else BLOOD[2])
    t.put(13, 13, BLOOD[3]); t.put(14, 13, BLOOD[3])


def scorch_overlay(t: T, r: random.Random) -> None:
    soot = C("0e0c0a")
    for y in range(S):
        for x in range(S):
            d = math.hypot(x - 15.5, y - 15.5)
            wob = 1.5 * math.sin(math.atan2(y - 15.5, x - 15.5) * 6)
            a = 1 - (d - 3) / (11 + wob)
            if a > 0:
                t.mix(x, y, soot, min(0.92, a * 1.2))
    for _ in range(18):
        x, y = r.randrange(8, 24), r.randrange(8, 24)
        t.mix(x, y, C("6e6a64"), 0.7)
    for (x, y) in ((14, 15), (17, 17), (15, 18)):
        t.put(x, y, C("e6461e"))
        t.put(x + 1, y, C("78191a"))


def collapse_overlay(t: T, r: random.Random) -> None:
    dark = C("101010")
    cx, cy = 16, 16
    for k in range(7):
        a = k * math.tau / 7 + r.uniform(-0.3, 0.3)
        x, y = float(cx), float(cy)
        for i in range(14):
            px, py = int(round(x)), int(round(y))
            if 1 <= px < 31 and 1 <= py < 31:
                t.put(px, py, dark)
                if i < 6:
                    t.put(px + 1, py, dark)
            x += math.cos(a) + r.uniform(-0.4, 0.4)
            y += math.sin(a) + r.uniform(-0.4, 0.4)
    # the middle has dropped: darker, with a gap opening
    for y in range(S):
        for x in range(S):
            d = math.hypot(x - cx, y - cy)
            if d < 9:
                t.shade(x, y, 0.7 + d * 0.03)
    for (x, y) in ((15, 15), (16, 15), (15, 16), (16, 16), (17, 16), (16, 17)):
        t.put(x, y, C("050505"))
    for _ in range(8):
        x, y = r.randrange(6, 26), r.randrange(6, 26)
        t.put(x, y, C("8a8a8f"))


def overlays() -> list:
    out = []
    for fn, key in ((blood_overlay, "blood"), (scorch_overlay, "scorch"), (collapse_overlay, "collapse")):
        t = T()
        fn(t, rng_for(key))
        out.append(t)
    return out


# --------------------------------------------------------------------------
# Build
# --------------------------------------------------------------------------

THEMES = (Ossuary, KinVaults, KeepersQuarters, DrownedHalls, Shrine, WarriorsRest,
          KingsRow, OldDiggings, TheDeep)


def strip_of(tiles: list) -> Image.Image:
    out = Image.new("RGBA", (S * len(tiles), S), (0, 0, 0, 0))
    for i, t in enumerate(tiles):
        out.alpha_composite(t.im, (i * S, 0))
    return out


def build() -> dict:
    out = {}
    for cls in THEMES:
        out[f"tiles/{cls.name}.png"] = strip_of(cls().frames())
    out["tiles/special.png"] = strip_of(special_tiles())
    out["tiles/special_overlay.png"] = strip_of(overlays())
    return out


# --------------------------------------------------------------------------
# Preview: one 8x6 room per district, plus the special tiles tiled 3x3
# --------------------------------------------------------------------------

def room(sheet: Image.Image, seed: str) -> Image.Image:
    fr = [sheet.crop((i * S, 0, i * S + S, S)) for i in range(15)]
    r = rng_for("room", seed)
    W, H = 8, 6
    img = Image.new("RGBA", (W * S, H * S), (12, 12, 14, 255))
    for y in range(H):
        for x in range(W):
            if y == 0 and x == 0:
                f = 7
            elif y == 0 and x == W - 1:
                f = 8
            elif y == H - 1 and x == 0:
                f = 9
            elif y == H - 1 and x == W - 1:
                f = 10
            elif y in (0, H - 1):
                f = 4 + r.randrange(3)
            elif x == 0:
                f = 7
            elif x == W - 1:
                f = 8
            else:
                f = r.randrange(4)
            if (x, y) == (3, H - 1):
                f = 11
            if (x, y) == (5, 0):
                f = 12
            if (x, y) == (0, 2):
                f = 14
            if (x, y) == (W - 1, 3):
                f = 13
            img.alpha_composite(fr[f], (x * S, y * S))
    return img


def preview(path: str = "/tmp/look/tiles_districts.png", scale: int = 2) -> None:
    import os
    from PIL import ImageDraw

    os.makedirs(os.path.dirname(path), exist_ok=True)
    sheets = build()
    rooms = []
    for cls in THEMES:
        rooms.append((cls.name, room(sheets[f"tiles/{cls.name}.png"], cls.name)))
    rw, rh = 8 * S * scale, 6 * S * scale
    pad = 16
    cols = 3
    rows = (len(rooms) + cols - 1) // cols
    sp = sheets["tiles/special.png"]
    sp_h = 3 * S * scale + 30
    sheet = Image.new("RGBA", (cols * (rw + pad) + pad, rows * (rh + pad + 14) + pad + sp_h),
                      (40, 30, 30, 255))
    d = ImageDraw.Draw(sheet)
    for n, (name, im) in enumerate(rooms):
        x0 = pad + (n % cols) * (rw + pad)
        y0 = pad + (n // cols) * (rh + pad + 14)
        d.text((x0, y0), name, fill=(230, 220, 200, 255))
        sheet.alpha_composite(im.resize((rw, rh), Image.NEAREST), (x0, y0 + 14))
    y0 = pad + rows * (rh + pad + 14)
    # special tiles each tiled 2x2 (to check seams) in a row
    n = len(SPECIAL)
    cell = 2 * S
    for i in range(n):
        tile = sp.crop((i * S, 0, i * S + S, S))
        block_im = Image.new("RGBA", (cell, cell))
        for yy in range(2):
            for xx in range(2):
                block_im.alpha_composite(tile, (xx * S, yy * S))
        sx = pad + i * (cell * 1 + 8) * 1
        bi = block_im.resize((cell * 1, cell * 1), Image.NEAREST)
        sheet.alpha_composite(bi, (sx, y0 + 12))
        d.text((sx, y0), SPECIAL[i][:10], fill=(230, 220, 200, 255))
    sheet.save(path)
    print("preview:", path)


if __name__ == "__main__":
    preview()
