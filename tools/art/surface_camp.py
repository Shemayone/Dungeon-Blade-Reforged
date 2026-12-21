"""The surface: the mound entrance in its states, field features, and the
looters' camp (buildings and props).

    surface/mound_entrance.png   64x64 frames, drawn into one 32px tile
    surface/features.png         32x32 frames
    camp/buildings.png           64x64 frames, each covering 2x2 tiles
    camp/props.png               32x32 frames

The mound entrance is painted at the same density as the original barrow
tileset (spr_barrows_tileset_2, 64px frames shown in 32px tiles), in its
muted olive and khaki stone. Features, buildings and props are drawn at one
pixel per screen pixel with a dark ink outline, like the items and
creatures, so they read on top of the grass.

Everything here is drawn by code: small text parts in the surface palette
below, laid back to front, plus a few procedural textures (cobbles,
mottled stone, turf, earth) seeded so the output never changes between
builds. FRAME_ORDER at the bottom lists the frames of every sheet.
"""

from __future__ import annotations

import math
import random

from PIL import Image, ImageDraw

# ------------------------------------------------------------------ palette

RGBA = tuple[int, int, int, int]


def _c(h: str, a: int = 255) -> RGBA:
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


# One character per colour, as in pixel.py, but in the surface's own muted
# tones (taken from the original grass and barrow stone).
SP: dict[str, RGBA] = {
    ".": (0, 0, 0, 0),
    # ink
    "k": _c("1a160c"),
    "K": _c("2c2214"),
    # grass, dark to light (the original grass tile's colours)
    "q": _c("343a10"),
    "g": _c("4a5018"),
    "G": _c("565e16"),
    "h": _c("677021"),
    "H": _c("7e8834"),
    "j": _c("98a04a"),
    # barrow stone, dark to light (the original mound's colours)
    "1": _c("121109"),
    "2": _c("282416"),
    "3": _c("342b19"),
    "4": _c("4c4737"),
    "5": _c("635e4c"),
    "6": _c("797461"),
    "7": _c("8b8672"),
    "8": _c("a5a08a"),
    "9": _c("c2bea6"),
    # the dark inside a door
    "N": _c("000000"),
    "n": _c("090905"),
    # earth: old, turned, fresh
    "e": _c("2e2212"),
    "E": _c("48361e"),
    "f": _c("624c2c"),
    "F": _c("7e643e"),
    "t": _c("9a7e52"),
    # trodden mud
    "m": _c("4a4226"),
    "M": _c("625632"),
    "Q": _c("7a6c42"),
    # peat water
    "w": _c("161810"),
    "W": _c("242a1e"),
    "v": _c("4e5c4a"),
    "V": _c("8c9c82"),
    # wood: dark to light
    "o": _c("34241a"),
    "O": _c("543c22"),
    "L": _c("765834"),
    "l": _c("96764a"),
    "T": _c("b4986a"),
    # canvas, rope and linen
    "c": _c("706650"),
    "C": _c("968c6e"),
    "D": _c("bab08e"),
    "d": _c("d6ceb0"),
    # fire
    "a": _c("d24a1e"),
    "A": _c("f0a032"),
    "Y": _c("fff096"),
    # red cloth and dried blood
    "r": _c("6a1c16"),
    "R": _c("a03224"),
    # iron
    "i": _c("3a3e46"),
    "I": _c("666c76"),
    "J": _c("a2a6ae"),
    # gold and brass
    "y": _c("a87828"),
    "z": _c("e6c864"),
    # bone
    "x": _c("c8bea0"),
    "X": _c("ece6d2"),
    # witchery purple
    "p": _c("3e2446"),
    "P": _c("6e4a7a"),
    # leaves
    "u": _c("2c3c14"),
    "U": _c("44581e"),
    # smoke (part see-through)
    "s": _c("8a8a84", 150),
    "S": _c("b4b4ac", 110),
    # window and lantern light
    "b": _c("ffd26e"),
    "B": _c("c8822c"),
    # soft ground shadow
    "Z": (0, 0, 0, 80),
    "_": (0, 0, 0, 0),
}

INK = SP["k"]


# ------------------------------------------------------------------ canvas

class Canvas:
    """A small RGBA canvas with the drawing moves the sprites below need."""

    def __init__(self, w: int, h: int):
        self.w, self.h = w, h
        self.img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        self.px = self.img.load()

    # -- single pixels
    def inside(self, x: int, y: int) -> bool:
        return 0 <= x < self.w and 0 <= y < self.h

    def set(self, x: int, y: int, ch: str) -> None:
        if self.inside(x, y):
            self.px[x, y] = SP[ch]

    def get(self, x: int, y: int) -> RGBA:
        return self.px[x, y] if self.inside(x, y) else (0, 0, 0, 0)

    def solid(self, x: int, y: int) -> bool:
        return self.get(x, y)[3] > 40

    # -- shapes
    def text(self, x: int, y: int, text: str) -> "Canvas":
        """Paints text rows; `.` is see-through, `_` clears."""
        rows = [r.strip() for r in text.strip("\n").splitlines()]
        rows = [r for r in rows if r]
        for j, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch == ".":
                    continue
                if self.inside(x + i, y + j):
                    self.px[x + i, y + j] = SP[ch]
        return self

    def rect(self, x0: int, y0: int, x1: int, y1: int, ch: str) -> None:
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                self.set(x, y, ch)

    def mask_of(self, draw_fn) -> set[tuple[int, int]]:
        m = Image.new("L", (self.w, self.h), 0)
        draw_fn(ImageDraw.Draw(m))
        mp = m.load()
        return {(x, y) for y in range(self.h) for x in range(self.w) if mp[x, y]}

    def poly(self, pts, ch: str) -> set[tuple[int, int]]:
        m = self.mask_of(lambda d: d.polygon(pts, fill=255))
        self.fill(m, ch)
        return m

    def ellipse(self, box, ch: str) -> set[tuple[int, int]]:
        m = self.mask_of(lambda d: d.ellipse(box, fill=255))
        self.fill(m, ch)
        return m

    def line(self, pts, ch: str, width: int = 1) -> set[tuple[int, int]]:
        m = self.mask_of(lambda d: d.line(pts, fill=255, width=width))
        self.fill(m, ch)
        return m

    def fill(self, mask, ch: str) -> None:
        for (x, y) in mask:
            self.set(x, y, ch)

    def paint(self, mask, fn) -> None:
        """Calls fn(x, y) -> char (or None to skip) for each pixel of a mask."""
        for (x, y) in mask:
            ch = fn(x, y)
            if ch:
                self.set(x, y, ch)

    # -- layering
    def outline(self, ink: str = "k", diag: bool = False) -> "Canvas":
        """Rings the opaque shape with ink, on the outside."""
        src = self.img.copy().load()
        nb = ((1, 0), (-1, 0), (0, 1), (0, -1))
        if diag:
            nb += ((1, 1), (-1, -1), (1, -1), (-1, 1))
        for y in range(self.h):
            for x in range(self.w):
                if src[x, y][3] > 40:
                    continue
                for dx, dy in nb:
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < self.w and 0 <= ny < self.h and src[nx, ny][3] > 40 \
                            and src[nx, ny] != SP["Z"]:
                        self.px[x, y] = SP[ink]
                        break
        return self

    def over(self, part: "Canvas", x: int = 0, y: int = 0, outline: str | None = "k") -> "Canvas":
        """Lays a part on top, optionally ringed with ink first."""
        if outline:
            p = Canvas(part.w + 2, part.h + 2)
            p.img.alpha_composite(part.img, (1, 1))
            p.outline(outline)
            self.img.alpha_composite(p.img, (x - 1, y - 1)) if x >= 1 and y >= 1 else \
                self._composite_clipped(p.img, x - 1, y - 1)
        else:
            self._composite_clipped(part.img, x, y)
        return self

    def _composite_clipped(self, im: Image.Image, x: int, y: int) -> None:
        sx, sy = max(0, -x), max(0, -y)
        if sx >= im.width or sy >= im.height:
            return
        self.img.alpha_composite(im, (x + sx, y + sy), (sx, sy))

    def shadow(self, box, alpha: int = 80) -> None:
        """A soft flat shadow ellipse on the ground under a thing."""
        m = self.mask_of(lambda d: d.ellipse(box, fill=255))
        for (x, y) in m:
            if self.px[x, y][3] == 0:
                self.px[x, y] = (0, 0, 0, alpha)

    def copy(self) -> "Canvas":
        c = Canvas(self.w, self.h)
        c.img = self.img.copy()
        c.px = c.img.load()
        return c


def part(text: str) -> Canvas:
    rows = [r.strip() for r in text.strip("\n").splitlines()]
    rows = [r for r in rows if r]
    c = Canvas(max(len(r) for r in rows), len(rows))
    c.text(0, 0, text)
    return c


# ------------------------------------------------------------------ textures

def cobbles(c: Canvas, mask, seed: int, cell: float = 6.0,
            tones=("4", "5", "6", "7", "8"), mortar=("2", "3")) -> None:
    """Fills a mask with rounded stones and dark mortar, lit from the top
    left: the original mound's dry-stone look."""
    rng = random.Random(seed)
    if not mask:
        return
    xs = [p[0] for p in mask]
    ys = [p[1] for p in mask]
    pts = []
    y = min(ys) - cell
    row = 0
    while y < max(ys) + cell:
        x = min(xs) - cell + (cell / 2 if row % 2 else 0)
        while x < max(xs) + cell:
            pts.append((x + rng.uniform(-cell * .3, cell * .3),
                        y + rng.uniform(-cell * .25, cell * .25),
                        rng.random()))
            x += cell * rng.uniform(.85, 1.2)
        y += cell * .8
        row += 1
    for (px, py) in mask:
        best = second = 1e9
        bi = None
        for (sx, sy, tone) in pts:
            d = (px - sx) ** 2 * .8 + (py - sy) ** 2 * 1.25
            if d < best:
                second, best, bi = best, d, (sx, sy, tone)
            elif d < second:
                second = d
        gap = math.sqrt(second) - math.sqrt(best)
        if gap < 1.05:
            c.set(px, py, mortar[0] if (px * 7 + py * 3) % 5 else mortar[1])
            continue
        sx, sy, tone = bi
        lit = (sx - px) + (sy - py) * 1.2      # positive: top left of the stone
        base = 1 + int(tone * 2.2)               # 1..3 into tones
        if lit > cell * .3:
            k = base + 1
        elif lit < -cell * .35 or gap < 1.6:
            k = base - 1
        else:
            k = base
        c.set(px, py, tones[max(0, min(len(tones) - 1, k))])


def mottle(c: Canvas, mask, seed: int, base: str, spots: str, density: float = .25,
           streak: int = 3) -> None:
    """A mottled surface, for dressed standing stones: base colour with
    short vertical streaks of the spot colours."""
    rng = random.Random(seed)
    for (x, y) in mask:
        c.set(x, y, base)
    for (x, y) in sorted(mask):
        if rng.random() < density / streak:
            ch = rng.choice(spots)
            for k in range(rng.randint(1, streak)):
                if (x, y + k) in mask:
                    c.set(x, y + k, ch)


def turf(c: Canvas, mask, seed: int, tones: str = "gGh", tuft: str = "H",
         dark: str = "q") -> None:
    """Grass like the original tile: an olive field with little tufts."""
    rng = random.Random(seed)
    for (x, y) in mask:
        c.set(x, y, tones[1] if rng.random() < .7 else tones[0])
    for (x, y) in sorted(mask):
        r = rng.random()
        if r < .05:
            # a "v" tuft: two light strokes over a dark root
            for (dx, dy, ch) in ((0, 0, tuft), (2, 0, tuft), (1, 1, tones[2]), (1, 2, dark)):
                if (x + dx, y + dy) in mask:
                    c.set(x + dx, y + dy, ch)
        elif r < .1:
            c.set(x, y, tones[2])


def earth(c: Canvas, mask, seed: int, tones: str = "EfF", grit: str = "e",
          stones: bool = True) -> None:
    rng = random.Random(seed)
    for (x, y) in mask:
        c.set(x, y, tones[1])
    for (x, y) in sorted(mask):
        r = rng.random()
        if r < .18:
            c.set(x, y, tones[0])
        elif r < .3:
            c.set(x, y, tones[2])
        elif r < .34:
            c.set(x, y, grit)
        elif stones and r < .36 and (x + 1, y) in mask:
            c.set(x, y, "6")
            c.set(x + 1, y, "5")


def shade_heap(c: Canvas, mask, light: str, dark: str, cx: float, cy: float) -> None:
    """Lightens the top-left and darkens the lower right rim of a heap."""
    for (x, y) in mask:
        edge_dr = (x + 1, y) not in mask or (x, y + 1) not in mask
        edge_ul = (x - 1, y) not in mask or (x, y - 1) not in mask
        if edge_dr and (x > cx or y > cy):
            c.set(x, y, dark)
        elif edge_ul and y < cy:
            c.set(x, y, light)


def ragged(mask, seed: int, amount: float = .35):
    """Bites single pixels off the edge of a mask, for rough outlines."""
    rng = random.Random(seed)
    out = set(mask)
    for (x, y) in mask:
        edge = any((x + dx, y + dy) not in mask for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
        if edge and rng.random() < amount:
            out.discard((x, y))
    return out


def rect_mask(x0, y0, x1, y1):
    return {(x, y) for y in range(y0, y1 + 1) for x in range(x0, x1 + 1)}


# ================================================================== mound entrance
# The doorway of the barrow, shown under the cobbled slope with its lintel
# (frame 26 of the original tileset) above it. Two dressed stone posts frame
# a passage that slopes down into the dark.

def _post(c: Canvas, x0: int, x1: int, seed: int, top: int = 2, bottom: int = 63,
          lean: int = 0) -> set:
    """A dressed standing post: pale mottled stone, shaded on its right."""
    m = set()
    for y in range(top, bottom + 1):
        off = round(lean * (bottom - y) / max(1, bottom - top))
        for x in range(x0 + off, x1 + 1 + off):
            m.add((x, y))
    mottle(c, m, seed, "7", "665448", density=.45, streak=4)
    rng = random.Random(seed + 1)
    for (x, y) in m:
        xl = x0 + round(lean * (bottom - y) / max(1, bottom - top))
        xr = xl + (x1 - x0)
        if x == xr or x == xr - 1 and rng.random() < .5:
            c.set(x, y, "5" if rng.random() < .6 else "4")
        elif x == xl and rng.random() < .7:
            c.set(x, y, "8")
        elif x == xl + 1 and rng.random() < .25:
            c.set(x, y, "8")
    # weathered pits
    for _ in range((x1 - x0) * (bottom - top) // 40):
        x, y = rng.randint(x0 + 2, x1 - 2), rng.randint(top + 2, bottom - 2)
        off = round(lean * (bottom - y) / max(1, bottom - top))
        c.set(x + off, y, "4")
        c.set(x + off + 1, y, "5")
    return m


def _doorway(c: Canvas, x0: int = 16, x1: int = 47, top: int = 0, bottom: int = 63) -> None:
    """The open passage: soot-dark sides fading to black, and the first
    steps going down."""
    for y in range(top, bottom + 1):
        for x in range(x0, x1 + 1):
            d = min(x - x0, x1 - x)
            c.set(x, y, "2" if d < 2 else "1" if d < 6 else "n" if d < 8 else "N")
    # the lintel's shadow on the passage roof
    for y in range(top, top + 5):
        for x in range(x0, x1 + 1):
            c.set(x, y, "1" if y < top + 3 else "n")
    # steps going down into the dark
    for i, y in enumerate((bottom - 1, bottom - 5, bottom - 9)):
        inset = 2 + i * 2
        for x in range(x0 + inset, x1 - inset + 1):
            c.set(x, y, "3" if i == 0 else "2")
            c.set(x, y + 1, "4" if i == 0 else "3" if i == 1 else "2")


def _lintel_shadow(c: Canvas) -> None:
    """The band of shade the lintel throws across the top of the frame."""
    for x in range(64):
        for y in range(0, 2):
            c.set(x, y, "2" if (x + y) % 3 else "3")


def _mound_base(seed: int = 32) -> Canvas:
    c = Canvas(64, 64)
    _post(c, 0, 15, seed)
    _post(c, 48, 63, seed + 10)
    _lintel_shadow(c)
    return c


def mound_open() -> Canvas:
    c = _mound_base()
    _doorway(c)
    return c


def mound_sealed() -> Canvas:
    c = _mound_base()
    _doorway(c)
    # The capstone: a great flat slab set across the doorway, wider than
    # the gap so it rests on both posts.
    slab = rect_mask(11, 3, 52, 63)
    for y in range(3, 7):          # rounded upper corners
        for x in range(11, 11 + (7 - y)):
            slab.discard((x, y))
        for x in range(52 - (7 - y) + 1, 53):
            slab.discard((x, y))
    mottle(c, slab, 77, "6", "57455", density=.5, streak=3)
    rng = random.Random(5)
    for (x, y) in slab:
        if (x - 1, y) not in slab or (x, y - 1) not in slab:
            c.set(x, y, "8")
        elif (x + 1, y) not in slab:
            c.set(x, y, "3")
        elif (x + 2, y) not in slab:
            c.set(x, y, "4")
    # shadow the slab throws on the right post
    for y in range(4, 64):
        c.set(53, y, "4")
        c.set(54, y, "5")
    # a long crack
    crack = [(20, 3), (21, 6), (21, 9), (23, 12), (22, 16), (24, 20), (25, 24)]
    for (ax, ay), (bx, by) in zip(crack, crack[1:]):
        for t in range(0, 9):
            x = round(ax + (bx - ax) * t / 8)
            y = round(ay + (by - ay) * t / 8)
            c.set(x, y, "2")
            c.set(x + 1, y, "8")
    # a warding sign cut into the stone: a ring with a spiral inside and
    # four strokes, worn and filled with grime
    cx, cy = 32, 34
    for a in range(0, 360, 6):
        r = 9
        c.set(round(cx + r * math.cos(math.radians(a))), round(cy + r * math.sin(math.radians(a))), "3")
        c.set(round(cx + (r + 1) * math.cos(math.radians(a))),
              round(cy + (r + 1) * math.sin(math.radians(a))), "8")
    for t in range(0, 140):
        a = t * 0.12
        r = 0.9 + t * 0.045
        c.set(round(cx + r * math.cos(a)), round(cy + r * math.sin(a)), "3")
    for (dx, dy) in ((0, -1), (1, 0), (0, 1), (-1, 0)):
        for k in range(11, 15):
            c.set(cx + dx * k, cy + dy * k, "3")
            c.set(cx + dx * k + (1 if dy else 0), cy + dy * k + (1 if dx else 0), "8")
    # lichen
    for _ in range(40):
        x, y = rng.randint(13, 50), rng.randint(46, 62)
        if (x, y) in slab and rng.random() < .7:
            c.set(x, y, rng.choice("hHG"))
    for _ in range(14):
        x, y = rng.randint(13, 28), rng.randint(6, 14)
        if (x, y) in slab:
            c.set(x, y, rng.choice("hj"))
    return c


def mound_buried() -> Canvas:
    """Earth and turf heaped over the doorway; only the tops of the posts
    show above the heap."""
    c = _mound_base()
    _doorway(c)
    heap = set()
    for x in range(64):
        # a broad rounded heap, highest in the middle
        top = round(9 + 12 * ((x - 32) / 32) ** 2 + .8 * math.sin(x * .9))
        for y in range(top, 64):
            heap.add((x, y))
    earth(c, heap, 11, tones="EfF")
    # turf laid over the heap: grass on top, earth showing in the slumped
    # lower edge and in a few bare patches
    grass = {(x, y) for (x, y) in heap if y < 56 - (3 if (x // 5) % 2 else 0)}
    bare = set()
    for (bx, by, r) in ((18, 44, 4), (44, 38, 3), (30, 52, 3)):
        bare |= {(x, y) for (x, y) in grass if (x - bx) ** 2 + ((y - by) * 1.6) ** 2 < r * r}
    turf(c, grass - bare, 3, tones="gGG", tuft="h")
    # the rim of the turf rolls over: a light lip and a dark undercut
    for (x, y) in heap:
        if (x, y - 1) not in heap:
            c.set(x, y, "H")
            c.set(x, y + 1, "h")
            c.set(x, y - 1, "q")
    for (x, y) in grass:
        if (x, y + 1) not in grass and (x, y + 1) in heap:
            c.set(x, y + 1, "e")
            c.set(x, y + 2, "E")
    # sods cut and laid, their seams
    rng = random.Random(9)
    for _ in range(9):
        x, y = rng.randint(4, 58), rng.randint(20, 50)
        for k in range(rng.randint(4, 8)):
            if (x + k, y) in grass - bare:
                c.set(x + k, y, "q")
    return c


def _rubble(c: Canvas, mask, seed: int, cell: float = 4.5) -> None:
    cobbles(c, mask, seed, cell=cell, tones=("3", "4", "5", "6", "7"), mortar=("1", "2"))


def _spoil(c: Canvas, cx: int, top: int, half: int, seed: int, tones="EfF",
           bottom: int = 63) -> set:
    """A heap of dug earth: a rounded cone sitting on the frame's bottom."""
    m = set()
    for x in range(cx - half, cx + half + 1):
        h = (1 - ((x - cx) / (half + .5)) ** 2)
        y0 = round(bottom - (bottom - top) * h)
        for y in range(y0, bottom + 1):
            m.add((x, y))
    m = ragged(m, seed, .3)
    earth(c, m, seed, tones=tones)
    shade_heap(c, m, tones[2] if tones[2] != "F" else "t", "e", cx - 2, top + 4)
    return m


def slab(c: Canvas, mask, seed: int, base: str = "6", spots: str = "5745",
         lit: str = "8", shade: str = "3", rim: str = "2") -> None:
    """A dressed stone block: mottled face, lit top and left edges, dark
    lower and right rims."""
    mottle(c, mask, seed, base, spots, density=.5, streak=3)
    for (x, y) in mask:
        if (x + 1, y) not in mask or (x, y + 1) not in mask:
            c.set(x, y, rim)
        elif (x + 2, y) not in mask or (x, y + 2) not in mask:
            c.set(x, y, shade)
        elif (x - 1, y) not in mask or (x, y - 1) not in mask:
            c.set(x, y, lit)


def bricks(c: Canvas, mask, seed: int) -> None:
    """The coursed dry-stone face of the mound's lower wall."""
    rng = random.Random(seed)
    xs = [p[0] for p in mask]
    ys = [p[1] for p in mask]
    for y0 in range(min(ys), max(ys) + 1, 3):
        x = min(xs) - rng.randint(0, 6)
        while x <= max(xs):
            n = rng.randint(4, 9)
            tone = rng.choice("5556")
            for i in range(n):
                for dy, ch in ((0, tone), (1, "4"), (2, "2")):
                    if (x + i, y0 + dy) in mask:
                        c.set(x + i, y0 + dy, ch if i < n - 1 else "2")
            x += n


def mound_plundered() -> Canvas:
    """Robbed long ago: the capstone broken and dragged aside, an old spoil
    heap grassed over, the passage gaping."""
    c = _mound_base()
    _doorway(c)
    # a chip knocked from the left post's edge where the bars went in
    for (x, y) in ((15, 20), (15, 21), (14, 21), (15, 22), (14, 22), (13, 22),
                   (15, 23), (14, 23), (15, 24)):
        c.set(x, y, "2" if x == 15 else "4")
    # an old spoil heap against the left post, turf grown over its top
    m = _spoil(c, 7, 40, 12, 21, tones="EfF")
    turf(c, {(x, y) for (x, y) in m if y < 47}, 4, tones="gGG", tuft="h")
    # the upper part of the capstone, leaning on the right post
    lean = set()
    for y in range(22, 62):
        t = (y - 22) / 39
        xl = round(46 - 12 * t)
        for x in range(xl, xl + 14):
            lean.add((x, y))
    slab(c, lean, 44)
    # the break: a jagged top edge
    for (x, y) in lean:
        if y < 22 + (x * 5) % 4:
            c.set(x, y, "2")
    # the warding ring, broken across the shard
    for a in range(0, 360, 5):
        x = round(41 + 8 * math.cos(math.radians(a)))
        y = round(46 + 8 * math.sin(math.radians(a)))
        if (x, y) in lean and (x + 2, y) in lean and (x, y + 2) in lean:
            c.set(x, y, "3")
    # the lower part, fallen flat in the passage mouth: its upper face
    # (lit) and its broken front edge
    low = {(x, y) for y in range(54, 64) for x in range(15, 40)
           if not (y < 57 and x > 34 - (57 - y) * 2)}
    slab(c, low, 46, base="6")
    for x in range(15, 40):
        if (x, 58) in low:
            c.set(x, 58, "4")
    for (x, y) in low:
        if y > 58:
            c.set(x, y, "5" if (x + y) % 3 else "4")
    # loose rubble
    rng = random.Random(8)
    for _ in range(16):
        x, y = rng.randint(18, 46), rng.randint(46, 62)
        if c.get(x, y) in (SP["N"], SP["n"], SP["1"], SP["2"]):
            c.set(x, y, "5")
            c.set(x + 1, y, "3")
    return c


def mound_collapsed() -> Canvas:
    """Fallen in: no doorway is left, only the face of the mound slumped
    into a slide of earth and stones, and up on the crown a ragged hole
    where the roof gave way (playtest finding 42). It is the hole a rope
    goes down."""
    c = Canvas(64, 64)
    bricks(c, rect_mask(0, 0, 63, 63), 3)
    # the slide: earth and stones spilled from the crown to the foot
    slide = set()
    for x in range(64):
        top = round(14 + 10 * ((x - 32) / 32) ** 2 + 2 * abs(math.sin(x * .7)))
        for y in range(top, 64):
            slide.add((x, y))
    slide = ragged(slide, 5, .4)
    earth(c, slide, 21, tones="Eff")
    rocks = {(x, y) for (x, y) in slide if (x - 32) ** 2 * .35 + (y - 46) ** 2 * .9 < 260}
    cobbles(c, rocks, 57, cell=5.0, tones=("3", "4", "5", "6", "7"), mortar=("E", "e"))
    # turf torn away with the fall, still green in tufts down the slide
    rng = random.Random(9)
    for _ in range(9):
        x, y = rng.randint(4, 58), rng.randint(26, 58)
        tuft = {(x + i, y + j) for i in range(4) for j in range(2) if (x + i, y + j) in slide}
        turf(c, tuft, x + y)
    for (x, y) in slide:
        if (x, y - 1) not in slide:
            c.set(x, y - 1, "1")
            c.set(x, y, "F")
    # the hole in the crown, small and dark, rimmed with fallen stones
    hole = {(x, y) for y in range(3, 20) for x in range(18, 47)
            if ((x - 32) / 13) ** 2 + ((y - 11) / 7.5) ** 2 < 1}
    hole = ragged(ragged(hole, 1, .5), 2, .4)
    rim = {(x + dx, y + dy) for (x, y) in hole for dx in (-2, -1, 0, 1, 2)
           for dy in (-1, 0, 1, 2)} - hole
    cobbles(c, rim, 61, cell=3.5, tones=("4", "5", "6", "7"), mortar=("1", "2"))
    for (x, y) in hole:
        r = ((x - 32) / 13) ** 2 + ((y - 11) / 7.5) ** 2
        c.set(x, y, "N" if r < .6 else "n" if r < .85 else "1")
    for (x, y) in hole:
        if (x, y - 1) not in hole:
            c.set(x, y, "2")
    return c


def mound_dug() -> Canvas:
    """Freshly opened by the player: turf cut back, new spoil heaps either
    side, a spade left standing in one."""
    c = _mound_base()
    _doorway(c)
    # fresh earth smeared down the passage floor
    rng = random.Random(4)
    for _ in range(30):
        x, y = rng.randint(18, 45), rng.randint(52, 63)
        c.set(x, y, rng.choice("Ef"))
    _spoil(c, 9, 32, 15, 31, tones="Eff")
    _spoil(c, 55, 36, 13, 32, tones="Eff")
    # turf sods cut and stacked on the left heap
    for (x, y) in ((2, 46), (9, 41), (5, 52)):
        turf(c, rect_mask(x, y, x + 6, y + 1), x)
        for i in range(x, x + 7):
            c.set(i, y + 2, "f")
            c.set(i, y + 3, "e")
    # the spade, driven into the right heap
    for y in range(18, 46):
        c.set(57, y, "L")
        c.set(58, y, "O")
    for x in range(54, 62):
        c.set(x, 16, "o")
        c.set(x, 17, "L" if x < 60 else "O")
    c.set(55, 15, "o")
    c.set(60, 15, "o")
    for y in range(45, 52):
        for x in range(54, 62):
            c.set(x, y, "J" if x < 57 else "I" if x < 60 else "i")
    for x in range(54, 62):
        c.set(x, 52, "f")
    return c


MOUND_STATES = (("open", mound_open), ("sealed", mound_sealed), ("buried", mound_buried),
                ("plundered", mound_plundered), ("collapsed", mound_collapsed),
                ("dug", mound_dug))


# ================================================================== field features
# 32x32 frames drawn over the grass, one pixel per screen pixel.

def _menhir_mask(seed: int, x0: int = 10, top: int = 4, base: int = 28,
                 wb: int = 12, wt: int = 8) -> set:
    rng = random.Random(seed)
    m = set()
    h = base - top
    for y in range(top, base + 1):
        t = (y - top) / h
        w = wt + (wb - wt) * t
        bulge = math.sin(t * math.pi) * 1.5
        l = round(x0 + (wb - w) / 2 - bulge * .5 + (1 if y < top + 3 else 0) * (top + 3 - y) * .7)
        r = round(x0 + (wb + w) / 2 + bulge - (y < top + 3) * (top + 3 - y) * .9)
        if y == top:
            l, r = l + 2, r - 2
        for x in range(l, r):
            m.add((x, y))
    return ragged(m, seed, .15)


def _stone_shade(c: Canvas, m: set, seed: int) -> None:
    mottle(c, m, seed, "6", "5577", density=.5, streak=3)
    for (x, y) in m:
        if (x + 1, y) not in m or (x + 2, y) not in m and (x + 1, y) in m and (x, y) > (0, 0) \
                and random.Random(x * 31 + y).random() < .6:
            c.set(x, y, "4")
        elif (x - 1, y) not in m:
            c.set(x, y, "8")
        elif (x, y - 1) not in m:
            c.set(x, y, "9")
        elif (x - 2, y) not in m and random.Random(x * 7 + y).random() < .5:
            c.set(x, y, "7")
    rng = random.Random(seed + 3)
    pts = sorted(m)
    for _ in range(len(m) // 18):            # lichen
        x, y = rng.choice(pts)
        for (dx, dy) in ((0, 0), (1, 0), (0, 1)):
            if (x + dx, y + dy) in m and rng.random() < .7:
                c.set(x + dx, y + dy, rng.choice("hHj"))


def standing_stone(carved: bool = False) -> Canvas:
    c = Canvas(32, 32)
    c.shadow((6, 25, 27, 31))
    s = Canvas(32, 32)
    m = _menhir_mask(7)
    _stone_shade(s, m, 7)
    if carved:
        # a cup-and-ring mark and a ladder of notches, cut long ago:
        # grooves dark above, catching light below
        for a in range(0, 360, 20):
            x = round(16 + 3.2 * math.cos(math.radians(a)))
            y = round(12 + 3.2 * math.sin(math.radians(a)))
            s.set(x, y, "3")
        s.set(16, 12, "2")
        s.set(16, 13, "8")
        for y in (18, 20, 22, 24):
            for x in range(13, 19):
                if (x, y) in m and (x, y + 1) in m:
                    s.set(x, y, "3")
                    s.set(x, y + 1, "8")
        for y in range(17, 26):
            s.set(13, y, "3")
    s.outline("k")
    c.over(s, 0, 0, outline=None)
    # grass round the foot
    c.text(7, 26, "..h.H...........h.\n.hGhGh.........GhG.")
    return c


def _heap_stones(c: Canvas, m: set, seed: int, cell: float = 3.4) -> None:
    cobbles(c, m, seed, cell=cell, tones=("4", "5", "6", "7", "8"), mortar=("2", "3"))


def cairn(opened: bool = False) -> Canvas:
    c = Canvas(32, 32)
    c.shadow((2, 17, 30, 31))
    s = Canvas(32, 32)
    if not opened:
        m = {(x, y) for y in range(10, 29) for x in range(3, 29)
             if ((x - 15.5) / 12.5) ** 2 + ((y - 20) / 8.5) ** 2 < 1}
        m = ragged(m, 2, .35)
        _heap_stones(s, m, 12)
        # the low heap is lit along its crest
        for (x, y) in m:
            if (x, y - 1) not in m:
                s.set(x, y, "8")
        # the marker stone at its head
        hm = _menhir_mask(4, x0=22, top=6, base=17, wb=5, wt=4)
        _stone_shade(s, hm, 4)
    else:
        # stones thrown back in a broken ring round a dug-out grave
        ring = {(x, y) for y in range(10, 30) for x in range(2, 30)
                if 0.45 < ((x - 15.5) / 13.5) ** 2 + ((y - 20) / 9) ** 2 < 1}
        ring = ragged(ring, 3, .5)
        _heap_stones(s, ring, 13)
        pit = {(x, y) for y in range(13, 28) for x in range(6, 26)
               if ((x - 15.5) / 9) ** 2 + ((y - 20) / 5.5) ** 2 < 1}
        earth(s, pit, 6, tones="eEf", stones=False)
        for (x, y) in pit:
            if ((x - 15.5) / 6.5) ** 2 + ((y - 20.5) / 3.6) ** 2 < 1:
                s.set(x, y, "1" if (x + y) % 5 else "2")
            elif (x, y - 1) not in pit:
                s.set(x, y, "e")
        # a few bones turned up, and the toppled marker
        s.text(12, 19, "x.xX\n.Xx.")
        hm = {(x, y) for y in range(7, 12) for x in range(19, 30) if not (y == 7 and x in (19, 29))}
        _stone_shade(s, hm, 5)
    s.outline("k")
    c.over(s, 0, 0, outline=None)
    return c


def _reed_clump(c: Canvas, x: int, base: int, seed: int, n: int = 5, tall: int = 12,
                heads: bool = True) -> None:
    rng = random.Random(seed)
    for i in range(n):
        h = rng.randint(tall // 2, tall)
        lean = rng.choice((-1, 0, 0, 1))
        xx = x + i * 2 - n + rng.randint(0, 1)
        for k in range(h):
            px = xx + (lean * k) // 6
            c.set(px, base - k, "u" if k < h // 3 else "H" if k % 3 else "j")
            c.set(px + 1, base - k, "u" if k < h // 2 else "U")
        tip = (xx + (lean * (h - 1)) // 6, base - h)
        if heads and rng.random() < .6:
            for k in range(4):
                c.set(tip[0], tip[1] - 3 + k, "L" if k == 0 else "O")
                c.set(tip[0] + 1, tip[1] - 3 + k, "o")
            c.set(tip[0], tip[1] - 4, "H")


def bog(frame: int) -> Canvas:
    c = Canvas(32, 32)
    pool = {(x, y) for y in range(6, 31) for x in range(1, 31)
            if ((x - 15.5) / 14.5) ** 2 + ((y - 18) / 11) ** 2 < 1}
    pool = ragged(pool, 21, .45)
    for (x, y) in pool:
        c.set(x, y, "e" if (x + y) % 4 else "E")
    water = {(x, y) for (x, y) in pool
             if ((x - 15.5) / 12) ** 2 + ((y - 18.5) / 8.5) ** 2 < 1}
    water = ragged(water, 22, .3)
    for (x, y) in water:
        deep = ((x - 15.5) / 8) ** 2 + ((y - 19) / 5) ** 2 < 1
        c.set(x, y, "w" if deep else "W")
        if (x, y - 1) not in water:
            c.set(x, y, "e")
        elif (x, y - 2) not in water:
            c.set(x, y, "w")
    # slow rings and the sky's glint on the peat water
    if frame == 0:
        c.text(9, 15, ".vvv\nv...v\n.vvv")
        c.text(18, 21, "vVv")
        c.text(13, 24, "vv")
    else:
        c.text(7, 13, "..vv\n.v..v\nv....v\n.v..v\n..vv")
        c.text(17, 21, ".vV")
        c.text(20, 14, "vv")
    # half-sunk stuff: a black stake and a tussock
    c.text(23, 16, "o\no\nO\nW")
    c.text(5, 22, ".GhG.\nGgGgG")
    # reeds round the margin
    _reed_clump(c, 6, 13, 1, n=4, tall=9)
    _reed_clump(c, 26, 26, 2, n=3, tall=8)
    _reed_clump(c, 15, 30, 3, n=3, tall=6, heads=False)
    return c


def reeds() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((6, 25, 26, 31), 60)
    _reed_clump(c, 12, 28, 5, n=6, tall=20)
    _reed_clump(c, 20, 29, 6, n=4, tall=15)
    _reed_clump(c, 9, 30, 7, n=3, tall=9, heads=False)
    c.text(8, 28, "..UgU.UgU..U.\n.gUgUgUgUgUg.")
    c.outline("q")
    return c


def path(seed: int) -> Canvas:
    """A trodden mud track: mud up to every edge but the corners, so it
    joins whichever way its neighbours run."""
    c = Canvas(32, 32)
    m = rect_mask(0, 0, 31, 31)
    for (cx, cy) in ((0, 0), (31, 0), (0, 31), (31, 31)):
        m -= {(x, y) for (x, y) in m if (x - cx) ** 2 + (y - cy) ** 2 < 10}
    rng = random.Random(seed)
    # grass creeping in at the corners only, so runs of path join up
    for (cx, cy) in ((0, 0), (31, 0), (0, 31), (31, 31)):
        for (x, y) in list(m):
            d = (x - cx) ** 2 + (y - cy) ** 2
            if d < 30 and rng.random() < .5:
                m.discard((x, y))
    for (x, y) in m:
        r = rng.random()
        c.set(x, y, "M" if r < .7 else "m" if r < .88 else "Q")
    for (x, y) in m:
        inner = [(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
                 if 0 <= x + dx < 32 and 0 <= y + dy < 32]
        if any(p not in m for p in inner):
            c.set(x, y, "m")
    if seed % 2:
        # two wheel ruts with standing water
        for y in range(1, 31):
            for x0 in (9, 21):
                x = x0 + round(math.sin(y / 5) * 1)
                c.set(x, y, "m")
                c.set(x + 1, y, "W" if 8 < y < 14 or 20 < y < 24 else "E")
        c.text(22, 10, "v\nV")
    else:
        # boot prints and a puddle
        for (x, y) in ((8, 6), (12, 11), (9, 17), (13, 22), (10, 27)):
            c.text(x, y, "mm\nEE\n.E")
        c.text(18, 14, ".WWW.\nWWvWW\n.WWW.")
        c.text(23, 25, "56")
    # grass poking through at the edge
    for (x, y) in ((1, 9), (29, 17), (14, 30), (16, 0), (30, 6)):
        c.set(x, y, "h")
        c.set(x, y + 1 if y < 31 else y, "G")
    return c


def bush() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((4, 22, 29, 31))
    s = Canvas(32, 32)
    blobs = ((10, 18, 7), (20, 17, 7), (15, 12, 7), (8, 22, 5), (23, 22, 5), (16, 21, 7))
    m = set()
    for (bx, by, r) in blobs:
        m |= {(x, y) for y in range(32) for x in range(32) if (x - bx) ** 2 + (y - by) ** 2 < r * r}
    m = ragged(m, 4, .3)
    rng = random.Random(9)
    for (x, y) in m:
        # light from the top left, leaf clusters as dither
        lit = min(((x - bx) + (y - by)) / r for (bx, by, r) in blobs
                  if (x - bx) ** 2 + (y - by) ** 2 < r * r) if any(
            (x - bx) ** 2 + (y - by) ** 2 < r * r for (bx, by, r) in blobs) else 0
        n = rng.random()
        if lit < -.7:
            ch = "h" if n < .6 else "H"
        elif lit < -.1:
            ch = "G" if n < .5 else "h"
        elif lit < .5:
            ch = "U" if n < .6 else "G"
        else:
            ch = "u" if n < .7 else "U"
        s.set(x, y, ch)
    for (x, y) in ((9, 17), (18, 13), (21, 20), (13, 22), (15, 18)):
        s.set(x, y, "R")
        s.set(x + 1, y + 1, "r")
    s.outline("k")
    c.over(s, 0, 0, outline=None)
    return c


DEAD_TREE = """
.........o..............o.......
..........o......o.....o........
...o.......o.....o....o.........
....o......O.....O...o..........
.....o......O....O..O...o.......
......O.....O...O..O...o........
..o....O....OL..O.O...O.........
...o....O...OL.OO.O..O..........
....O....O..OLOO.OO.O...........
.....O....OOLLOO.OO.O...........
......OO...OLLO..OOO............
........O..OLLO.OO..............
.........OOOLLOOO...............
...........OLLO.................
...........OLLOo................
...........OLLOo................
...........OlLOo................
...........OlLOo................
...........OlLLO................
..........OOlLLO................
..........OlLLLO................
..........OlLLOo................
.........OOlLLLOo...............
........OOlLLLLOOo..............
.......OO.OlLLOO.Oo.............
......o..OO.lL.OO..o............
"""


def dead_tree() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((4, 26, 26, 31))
    t = part(DEAD_TREE)
    s = Canvas(32, 32)
    s.over(t, 0, 4, outline="k")
    # a raven's perch: a strip of torn cloth caught on a branch
    s.text(5, 9, "R\nr")
    c.over(s, 0, 0, outline=None)
    return c


SIGNPOST = """
..............OO........
...LLLLLLLLLLLlO........
..LlTTTTTTTTTTlOL.......
.LlTToTToToTToTOLL......
..LlTTTTTTTTTTlOL.......
...LLLLLLLLLLLlO........
..............lO........
........OLLLLLlOLLLLLLL.
.......OLTTTTTlOTTTTTTlL
......OLTToToTlOToToTTTlL
.......OLTTTTTlOTTTTTTlL
........OLLLLLlOLLLLLLL.
..............lO........
..............lO........
..............lO........
..............lO........
..............lO........
..............lO........
.............ElOE.......
............EflOfE......
"""


def signpost() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((10, 26, 28, 31))
    c.over(part(SIGNPOST), 4, 9, outline="k")
    # a skull nailed above the boards: the road to the barrows
    c.over(part(".XX.\nXkXk\n.XX."), 17, 5, outline="k")
    return c


def _fire_ring(c: Canvas) -> None:
    ring = [(5, 21), (9, 19), (14, 18), (19, 18), (23, 19), (26, 22), (24, 26), (19, 28),
            (13, 28), (8, 27), (4, 25)]
    for i, (x, y) in enumerate(ring):
        st = part("6787\n5667\n.45." if i % 2 else "787\n566\n45.")
        c.over(st, x - 1, y - 1, outline="k")


def campfire(frame: int | None) -> Canvas:
    c = Canvas(32, 32)
    c.shadow((2, 19, 30, 31), 60)
    # ash bed
    c.ellipse((7, 20, 25, 28), "3")
    c.ellipse((9, 21, 23, 27), "4")
    _fire_ring(c)
    if frame is None:
        # burnt out: charred ends, grey ash, a thread of smoke
        c.over(part("kKKoO\n.kKKo"), 9, 22, outline="k")
        c.over(part("OoKKk\noKKk."), 17, 23, outline="k")
        c.text(13, 22, "5.6\n.7.")
        c.text(15, 9, ".S\nS.\n.s\ns.\n.s\ns")
        return c
    # crossed logs, lit ends glowing
    c.over(part("OLLOOoa\n.OOooa."), 8, 22, outline="k")
    c.over(part("aoOOLLO\n.aooOO."), 17, 22, outline="k")
    flames = [
        """
        ....a.....
        ...aA..a..
        ..aAa.aA..
        .aAYAaAa..
        .aAYYAAa..
        aAYYYYAAa.
        aAYYYYYAa.
        .aAYYYAa..
        """,
        """
        ..a.......
        ..Aa..a...
        .aAa.aAa..
        .aAA.AYa..
        aAYAaAYAa.
        aAYYYYYAa.
        .aAYYYYAa.
        ..aAYYAa..
        """,
    ]
    c.over(part(flames[frame]), 11, 14 - frame, outline=None)
    # sparks
    sp = (((12, 10), (19, 8)), ((18, 11), (14, 7)))[frame]
    for (x, y) in sp:
        c.set(x, y, "A")
    return c


TENT_SMALL = """
............o...........
...........oDo..........
..........oDdCo.........
.........oDdDCCo........
........oDdDDCCCo.......
.......oDdDDDCCCCo......
......oDdDDDKkCCCco.....
.....oDdDDDKkkKCCCco....
....oDdDDDKkkkkKCCCco...
...oDdDDDKkkkkkkKCCCco..
..oDdDDDKkkkkkkkkcCCCco.
.oDdDDDDKkkkkkkkkcCCCCco
oCCCCCCCKkkkkkkkkcccccco
"""


def tent_small() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((2, 24, 30, 31))
    c.over(part(TENT_SMALL), 4, 13, outline="k")
    # the flap tied back, guy lines and pegs
    c.text(13, 19, "D\nDD\nDCD\n.DCD")
    c.text(1, 25, "c..\n.c.\n..c")
    c.text(1, 28, "O")
    c.text(29, 25, "..c\n.c.\nc..")
    c.text(30, 28, "O")
    return c


FEATURES = (
    ("standing_stone", lambda: standing_stone()),
    ("standing_stone_carved", lambda: standing_stone(carved=True)),
    ("cairn_small", lambda: cairn()),
    ("cairn_opened", lambda: cairn(opened=True)),
    ("bog_a", lambda: bog(0)),
    ("bog_b", lambda: bog(1)),
    ("reeds", reeds),
    ("path_a", lambda: path(2)),
    ("path_b", lambda: path(3)),
    ("bush", bush),
    ("dead_tree", dead_tree),
    ("signpost", signpost),
    ("campfire_a", lambda: campfire(0)),
    ("campfire_b", lambda: campfire(1)),
    ("campfire_out", lambda: campfire(None)),
    ("tent_flap", tent_small),
)


# ================================================================== camp: helpers

def planks(c: Canvas, x0: int, y0: int, x1: int, y1: int, seed: int, w: int = 3,
           tones: str = "LLO", seam: str = "o", vertical: bool = True) -> None:
    """Rough boards, with dark seams and the odd knot."""
    rng = random.Random(seed)
    if vertical:
        x = x0
        while x <= x1:
            bw = w + rng.randint(-1, 1)
            tone = rng.choice(tones)
            for xx in range(x, min(x + bw, x1 + 1)):
                for y in range(y0, y1 + 1):
                    c.set(xx, y, seam if xx == x + bw - 1 else tone)
            ky = rng.randint(y0, y1)
            c.set(x + bw // 2 - 1, ky, seam)
            c.set(x, y0, "l")
            x += bw
    else:
        y = y0
        while y <= y1:
            bh = w + rng.randint(-1, 0)
            tone = rng.choice(tones)
            for yy in range(y, min(y + bh, y1 + 1)):
                for x in range(x0, x1 + 1):
                    c.set(x, yy, seam if yy == y + bh - 1 else ("l" if yy == y else tone))
            kx = rng.randint(x0, x1)
            c.set(kx, y + 1, seam)
            y += bh


def thatch(c: Canvas, mask, seed: int, tones: str = "fFt", dark: str = "E") -> None:
    """Straw thatch: combed downward strokes, a ragged dark fringe."""
    rng = random.Random(seed)
    for (x, y) in mask:
        c.set(x, y, tones[1])
    for (x, y) in sorted(mask):
        r = rng.random()
        if r < .22:
            ch = tones[0] if r < .14 else tones[2]
            for k in range(rng.randint(2, 4)):
                if (x, y + k) in mask:
                    c.set(x, y + k, ch)
    for (x, y) in mask:
        if (x, y + 1) not in mask:
            c.set(x, y, dark)
            if rng.random() < .5 and (x, y - 1) in mask:
                c.set(x, y - 1, tones[0])


def cloth(c: Canvas, mask, cx: float, tones: str = "dDCc", folds: int = 0) -> None:
    """Canvas lit from the left: light, mid, shade, deep shade."""
    for (x, y) in mask:
        if x < cx - 3:
            ch = tones[1]
        elif x < cx:
            ch = tones[0]
        elif x < cx + 4:
            ch = tones[2]
        else:
            ch = tones[2]
        c.set(x, y, ch)
    for (x, y) in mask:
        if (x - 1, y) not in mask:
            c.set(x, y, tones[0] if x < cx else tones[2])
        if (x + 1, y) not in mask:
            c.set(x, y, tones[3])
        if (x, y + 1) not in mask:
            c.set(x, y, tones[3])


def wheel(c: Canvas, cx: int, cy: int, r: int) -> None:
    rim = {(x, y) for y in range(cy - r, cy + r + 1) for x in range(cx - r, cx + r + 1)
           if (r - 1.6) ** 2 <= (x - cx) ** 2 + (y - cy) ** 2 <= (r + .4) ** 2}
    c.fill(rim, "O")
    for (x, y) in rim:
        if (x - cx) ** 2 + (y - cy) ** 2 >= (r - .4) ** 2:
            c.set(x, y, "o")
        elif y < cy and x < cx:
            c.set(x, y, "L")
    for a in range(0, 360, 45):
        for k in range(1, r - 1):
            c.set(round(cx + k * math.cos(math.radians(a))), round(cy + k * math.sin(math.radians(a))), "L")
    c.text(cx - 1, cy - 1, "oOo\nOio\noOo")


def stakes(c: Canvas, x0: int, x1: int, top: int, bottom: int, seed: int,
           w: int = 4) -> None:
    """Sharpened logs side by side, bark on the right, pale cut points."""
    rng = random.Random(seed)
    x = x0
    while x + w - 1 <= x1:
        t = top + rng.randint(-2, 1)
        for xx in range(x, x + w):
            k = xx - x
            for y in range(t, bottom + 1):
                ch = "l" if k == 0 else "L" if k < w - 1 else "O"
                if y < t + 3:                       # the point
                    if abs(k - (w - 1) / 2) > (y - t) * .9 + .5:
                        continue
                    ch = "T" if k < w / 2 else "l"
                c.set(xx, y, ch)
        for y in range(t + 4, bottom, rng.randint(4, 6)):
            c.set(x + w - 2, y, "o")
        x += w


def finish(s: Canvas, shadow_box=None, ink: str = "k") -> Canvas:
    """Rings a building with ink and drops it on its ground shadow."""
    s.outline(ink)
    c = Canvas(s.w, s.h)
    if shadow_box:
        c.shadow(shadow_box)
    c.over(s, 0, 0, outline=None)
    return c


def glow(c: Canvas, cx: float, cy: float, rx: float, ry: float, ch: str = "B",
         only: str | None = None, strength: int = 90) -> None:
    """Warm light spilling onto the ground round a fire or a door: a
    see-through wash over the grass and the shadow, never over the
    building itself."""
    r, g, b, _ = SP[ch]
    for y in range(int(cy - ry), int(cy + ry) + 1):
        for x in range(int(cx - rx), int(cx + rx) + 1):
            d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2
            if d >= 1 or not c.inside(x, y):
                continue
            cur = c.get(x, y)
            if cur[3] > 90:
                continue
            a = int(strength * (1 - d) ** .7)
            # step the falloff so it stays pixel-art flat
            a = (a // 24) * 24
            if a:
                c.px[x, y] = (r, g, b, max(a, cur[3]))


# ================================================================== camp: buildings
# 64x64, each standing on 2x2 tiles, seen from the front and a little above.

TANKARD = """
.JJJJ...
dXddXd..
JIIIIJk.
JIJIIJ.k
JIJIIJ.k
JIJIIJk.
JIIIIJ..
.iiii...
"""


def alehouse() -> Canvas:
    s = Canvas(64, 64)
    # thatched roof, its front slope seen from above
    roof = s.poly([(12, 5), (51, 5), (62, 33), (1, 33)], "F")
    thatch(s, roof, 1)
    for x in range(12, 52):                     # the ridge
        s.set(x, 5, "E")
        s.set(x, 6, "t")
    # smoke hole in the ridge
    s.text(36, 6, "kkk\nk1k")
    # timber front wall under the eaves
    planks(s, 4, 34, 59, 58, 2, w=4, tones="LOL")
    for x in (4, 5, 31, 32, 58, 59):            # corner and middle posts
        for y in range(33, 59):
            s.set(x, y, "o" if x % 2 else "O")
    for x in range(4, 60):                      # sill beam
        s.set(x, 58, "o")
        s.set(x, 57, "O")
    # the lit doorway
    for y in range(41, 58):
        for x in range(25, 38):
            if x in (25, 37) or y == 41:
                s.set(x, y, "o")
            else:
                s.set(x, y, "b" if 28 <= x <= 34 and y > 44 else "B")
    s.text(30, 45, ".KK.\n.KK.\nKKKK\nKKKK\nKKKK\nKKKK\n.KK.\n.K.K")  # someone in the door
    s.rect(26, 42, 27, 57, "O")                 # the door, swung in
    # a shuttered window, lit
    s.text(9, 40, "oooooooo\noBbbBbBo\noBbBbbBo\noBbbBbBo\noooooooo")
    s.text(44, 40, "oooooo\noBbbBo\noBbBbo\noooooo")
    # the hanging sign: an iron bracket and a tankard board
    s.text(38, 35, "iiiiiiiiiiiiiiI\n..........i...i")
    sign = Canvas(13, 12)
    sign.rect(0, 0, 12, 11, "L")
    sign.rect(0, 0, 12, 0, "l")
    sign.rect(12, 0, 12, 11, "O")
    sign.rect(0, 11, 12, 11, "O")
    sign.text(2, 2, TANKARD)
    s.over(sign, 46, 37)
    # a barrel and a bench by the door
    s.over(part(".oLLLo.\noLLLLLo\niiiiiii\noLLLLLo\noLLLLLo\niiiiiii\n.oLLLo."), 50, 52)
    s.over(part("LLLLLLLLL\nOOOOOOOOO\n.o.....o."), 13, 57)
    c = finish(s, (0, 54, 63, 63))
    glow(c, 31, 61, 12, 4, "A")
    return c


def smithy() -> Canvas:
    s = Canvas(64, 64)
    # lean-to roof of split shingles on four posts
    for x in (6, 7, 56, 57):
        for y in range(18, 57):
            s.set(x, y, "O" if x % 2 else "L")
    roof = s.poly([(2, 6), (61, 6), (63, 20), (0, 20)], "O")
    planks(s, 1, 6, 62, 20, 7, w=3, tones="OLO", seam="o", vertical=False)
    for (x, y) in roof:
        if (x, y + 1) not in roof:
            s.set(x, y, "o")
    # the forge: a stone hearth with a hood going up through the roof
    hood = rect_mask(10, 0, 22, 20)
    cobbles(s, hood, 3, cell=3.4, tones=("4", "5", "6", "7", "8"), mortar=("2", "3"))
    hearth = rect_mask(6, 28, 28, 50)
    cobbles(s, hearth, 4, cell=3.6, tones=("4", "5", "6", "7", "8"), mortar=("2", "3"))
    for y in range(20, 28):
        for x in range(12, 21):
            s.set(x, y, "1" if x in (12, 20) else "2")
    # fire mouth with live coals
    s.text(10, 33, "1111111111111\n1aAaAAaaAaAa1\n1AYAaYYAaAYA1\n1aAYYAAYYAa11\n1aaAaAaaAaa1.\n.11111111111.")
    s.text(14, 30, "..a...\n.aA.a.\n.aYAA.")
    # bellows on the left, leather and wood
    s.over(part("..oo....\n.oLLo...\noFFFFo..\noffffFoo\noFFFFoLL\n.oooo..."), 0, 40)
    # anvil on its stump
    s.over(part("..oOOLLOOo.\n..oOLLLOOo.\n..oOLLLLOo.\n..ooooooo.."), 34, 52)
    s.over(part("iIIIIIIJJJ\n.iIIIIIJ..\n..iIIIi...\n..iIIIi...\n.iIIIIIi.."), 34, 46)
    # hammer and tongs racked on the right post
    s.text(51, 24, "IIi\n.L.\n.L.\n.L.\n.L.")
    s.text(53, 26, "i.i\n.i.\n.i.\n.i.\n.i.")
    # quench tub
    s.over(part(".oLLLLo.\noWvWWWWo\noLLLLLLo\niiiiiiii\noLLLLLLo\n.oooooo."), 47, 50)
    c = finish(s, (2, 52, 62, 63))
    glow(c, 18, 55, 16, 8, "A", strength=110)
    return c


def outfitter_stall() -> Canvas:
    s = Canvas(64, 64)
    # posts
    for x in (5, 6, 56, 57):
        for y in range(14, 58):
            s.set(x, y, "O" if x % 2 else "L")
    # striped awning, sagging between the posts
    aw = s.poly([(3, 6), (60, 6), (62, 20), (1, 20)], "D")
    for (x, y) in aw:
        s.set(x, y, "D" if (x // 6) % 2 else "R")
        if y > 16:
            s.set(x, y, "C" if (x // 6) % 2 else "r")
    for x in range(1, 63):                      # scalloped edge
        y = 21 + (1 if (x % 6) in (2, 3) else 0)
        for yy in range(20, y + 1):
            s.set(x, yy, "C" if (x // 6) % 2 else "r")
    # the back cloth, shadowed
    s.rect(7, 22, 55, 40, "c")
    # wares hung under the awning: rope coils, lanterns, a pick
    for x0 in (10, 22):
        s.over(part(".DCD.\nDcCcD\nCc.cC\nDcCcD\n.DCD."), x0, 24)
    s.text(16, 22, "i\ni\nI\nyzy\nyby\nyzy\n.y.")
    s.text(46, 22, "i\ni\nI\nyzy\nyby\nyzy\n.y.")
    s.text(32, 23, "IJJJJI\n..L...\n..L...\n..L...\n..L...\n..O...")
    # the counter
    planks(s, 6, 40, 57, 56, 3, w=5, tones="LOL")
    s.rect(4, 39, 59, 41, "l")
    s.rect(4, 41, 59, 41, "O")
    # on the counter: packs, a coil, a spade
    s.over(part(".mmmm.\nmMMMMm\nMffffM\nmMyMMm\nmMMMMm\n.mmmm."), 10, 33)
    s.over(part(".DCD.\nDcCcD\nCcEcC\n.DCD."), 22, 35)
    s.over(part(".nn.\nffff\nFFFF\nFffF\nffff"), 30, 34)
    s.over(part("..O..\n..O..\nJJIIi\nJIIIi\n.IIi."), 40, 33)
    s.over(part(".i.\nIJI\nIJI\n.i."), 50, 36)
    c = finish(s, (1, 52, 62, 63))
    return c


def rumour_table() -> Canvas:
    s = Canvas(64, 64)
    for x in (4, 5, 58, 59):
        for y in range(12, 56):
            s.set(x, y, "O" if x % 2 else "L")
    # a patched awning of old sailcloth, sagging between the poles
    aw = s.poly([(2, 4), (61, 4), (63, 16), (0, 16)], "C")
    for (x, y) in aw:
        s.set(x, y, "D" if y < 8 else "C" if y < 13 else "c")
    s.rect(10, 6, 19, 11, "R")
    s.rect(10, 11, 19, 11, "r")
    s.rect(40, 8, 47, 13, "E")
    for x in range(10, 20, 2):
        s.set(x, 6, "r")
    for x in range(0, 64):
        s.set(x, 17, "c" if x % 4 else "C")
        if x % 8 in (3, 4):
            s.set(x, 18, "c")
    s.text(31, 17, "i\ni\nI\nyzy\nybb\nyzy\n.y.")       # lantern on a hook
    # stools behind the table
    for x0 in (11, 27, 43):
        s.over(part("lTTTl\nOLLLO\n.O.O.\n.O.O."), x0, 30)
    # trestle table: thick top, X trestles
    s.rect(6, 35, 57, 39, "L")
    s.rect(6, 35, 57, 35, "T")
    s.rect(6, 36, 57, 36, "l")
    s.rect(6, 40, 57, 41, "O")
    for t in range(0, 12):
        for x0 in (8, 50):
            s.set(x0 + t // 2, 42 + t, "O")
            s.set(x0 + 5 - t // 2, 42 + t, "L")
    # cups, a jug, a map weighted with a dagger, dice
    s.over(part("JIJ\nIiI\nIiI"), 13, 32)
    s.over(part(".JJ.\nJIIJ\nJIIJ\nJiiJ"), 46, 31)
    s.over(part("dDdDdd\nDdkkdD\ndkdDkd\nDdDddd"), 23, 33)
    s.text(25, 33, "J.....\n.J....\n..I...")
    s.over(part("X\nk"), 37, 35)
    s.over(part("Xk"), 40, 36)
    # a stool in front, kicked over
    s.over(part("lTTTl\nOLLLO\n.O.O.\n.O.O."), 20, 52)
    s.over(part("OO....\n..LLLl\nOO.LLT"), 36, 55)
    c = finish(s, (0, 48, 63, 63))
    glow(c, 32, 50, 20, 10, "b", strength=70)
    return c


BANDAGED_HAND = """
...d.d.d..
..dDdDdDd.
..dDdDdDd.
d.dDdDdDd.
dDdRRRRDd.
.dDDDDDDd.
..dRRRRd..
..dDDDDd..
...dddd...
"""


def healer_tent() -> Canvas:
    s = Canvas(64, 64)
    # a pale ridge tent, door to the front, seen end on
    tent = s.poly([(32, 4), (60, 54), (4, 54)], "D")
    cloth(s, tent, 30, tones="ddDC")
    # seams along the slope
    for t in range(0, 50):
        s.set(32 - round(t * .56), 4 + t, "D")
        s.set(32 + round(t * .56), 4 + t, "C")
    # the door flaps, one tied back, a warm inside
    door = s.poly([(32, 22), (42, 54), (24, 54)], "B")
    for (x, y) in door:
        if y > 40 and 28 < x < 38:
            s.set(x, y, "b")
    s.poly([(32, 22), (27, 54), (22, 54)], "d")
    s.text(26, 36, "C\nCC")
    s.text(33, 44, ".kk.\nkkkk\nkkkk")      # a cot
    # the ridge pole and stakes
    s.text(31, 1, ".O.\n.O.\nOLO")
    # the sign: a bandaged hand on a board hung from a pole
    for y in range(18, 58):
        s.set(57, y, "O")
        s.set(58, y, "L")
    board = Canvas(13, 12)
    board.rect(0, 0, 12, 11, "l")
    board.rect(0, 11, 12, 11, "O")
    board.text(1, 1, BANDAGED_HAND)
    s.over(board, 47, 20)
    s.text(49, 18, "i........i\n.i......i.")
    # a basin and folded linen outside
    s.over(part(".IIII.\nIvvvvI\n.IJJI.\n..ii.."), 6, 52)
    s.over(part("dddd\nDDDD\ndddd"), 14, 55)
    c = finish(s, (2, 50, 63, 63))
    return c


def witch_hut() -> Canvas:
    s = Canvas(64, 64)
    # crooked walls of dark wattle, leaning to the right
    wall = s.poly([(8, 28), (50, 26), (54, 58), (6, 58)], "o")
    rng = random.Random(3)
    for (x, y) in wall:
        s.set(x, y, "O" if (x + (y // 3)) % 4 == 0 else "o" if (y % 3) else "K")
    # a low warped door and a window with a sickly glow
    s.poly([(22, 40), (33, 39), (34, 58), (22, 58)], "k")
    s.poly([(23, 41), (32, 40), (33, 57), (23, 57)], "1")
    s.text(31, 48, "i")
    s.text(38, 35, "kkkkkkk\nkPhPPhk\nkhPjPPk\nkPPhPhk\nkhPPPPk\nkkkkkkk")
    # the roof: a sagging heap of mossy thatch, its peak bent over
    roof = s.poly([(18, 6), (28, 2), (36, 10), (58, 34), (2, 33)], "f")
    thatch(s, roof, 9, tones="EfF", dark="e")
    for (x, y) in list(roof):
        if rng.random() < .25:
            s.set(x, y, rng.choice("UgG"))
    s.text(26, 1, "kk\n.kU")
    # a crooked chimney with a green wisp
    s.text(44, 12, "6767\n5656\n6757\n5656\n6565")
    s.text(44, 4, ".h..\nh.h.\n.hU.\n..h.\n.U..\n..h.\n.h..")
    # herbs drying under the eaves
    for x0 in (12, 19, 36, 46):
        s.text(x0, 33, "o\nU\nGU\nUhU\n.U")
    # a skull on a pole by the door
    for y in range(24, 60):
        s.set(59, y, "O")
        s.set(60, y, "L")
    s.over(part(".XXX.\nXXXXX\nXkXkX\n.XxX.\n.k.k."), 57, 18)
    s.text(56, 30, "R.....\n.R...R\n..R.R.")      # rags tied on
    # a cauldron outside
    s.over(part(".kiiiik.\nkUhhhUUk\niiiiiiii\nIiIiiiIi\niIiiiIii\n.iiiiii.\n.k....k."), 4, 52)
    c = finish(s, (2, 52, 63, 63))
    return c


NOTICE = ".ddd\ndDdD\nddkd\nDdkd\n.ddd"


def hiring_post() -> Canvas:
    s = Canvas(64, 64)
    # a thick notice post with a little roof
    s.text(18, 4, ".OOOOOOOOOOOO.\nOLLLLLLLLLLLLO\nooooooooooooo.")
    for y in range(7, 58):
        for x in range(21, 29):
            s.set(x, y, "l" if x == 21 else "L" if x < 27 else "O")
        if y % 6 == 0:
            s.set(24, y, "O")
    # notices, nailed one over another
    bills = (
        (15, 9, "dddddd\ndKKKKd\ndddddd\ndKKKdd\ndddddd\ndKKKKd\ndddddd"),
        (24, 12, "DDDDDDD\nDdKKKdD\nDKdddKD\nDdKdKdD\nDddKddD\nDDDDDDD\nDKKKKKD\nDDDDDDD"),
        (17, 21, "dddddd\ndKKdKd\ndddddd\ndKdKKd\ndddddd"),
        (25, 25, "DDDDD\nDKKKD\nDDDDD\nDKKDD\nDDDDD"),
        (18, 31, "dddddd\ndRKKKd\ndddddd\ndKKKdd\ndddddd\ndKKdKd\ndddddd"),
        (24, 37, "DDDDD\nDKDKD\nDDDDD\nDKKKD\nDDDDD"),
    )
    for (x, y, t) in bills:
        s.over(part(t), x, y)
        s.set(x + len(t.split(chr(10))[0]) // 2, y, "i")
    # a bench beside it, with a helm and a coil of rope left on it
    s.over(part("LLLLLLLLLLLLLLLLLLLL\nOOOOOOOOOOOOOOOOOOOO\n.o................o.\n.o................o.\n.o................o."), 34, 50)
    s.over(part(".iIIi.\niIJJIi\niIIIIi\nikkkki"), 37, 44)
    s.over(part(".DCD.\nDcCcD\n.DCD."), 48, 47)
    # a spear leant against the post
    spear = Canvas(8, 52)
    spear.text(1, 0, ".J\nJJ\nIJ\n.I")
    for k in range(4, 52):
        spear.set(2 + k // 18, k, "L" if k % 5 else "O")
    s.over(spear, 10, 6)
    s.text(9, 54, "ff\nFf")                      # a dropped sack
    c = finish(s, (8, 52, 58, 63))
    return c


def player_tent() -> Canvas:
    s = Canvas(64, 64)
    tent = s.poly([(30, 12), (50, 46), (8, 46)], "C")
    cloth(s, tent, 27, tones="DCcc")
    # the side wall going back on the right
    side = s.poly([(30, 12), (40, 8), (60, 42), (50, 46)], "c")
    for (x, y) in side:
        s.set(x, y, "c" if (x + y) % 5 else "C")
    s.poly([(30, 22), (37, 46), (23, 46)], "k")
    s.poly([(30, 22), (25, 46), (20, 46)], "D")       # flap tied back
    s.text(29, 9, "O\nO\nL")
    s.text(39, 5, "O\nO\nL")
    # bedroll unrolled in front, a pack beside it
    s.over(part("..RRRRRRRRRRRR\n.RRrRRRRRRRRrR\nRRRrRRRRRRRRrR\nRRRRRRRRRRRRRR\n.dddd.rrrrrrrr\nddddd........"), 22, 48)
    s.over(part(".mmmm.\nmMMMMm\nMffffM\nmMMyMm\nmMMMMm\n.mmmm."), 6, 48)
    # guy ropes and pegs
    s.text(2, 40, "c.\n.c\n..c\n...c\n....c\n.....O")
    s.text(55, 44, "...c\n..c.\n.c..\nO...")
    c = finish(s, (2, 44, 62, 62))
    return c


def palisade_gate() -> Canvas:
    s = Canvas(64, 64)
    # two gate towers of thick stakes either side
    stakes(s, 0, 15, 4, 60, 1, w=5)
    stakes(s, 48, 63, 4, 60, 2, w=5)
    # the gate: two leaves of lighter stakes, cross-braced
    stakes(s, 16, 47, 14, 60, 3, w=4)
    for x in range(16, 48):
        for y in (24, 25, 48, 49):
            s.set(x, y, "O" if y % 2 else "L")
    for t in range(0, 24):
        for (x0, y0, dx) in ((17, 26, 1), (46, 26, -1)):
            x = x0 + dx * round(t * 14 / 23)
            y = y0 + t
            s.set(x, y, "O")
            s.set(x + dx, y, "o")
            s.set(x - dx, y, "L")
    s.rect(31, 14, 32, 60, "o")                         # the join between the leaves
    s.text(28, 34, "iIIi.iIIi\n.ii....ii")                # the latch bar
    # skulls on the gate towers, a torch
    s.over(part(".XXX.\nXXXXX\nXkXkX\n.XxX."), 5, 0)
    s.over(part(".XXX.\nXXXXX\nXkXkX\n.XxX."), 53, 0)
    s.over(part(".A..\naYA.\naYAa\n.aa.\n.ii.\n.OL.\n.OL.\n.OL."), 12, 12, outline="k")
    c = finish(s, (0, 56, 63, 63))
    return c


def fence_wagon() -> Canvas:
    s = Canvas(64, 64)
    # canvas hood over hoops
    hood = s.mask_of(lambda d: d.chord((6, 6, 50, 50), 180, 360, fill=255))
    hood = {(x, y) for (x, y) in hood if y <= 30}
    cloth(s, hood, 22, tones="DCcc")
    for x0 in (14, 22, 30, 38):                     # hoops showing through
        for (x, y) in hood:
            if x == x0:
                s.set(x, y, "c")
    # the open back of the hood, dark, with goods glinting
    s.ellipse((40, 14, 52, 32), "K")
    s.text(44, 24, "z.\nyz\n.I")
    # the wagon bed
    planks(s, 4, 30, 54, 42, 5, w=3, tones="LOL", vertical=False)
    s.rect(4, 42, 54, 43, "o")
    # wheels
    wheel(s, 14, 46, 8)
    wheel(s, 44, 46, 8)
    # the shaft out to the left, a lantern hung from a hoop
    s.text(0, 40, "OOOOOO\nLLLLLL")
    s.text(48, 8, "i\nI\nyzy\nyby\nyzy\n.y.")
    # crates and a strongbox stacked beside
    s.over(part("LLLLLLLL\nLOoOOoOL\nLoLLLLoL\nLOoOOoOL\nLLLLLLLL\noooooooo"), 55, 44)
    s.over(part("oiiio\nOyOyO\nOOzOO\noiiio"), 57, 39)
    c = finish(s, (0, 50, 63, 63))
    return c


BUILDINGS = (
    ("fence_wagon", fence_wagon),
    ("smithy", smithy),
    ("outfitter_stall", outfitter_stall),
    ("alehouse", alehouse),
    ("rumour_table", rumour_table),
    ("healer_tent", healer_tent),
    ("witch_hut", witch_hut),
    ("hiring_post", hiring_post),
    ("player_tent", player_tent),
    ("palisade_gate", palisade_gate),
)


# ================================================================== camp: props
# 32x32 frames.

def palisade_h() -> Canvas:
    """A run of stakes, left to right; tiles with itself across."""
    s = Canvas(32, 32)
    stakes(s, 0, 31, 6, 30, 11, w=4)
    for x in range(32):                       # the binding rail
        s.set(x, 18, "o")
        s.set(x, 19, "O" if x % 4 else "o")
    s.outline("k")
    c = Canvas(32, 32)
    c.shadow((-4, 27, 35, 33))
    c.over(s, 0, 0, outline=None)
    return c


def palisade_v() -> Canvas:
    """A run of stakes going up and down the screen: seen end on, each
    stake's cut point stands just in front of the one behind it."""
    s = Canvas(32, 32)
    stake = ("....TT....\n...TTlL...\n..lTTlLO..\n.lTTTlLOO.\nlLLLLLLLOO\nlLLLLLLOOO"
             "\nlLLLoLLLOO\nlLLLLLLOOO\nlLLLLLLLOO\nlLLLLoLOOO\nlLLLLLLLOO\nlLLLLLLOOO")
    for i, y in enumerate(range(-8, 32, 6)):
        s.over(part(stake), 11 + (i % 2), y, outline="k")
    for y in range(32):                         # the binding rope down the run
        if y % 6 in (4, 5):
            s.set(13 + (y // 6) % 2, y, "C")
    c = Canvas(32, 32)
    c.shadow((14, -2, 28, 33), 60)
    c.over(s, 0, 0, outline=None)
    return c


def palisade_corner() -> Canvas:
    """A heavy corner post, lashed, where runs meet."""
    s = Canvas(32, 32)
    stakes(s, 0, 31, 8, 30, 12, w=4)
    post = Canvas(12, 30)
    post.text(0, 0, "....TT......\n...TTlL.....\n..lTTlLO....\n.lTTTlLOO...\nlLLLLLLLOO..")
    for y in range(5, 30):
        for x in range(0, 10):
            post.set(x, y, "l" if x == 0 else "L" if x < 7 else "O")
        if y % 5 == 2:
            post.set(4, y, "o")
    for y in (11, 12, 21, 22):                # rope lashings
        for x in range(0, 10):
            post.set(x, y, "C" if (x + y) % 2 else "c")
    s.over(post, 11, 1)
    s.outline("k")
    c = Canvas(32, 32)
    c.shadow((-4, 27, 35, 33))
    c.over(s, 0, 0, outline=None)
    return c


def anvil() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((4, 24, 28, 31))
    c.over(part("..oOOLLLOOo..\n.oOLLlLLLOOo.\n.oOLLLLLLLOo.\n.oOLLlLLLLOo.\n..ooooooooo.."), 9, 22)
    c.over(part("iIIIIIIIIJJJJJ.\niIIIIIIIIIJJJJJ\n.iiIIIIIIIi....\n...iIIIIIi.....\n...iIIIIIi.....\n..iiIIIIIii...."
                "\n.iiiiiiiiiiii.."), 8, 15)
    c.text(9, 15, "JJJJJJJJJ")
    c.over(part("IIi\n.L.\n.L.\n.O."), 22, 10)
    return c


def barrel() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((7, 25, 26, 31))
    c.over(part("""
    ...oooooooo...
    ..oLLLLLLLLo..
    .oLlOOOOOOLLo.
    .oLOoooooOOLo.
    .oLlOOOOOOLLo.
    .iiiiiiiiiiii.
    oLlLLLLLLLLOOo
    oLlLLLLLLLLOOo
    oLlLLOLLLLLOOo
    iiiiiiiiiiiiii
    oLlLLLLLLLLOOo
    oLlLLLLLOLLOOo
    oLlLLLLLLLLOOo
    .iiiiiiiiiiii.
    .oLlLLLLLLLOo.
    ..oooooooooo..
    """), 9, 11)
    return c


def crates() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((2, 24, 30, 31))
    box = """
    lTTTTTTTTTl
    LllllllllLO
    LOLLLLLLOLO
    LLOLLLLOLLO
    LLLOLLOLLLO
    LLLLOOLLLLO
    LLLOLLOLLLO
    LLOLLLLOLLO
    LOLLLLLLOLO
    LllllllllLO
    OOOOOOOOOOO
    """
    c.over(part(box), 3, 17)
    c.over(part(box), 16, 18)
    c.over(part(box), 9, 6)
    c.text(12, 12, "kRk\n.k.")          # a trader's mark burnt into the lid
    return c


def sacks() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((2, 23, 30, 31))
    sack = """
    ...C.C...
    ...cDc...
    ..CDDDC..
    .CDDdDDC.
    CDDDdDDDc
    CDDDDDDCc
    CDDDDDCCc
    CDDDDDDCc
    .cCCCCCc.
    """
    c.over(part(sack), 3, 18)
    c.over(part(sack), 19, 19)
    c.over(part(sack.replace("D", "C").replace("d", "D")), 11, 13)
    c.text(13, 22, "R.R\n.R.")          # a red mark: grain for the alehouse
    c.text(8, 28, "D.d..")               # spilled grain
    return c


def lantern_post(frame: int) -> Canvas:
    c = Canvas(32, 32)
    c.shadow((8, 27, 24, 31))
    post = Canvas(20, 32)
    for y in range(4, 31):
        post.set(6, y, "l")
        post.set(7, y, "L")
        post.set(8, y, "O")
    post.text(6, 3, "LLLLLLLLLl\nOOOOOOOOOO")
    post.text(4, 28, "oLLLOo\noLLLLOo")
    s = Canvas(32, 32)
    s.over(post, 6, 0)
    # the lantern on its hook: on the second beat the flame gutters
    lan = part((".i.\niIi\nyzy\nybY\nybb\nyzy\n.y.", ".i.\niIi\nyzy\nyBb\nyBB\nyzy\n.y.")[frame])
    s.over(lan, 19, 6)
    s.text(20, 5, "i")
    c.over(s, 0, 0)
    glow(c, 20, 26, 9 - frame, 3, "b", strength=80 - frame * 20)
    return c


def bench() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((2, 24, 30, 31))
    c.over(part("""
    TTTTTTTTTTTTTTTTTTTTTTTT
    lLLLLLLLLLLLLLLLLLLLLLLl
    OOOOOOOOOOOOOOOOOOOOOOOO
    .OL................OL...
    .OL................OL...
    .OL................OL...
    .OL................OL...
    """), 4, 18)
    c.over(part(".J.\nJIJ\nIiI"), 8, 15)          # someone's cup
    return c


def well() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((1, 22, 31, 31))
    s = Canvas(32, 32)
    # stone ring
    ring = {(x, y) for y in range(14, 31) for x in range(2, 30)
            if ((x - 15.5) / 13.5) ** 2 + ((y - 22) / 7.5) ** 2 < 1}
    cobbles(s, ring, 8, cell=3.2, tones=("4", "5", "6", "7", "8"), mortar=("2", "3"))
    mouth = {(x, y) for (x, y) in ring if ((x - 15.5) / 9.5) ** 2 + ((y - 20) / 4) ** 2 < 1}
    for (x, y) in mouth:
        s.set(x, y, "N" if y > 17 else "1")
    for (x, y) in mouth:
        if (x, y - 1) not in mouth:
            s.set(x, y, "2")
    s.text(14, 20, "vV")                         # water far down
    # the frame and windlass
    for y in range(2, 23):
        for x in (3, 4, 27, 28):
            s.set(x, y, "L" if x in (3, 27) else "O")
    s.text(2, 1, "TTTTTTTTTTTTTTTTTTTTTTTTTTT\nOOOOOOOOOOOOOOOOOOOOOOOOOOO")
    s.text(5, 6, "LLLLLLLLLLLLLLLLLLLLLL\nOOOOOOOOOOOOOOOOOOOOOO")
    s.text(28, 5, "LO\nO.\nO.")                # crank
    for y in range(8, 15):
        s.set(16, y, "C")
    s.text(14, 14, "oLLo\noOOo\n.oo.")         # bucket
    s.outline("k")
    c.over(s, 0, 0, outline=None)
    return c


def hitching_post() -> Canvas:
    c = Canvas(32, 32)
    c.shadow((1, 24, 31, 31))
    s = Canvas(32, 32)
    for x0 in (3, 25):
        for y in range(12, 30):
            s.set(x0, y, "l")
            s.set(x0 + 1, y, "L")
            s.set(x0 + 2, y, "O")
        s.text(x0, 11, "TTT")
    s.text(1, 14, "LLLLLLLLLLLLLLLLLLLLLLLLLLLLLL\nOOOOOOOOOOOOOOOOOOOOOOOOOOOOOO")
    # a rope halter tied to the rail, and a trough
    s.text(14, 14, "D\nCD\n.C\n.D\nC.\nD.")
    s.over(part("oLLLLLLLLLLLo\noWvWWWWWvWWWo\noOOOOOOOOOOOo"), 9, 24)
    s.outline("k")
    c.over(s, 0, 0, outline=None)
    return c


PROPS = (
    ("palisade_h", palisade_h),
    ("palisade_v", palisade_v),
    ("palisade_corner", palisade_corner),
    ("anvil", anvil),
    ("barrel", barrel),
    ("crates", crates),
    ("sacks", sacks),
    ("lantern_post_a", lambda: lantern_post(0)),
    ("lantern_post_b", lambda: lantern_post(1)),
    ("bench", bench),
    ("well", well),
    ("hitching_post", hitching_post),
)


def sheet(frames: list[Canvas]) -> Image.Image:
    w, h = frames[0].w, frames[0].h
    out = Image.new("RGBA", (w * len(frames), h), (0, 0, 0, 0))
    for i, f in enumerate(frames):
        assert (f.w, f.h) == (w, h)
        out.alpha_composite(f.img, (i * w, 0))
    return out


FRAME_ORDER = {
    "surface/mound_entrance.png": [n for n, _ in MOUND_STATES],
    "surface/features.png": [n for n, _ in FEATURES],
    "camp/buildings.png": [n for n, _ in BUILDINGS],
    "camp/props.png": [n for n, _ in PROPS],
}


def build() -> dict[str, Image.Image]:
    return {
        "surface/mound_entrance.png": sheet([fn() for _, fn in MOUND_STATES]),
        "surface/features.png": sheet([fn() for _, fn in FEATURES]),
        "camp/buildings.png": sheet([fn() for _, fn in BUILDINGS]),
        "camp/props.png": sheet([fn() for _, fn in PROPS]),
    }
