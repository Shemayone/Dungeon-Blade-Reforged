"""Tomb furniture: urns, coffins, altars, statues, wall niches and the other
things a barrow robber searches, breaks or trips over.

Every sheet is a horizontal strip of 32x32 frames, one (plain, highlighted)
pair per state, in the order listed in SHEETS at the bottom. Sprites are
drawn on a character grid in the shared palette (plus a few greys taken
from the original wall, chest and sarcophagus art, see EXTRA) and turned into
images at the end. Floor objects get a soft drop shadow that the
highlighted frame keeps but does not outline.

    cd tools/art && ONLY=structures_tomb python3 build.py --extra
"""

from __future__ import annotations

from PIL import Image

from pixel import PALETTE, Sprite, inner_highlight, strip, HIGHLIGHT

W = H = 32

# Greys lifted from the original sprites so new pieces sit next to them.
EXTRA = {
    # wall tiles
    ":": (25, 25, 25, 255),     # mortar
    ";": (102, 102, 102, 255),  # face brick
    "'": (76, 76, 76, 255),     # crack / dark brick
    "^": (127, 127, 127, 255),  # wall cap
    "*": (153, 153, 153, 255),  # wall cap light
    "`": (13, 13, 13, 255),     # deep hole
    # spr_sarcophagus
    "(": (112, 112, 112, 255),
    ")": (125, 125, 125, 255),
    # stone figure greys (spr_statue range)
    "{": (74, 74, 76, 255),
    "}": (98, 98, 100, 255),
    "|": (122, 122, 124, 255),
    "<": (146, 146, 148, 255),
    ">": (196, 196, 198, 255),
    # cobweb
    "@": (214, 214, 206, 230),
    "$": (178, 178, 172, 150),
    # floor shadow
    ",": (0, 0, 0, 70),
    # faded fresco paints
    "%": (188, 150, 110, 255),  # plaster
    "&": (160, 122, 88, 255),   # plaster shade
    "+": (150, 70, 52, 255),    # faded red ochre
    "-": (112, 88, 70, 255),    # faded umber
    "/": (96, 112, 108, 255),   # faded blue-green
    "?": (205, 160, 70, 255),   # faded gold
}
SHADOWY = {",", "."}
KEYS = dict(PALETTE)
KEYS.update(EXTRA)


# ------------------------------------------------------------------ grid

class G:
    """A 32x32 character grid in palette keys."""

    def __init__(self, fill: str = "."):
        self.g = [[fill] * W for _ in range(H)]

    def copy(self) -> "G":
        n = G()
        n.g = [r[:] for r in self.g]
        return n

    def get(self, x: int, y: int) -> str:
        if 0 <= x < W and 0 <= y < H:
            return self.g[y][x]
        return "."

    def px(self, x: int, y: int, c: str) -> "G":
        if 0 <= x < W and 0 <= y < H:
            self.g[y][x] = c
        return self

    def pts(self, pts, c: str) -> "G":
        for x, y in pts:
            self.px(x, y, c)
        return self

    def rect(self, x0: int, y0: int, x1: int, y1: int, c: str) -> "G":
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                self.px(x, y, c)
        return self

    def hline(self, x0: int, x1: int, y: int, c: str) -> "G":
        return self.rect(x0, y, x1, y, c)

    def vline(self, x: int, y0: int, y1: int, c: str) -> "G":
        return self.rect(x, y0, x, y1, c)

    def line(self, x0: int, y0: int, x1: int, y1: int, c: str) -> "G":
        dx, dy = abs(x1 - x0), -abs(y1 - y0)
        sx, sy = (1 if x0 < x1 else -1), (1 if y0 < y1 else -1)
        err = dx + dy
        while True:
            self.px(x0, y0, c)
            if (x0, y0) == (x1, y1):
                return self
            e2 = 2 * err
            if e2 >= dy:
                err += dy
                x0 += sx
            if e2 <= dx:
                err += dx
                y0 += sy

    def part(self, text: str, x: int, y: int) -> "G":
        """Pastes text rows; `.` is see-through, `_` clears."""
        for j, row in enumerate(_rows(text)):
            for i, c in enumerate(row):
                if c == ".":
                    continue
                self.px(x + i, y + j, "." if c == "_" else c)
        return self

    def over(self, other: "G", dx: int = 0, dy: int = 0) -> "G":
        for y in range(H):
            for x in range(W):
                c = other.g[y][x]
                if c != ".":
                    self.px(x + dx, y + dy, c)
        return self

    def solid(self, x: int, y: int) -> bool:
        return self.get(x, y) not in SHADOWY

    def ink(self, c: str = "k", diag: bool = False) -> "G":
        """Outlines everything drawn so far."""
        add = []
        nb = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        if diag:
            nb += [(1, 1), (-1, 1), (1, -1), (-1, -1)]
        for y in range(H):
            for x in range(W):
                if self.solid(x, y):
                    continue
                if any(self.solid(x + dx, y + dy) for dx, dy in nb):
                    add.append((x, y))
        return self.pts(add, c)

    def shadow(self, dx: int = 1, dy: int = 1) -> "G":
        """Soft drop shadow to the lower right on the floor."""
        add = [(x + dx, y + dy) for y in range(H) for x in range(W)
               if self.solid(x, y) and self.get(x + dx, y + dy) == "."
               and 0 <= x + dx < W and 0 <= y + dy < H]
        return self.pts(add, ",")

    def floor_shadow(self, x0: int, x1: int, y: int, rows: int = 2) -> "G":
        """A flat contact shadow under an object, drawn behind it."""
        for j in range(rows):
            for x in range(x0 + j, x1 + 1 - j + 1):
                if self.get(x, y + j) == ".":
                    self.px(x, y + j, ",")
        return self

    def without_shadow(self) -> "G":
        n = self.copy()
        n.g = [["." if c == "," else c for c in r] for r in n.g]
        return n

    def image(self) -> Image.Image:
        img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
        px = img.load()
        for y in range(H):
            for x in range(W):
                c = self.g[y][x]
                if c == "#":
                    c = "3" if (x + y) % 2 else "2"
                elif c == "=":
                    c = "E" if (x + y) % 2 else "e"
                elif c == "~":
                    c = "n" if (x + y) % 2 else "m"
                px[x, y] = KEYS[c]
        return img


def _rows(text: str) -> list[str]:
    rows = [r.strip() for r in text.strip("\n").splitlines()]
    return [r for r in rows if r]


def text(t: str) -> G:
    return G().part(t, 0, 0)


def layered(*parts: tuple[G, int, int], ink: str = "k") -> G:
    """Composites parts back to front, each with its own outline."""
    out = G()
    for p, dx, dy in parts:
        q = p.copy().ink(ink)
        out.over(q, dx, dy)
    return out


def lathe(cx: int, y0: int, widths: list[float], light: str, base: str, dark: str,
          hi: str | None = None) -> G:
    """A turned shape (jar, urn, bowl): row by row half-widths around cx,
    lit from the upper left."""
    g = G()
    for j, hw in enumerate(widths):
        if hw <= 0:
            continue
        x0 = int(round(cx - hw))
        x1 = int(round(cx + hw)) - 1
        n = x1 - x0 + 1
        for x in range(x0, x1 + 1):
            t = (x - x0 + 0.5) / n
            if hi and 0.18 <= t < 0.3 and n >= 5:
                c = hi
            elif t < 0.38:
                c = light if t >= 0.12 or n < 4 else base
            elif t > 0.72:
                c = dark
            else:
                c = base
            g.px(x, y0 + j, c)
    return g


def brighten(img: Image.Image, f: float, box=None) -> Image.Image:
    out = img.copy()
    px = out.load()
    x0, y0, x1, y1 = box or (0, 0, W, H)
    for y in range(y0, y1):
        for x in range(x0, x1):
            r, g, b, a = px[x, y]
            if a:
                px[x, y] = (min(255, int(r * f)), min(255, int(g * f)),
                            min(255, int(b * f)), a)
    return out


def pairs(frames: list[G], inner: bool = True) -> list[Sprite]:
    """(plain, highlighted) per state, like pixel.states, but the floor
    shadow is left out of the highlight ring and put back under it."""
    out = []
    for f in frames:
        plain = Sprite(f.image())
        bare = Sprite(f.without_shadow().image())
        hl = inner_highlight(bare) if inner else bare.outlined(HIGHLIGHT)
        shadow_only = G()
        shadow_only.g = [["," if c == "," else "." for c in r] for r in f.g]
        img = shadow_only.image()
        img.alpha_composite(hl.image)
        out.append(plain)
        out.append(Sprite(img))
    return out


# ------------------------------------------------------------------ urn

def _urn_body() -> G:
    lid = [1, 1, 3, 5, 6]
    neck = [4, 4]
    shoulder = [5, 6, 7]
    body = [8, 8, 8, 8, 8, 8, 7, 7, 6, 5]
    foot = [4, 5, 5]
    y = 4
    g = lathe(16, y, lid, "s", "s", "T", hi="J")
    y += len(lid)
    g.over(lathe(16, y, [6], "T", "t", "w"))           # lid lip
    y += 1
    g.over(lathe(16, y, neck + shoulder + body, "s", "T", "t"))
    band = y + len(neck) + len(shoulder) + 1
    g.over(lathe(16, band, [8], "t", "t", "w"))
    g.over(lathe(16, band + 1, [8], "o", "O", "o"))
    for x in range(8, 24, 3):
        g.px(x, band + 1, "t")
    g.over(lathe(16, band + 2, [8], "t", "t", "w"))
    y += len(neck) + len(shoulder) + len(body)
    g.over(lathe(16, y, foot, "T", "t", "w"))
    return g


def urn() -> list[G]:
    intact = _urn_body().ink().shadow()

    cracked = _urn_body()
    for x, y in ((21, 9), (21, 10), (20, 9)):        # chipped lid
        cracked.px(x, y, ".")
    crack = [(12, 13), (12, 14), (13, 15), (13, 16), (12, 17), (12, 18), (13, 19),
             (14, 20), (14, 21), (13, 22), (13, 23), (14, 24), (15, 25),
             (13, 18), (11, 19), (10, 20), (19, 17), (19, 18), (20, 19), (20, 20), (19, 21)]
    cracked.pts(crack, "k")
    cracked.pts([(11, 14), (11, 16), (14, 19)], "t")
    cracked.ink()
    cracked.part("kk\nkTk\n.kk", 24, 27).part("kk\nks", 6, 28)
    cracked.shadow()

    # Smashed: the foot still stands, the rest lies around it.
    whole = _urn_body()
    tops = [23, 22, 23, 24, 25, 24, 25, 25, 24, 25, 24, 23, 24, 22, 23, 24]
    smashed = broken_base(whole, 8, tops)
    smashed.ink()
    lid = text("""
    ..kkkk..
    .ksJsTk.
    kssssTtk
    kTTTTttk
    .kkkkkk.
    """)
    shards = [("kkk\nksTk\n.kkk", 3, 22), ("kk.\nkTk\n.kk", 25, 20), ("kkkk\nktTsk\n.kkkk", 22, 28),
              ("kk\nkk", 27, 25), ("kkk\nkTk\nkk.", 5, 27), ("kk\nks", 19, 18), ("k\n", 12, 19)]
    smashed.over(lid, 1, 15)
    for t, x, y in shards:
        smashed.part(t, x, y)
    smashed.pts([(10, 28), (11, 29), (21, 29), (8, 30), (26, 30)], "e")   # spilled ash
    smashed.pts([(9, 29), (22, 30), (24, 26)], "i")                       # a finger bone or two
    smashed.shadow()
    return [intact, cracked, smashed]


# ------------------------------------------------------------- organ jars

def _jar(cx: int, y: int, body: str, lid: str, band: str, tall: int = 0) -> G:
    pal = {"clay": ("s", "T", "t"), "pale": ("F", "E", "e"), "stone": ("8", "7", "6"),
           "dark": ("T", "t", "w")}
    lb, lm, ld = pal[lid]
    bl, bm, bd = pal[body]
    g = lathe(cx, y, [1, 3, 3], lb, lm, ld)
    g.over(lathe(cx, y + 3, [3], ld, ld, ld))
    rows = [3, 4, 4, 4] + [4] * tall + [4, 3, 3, 3, 2]
    g.over(lathe(cx, y + 4, rows, bl, bm, bd))
    g.over(lathe(cx, y + 6, [4], band, band, band))
    g.px(cx - 3, y + 6, bl)
    return g


def broken_base(src: G, x0: int, tops: list[int], inside: str = "K", rim: str = "t") -> G:
    """The lower part of a vessel `src` that broke off at the given column
    heights: inside the jagged front edge, the dark inside and the broken
    back wall show."""
    g = G()
    n = len(tops)
    for i, top in enumerate(tops):
        x = x0 + i
        edge = i in (0, n - 1)
        back = top if edge else min(tops[j] for j in (i - 1, i, i + 1)) - 2
        for y in range(back, H):
            c = src.get(x, y)
            if c == ".":
                continue
            if y < top:
                c = rim if y == back else inside
            g.px(x, y, c)
    return g


def organ_jars() -> list[G]:
    back = _jar(16, 5, "pale", "stone", "b", tall=1)
    left = _jar(10, 12, "clay", "pale", "t")
    right = _jar(22, 13, "stone", "clay", "o")
    intact = layered((back, 0, 0), (left, 0, 0), (right, 0, 0)).shadow()

    stub = broken_base(right, 17, [24, 22, 23, 23, 22, 23, 24, 23, 22, 24], rim="6")
    spill = G().part("""
    ...99YY9..
    ..9YYYYY99
    .99YY9YY9.
    99Y99.....
    """, 18, 25)
    fallen_lid = text("""
    .kkkk.
    kssTtk
    kTTttk
    .kkkk.
    """)
    broken = layered((back, 0, 0), (spill, 0, 0), (left, 0, 0), (stub, 0, 0))
    broken.over(fallen_lid, 25, 9)
    for t, x, y in (("kkk\nk7k\n.kk", 27, 19), ("kk\nk8k\n.k", 16, 28), ("kkk\nk6k\nkk", 28, 27)):
        broken.part(t, x, y)
    broken.shadow()
    return [intact, broken]


# ---------------------------------------------------------------- brazier

BRAZIER = """
...kkkkkkkkkkkk...
..k344444444443k..
.k35555555555553k.
.k25555555555552k.
.k12555555555521k.
.k22222222222221k.
..k122222222221k..
...k1111111111k...
....kkkk11kkkk....
....k1k.kk.k1k....
....k1k.k1kk1k....
...k1k..k1k.k1k...
...k1k..k1k.k1k...
..k1k...kkk..k1k..
..k1k.........k1k.
.k11k.........k11k
.kkk...........kkk
"""

FLAME_A = """
......a.....
.....aa...a.
..a..aAa..a.
..aa.aAa.aa.
..aAaAHAaAa.
.aAAHHHAAAa.
.aAHHHHHHAa.
aAAHHHHHHAAa
"""

FLAME_B = """
.....a......
.a...aa.....
.a..aAa..a..
.aa.aAa.aa..
.aAaAHAaAa..
.aAAHHHHAAa.
aAHHHHHHHAa.
aAAHHHHHHAAa
"""


def brazier() -> list[G]:
    base = G().part(BRAZIER, 7, 13)
    unlit = base.copy()
    unlit.pts([(11, 15), (13, 16), (16, 15), (19, 16), (21, 15), (14, 17), (18, 17)], "K")
    unlit.pts([(12, 16), (17, 16), (20, 17), (15, 15)], "e")
    unlit.pts([(10, 16), (22, 16)], "6")
    unlit.shadow()
    out = [unlit]
    for flame in (FLAME_A, FLAME_B):
        g = base.copy()
        g.pts([(x, y) for y in (15, 16, 17) for x in range(9, 23)], "c")
        g.pts([(11, 16), (14, 15), (16, 17), (19, 16), (21, 15), (13, 17), (18, 15)], "a")
        g.pts([(12, 15), (17, 16), (20, 17)], "A")
        g.part(flame, 10, 8)
        g.shadow()
        out.append(g)
    return out


# ---------------------------------------------------------------- candles

CANDLES = [  # (x, top, width)
    (9, 19, 2), (12, 15, 3), (16, 18, 3), (20, 14, 2), (23, 20, 2),
]


def candles() -> list[G]:
    base = G()
    base.part("""
    ..eEEEEEEEEEEEEEEEe..
    .eEEFEEEEEEEEEFEEEEe.
    ..eeeeEEeeeeeEEeeee..
    """, 6, 24)
    for x, top, w in CANDLES:
        for y in range(top, 25):
            base.px(x, y, "F")
            base.px(x + w - 1, y, "e" if w == 2 else "E")
            if w == 3:
                base.px(x + 2, y, "e")
        base.px(x, top, "E")
    base.pts([(13, 20), (13, 21), (21, 18), (17, 21), (10, 22)], "E")   # drips
    base.ink("K")
    frames = []
    for state in ("unlit", "a", "b"):
        g = base.copy()
        for i, (x, top, w) in enumerate(CANDLES):
            wx = x + w // 2 - (1 if w == 2 else 0)
            g.px(wx, top - 1, "k")
            if state == "unlit":
                continue
            tall = (i + (state == "b")) % 2
            g.px(wx, top - 2, "H")
            g.px(wx, top - 3, "A")
            if tall:
                g.px(wx, top - 4, "a")
            else:
                g.px(wx + (1 if state == "a" else -1), top - 3, "a")
        g.shadow()
        frames.append(g)
    return frames


# ----------------------------------------------------------------- coffin

def _coffin_shape(open_: bool, lid_only: bool = False) -> G:
    """Coffin box, head to the left: the lid's top face over a 4-row side."""
    g = G()
    x0, n, cy = 4, 24, 17
    for i in range(n):
        x = x0 + i
        h = 2 + 2.6 * i / 6 if i < 6 else 4.6 - 2 * (i - 6) / (n - 7)
        top, bot = cy - int(round(h)), cy + int(round(h - 0.4))
        for y in range(top, bot + 1):
            edge = y in (top, bot) or i in (0, n - 1)
            if open_:
                c = "W" if edge else ("w" if y == top + 1 else "K")
            else:
                c = "n" if y == top else ("W" if edge else "L")
                if not edge and (y == top + 1 or i == 1):
                    c = "n"
            g.px(x, y, c)
        if lid_only:
            g.px(x, bot + 1, "w")
            continue
        for y in range(bot + 1, bot + 5):
            g.px(x, y, "w" if y == bot + 4 else "W")
        g.px(x, bot + 1, "w")
    if not open_:
        for x, y in ((6, 15), (6, 19), (25, 16), (25, 18), (10, 13), (10, 21)):
            g.px(x, y, "2")          # nail heads
        g.pts([(14, 15), (15, 15), (16, 15), (19, 19), (20, 19)], "W")   # grain
    return g


def coffin() -> list[G]:
    closed = _coffin_shape(False).ink().shadow()

    box = _coffin_shape(True)
    # remains: skull at the head end, ribs, a pelvis and long bones.
    box.part("""
    .JI.
    JIIi
    k0I0
    .Ii.
    """, 6, 15)
    for x in (11, 13, 15):
        box.vline(x, 15, 19, "I")
    box.hline(10, 16, 17, "i")
    box.part("III\n.i.", 18, 16)
    box.hline(21, 25, 16, "I")
    box.hline(21, 25, 18, "i")
    box = box.ink()
    lid = _coffin_shape(False, lid_only=True).ink()
    open_ = box.copy().over(lid, 3, 7)
    for x in range(W):                       # the lid's shadow inside the box
        for y in range(H):
            if lid.get(x - 3, y - 7) == "k" and lid.get(x - 3, y - 6) != "." and \
                    lid.get(x - 3, y - 8) == "." and box.get(x, y - 1) in "KwI":
                open_.px(x, y - 1, "0")
    open_.shadow()
    return [closed, open_]


# ------------------------------------------------------------ sarcophagus

def _sarc() -> G:
    """The original spr_sarcophagus, closed, as grid keys."""
    from pathlib import Path
    img = Image.open(Path(__file__).resolve().parents[2] / "godot" / "art" /
                     "spr_sarcophagus.png").convert("RGBA")
    rev = {EXTRA["("]: "(", EXTRA[")"]: ")"}
    g = G()
    for y in range(H):
        for x in range(W):
            p = img.getpixel((x, y))
            if p[3]:
                g.px(x, y, rev.get(p, "("))
    return g


def sarcophagus_open() -> list[G]:
    g = _sarc()
    g.rect(6, 17, 25, 20, "5")           # the open box
    g.hline(6, 25, 17, "6")             # inner back wall
    g.vline(5, 17, 20, "(")
    g.vline(26, 17, 20, "(")
    g.part("""
    .JJI.
    JJIIi
    J0I0i
    .IIi.
    """, 7, 16)
    g.part("""
    ==========
    ==E=======
    ==========
    """, 11, 18)
    g.pts([(12, 17), (13, 17), (15, 17), (16, 17), (18, 17)], "e")
    # the lid, pushed half off to the right
    lid = G()
    lid.rect(16, 14, 31, 18, ")")
    lid.hline(16, 31, 14, "(")
    lid.vline(16, 14, 18, "(")
    lid.pts([(16, 14), (16, 18)], ".")
    lid.hline(17, 31, 19, "(")
    lid.hline(17, 31, 20, "6")
    lid.hline(20, 29, 16, "(")
    lid.vline(23, 15, 18, "(")
    g.over(lid)
    g.vline(15, 17, 20, "0")              # its shadow
    g.vline(14, 18, 20, "0")
    return [g]


def bridal() -> list[G]:
    """Two stone beds cut from one block, his on the left and hers on the
    right, standing on neighbouring squares. A carved hand on each lid
    reaches over the join. His: shut, and with the lid pushed off. Hers:
    shut, open and empty, and broken. Last, the plank coffin she was
    really buried in, opened and emptied."""

    def block(left: bool) -> G:
        g = G()
        a, b = (3, 31) if left else (0, 28)
        g.rect(a, 9, b, 26, "k")
        x0, x1 = (4, 31) if left else (0, 27)
        g.rect(x0, 10, x1, 19, "|")          # the lids, seen from above
        g.hline(x0, x1, 10, "<")
        g.rect(x0, 20, x1, 25, "{")          # the front of the block
        g.hline(x0, x1, 20, "k")
        g.hline(x0, x1, 21, "}")
        for x in range(x0 + 2, x1 - 1, 5):   # a border of rings
            g.part("}}}\n}k}\n}}}", x, 22)
        return g

    def lid(g: G, left: bool) -> G:
        x0, x1 = (6, 29) if left else (2, 25)
        g.rect(x0, 11, x1, 18, "}")
        g.rect(x0 + 1, 12, x1 - 1, 17, "<")
        g.hline(x0 + 1, x1 - 1, 17, "|")
        # A figure at rest, carved shallow: the head, the folds, the feet.
        head = x0 + 2
        g.part(".>>.\n>>>>\n>}>|\n.||.", head, 13)
        if not left:                          # her hair
            g.part("}}}\n>..\n", head, 12)
        for x in range(head + 6, x1 - 2, 3):
            g.line(x, 13, x + 1, 16, "}")
        g.hline(head + 5, x1 - 3, 12, ">")
        return g

    def hand(g: G, left: bool) -> G:
        if left:
            g.part("..>>>>>\n>>>>|>>\n.||>>>|", 25, 14)
        else:
            g.part(">>>>..\n>|>>>>\n>>>||.", 0, 13)
        return g

    def hollow(g: G, left: bool, bones: bool) -> G:
        x0, x1 = (6, 29) if left else (2, 25)
        g.rect(x0, 11, x1, 18, "k")
        g.rect(x0 + 1, 12, x1 - 1, 18, "`")
        g.hline(x0 + 1, x1 - 1, 12, "{")
        g.hline(x0 + 1, x1 - 1, 18, "{")
        if not bones:                         # a folded cloth, never used
            g.part(".EEEE\nEEeEe\neeeee", x0 + 3, 14)
            g.pts([(x0 + 13, 16), (x0 + 16, 14), (x0 + 19, 16)], "}")
        return g

    his = hand(lid(block(True), True), True).shadow()
    his_open = hollow(block(True), True, True)
    slab = G()                                # his lid, on the floor in front
    slab.rect(6, 22, 27, 29, "k")
    slab.rect(7, 23, 26, 28, "|")
    slab.hline(7, 26, 23, "<")
    slab.part(".>>.\n>>>>\n>}>|", 9, 24)
    for x in range(15, 25, 3):
        slab.line(x, 25, x + 1, 27, "}")
    his_open = his_open.over(slab).shadow()

    hers = hand(lid(block(False), False), False).shadow()
    hers_open = hollow(block(False), False, False)
    slab = G()
    slab.rect(4, 22, 25, 29, "k")
    slab.rect(5, 23, 24, 28, "|")
    slab.hline(5, 24, 23, "<")
    slab.part(".>>.\n>>>>\n>}>|", 7, 24)
    for x in range(13, 23, 3):
        slab.line(x, 25, x + 1, 27, "}")
    hers_open = hers_open.over(slab).shadow()

    broken = hollow(block(False), False, False)
    for x, y, w, h in ((5, 10, 9, 5), (15, 15, 9, 5), (3, 21, 8, 6), (12, 23, 10, 6), (22, 21, 6, 5)):
        broken.rect(x, y, x + w - 1, y + h - 1, "k")
        broken.rect(x + 1, y + 1, x + w - 2, y + h - 2, "|")
        broken.hline(x + 1, x + w - 2, y + 1, "<")
        broken.px(x + w - 2, y + h - 2, "}")
    broken.line(19, 9, 16, 26, "k")
    broken.line(18, 9, 15, 26, "`")
    broken.pts([(1, 28), (2, 28), (10, 28), (27, 28), (25, 27)], "|")
    broken.pts([(8, 12), (9, 13), (16, 25), (17, 26)], "k")
    broken.shadow()

    box = _coffin_shape(True)
    box.part(".Ee\nEeE", 7, 17)               # a thread of her cloak
    box = box.ink()
    planks = box.over(_coffin_shape(False, lid_only=True).ink(), 3, 7).shadow()
    return [his, his_open, hers, hers_open, broken, planks]


def sarcophagus_lid_trap() -> list[G]:
    closed = _sarc()        # no tell: exactly the plain sarcophagus
    g = _sarc()
    lid = G()
    for y in range(16, 21):
        for x in range(W):
            if g.get(x, y) != ".":
                lid.px(x, y - 2, g.get(x, y))
                g.px(x, y, ".")
    g.rect(4, 19, 27, 20, "`")           # the dark gap under the raised lid
    g.rect(4, 18, 27, 18, "(")
    g.vline(4, 18, 20, "(")
    g.vline(27, 18, 20, "(")
    g.over(lid)
    g.hline(5, 26, 19, "`")
    # spring arm and the needle rack showing in the gap
    g.pts([(6, 19), (7, 20), (8, 19), (9, 20)], "2")
    g.pts([(10, 20), (11, 20)], "1")
    for x in range(12, 26, 3):
        g.px(x, 20, "4")
        g.px(x, 21, "3")
    g.px(25, 19, "1")
    # a spent dart on the floor in front
    g.part("Rk3334", 14, 29)
    g.part("R", 14, 28)
    return [closed, g]


# ------------------------------------------------------------ stash chest

def _stash_body(g: G) -> G:
    g.rect(4, 18, 27, 27, "W")
    for y in (20, 23, 26):
        g.hline(5, 26, y, "w")
    g.rect(4, 18, 5, 27, "1")
    g.rect(26, 18, 27, 27, "1")
    g.hline(4, 27, 27, "1")
    g.vline(5, 18, 26, "2")
    g.vline(26, 18, 26, "2")
    for x in (9, 21):
        g.rect(x, 18, x + 1, 26, "2")
        g.vline(x + 1, 18, 26, "1")
        g.pts([(x, 20), (x, 24)], "3")
    g.hline(4, 27, 18, "1")
    return g


def stash_chest() -> list[G]:
    closed = G()
    closed.rect(4, 10, 27, 17, "L")
    closed.hline(4, 27, 10, "1")
    closed.hline(5, 26, 11, "2")
    for y in (13, 15):
        closed.hline(5, 26, y, "W")
    closed.rect(4, 10, 5, 17, "1")
    closed.rect(26, 10, 27, 17, "1")
    closed.vline(5, 11, 17, "2")
    closed.vline(26, 11, 17, "2")
    for x in (9, 21):
        closed.rect(x, 10, x + 1, 17, "2")
        closed.vline(x + 1, 11, 17, "1")
        closed.px(x, 12, "3")
        closed.px(x, 15, "3")
    _stash_body(closed)
    closed.part("""
    oOOo
    OGGO
    OkkO
    OGkO
    oOOo
    """, 14, 16)
    closed.ink().shadow()

    open_ = G()
    open_.rect(4, 5, 27, 11, "w")          # inside of the raised lid
    open_.hline(4, 27, 5, "1")
    open_.rect(4, 5, 5, 11, "1")
    open_.rect(26, 5, 27, 11, "1")
    for x in (9, 21):
        open_.rect(x, 5, x + 1, 11, "1")
    open_.hline(6, 25, 8, "K")
    open_.rect(4, 12, 27, 17, "0")         # the inside of the box
    open_.hline(6, 25, 12, "w")
    open_.rect(4, 12, 5, 17, "1")
    open_.rect(26, 12, 27, 17, "1")
    open_.vline(6, 12, 17, "w")
    open_.vline(25, 12, 17, "K")
    open_.part("""
    ..eeEe......
    .=========..
    ==========E.
    """, 8, 15)
    _stash_body(open_)
    open_.part("""
    oOOo
    OkkO
    oOOo
    """, 14, 18)
    open_.ink().shadow()
    return [closed, open_]


# ------------------------------------------------------------- wall tiles

def _wall() -> G:
    """The original front wall tile (cap over a brick face), moss removed."""
    from pathlib import Path
    img = Image.open(Path(__file__).resolve().parents[2] / "godot" / "art" /
                     "spr_wall_tileset.png").convert("RGBA").crop((4 * 32, 0, 5 * 32, 32))
    rev = {(127, 127, 127): "^", (153, 153, 153): "*", (25, 25, 25): ":", (0, 0, 0): "N",
           (102, 102, 102): ";", (76, 76, 76): "'"}
    g = G()
    for y in range(H):
        for x in range(W):
            r, gg, b, a = img.getpixel((x, y))
            g.px(x, y, rev.get((r, gg, b), ";"))
    return g


SKULL = """
.JJJ.
JJJJI
J`J`I
.IiI.
"""
SKULL_SIDE = """
.IJJ.
IJJJ`
iIJ`J
.iiI.
"""
BONE = "JIIIJ"


def _niche(g: G, x: int, y: int, w: int = 8, h: int = 7) -> None:
    g.rect(x - 1, y - 1, x + w, y + h + 1, ":")
    g.rect(x, y, x + w - 1, y + h - 1, "`")
    g.pts([(x, y), (x + w - 1, y)], ":")
    g.hline(x - 1, x + w, y + h, "^")       # sill
    g.hline(x - 1, x + w, y + h + 1, "'")
    g.hline(x + 1, x + w - 2, y + 1, "N")


NICHES = [(2, 10), (12, 10), (22, 10), (2, 20), (12, 20), (22, 20)]


def niche_wall() -> list[G]:
    base = _wall()
    base.rect(0, 8, 31, 31, ";")
    for y in (11, 15, 19, 23, 27, 31):      # keep the brick courses between niches
        base.hline(0, 31, y, ":")
    for y0 in (8, 12, 16, 20, 24, 28):
        off = 4 if (y0 // 4) % 2 else 0
        for x in range(off, 32, 8):
            base.vline(x, y0, y0 + 2, ":")
    for x, y in NICHES:
        _niche(base, x, y)
    intact = base.copy()
    fill = [  # what lies in each niche: (part, dx, dy)
        [(BONE, 0, 5), (BONE, 3, 6), (SKULL, 1, 1)],
        [(BONE, 1, 6), (SKULL, 0, 2), ("J\nI\nJ", 6, 3)],
        [(BONE, 2, 6), (BONE, 0, 5), (SKULL, 3, 1)],
        [(SKULL, 2, 1), (BONE, 0, 6), (BONE, 3, 5)],
        [(BONE, 0, 6), (BONE, 3, 5), (SKULL, 1, 1)],
        [(SKULL, 3, 2), (BONE, 0, 6), ("J\nI\nJ", 0, 3)],
    ]
    for (nx, ny), parts in zip(NICHES, fill):
        for t, dx, dy in parts:
            intact.part(t, nx + dx, ny + dy)

    searched = base.copy()
    left = [
        [("e.e", 2, 6), (BONE, 3, 5)],
        [("ee.e", 1, 6)],
        [(SKULL_SIDE, 3, 3), ("JII", 0, 6)],
        [("e.ee", 3, 6)],
        [(BONE, 4, 5), (SKULL_SIDE, 0, 3)],
        [("e..e", 2, 6)],
    ]
    for (nx, ny), parts in zip(NICHES, left):
        for t, dx, dy in parts:
            searched.part(t, nx + dx, ny + dy)
    # bones pulled over the sills and dropped along the foot of the wall
    searched.part("J\nI\nI\nJ", 9, 15)
    searched.part("JI\n.IJ", 28, 27)
    searched.part(".iJJi\nIJJJ`\n.ii..", 14, 28)
    searched.part("JIIJ", 3, 29)
    return [intact, searched]


PROCESSION = [  # x, body key, burden
    (4, "+", "jar"), (10, "-", "box"), (16, "/", "jar"), (22, "+", "staff"),
]


def _figure(g: G, x: int, y: int, body: str, burden: str) -> None:
    g.part(f"""
    .-.
    .{body}.
    {body}{body}{body}
    {body}{body}{body}
    .{body}.
    .{body}.
    {body}.{body}
    {body}..
    """, x, y)
    if burden == "jar":
        g.part("??\n&?\n.-", x + 3, y - 1)
        g.px(x + 3, y + 2, body)
    elif burden == "box":
        g.part("???\n?-?", x + 2, y + 1)
    elif burden == "staff":
        g.vline(x + 3, y - 2, y + 7, "-")
        g.px(x + 3, y - 3, "?")


def fresco() -> list[G]:
    g = _wall()
    g.rect(1, 8, 30, 31, ":")
    g.rect(2, 9, 29, 30, "%")
    g.hline(2, 29, 9, "&")
    g.hline(2, 29, 30, "&")
    for x in range(2, 30, 4):               # border band
        g.part("+.\n.+", x, 11)
    g.hline(2, 29, 13, "&")
    g.hline(3, 28, 27, "-")                # ground line
    for x, body, burden in PROCESSION:
        _figure(g, x, 19, body, burden)
    g.part("?\n?", 28, 20)                  # what they walk toward
    g.part("???\n?-?\n???", 26, 22)
    for x, y in ((3, 16), (4, 16), (3, 17), (27, 28), (28, 28), (26, 29), (13, 15), (14, 15)):
        g.px(x, y, ";")                       # flaked plaster
    for x, y in ((8, 14), (19, 28), (24, 16), (6, 29)):
        g.px(x, y, "&")
    lit = g.copy()
    return [g, lit]


GLYPHS = [
    ("#..", "##.", "#.#", "#.."), (".#.", "#.#", ".#.", ".#."), ("#.#", ".#.", ".#.", "#.#"),
    ("###", "#..", "##.", "#.."), ("#..", "#..", "#.#", "###"), (".##", "#..", ".#.", "..#"),
    ("#.#", "##.", "#..", "#.."), ("..#", ".#.", "#.#", "..#"), ("###", ".#.", "#.#", ".#."),
    ("#..", ".#.", "..#", "###"),
]
TEXT = [[0, 4, 7, 2, 5], [8, 1, 3, 9, 6], [2, 6, 0, 1, 4]]


def inscription() -> list[G]:
    frames = []
    for chalk in (False, True):
        g = _wall()
        g.rect(2, 8, 29, 31, ":")
        g.rect(3, 9, 28, 30, "7")
        g.hline(3, 28, 9, "8")
        g.vline(3, 9, 30, "8")
        g.hline(3, 28, 30, "6")
        g.vline(28, 9, 30, "6")
        for row, line in enumerate(TEXT):
            y = 11 + row * 6
            for col, gi in enumerate(line):
                x = 5 + col * 5
                for j, r in enumerate(GLYPHS[gi]):
                    for i, c in enumerate(r):
                        if c == "#":
                            g.px(x + i, y + j, "F" if chalk else "5")
                            if not chalk and g.get(x + i + 1, y + j + 1) == "7":
                                g.px(x + i + 1, y + j + 1, "6")
            g.hline(5, 26, y + 5, "6")
        g.pts([(25, 27), (26, 28), (6, 28)], "6")     # chips
        frames.append(g)
    return frames


def lever() -> list[G]:
    plate = G()
    plate.rect(12, 9, 19, 20, "2")
    plate.hline(12, 19, 9, "3")
    plate.vline(12, 9, 20, "3")
    plate.hline(12, 19, 20, "1")
    plate.vline(19, 9, 20, "1")
    plate.pts([(13, 10), (18, 10), (13, 19), (18, 19)], "4")
    plate.vline(15, 11, 18, "`")
    plate.vline(16, 11, 18, "`")
    frames = []
    for up in (True, False):
        g = plate.copy()
        if up:
            g.rect(15, 4, 16, 14, "3")
            g.vline(16, 4, 14, "2")
            g.part("LLL\nLWW\nWWw", 14, 1)
        else:
            g.rect(15, 14, 16, 25, "3")
            g.vline(16, 14, 25, "2")
            g.part("LLL\nLWW\nWWw", 14, 25)
        g.part("12\n21", 15, 14)          # pivot
        g.ink()
        frames.append(g)
    return frames


# ------------------------------------------------------------ the dead

SKULL_UP = """
.JJJ.
JJJ`I
JJJJi
JJJ`I
.IIi.
"""


def _skeleton(g: G, cy: int = 16, ribs: bool = True) -> None:
    g.part(SKULL_UP, 3, cy - 2)
    g.hline(8, 9, cy, "i")                         # neck
    if ribs:
        for x in (10, 12, 14):
            g.vline(x, cy - 3, cy + 3, "I")
            g.pts([(x + 1, cy - 3), (x + 1, cy + 3)], "i")
    g.hline(9, 18, cy, "J")                        # spine
    g.part("III\nIiI\nI.I\nIiI\nIII", 18, cy - 2)   # pelvis
    for side in (-1, 1):
        y = cy + side * 4
        g.hline(9, 14, y, "I")                    # upper arm, forearm
        g.hline(15, 18, y + side, "I")
        g.pts([(19, y + side), (20, y + side * 2), (19, y + side * 2)], "i")   # hand
        ly = cy + side * 2
        g.hline(21, 25, ly, "J")                  # femur, shin
        g.px(25, ly - side, "I")
        g.hline(26, 28, ly + side, "I")
        g.pts([(29, ly + side), (29, ly)], "i")


def remains() -> list[G]:
    plain = G()
    _skeleton(plain)
    plain.part("""
    ..-~-~-~--.
    .-~~~~~~~~~-
    -~K~~e~~~~e~
    -~~~~e~~~~~-
    .~K~~~~e~~-.
    -~~~~~~~~~e~
    .-~~~~~~~-~.
    ..-.-~~-..-
    """, 9, 12)
    plain.part("-~-\n~-.", 22, 13)                 # a scrap over the leg
    plain.ink("5")
    plain.shadow()

    looted = G()
    looted.part("""
    ...-~-~--.
    .-~~~~~~~~-
    -~e~~K~~~-.
    """, 9, 7)                                   # the rag thrown back
    looted.part("""
    .-~-~~-.
    -~~~e~~-
    .-.-~-..
    """, 11, 23)
    _skeleton(looted)
    looted.pts([(16, 13), (16, 19)], "I")
    looted.ink("5")
    looted.shadow()
    return [plain, looted]


def dead_looter() -> list[G]:
    g = G()
    g.part("""
    ....rrrrr.......
    ..rrYYYYrrr.....
    .rYYYYYYYYrrr...
    rrYYYYYYYYYYrr..
    .rrYYYYYYYYrr...
    ...rrrrYYrr.....
    .......rr.......
    """, 6, 16)                                  # blood under the body
    body = G()
    body.part("""
    ..www.
    .wKwww
    wwKKww
    wwddwd
    .dDddd
    ..dd..
    """, 2, 12)                                  # head, face turned down-left
    body.part("""
    QQQQQQqq
    QhQQQQQq
    QQQQQQQq
    QQQQQqqq
    QQQQQqqq
    qQQQQQqq
    .qqqqqq.
    """, 8, 12)                                  # tunic
    body.part("""
    llllll.
    mmmmmmlk
    mmmmmmlkk
    """, 16, 12)                                 # one leg
    body.part("""
    mmmmmmm.
    mmmmmmlkk
    llllllkkk
    """, 16, 16)                                 # the other, bent
    body.hline(8, 15, 15, "l")                   # belt
    body.px(11, 15, "O")
    body.part("""
    ......dd
    .....QQQ
    ...QQQq.
    .dQQq...
    dd......
    """, 3, 6)                                   # arm thrown up and out
    body.part("QQqq\nqqqqd\n....dd", 10, 19)      # the other arm
    g.over(body.ink())
    pack = G().part("""
    .eeeeee.
    eEEEEEEe
    .eeeeee.
    WLLLLLLW
    WLmmmmLW
    WLLOLLLW
    WLLLLLWW
    WWWWWWWw
    .wwwwww.
    """, 21, 21)
    g.over(pack.ink())
    g.shadow()
    return [g]


FEMUR = """
.J......J.
JJIIIIIIJJ
JJiiiiiiJJ
.i......i.
"""
SKULL_FRONT = """
.JJJJJ.
JJJJJJI
J``J``I
JJJiJJI
.JIIIi.
..iii..
"""
SKULL_LYING = """
..JJJJ.
.JJJJJI
JJ`JJJI
iJJJJI.
.k`ii..
"""
RIBS = """
.IIIII.
I.....I
.IIIII.
I.....I
.IIIII.
"""
JAW = """
I...I
Ii.iI
.iii.
"""


def _long_bone(g: G, x0: int, y0: int, x1: int, y1: int) -> None:
    g.line(x0, y0, x1, y1, "I")
    g.line(x0 + 1, y0, x1 + 1, y1, "i")
    for x, y in ((x0, y0), (x1, y1)):
        g.part("JJ\nJJ", x - 1 if x == x0 else x, y - 1 if y == y0 else y)


def bones() -> list[G]:
    a = G()
    _long_bone(a, 9, 22, 20, 13)
    a.part(FEMUR, 11, 20)
    a.part(SKULL_FRONT, 7, 12)
    a.part("JIJ", 21, 22)
    b = G()
    b.part(RIBS, 9, 13)
    b.part(FEMUR, 14, 20)
    b.part(JAW, 19, 13)
    b.part("JIIJ", 7, 22)
    b.part("I\nJ", 23, 18)
    c = G()
    _long_bone(c, 8, 13, 14, 19)
    c.part(SKULL_LYING, 14, 14)
    c.part(FEMUR, 8, 21)
    c.part("JIIJ", 21, 20)
    c.part("ii", 20, 12)
    out = []
    for g in (a, b, c):
        g.ink("5")
        g.shadow()
        out.append(g)
    return out


# -------------------------------------------------------------------- web

def web() -> list[G]:
    hub = (15, 14)
    anchors = [(0, 0), (10, 0), (21, 0), (31, 0), (31, 9), (31, 22), (31, 31),
               (20, 31), (9, 31), (0, 31), (0, 20), (0, 8)]
    intact = G()
    for i, a in enumerate(anchors):
        intact.line(hub[0], hub[1], a[0], a[1], "@" if i % 2 == 0 else "$")
    rings = [3, 6, 10, 14]
    for k, r in enumerate(rings):
        pts = []
        for ax, ay in anchors:
            dx, dy = ax - hub[0], ay - hub[1]
            d = max(abs(dx), abs(dy)) or 1
            pts.append((hub[0] + round(dx * r / d), hub[1] + round(dy * r / d)))
        for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
            intact.line(x0, y0, x1, y1, "$" if k % 2 else "@")
    for x, y in ((1, 1), (2, 1), (1, 2), (30, 1), (29, 1), (30, 2), (1, 30), (2, 30), (1, 29),
                 (30, 30), (29, 30), (30, 29), (3, 1), (1, 3)):
        intact.px(x, y, "@")                       # thick sheets in the corners
    intact.rect(14, 13, 16, 15, "@")
    intact.part("..k\n.k.\nkkk\n.k.", 19, 19)        # a wrapped husk
    intact.part("e\ne", 20, 21)

    burnt = G()
    for i, (ax, ay) in enumerate(anchors):
        n = 4 + (i * 5) % 6
        x1 = ax + round((hub[0] - ax) * n / 16)
        y1 = ay + round((hub[1] - ay) * n / 16)
        burnt.line(ax, ay, x1, y1, "k" if i % 2 else "K")
        burnt.px(x1, y1 + 1, "K")                # a curled, melted end
        if i % 3 == 0:
            burnt.px(x1, y1, "a")
    for k, r in enumerate((12, 14)):          # scraps of the outer rings
        pts = []
        for ax, ay in anchors:
            dx, dy = ax - hub[0], ay - hub[1]
            d = max(abs(dx), abs(dy)) or 1
            pts.append((hub[0] + round(dx * r / d), hub[1] + round(dy * r / d)))
        for j, ((x0, y0), (x1, y1)) in enumerate(zip(pts, pts[1:] + pts[:1])):
            if (j + k) % 3 == 0:
                burnt.line(x0, y0, (x0 + x1) // 2, (y0 + y1) // 2, "K")
    for x, y in ((1, 1), (2, 1), (1, 2), (30, 1), (29, 1), (30, 2), (1, 30), (2, 30), (1, 29),
                 (30, 30), (29, 30), (30, 29)):
        burnt.px(x, y, "k")
    burnt.part("""
    .5e5..
    5e555e
    .555e.
    """, 12, 22)                               # ash heap where the husk fell
    burnt.pts([(9, 25), (19, 24), (20, 27), (8, 20)], "5")
    burnt.pts([(13, 23), (16, 23)], "a")
    return [intact, burnt]


# --------------------------------------------------------------- statues

def _pedestal(g: G) -> None:
    g.rect(8, 27, 23, 28, "|")
    g.hline(8, 23, 27, "<")
    g.rect(8, 29, 23, 30, "}")
    g.hline(8, 23, 30, "{")
    g.vline(8, 27, 30, "<")
    g.vline(23, 27, 30, "{")


def _flip(g: G) -> G:
    n = G()
    n.g = [list(reversed(r)) for r in g.g]
    return n


def statue(facing: str = "down", necklace: bool = False) -> G:
    """A hooded stone figure holding a bowl, on a low pedestal."""
    if facing == "left":
        return _flip(statue("right"))
    g = G()
    _pedestal(g)
    side = facing == "right"
    robe = [4, 5, 5, 5, 5, 5, 5, 5, 5.5, 5.5, 5.5, 6, 6, 6, 6, 6, 6, 6] if side else \
           [5, 6, 6, 6, 6, 6, 6, 6, 6.5, 6.5, 6.5, 7, 7, 7, 7, 7, 7, 7]
    g.over(lathe(16, 9, robe, "<", "|", "}", hi=">"))
    g.hline(10, 22, 26, "}")
    hood = [2, 3, 4, 4, 4, 4, 4, 3, 3]
    g.over(lathe(16, 0, hood, "<", "|", "}", hi=">"))
    if facing == "down":
        g.hline(14, 17, 3, "5")
        g.vline(13, 4, 7, "5")
        g.vline(18, 4, 7, "5")
        g.part("|<<|\n5<<5\n|<||\n|{{|", 14, 4)
        g.hline(14, 17, 8, "{")
        for x in (13, 19):                     # folds down the robe
            g.vline(x, 18, 25, "}")
        g.vline(16, 20, 25, "{")
        # arms come round to the bowl held at the chest
        g.part("<\n<|\n<|\n.<|", 10, 10)
        g.part("}\n}}\n}}\n}}.", 21, 10)
        g.part("""
        .>>>>>>.
        >}5555}<
        |<<|||}{
        .}}}}}{.
        """, 12, 13)
        if necklace:
            g.pts([(12, 9), (19, 9), (13, 10), (18, 10)], "O")
            g.hline(14, 17, 11, "O")
            g.pts([(15, 11), (16, 11)], "G")
            g.pts([(15, 12), (16, 12)], "G")
            g.px(16, 12, "O")
    elif side:
        g.part(".<<\n5|\n5<<\n5||\n{}", 18, 2)
        g.pts([(19, 4), (20, 6)], "5")
        g.px(19, 8, "}")
        g.vline(14, 17, 25, "}")
        g.vline(18, 19, 25, "}")
        g.part("""
        ||....
        ||}...
        <||}..
        .|||}}
        """, 14, 10)
        g.part("""
        .>>>>>.
        ><}555<
        .<<||}.
        ..}}}..
        """, 18, 12)
        g.px(19, 15, "|")
    else:  # up: the back of the hood and cloak
        g.vline(16, 1, 8, "}")
        g.pts([(15, 7), (17, 7), (16, 8)], "{")
        g.vline(16, 10, 25, "}")
        for x in (12, 20):
            g.vline(x, 16, 25, "}")
        g.part("<\n<\n<|", 10, 11)
        g.part("}\n}\n}}", 21, 11)
    g.ink("5")
    return g


def statue_necklace() -> list[G]:
    return [statue("down", necklace=True), statue("down")]


def statue_turned() -> list[G]:
    return [statue(f) for f in ("down", "right", "up", "left")]


# --------------------------------------------------- altar, table, plinth

def _altar() -> G:
    g = G()
    g.rect(5, 13, 26, 17, "7")              # top slab
    g.hline(5, 26, 13, "8")
    g.vline(5, 13, 17, "8")
    g.hline(5, 26, 17, "6")
    g.rect(4, 18, 27, 19, "8")              # slab lip
    g.hline(4, 27, 19, "6")
    g.rect(6, 20, 25, 28, "7")              # carved front
    g.vline(6, 20, 28, "8")
    g.vline(25, 20, 28, "6")
    g.rect(5, 28, 26, 29, "6")
    g.hline(5, 26, 28, "7")
    g.rect(8, 21, 23, 27, "6")             # sunken panel
    g.rect(9, 22, 23, 27, "7")
    g.part("""
    .6.....6.....6.
    .5....565....5.
    .5...57875...5.
    .5..5787875..5.
    .5...57875...5.
    .5....565....5.
    """, 8, 21)                              # a carved lozenge between two flutes
    return g


def altar() -> list[G]:
    bare = _altar().ink("5").shadow()
    gifts = _altar()
    gifts.part("""
    .oOGo.
    .oGGo.
    ..oo..
    ..Oo..
    .oOOo.
    """, 13, 9)                              # a gold cup
    for x, top in ((7, 9), (10, 11), (22, 10)):
        gifts.vline(x, top, 15, "F")
        gifts.vline(x + 1, top, 15, "E")
        gifts.px(x, top - 1, "k")
        gifts.px(x, top - 2, "H")
        gifts.px(x, top - 3, "A")
        gifts.hline(x - 1, x + 2, 16, "E")   # wax run onto the slab
    gifts.part("""
    .tTTt.
    tRRRRt
    .tttt.
    """, 17, 13)                             # a bowl of something dark red
    gifts.pts([(25, 15), (24, 16)], "G")      # a dropped coin or two
    gifts.ink("5").shadow()
    return [bare, gifts]


def _table() -> G:
    g = G()
    g.rect(9, 18, 10, 23, "w")               # back legs
    g.rect(21, 18, 22, 23, "w")
    g.rect(4, 15, 27, 19, "L")               # top
    g.hline(4, 27, 15, "n")
    g.hline(4, 27, 19, "W")
    g.pts([(9, 17), (10, 17), (11, 17), (19, 16), (20, 16)], "W")   # grain
    g.rect(4, 20, 27, 21, "W")               # apron
    g.hline(4, 27, 21, "w")
    g.rect(5, 22, 6, 27, "W")                # front legs
    g.vline(6, 22, 27, "w")
    g.rect(25, 22, 26, 27, "W")
    g.vline(26, 22, 27, "w")
    g.pts([(5, 20), (26, 20)], "2")          # iron pegs
    return g


def offering_table() -> list[G]:
    bare = _table().ink().shadow()
    goods = _table()
    goods.part("""
    .tt.
    sTTt
    sTTt
    sTTt
    .tt.
    """, 6, 11)                              # a clay flask
    goods.part("""
    .GG.
    oOOo
    GGGG
    oOOo
    """, 11, 13)                             # a stack of coins
    goods.part("""
    .=====.
    ==E=====
    -======-
    """, 16, 14)                             # a folded burial cloth
    goods.part("4333\n...2c\n....cC", 19, 12)  # a bronze-hilted knife on it
    goods.part(".O.\nO.O\n.O.", 24, 15)     # a ring
    goods.ink().shadow()
    return [bare, goods]


def _plinth() -> G:
    g = G()
    g.rect(10, 11, 21, 14, "7")
    g.rect(10, 11, 21, 12, "8")
    g.hline(10, 21, 14, "6")
    g.rect(11, 15, 20, 25, "7")
    g.vline(11, 15, 25, "8")
    g.vline(12, 15, 25, "8")
    g.vline(19, 15, 25, "6")
    g.vline(20, 15, 25, "6")
    g.hline(11, 20, 15, "6")
    g.rect(9, 26, 22, 28, "7")
    g.hline(9, 22, 26, "8")
    g.hline(9, 22, 28, "6")
    g.vline(15, 18, 22, "6")                 # a carved groove
    return g


def plinth() -> list[G]:
    empty = _plinth()
    empty.pts([(13, 12), (17, 12), (18, 11)], "7")      # dust ring where it stood
    empty = empty.ink("5").shadow()
    idol = _plinth()
    idol.part("""
    ..oGGo..
    .oGZGGo.
    .oGoGoO.
    ..oGGo..
    .OGGGGO.
    OGGOOGGO
    oGGGGGGo
    .oOOOOo.
    """, 12, 4)
    idol = idol.ink("5").shadow()
    return [empty, idol]


def build() -> dict[str, Image.Image]:
    out = {}
    for name, (fn, inner) in SHEETS.items():
        frames = pairs(fn(), inner)
        if name == "fresco":            # the lit state: lamplight on the paint
            frames[2] = Sprite(brighten(frames[2].image, 1.16, (2, 9, 30, 31)))
            frames[3] = Sprite(brighten(frames[3].image, 1.16, (2, 9, 30, 31)))
        out[f"structures/{name}.png"] = strip(frames)
    return out


SHEETS = {
    "urn": (urn, True),
    "organ_jars": (organ_jars, True),
    "brazier": (brazier, True),
    "candles": (candles, False),
    "coffin": (coffin, True),
    "sarcophagus_open": (sarcophagus_open, True),
    "bridal": (bridal, True),
    "sarcophagus_lid_trap": (sarcophagus_lid_trap, True),
    "stash_chest": (stash_chest, True),
    "niche_wall": (niche_wall, True),
    "fresco": (fresco, True),
    "inscription": (inscription, True),
    "lever": (lever, True),
    "remains": (remains, True),
    "dead_looter": (dead_looter, True),
    "bones": (bones, True),
    "web": (web, True),
    "statue_necklace": (statue_necklace, True),
    "statue_turned": (statue_turned, True),
    "altar": (altar, True),
    "offering_table": (offering_table, True),
    "plinth": (plinth, True),
}
