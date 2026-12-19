"""Obstacles and traps: stuck doors, portcullises, bricked-up doorways,
rubble, shafts, pits, ropes, capstones, buried entrances, flooded floor,
the trap sheet and the chalk marks the player leaves.

Every sheet is a horizontal strip of 32x32 frames. Unless noted, each state
is a (plain, highlighted) pair, as `pixel.states` lays them out, so frame
`state * 2 + highlighted`. Most sprites are overlays drawn on top of the
tile beneath them (floor, wall face or doorway); `bricked_wall` is a whole
wall-face tile.

Drawn on a character grid in the shared palette plus the greys of the
original wall tileset (see EXTRA), so the pieces sit on the original floor
and walls.

    cd tools/art && ONLY=structures_obstacles python3 build.py --extra
"""

from __future__ import annotations

import math
import random

from PIL import Image

from pixel import PALETTE, CHECKERS, Sprite, states, strip

W = H = 32

EXTRA = {
    # Greys of the original wall and floor tiles.
    "%": (25, 25, 25, 255),     # mortar, grout shadow
    "@": (37, 37, 37, 255),
    ",": (51, 51, 51, 255),     # flagstone rim
    "-": (76, 76, 76, 255),     # flagstone bevel
    ":": (102, 102, 102, 255),  # flagstone, face brick
    ";": (127, 127, 127, 255),  # wall cap
    "*": (153, 153, 153, 255),  # wall cap light
    "+": (190, 190, 190, 255),  # fresh broken stone
    "_": (10, 10, 10, 255),     # deep dark
    "&": (69, 102, 50, 255),    # moss
    # Shallow black water.
    "<": (6, 10, 16, 185),
    ">": (70, 84, 100, 200),
    "^": (170, 185, 200, 220),
    # Grave gas.
    "(": (130, 180, 80, 95),
    ")": (185, 225, 125, 140),
    "[": (110, 160, 70, 55),
    # Ward glow.
    "{": (190, 110, 230, 90),
    "}": (245, 215, 255, 255),
    "|": (150, 80, 190, 160),
    # Chalk.
    "!": (238, 234, 220, 235),
    "?": (225, 220, 205, 140),
    # Soft dark for smoke, dust, wet stains.
    "$": (20, 20, 20, 110),
    "/": (120, 120, 120, 120),
}
KEYS = dict(PALETTE)
KEYS.update(EXTRA)


# ------------------------------------------------------------------ grid

class G:
    """A 32x32 grid of palette keys; `.` is transparent."""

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
        if 0 <= x < W and 0 <= y < H and c != " ":
            self.g[y][x] = c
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

    def stamp(self, text: str, x: int, y: int, clear: bool = False) -> "G":
        """Copies rows of keys in; `.` leaves the pixel alone unless
        `clear`, a space always does."""
        rows = [r.strip() for r in text.strip("\n").splitlines()]
        rows = [r for r in rows if r]
        for j, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch == "." and not clear:
                    continue
                if ch == "`":
                    continue
                self.px(x + i, y + j, ch)
        return self

    def line(self, x0: int, y0: int, x1: int, y1: int, c: str) -> "G":
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        for i in range(n + 1):
            self.px(round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n), c)
        return self

    def over(self, other: "G") -> "G":
        n = self.copy()
        for y in range(H):
            for x in range(W):
                if other.g[y][x] != ".":
                    n.g[y][x] = other.g[y][x]
        return n

    def sprite(self) -> Sprite:
        img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
        p = img.load()
        for y in range(H):
            for x in range(W):
                ch = self.g[y][x]
                if ch == ".":
                    continue
                if ch in CHECKERS:
                    a, b = CHECKERS[ch]
                    ch = a if (x + y) % 2 else b
                p[x, y] = KEYS[ch]
        return Sprite(img)


def pairs(grids: list[G], inner: bool | list[bool] = True) -> list[Sprite]:
    """(plain, highlighted) per state. `inner` turns the outermost pixels
    yellow (things that fill their tile); otherwise a yellow outline is
    drawn around the sprite (thin things lying on the floor)."""
    modes = inner if isinstance(inner, list) else [inner] * len(grids)
    out = []
    for g, m in zip(grids, modes):
        out += states([g.sprite()], inner=m)
    return out


# ------------------------------------------------------------ pieces

def stone_frame(g: G) -> G:
    """A heavy stone door frame: lintel and two posts around a 16x24
    opening at x 8..23, y 8..31 (the same footprint as spr_door)."""
    # Lintel.
    g.rect(4, 3, 27, 7, ";")
    g.hline(5, 26, 3, "*")
    g.hline(4, 27, 4, "*")
    g.px(4, 3, ".").px(27, 3, ".")
    g.hline(4, 27, 7, "-")
    g.vline(4, 3, 7, "%").vline(27, 3, 7, "%")
    g.hline(5, 26, 2, "%")
    g.px(4, 3, "%").px(27, 3, "%")
    g.vline(15, 4, 6, "%").px(16, 4, "*")
    # Keystone notch.
    g.px(14, 5, ":").px(17, 5, ":")
    # Posts with stacked blocks.
    for x0 in (4, 24):
        g.rect(x0, 8, x0 + 3, 31, ":")
        g.vline(x0, 8, 31, "%")
        g.vline(x0 + 3, 8, 31, "%")
        g.vline(x0 + 1, 8, 31, ";")
        for y in (13, 19, 25):
            g.hline(x0 + 1, x0 + 2, y, "%")
            g.hline(x0 + 1, x0 + 2, y + 1, "*")
    g.hline(5, 6, 8, "-").hline(25, 26, 8, "-")
    return g


def wood_door(g: G) -> G:
    """Planked, iron-banded door filling the opening."""
    for x in range(8, 24):
        k = (x - 8) % 4
        g.vline(x, 8, 31, {0: "L", 1: "W", 2: "W", 3: "w"}[k])
    # grain
    for x, y0, y1 in ((9, 15, 18), (14, 27, 29), (18, 10, 11), (21, 16, 19), (10, 28, 30),
                      (17, 20, 22)):
        g.vline(x, y0, y1, "w")
    g.hline(8, 23, 8, "w")
    for y in (12, 25):
        g.hline(8, 23, y, "2")
        g.hline(8, 23, y + 1, "1")
        for x in (9, 13, 17, 21):
            g.px(x, y, "3")
    # Ring pull.
    g.stamp("""
    .1.
    1.1
    .3.
    """, 19, 17)
    g.px(19, 19, "1")
    # Damp at the foot.
    g.px(8, 31, "&").px(9, 30, "&").px(22, 31, "&")
    return g


# --------------------------------------------------------- stuck door

def stuck_door() -> list[G]:
    closed = wood_door(stone_frame(G()))
    # Swollen, jammed: a wedge of warped wood at the foot and scrapes.
    closed.px(23, 30, "%").px(23, 29, "%")
    closed.hline(10, 13, 31, "w")

    forced = stone_frame(G())
    forced.rect(8, 8, 23, 31, "$")
    # Door swung in: seen edge-on along the hinge side.
    forced.rect(8, 8, 10, 31, "W")
    forced.vline(8, 8, 31, "L")
    forced.vline(10, 8, 31, "w")
    for y in (12, 25):
        forced.hline(8, 10, y, "2").hline(8, 10, y + 1, "1")
    # Floor beyond the open door is the tile underneath; a shadow line.
    forced.hline(11, 23, 8, "@")
    # Splintered jamb where the bolt tore out.
    forced.stamp("""
    .L%
    LW%
    .L%
    +%%
    .+%
    """, 22, 15)
    forced.px(24, 16, "+").px(24, 18, "+").px(25, 17, "*")
    # Splinters on the threshold.
    forced.px(16, 30, "L").px(17, 31, "W").px(20, 29, "L").px(13, 31, "L")

    broken = stone_frame(G())
    broken.rect(8, 8, 23, 31, "$")
    # Jagged stumps still on the hinges.
    for x, bottom in ((8, 21), (9, 18), (10, 23), (11, 16)):
        broken.vline(x, 8, bottom, {8: "L", 9: "W", 10: "W", 11: "w"}[x])
        broken.px(x, bottom + 1, "L" if x % 2 else ".")
    broken.hline(8, 11, 12, "2").hline(8, 11, 13, "1")
    broken.px(12, 12, "2").px(12, 13, "1")
    # A stump on the lock side.
    for x, bottom in ((21, 10), (22, 13), (23, 11)):
        broken.vline(x, 8, bottom, "W" if x != 23 else "w")
        broken.px(x, bottom + 1, "L")
    # Broken planks lying across the threshold.
    broken.line(9, 29, 20, 25, "W")
    broken.line(9, 30, 20, 26, "w")
    broken.line(10, 28, 19, 25, "L")
    broken.line(14, 31, 23, 28, "W")
    broken.line(14, 30, 22, 27, "L")
    broken.px(18, 29, "2").px(19, 28, "1")
    broken.px(12, 26, "L").px(21, 31, "L").px(23, 25, "W")
    return [closed, forced, broken]


# ---------------------------------------------------------- portcullis

def portcullis() -> list[G]:
    def grate(bottom: int) -> G:
        g = stone_frame(G())
        g.rect(8, 8, 23, 31, "$")
        # Slot in the lintel the grate slides into.
        g.hline(8, 23, 7, "_")
        top = 8
        bars = (9, 13, 17, 21)
        for bx in bars:
            g.vline(bx, top, bottom - 2, "3")
            g.vline(bx + 1, top, bottom - 2, "1")
            # Spiked foot.
            g.px(bx, bottom - 1, "3").px(bx + 1, bottom - 1, "2")
            g.px(bx, bottom, "4")
        for cy in (11, 19, 27):
            if cy + 1 <= bottom - 3:
                g.hline(8, 23, cy, "2")
                g.hline(8, 23, cy + 1, "1")
                for bx in bars:
                    g.px(bx, cy, "4")
        # Shadow the bars cast into the doorway.
        for bx in bars:
            for y in range(top + 1, bottom - 1):
                if g.get(bx + 2, y) == "$":
                    g.px(bx + 2, y, "@")
        return g

    down = grate(31)
    half = grate(19)
    up = stone_frame(G())
    up.rect(8, 8, 23, 31, "$")
    up.hline(8, 23, 7, "_")
    for bx in (9, 13, 17, 21):
        up.px(bx, 8, "3").px(bx + 1, 8, "2").px(bx, 9, "4")
    # Chains up to the winch.
    for x in (5, 26):
        for y in range(9, 22, 2):
            up.px(x, y, "2")
            up.px(x, y + 1, "1")
    return [down, half, up]


# --------------------------------------------------------------- walls

def wall_face(seed: int = 3) -> G:
    """A wall-face tile in the manner of the original: a two-course wall
    top, then courses of face brick three rows high."""
    rng = random.Random(seed)
    g = G(":")
    # Wall top: lighter capping courses.
    for y0, off in ((0, 4), (4, 0)):
        g.rect(0, y0, 31, y0 + 2, ";")
        g.hline(0, 31, y0 + 2, "*")
        g.hline(0, 31, y0 + 3, "%")
        for x in range(off, 32, 9):
            g.vline(x, y0, y0 + 2, "%")
            g.px(x - 1, y0, "*")
    # Face courses.
    for i, y0 in enumerate(range(8, 32, 4)):
        g.hline(0, 31, y0 + 3, "%")
        off = 4 if i % 2 else 0
        for x in range(off, 32, 9):
            g.vline(x, y0, y0 + 2, "%")
            if rng.random() < 0.5:
                g.px(x + 1, y0, ";")
                g.px(x + 2, y0, ";")
        for _ in range(2):
            x = rng.randrange(0, 31)
            g.px(x, y0 + rng.randrange(0, 3), "-")
    # A little moss in the joints.
    for x, y in ((19, 27), (20, 27), (19, 26), (5, 15), (6, 15), (27, 31)):
        g.px(x, y, "&")
    return g


ARCH = {8: (11, 20), 9: (9, 22), 10: (8, 23)}


def arch_cols(y: int) -> tuple[int, int]:
    """Columns of the bricked-up doorway on row y (inclusive)."""
    return ARCH.get(y, (7, 24))


def in_arch(x: int, y: int) -> bool:
    if y < 8:
        return False
    a, b = arch_cols(y)
    return a <= x <= b


def bricked_wall() -> list[G]:
    base = wall_face()
    # Infill of rough later bricks in a different stone and pale mortar.
    infill = base.copy()
    rng = random.Random(11)
    for y in range(8, 32):
        for x in range(32):
            if not in_arch(x, y):
                continue
            row = (y - 8) % 3
            course = (y - 8) // 3
            off = (course * 3) % 6
            if row == 2:
                infill.px(x, y, "-")
            elif (x + off) % 6 == 0:
                infill.px(x, y, "-")
            else:
                infill.px(x, y, "8" if row == 0 and (x + off) % 6 == 1 else ("7" if row == 0 else "6"))
            if row == 1 and rng.random() < 0.08:
                infill.px(x, y, "5")
    # The old arch edge: a black outline and a lighter dressed surround.
    for y in range(8, 32):
        a, b = arch_cols(y)
        infill.px(a - 1, y, "N")
        infill.px(b + 1, y, "N")
    infill.hline(11, 20, 7, "N")
    infill.px(10, 8, "N").px(9, 8, "N").px(21, 8, "N").px(22, 8, "N")
    infill.px(8, 9, "N").px(23, 9, "N")
    infill.px(7, 10, "N").px(24, 10, "N")
    # Keystone above the old arch.
    infill.stamp("""
    %*;;%
    %;;:%
    """, 13, 4)

    cracked = infill.copy()
    for pts in (((14, 8), (15, 11), (13, 14), (14, 17), (12, 20)),
                ((19, 18), (21, 21), (20, 24), (22, 27)),
                ((14, 17), (17, 19), (19, 18))):
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            cracked.line(x0, y0, x1, y1, "%")
    cracked.px(10, 26, "5").px(11, 26, "5").px(10, 27, "5")
    cracked.px(17, 12, "5").px(18, 12, "5")
    # Dust at the foot.
    cracked.px(12, 31, "8").px(19, 31, "7").px(20, 31, "8")

    holed = cracked.copy()
    hole = """
    ...++..+.
    ..+__+___+
    .+_______+
    +________+.
    +_________+
    .+________+
    .+_______+.
    +________+
    .+______+.
    ..+_____+
    ...+.++.
    """
    holed.stamp(hole, 11, 12)
    # Darker rim: the hole has depth.
    holed.hline(13, 19, 14, "N")
    holed.line(9, 11, 12, 13, "%").line(20, 14, 23, 11, "%").line(19, 23, 21, 26, "%")
    # Loose bricks at the foot.
    holed.stamp("""
    .67.
    6766
    """, 12, 30)
    holed.stamp("""
    76
    65
    """, 20, 30)

    through = base.copy()
    for y in range(8, 32):
        for x in range(32):
            if in_arch(x, y):
                through.px(x, y, "_")
    # Ragged remnants of the infill clinging to the arch edges.
    for y in range(8, 26):
        a, b = arch_cols(y)
        wl = (2, 3, 1, 2, 3, 2, 1, 1, 2, 3, 2, 2, 1, 1, 0, 1, 2, 1)[y - 8]
        wr = (1, 2, 2, 1, 1, 2, 3, 2, 1, 1, 2, 1, 1, 0, 1, 2, 2, 1)[y - 8]
        for i in range(wl):
            through.px(a + i, y, "6" if (y % 3) != 2 else "-")
        if wl:
            through.px(a + wl, y, "+")
        for i in range(wr):
            through.px(b - i, y, "6" if (y % 3) != 2 else "-")
        if wr:
            through.px(b - wr, y, "+")
    for y in range(8, 32):
        a, b = arch_cols(y)
        through.px(a - 1, y, "N")
        through.px(b + 1, y, "N")
    through.hline(11, 20, 7, "N")
    through.stamp("""
    %*;;%
    %;;:%
    """, 13, 4)
    # A glimpse of floor beyond.
    through.hline(10, 21, 22, "@")
    through.hline(9, 22, 23, ",")
    # Rubble heap at the foot.
    through.stamp("""
    .....67..8...
    ...67876678...
    ..6878i6878766.
    .67i6787i6878i6
    6787678768i7876
    7676i6767676i67
    """, 8, 26)
    through.px(7, 31, "7").px(23, 31, "6").px(24, 30, "7")
    return [infill, cracked, holed, through]


# -------------------------------------------------------------- rubble

TONES = (
    ("*", ";", ":", "-", ","),   # pale
    (";", ":", ":", "-", "@"),   # mid
    (":", "-", "-", ",", "%"),   # dark
)


def rock(g: G, x0: int, y0: int, w: int, h: int, tone: int = 1,
         rng: random.Random | None = None) -> None:
    """An angular stone lit from the top left: light top edge, dark
    bottom and right edges, chipped corners."""
    rng = rng or random.Random(x0 * 31 + y0)
    hi, light, body, dark, shadow = TONES[tone]
    inset = {}
    for y in range(h):
        if y == 0 or y == h - 1:
            inset[y] = (rng.choice((1, 1, 2)) if w > 3 else 1, rng.choice((1, 1, 2)) if w > 3 else 0)
        else:
            inset[y] = (0, 0)
    cells = {(x, y) for y in range(h) for x in range(inset[y][0], w - inset[y][1])}
    for x, y in cells:
        top = (x, y - 1) not in cells
        bottom = (x, y + 1) not in cells
        left = (x - 1, y) not in cells
        right = (x + 1, y) not in cells
        if bottom:
            k = shadow
        elif top:
            k = hi
        elif right:
            k = dark
        elif left or y == 1:
            k = light
        elif y == h - 2:
            k = dark
        else:
            k = body
        g.px(x0 + x, y0 + y, k)


def heap(g: G, cx: float, cy: float, rx: float, ry: float, seed: int,
         step: tuple[int, int] = (5, 4)) -> None:
    """Fallen stones packed into a ragged mound."""
    rng = random.Random(seed)
    bumps = [rng.uniform(0.85, 1.08) for _ in range(16)]

    def inside(x: float, y: float, slack: float = 1.0) -> bool:
        ang = math.atan2(y - cy, x - cx)
        i = ang / math.tau * 16
        f = bumps[int(math.floor(i)) % 16] * (1 - (i % 1)) + bumps[int(math.floor(i) + 1) % 16] * (i % 1)
        return ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= (f * slack) ** 2

    mask = G()
    for y in range(H):
        for x in range(W):
            if inside(x + 0.5, y + 0.5):
                mask.px(x, y, "%")
                g.px(x, y, "@" if y > cy else ",")
    sx, sy = step
    stones = []
    for row, y in enumerate(range(int(cy - ry) - 2, int(cy + ry) + 2, sy)):
        for x in range(int(cx - rx) - 3 + (row % 2) * (sx // 2), int(cx + rx) + 2, sx):
            px, py = x + rng.randint(-1, 1), y + rng.randint(-1, 1)
            w = rng.choice((5, 6, 6, 7, 8))
            h = rng.choice((4, 4, 5, 5, 6))
            if not inside(px + w / 2, py + h / 2, 0.95):
                continue
            # Stones lower on the heap face away from the light.
            depth = (py + h / 2 - cy) / ry
            t = rng.random()
            tone = 0 if t < 0.3 else (1 if t < 0.85 else 2)
            if depth > 0.45:
                tone = min(2, tone + 1)
            stones.append((py, px, w, h, tone))
    for py, px, w, h, tone in sorted(stones):
        rock(g, px, py, w, h, tone, rng)
    # Trim to the heap outline, then a ragged dark foot.
    for y in range(H):
        for x in range(W):
            if mask.get(x, y) == ".":
                g.px(x, y, ".")
    for y in range(H - 1, 0, -1):
        for x in range(W):
            if mask.get(x, y) != "." and mask.get(x, y + 1) == "." and y + 1 < H:
                g.px(x, y + 1, "$")


def rubble() -> list[G]:
    full = G()
    heap(full, 16, 16.5, 17, 16.5, seed=5)
    half = G()
    heap(half, 9, 12, 10, 11, seed=8)
    rng = random.Random(3)
    rock(half, 19, 23, 6, 5, 0, rng)
    rock(half, 24, 17, 5, 4, 1, rng)
    rock(half, 14, 27, 4, 3, 1, rng)
    half.px(20, 19, ",").px(26, 27, ",").px(22, 29, "-").px(18, 15, ",")
    cleared = G()
    rock(cleared, 3, 5, 6, 5, 1, rng)
    rock(cleared, 22, 21, 5, 4, 2, rng)
    rock(cleared, 24, 6, 4, 3, 0, rng)
    rock(cleared, 8, 24, 4, 4, 0, rng)
    for x, y in ((14, 12), (18, 9), (12, 19), (20, 15), (7, 14), (27, 27), (16, 26)):
        cleared.px(x, y, ",")
    cleared.px(15, 12, "-").px(21, 15, "-").px(17, 26, "-")
    return [drop_shadow(full), drop_shadow(half), drop_shadow(cleared)]


def drop_shadow(g: G) -> G:
    n = g.copy()
    for y in range(H - 1):
        for x in range(W - 1):
            if g.get(x, y) not in ".$" and g.get(x + 1, y + 1) == ".":
                n.px(x + 1, y + 1, "$")
    return n


# ------------------------------------------------------- shafts and pits

def lip_square(g: G, x0: int, y0: int, x1: int, y1: int) -> None:
    """A ring of dressed stones three pixels wide around a hole."""
    g.rect(x0, y0, x1, y1, ";")
    g.rect(x0, y0, x1, y0, "%")
    g.rect(x0, y1, x1, y1, "%")
    g.vline(x0, y0, y1, "%")
    g.vline(x1, y0, y1, "%")
    g.hline(x0 + 1, x1 - 1, y0 + 1, "*")
    g.vline(x0 + 1, y0 + 1, y1 - 1, "*")
    # joints
    for x in range(x0 + 6, x1 - 2, 6):
        g.vline(x, y0 + 1, y0 + 3, "%")
        g.vline(x + 3, y1 - 3, y1 - 1, "%")
    for y in range(y0 + 6, y1 - 2, 6):
        g.hline(x0 + 1, x0 + 3, y, "%")
        g.hline(x1 - 3, x1 - 1, y + 3, "%")


def shaft() -> list[G]:
    g = G()
    lip_square(g, 3, 3, 28, 28)
    # The opening.
    g.rect(7, 7, 24, 24, "_")
    # Inner shadow on the lip edge.
    g.hline(7, 24, 7, "N")
    g.hline(6, 25, 25, "-")
    g.hline(6, 25, 26, ";")
    # The far wall going down: courses of dark stone into the black.
    for y, k, m in ((7, ",", "@"), (8, ",", "@"), (9, "@", "%"), (10, "@", "%"),
                    (11, "@", "%"), (12, "%", "_"), (13, "%", "_")):
        g.hline(7, 24, y, k)
    for y in (9, 12):
        g.hline(7, 24, y, "%")
    for x in range(9, 24, 5):
        g.vline(x, 7, 8, "@")
    for x in range(11, 24, 5):
        g.vline(x, 10, 11, "%")
    # Side walls fade in perspective.
    for y in range(7, 20):
        g.px(7, y, "@" if y < 13 else "%")
        g.px(24, y, "%" if y < 13 else "_")
    open_ = g

    roped = g.copy()
    # Iron ring set in the top lip.
    roped.stamp("""
    .121.
    2...2
    1...1
    .212.
    """, 14, 1)
    # Rope knotted on the ring, over the lip and down into the dark.
    roped.stamp("""
    nm
    mn
    nm
    """, 15, 3)
    for y in range(6, 24):
        a, b = ("n", "m") if y % 2 else ("m", "n")
        if y > 13:
            a, b = ("m", "l") if y % 2 else ("l", "m")
        if y > 18:
            a, b = ("l", "w") if y % 2 else ("w", "l")
        roped.px(15, y, a).px(16, y, b)
    roped.px(17, 8, "$").px(17, 9, "$").px(17, 10, "$")
    return [open_, roped]


PIT = (6, 6, 25, 25)


def pit_open() -> G:
    x0, y0, x1, y1 = PIT
    g = G()
    g.rect(x0, y0, x1, y1, "_")
    # Broken flag edges around the hole.
    g.hline(x0 - 1, x1 + 1, y0 - 1, "%")
    g.hline(x0 - 1, x1 + 1, y1 + 1, "-")
    g.hline(x0 - 1, x1 + 1, y1 + 2, ";")
    g.vline(x0 - 1, y0 - 1, y1 + 1, "%")
    g.vline(x1 + 1, y0 - 1, y1 + 1, "%")
    for x, y in ((9, 5), (10, 5), (20, 5), (5, 13), (5, 14), (26, 18), (14, 26), (15, 26),
                 (22, 27)):
        g.px(x, y, ".")
    for x, y in ((9, 6), (10, 6), (20, 6), (6, 13), (6, 14), (25, 18), (14, 25), (15, 25)):
        g.px(x, y, "%")
    # Far wall: packed earth and stone, falling into darkness.
    for x in range(x0, x1 + 1):
        g.px(x, y0, ",")
        g.px(x, y0 + 1, "K" if x % 5 else ",")
        g.px(x, y0 + 2, "@" if x % 3 else "K")
        g.px(x, y0 + 3, "%" if x % 4 else "@")
        g.px(x, y0 + 4, "%" if x % 7 else "_")
    g.px(9, y0, "%").px(10, y0, "%").px(20, y0, "%")
    for x, y in ((11, y0 + 1), (12, y0 + 1), (17, y0 + 2), (22, y0 + 1)):
        g.px(x, y, "-")
    for y in range(y0, y0 + 9):
        g.px(x0, y, "@" if y < y0 + 5 else "%")
        g.px(x1, y, "%")
    return g


def pit() -> list[G]:
    x0, y0, x1, y1 = PIT
    open_ = pit_open()

    covered = G()
    # A hairline seam no wider than a grout scratch, and a faint sag.
    for x in range(x0, x1 + 1):
        covered.px(x, y0, "-" if x % 7 else ".")
        covered.px(x, y1, "," if x % 5 else "-")
    for y in range(y0, y1 + 1):
        covered.px(x0, y, "-" if y % 6 else ".")
        covered.px(x1, y, "," if y % 4 else "-")

    spiked = open_.copy()
    spike = """
    .4.
    .3.
    .32
    232
    121
    """
    for y, xs in ((13, (8, 13, 18, 22)), (17, (10, 15, 20)), (20, (7, 12, 17, 22))):
        for x in xs:
            spiked.stamp(spike, x, y)
    # Old bones at the bottom.
    spiked.stamp("""
    J.I
    .I.
    I.J
    """, 15, 21)
    spiked.hline(9, 11, 24, "I").px(8, 24, "J")

    lidded = G()
    # The lid sits a hair below the floor: dark gap all round.
    lidded.rect(x0 - 1, y0 - 1, x1 + 1, y1 + 1, "%")
    lidded.rect(x0, y0, x1, y1, "W")
    for y in range(y0, y1 + 1):
        if (y - y0) % 4 == 3:
            lidded.hline(x0, x1, y, "w")
        elif (y - y0) % 4 == 0:
            lidded.hline(x0, x1, y, "L")
    # Two leaves meeting in the middle, iron-shod.
    lidded.vline(15, y0, y1, "N").vline(16, y0, y1, "%")
    lidded.vline(14, y0, y1, "1")
    lidded.vline(17, y0, y1, "1")
    for y in (y0 + 2, y1 - 3):
        lidded.hline(x0, 13, y, "2").hline(18, x1, y, "2")
        lidded.hline(x0, 13, y + 1, "1").hline(18, x1, y + 1, "1")
        lidded.px(x0 + 1, y, "3").px(x1 - 1, y, "3").px(11, y, "3").px(20, y, "3")
    # Hinge knuckles on the outer edges.
    for y in (y0 + 2, y1 - 3):
        lidded.px(x0 - 1, y, "3").px(x0 - 1, y + 1, "2")
        lidded.px(x1 + 1, y, "3").px(x1 + 1, y + 1, "2")
    lidded.hline(x0 - 1, x1 + 1, y1 + 2, "-")
    return [open_, covered, spiked, lidded]


# --------------------------------------------------------------- ropes

def rope_anchor() -> list[G]:
    g = G()
    # Shadow, spike head, ring.
    g.stamp("""
    ..$$$..
    .$121$.
    $12321$
    .$121$.
    ..$$$..
    """, 6, 12)
    g.stamp("""
    .1221.
    2....2
    1....1
    3....2
    .1221.
    """, 10, 12)
    # Knot on the ring and the rope running off toward the shaft.
    g.stamp("""
    mnm
    nlnm
    mnml
    .lm
    """, 13, 12)
    y = 14
    for x in range(17, 32):
        a, b = ("n", "m") if x % 2 else ("m", "l")
        g.px(x, y, a).px(x, y + 1, b)
        if x in (21, 26):
            y += 1
            g.px(x, y - 1, a)
    # The loose tail.
    g.line(13, 16, 11, 20, "m").line(14, 16, 12, 20, "l").px(11, 21, "n").px(12, 21, "m")
    return [g]


def rope_up() -> list[G]:
    g = G()
    # Hanging line from the dark above.
    for y in range(0, 20):
        a, b = ("n", "m") if y % 2 else ("m", "l")
        g.px(15, y, a).px(16, y, b)
    g.px(17, 4, "$").px(17, 8, "$").px(17, 12, "$").px(17, 16, "$")
    # Coil on the floor.
    g.stamp("""
    ......lmmnnmml.....
    ...lmnnmmlllmmnnml..
    .lmnml.........lmnml
    lmnl...lmnnml....lnm
    mnl..lmn.....nml..nm
    mn..mnl.......lnm.nm
    mnl..lmn.....nml.lnm
    lmnl...lmnnmml..lmnl
    .lmnml.........lmnl.
    ...lmnnmmlllmmnnml..
    .....lllmmmmmlll....
    """, 6, 19)
    # Floor shadow under the coil.
    for x in range(8, 25):
        if g.get(x, 30) == ".":
            g.px(x, 30, "$")
    return [g]


# ------------------------------------------------------------ capstone

def slab(g: G, x0: int, y0: int, x1: int, y1: int, face: int = 4) -> None:
    """A raised stone block, top surface then a front face."""
    g.rect(x0, y0, x1, y1, ";")
    g.hline(x0 + 1, x1 - 1, y0 + 1, "*")
    g.vline(x0 + 1, y0 + 1, y1 - face - 1, "*")
    g.vline(x1 - 1, y0 + 2, y1 - face - 1, ":")
    g.hline(x0 + 1, x1 - 1, y1 - face - 1, ":")
    g.rect(x0, y1 - face, x1, y1, "-")
    g.hline(x0, x1, y1 - face, ":")
    g.hline(x0, x1, y1, ",")
    g.hline(x0, x1, y0, "%")
    g.vline(x0, y0, y1, "%")
    g.vline(x1, y0, y1, "%")
    g.hline(x0, x1, y1 + 1, "%")


def capstone() -> list[G]:
    sealed = G()
    slab(sealed, 2, 3, 29, 29)
    # A groove cut round the edge of the top.
    sealed.hline(6, 25, 7, ",").hline(6, 25, 21, ",")
    sealed.vline(6, 7, 21, ",").vline(25, 7, 21, ",")
    sealed.hline(7, 25, 22, "*").vline(26, 8, 22, "*")
    # A worn rune in the middle: a stem with three pairs of branches.
    sealed.vline(15, 9, 19, ",").vline(16, 10, 20, "*")
    for y, s in ((10, 3), (13, 4), (16, 3)):
        sealed.line(15, y + 1, 15 - s, y + 1 - s + 1, ",")
        sealed.line(15, y + 1, 15 + s, y + 1 - s + 1, ",")
    sealed.hline(13, 17, 19, ",").hline(14, 18, 20, "*")
    # Chisel scratches and lichen.
    sealed.px(4, 23, ":").px(5, 23, ":").px(27, 6, ":").px(23, 24, ":")
    sealed.px(4, 5, "&").px(5, 5, "&").px(27, 23, "&")

    cracked = sealed.copy()
    for pts in (((3, 9), (8, 11), (11, 10), (15, 15), (19, 17), (21, 22), (24, 25)),
                ((15, 15), (17, 11), (21, 9), (24, 4)),
                ((19, 17), (25, 18), (28, 16))):
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            cracked.line(x0, y0 + 1, x1, y1 + 1, "*")
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            cracked.line(x0, y0, x1, y1, "%")
    # The crack runs down the front face; chips on the floor.
    cracked.vline(24, 25, 29, "%")
    cracked.px(23, 31, "+").px(26, 31, ":").px(8, 31, ";")

    broken = G()
    # The dark way down: a stone-lipped hole with steps falling away.
    x0, y0, x1, y1 = 6, 6, 24, 26
    broken.rect(x0 - 1, y0 - 1, x1 + 1, y1 + 1, "%")
    broken.rect(x0, y0, x1, y1, "_")
    for y, top, face in ((22, ":", "-"), (18, "-", ","), (14, ",", "@"), (10, "@", "%")):
        broken.hline(x0, x1, y, "*" if top == ":" else top)
        broken.hline(x0, x1, y + 1, top)
        broken.hline(x0, x1, y + 2, face)
        broken.hline(x0, x1, y + 3, "_" if y < 22 else face)
    broken.hline(x0 - 1, x1 + 1, y1 + 1, "-").hline(x0 - 1, x1 + 1, y1 + 2, ";")
    # Side walls of the stair well.
    for y in range(y0, y1 + 1):
        broken.px(x0, y, "%").px(x1, y, "_")
    # The slab, broken in two and levered aside.
    big = G()
    slab(big, 19, 1, 31, 23, face=3)
    for y, cut in ((1, 22), (2, 21), (3, 21), (4, 20), (5, 20), (6, 21), (7, 21), (8, 20),
                   (9, 19), (10, 19), (11, 20), (12, 20), (13, 21), (14, 21), (15, 20),
                   (16, 20), (17, 21), (18, 21), (19, 22), (20, 22), (21, 22), (22, 22),
                   (23, 22), (24, 22)):
        for x in range(19, cut):
            big.px(x, y, ".")
        big.px(cut, y, "+" if y < 20 else "%")
    small = G()
    slab(small, 0, 18, 10, 30, face=3)
    for y, cut in ((18, 6), (19, 7), (20, 8), (21, 8), (22, 9), (23, 9), (24, 10)):
        for x in range(cut, 11):
            small.px(x, y, ".")
        small.px(cut - 1, y, "+")
    broken = broken.over(big).over(small)
    broken.px(12, 28, ";").px(13, 28, "-").px(16, 29, ";").px(17, 29, ",")
    broken.px(10, 3, ";").px(11, 3, "-").px(4, 9, ":")
    return [sealed, cracked, broken]


# ----------------------------------------------------- buried entrance

def mound(g: G, cx: float, cy: float, rx: float, ry: float, seed: int) -> None:
    """Heaped earth: dark loam, lighter on the upper slope, clods and
    stones, a ragged edge."""
    rng = random.Random(seed)
    bumps = [rng.uniform(0.88, 1.06) for _ in range(12)]
    for y in range(H):
        for x in range(W):
            ang = math.atan2(y + 0.5 - cy, x + 0.5 - cx)
            f = bumps[int((ang / math.tau * 12) % 12)]
            d = ((x + 0.5 - cx) / rx) ** 2 + ((y + 0.5 - cy) / ry) ** 2
            if d > f * f:
                continue
            slope = (x + 0.5 - cx) / rx * 0.5 + (y + 0.5 - cy) / ry
            if d > 0.8 * f * f and y > cy:
                k = "K"
            elif slope < -0.6:
                k = "m"
            elif slope < 0.15:
                k = "l"
            elif slope < 0.6:
                k = "w"
            else:
                k = "K"
            r = rng.random()
            if r < 0.08:
                k = {"m": "n", "l": "m", "w": "l", "K": "w"}[k]
            elif r < 0.16:
                k = {"m": "l", "l": "w", "w": "K", "K": "k"}[k]
            g.px(x, y, k)
    # Stones turned up in the soil.
    for i in range(int(rx * ry / 30)):
        x = int(cx + rng.uniform(-0.7, 0.7) * rx)
        y = int(cy + rng.uniform(-0.7, 0.7) * ry)
        if g.get(x, y) in "mlwK" and g.get(x + 1, y) in "mlwK":
            g.px(x, y, ";" if i % 2 else ":")
            if i % 3 == 0:
                g.px(x + 1, y, "-")


def lintel(g: G) -> None:
    g.rect(5, 4, 26, 10, ";")
    g.hline(6, 25, 4, "*")
    g.hline(5, 26, 5, "*")
    g.rect(5, 8, 26, 10, ":")
    g.hline(5, 26, 8, "-")
    g.hline(5, 26, 10, ",")
    g.hline(5, 26, 3, "%")
    g.vline(4, 4, 10, "%").vline(27, 4, 10, "%")
    g.px(5, 4, "%").px(26, 4, "%")
    g.hline(5, 26, 11, "%")
    # Worn carving: a row of notches.
    for x in range(9, 23, 3):
        g.px(x, 6, "-")


def tufts(g: G, pts) -> None:
    for x, y in pts:
        g.px(x, y, "Q").px(x + 1, y - 1, "h").px(x - 1, y, "q").px(x + 1, y, "q")


def buried_entrance() -> list[G]:
    buried = G()
    lintel(buried)
    mound(buried, 16, 19, 16, 12.5, seed=2)
    # Earth spilling over the lintel's middle.
    for x in range(10, 22):
        buried.px(x, 9, "m" if x % 3 else "l")
        buried.px(x, 10, "m")
    for x in range(13, 19):
        buried.px(x, 8, "n" if x % 2 else "m")
    tufts(buried, ((6, 17), (24, 14), (11, 26), (21, 27)))

    half = G()
    mound(half, 4, 21, 7, 10, seed=4)
    mound(half, 28, 20, 6, 10, seed=6)
    lintel(half)
    # Jambs and the dark under the lintel, earth still filling the foot.
    half.rect(5, 12, 8, 20, ":").vline(5, 12, 20, "%").vline(6, 12, 20, ";").vline(8, 12, 20, "%")
    half.rect(23, 12, 26, 20, ":").vline(23, 12, 20, "%").vline(24, 12, 20, ";").vline(26, 12, 20, "%")
    half.rect(9, 12, 22, 19, "_")
    half.hline(9, 22, 12, "N")
    mound(half, 16, 26, 13, 8, seed=7)
    for x in range(9, 23):
        if half.get(x, 19) == "_":
            half.px(x, 19, "l")
    tufts(half, ((3, 14), (28, 13)))

    dug = G()
    mound(dug, 2, 22, 5, 10, seed=9)
    mound(dug, 30, 21, 5, 10, seed=10)
    lintel(dug)
    dug.rect(5, 12, 8, 29, ":").vline(5, 12, 29, "%").vline(6, 12, 29, ";").vline(8, 12, 29, "%")
    dug.rect(23, 12, 26, 29, ":").vline(23, 12, 29, "%").vline(24, 12, 29, ";").vline(26, 12, 29, "%")
    for y in (18, 24):
        dug.hline(6, 7, y, "%").hline(24, 25, y, "%")
    dug.rect(9, 12, 22, 29, "_")
    dug.hline(9, 22, 12, "N")
    # Steps down into the barrow, darkening.
    for y, top, face in ((27, ";", ":"), (24, ":", "-"), (21, "-", ","), (18, ",", "@")):
        dug.hline(9, 22, y, top)
        dug.hline(9, 22, y + 1, face)
        dug.hline(9, 22, y + 2, "%")
    dug.hline(5, 26, 30, "l").hline(6, 25, 31, "m")
    dug.px(10, 30, "n").px(19, 31, "n").px(14, 31, ":")
    tufts(dug, ((2, 15), (29, 14)))
    return [buried, half, dug]


# ------------------------------------------------------------- flooded

def flooded() -> list[G]:
    """Black standing water over the flags; ripples drift between the two
    frames and a drip ring spreads."""
    frames = []
    ripples = [(3, 3, 5), (14, 5, 4), (24, 2, 3), (8, 10, 6), (19, 12, 5), (2, 17, 4),
               (12, 19, 5), (24, 18, 6), (6, 25, 5), (17, 27, 4), (26, 27, 3), (10, 30, 3)]
    for phase in (0, 1):
        g = G("<")
        for i, (x, y, ln) in enumerate(ripples):
            dx = (1 if i % 2 else -1) * phase
            y2 = y + (phase if i % 3 == 0 else 0)
            g.hline(x + dx, x + dx + ln - 1, y2, ">")
            g.px(x + dx + ln // 2, y2, "^")
            if ln > 4:
                g.hline(x + dx + 1, x + dx + ln - 2, y2 + 1, "$")
        # Drip ring.
        cx, cy = 21.5, 8.5
        rx, ry = (2.5, 1.2) if phase == 0 else (4.5, 2.2)
        for a in range(0, 360, 10):
            x = round(cx + math.cos(math.radians(a)) * rx)
            y = round(cy + math.sin(math.radians(a)) * ry)
            g.px(x, y, "^" if phase == 0 or 200 < a < 340 else ">")
        if phase == 0:
            g.px(21, 8, "^").px(22, 8, "^")
        frames.append(g)
    return frames


# --------------------------------------------------------------- traps

PLATE = (10, 9, 21, 20)


def plate_seam(g: G) -> None:
    x0, y0, x1, y1 = PLATE
    for x in range(x0 + 1, x1):
        g.px(x, y0, "-")
        g.px(x, y1, ",")
    for y in range(y0 + 1, y1):
        g.px(x0, y, "-")
        g.px(x1, y, ",")
    # Gaps where the seam is lost in grime.
    for x, y in ((13, y0), (19, y1), (x0, 15), (x1, 12)):
        g.px(x, y, ".")


def traps() -> list[G]:
    out = []

    hidden = G()
    plate_seam(hidden)
    out.append(hidden)

    found = hidden.copy()
    x0, y0, x1, y1 = PLATE
    for x in range(x0 - 2, x1 + 3):
        found.px(x, y0 - 2, "!" if x % 3 else "?")
        found.px(x, y1 + 2, "!" if x % 4 else "?")
    for y in range(y0 - 2, y1 + 3):
        found.px(x0 - 2, y, "!" if y % 3 else "?")
        found.px(x1 + 2, y, "!" if y % 5 else "?")
    # A chalk X at the plate's middle.
    found.line(14, 13, 17, 16, "?").line(17, 13, 14, 16, "?")
    out.append(found)

    slot = G()
    slot.hline(3, 28, 21, "_")
    slot.hline(3, 28, 22, "%")
    slot.hline(3, 28, 20, "%")
    slot.hline(3, 28, 23, ";")
    slot.px(2, 21, "%").px(29, 21, "%")
    out.append(slot)

    sprung = slot.copy()
    # A crescent blade swung up out of the slot.
    blade = """
    ..........44....
    .......4433.....
    .....4433211....
    ....433221......
    ...43321........
    ..4332..........
    ..4321..........
    .43321..........
    .4321...........
    .4321...........
    .4331...........
    4332............
    4321............
    4321............
    .....
    """
    sprung.stamp(blade, 8, 4)
    # Its arm and the hub in the slot.
    sprung.line(12, 18, 16, 21, "1").line(13, 18, 17, 21, "2")
    sprung.stamp("""
    .21.
    2331
    .11.
    """, 15, 19)
    sprung.px(4, 6, "?").px(6, 4, "?").px(3, 9, "?").px(9, 2, "?")
    out.append(sprung)

    holes = [(x, y) for y in (6, 14, 22) for x in (6, 14, 22)]
    holes = [(x + (2 if y == 14 else 0), y) for x, y in holes]
    down = G()
    for x, y in holes:
        down.stamp("""
        %%%
        _N_
        -;-
        """, x - 1, y)
    out.append(down)

    up = down.copy()
    spear = """
    .4.
    434
    .3.
    .2.
    .3.
    .2.
    .2.
    .1.
    """
    for x, y in sorted(holes, key=lambda p: p[1]):
        up.stamp(spear, x - 1, y - 6)
    out.append(up)

    darts = G()
    dart_holes = [(7, 17), (15, 17), (23, 17), (11, 23), (19, 23)]
    for x, y in dart_holes:
        darts.stamp("""
        -%%-
        %__%
        ;--;
        """, x - 1, y - 1)
    out.append(darts)

    fired = darts.copy()
    for x, y in ((8, 20), (16, 22), (24, 19), (12, 27), (20, 28)):
        fired.stamp("""
        R
        E
        w
        W
        3
        4
        """, x, y - 1)
        fired.px(x, y - 3, "?").px(x, y - 5, "?")
    out.append(fired)

    vent = G()
    vent.stamp("""
    ...%%%%%%...
    ..%1222221%.
    .%12_2_2_21%
    %12_2_2_2_21
    %1_2_2_2_2_1
    %12_2_2_2_21
    %1_2_2_2_2_1
    .%12_2_2_21%
    ..%1111111%.
    ...-;;;;;-..
    """, 10, 10)
    for x, y in ((9, 14), (8, 17), (22, 12), (23, 16), (14, 22), (19, 22)):
        vent.px(x, y, "j" if (x + y) % 2 else "q")
    out.append(vent)

    puff = vent.copy()
    rng = random.Random(4)
    blobs = ((15.5, 14.5, 3.0), (11.0, 13.0, 3.4), (20.5, 12.5, 3.2), (16.0, 9.0, 3.6),
             (23.5, 8.0, 2.4), (12.0, 5.5, 2.6), (18.5, 3.0, 2.2), (7.0, 9.5, 2.0))
    for y in range(H):
        for x in range(W):
            best = 9.0
            for bx, by, r in blobs:
                best = min(best, math.hypot((x + 0.5 - bx) / 1.15, y + 0.5 - by) / r)
            best += rng.uniform(-0.12, 0.12)
            if best < 0.45:
                puff.px(x, y, ")")
            elif best < 0.8:
                puff.px(x, y, "(")
            elif best < 1.0:
                puff.px(x, y, "[")
    out.append(puff)

    raised = G()
    # Lintel with a slot; the slab's edge peers out above the doorway.
    raised.rect(5, 5, 26, 9, ";")
    raised.hline(5, 26, 5, "*")
    raised.hline(5, 26, 4, "%")
    raised.vline(4, 5, 9, "%").vline(27, 5, 9, "%")
    raised.hline(6, 25, 9, "_")
    raised.hline(6, 25, 10, "-")
    raised.hline(6, 25, 11, ",")
    raised.hline(6, 25, 12, "$")
    # Grooves down both jambs.
    for x in (6, 25):
        raised.vline(x, 10, 31, "%")
        raised.vline(x + (1 if x == 6 else -1), 10, 31, "$")
    # Scrape marks on the threshold.
    raised.hline(8, 23, 31, "-")
    raised.px(10, 31, ",").px(17, 31, ",")
    out.append(raised)

    shut = G()
    shut.rect(5, 5, 26, 9, ";")
    shut.hline(5, 26, 5, "*")
    shut.hline(5, 26, 4, "%")
    shut.vline(4, 5, 9, "%").vline(27, 5, 9, "%")
    shut.hline(6, 25, 9, "%")
    # One massive block filling the doorway.
    shut.rect(6, 10, 25, 31, ":")
    shut.vline(6, 10, 31, "%").vline(25, 10, 31, "%")
    shut.vline(7, 10, 30, ";").hline(7, 24, 10, ";")
    shut.vline(24, 11, 31, "-").hline(7, 24, 31, "-")
    shut.vline(8, 11, 29, "*")
    for x, y in ((12, 15), (13, 16), (19, 22), (20, 23), (21, 23), (11, 26), (16, 13)):
        shut.px(x, y, "-")
    shut.line(14, 19, 17, 21, "-")
    # Dust shaken loose when it fell.
    shut.px(5, 31, ";").px(26, 30, ";").px(27, 31, "-").px(4, 30, "-")
    out.append(shut)

    ward = G()
    cx, cy = 15.5, 17.5
    for y in range(H):
        for x in range(W):
            d = math.hypot(x - cx, y - cy)
            if abs(d - 6.5) < 0.6:
                ward.px(x, y, "V")
            elif abs(d - 6.5) < 1.6:
                ward.px(x, y, "|")
            elif 1.6 <= abs(d - 6.5) < 3.0 and d > 4:
                ward.px(x, y, "{")
    # A sigil inside: an eye-and-cross mark.
    ward.stamp("""
    ...V...
    ..V}V..
    .V.}.V.
    V}}}}}V
    .V.}.V.
    ..V}V..
    ...V...
    """, 13, 14)
    for a in range(0, 360, 45):
        x = round(cx + math.cos(math.radians(a)) * 8.6)
        y = round(cy + math.sin(math.radians(a)) * 8.6)
        ward.px(x, y, "}")
    out.append(ward)

    broken_ward = G()
    for y in range(H):
        for x in range(W):
            d = math.hypot(x - cx, y - cy)
            if abs(d - 6.5) < 0.6:
                # Burnt out in places.
                ang = math.degrees(math.atan2(y - cy, x - cx)) % 360
                if 40 < ang < 80 or 200 < ang < 230:
                    continue
                broken_ward.px(x, y, "U" if ang % 90 < 60 else "u")
    broken_ward.stamp("""
    ...u...
    ..u.u..
    .u...u.
    u.UU..u
    .u...u.
    ..u.u..
    ...u...
    """, 13, 14)
    # A scorched crack through the seal and a wisp of smoke.
    broken_ward.line(10, 10, 15, 17, "%").line(15, 17, 21, 25, "%")
    broken_ward.line(11, 10, 16, 17, "$").line(16, 17, 22, 25, "$")
    broken_ward.stamp("""
    ./..
    ..//
    .//.
    //..
    .//.
    """, 21, 4)
    out.append(broken_ward)
    return out


# ------------------------------------------------------------- chalk

def chalk_marks() -> list[G]:
    marks = []

    arrow = G()
    arrow.line(9, 16, 22, 16, "!")
    arrow.line(9, 17, 21, 17, "?")
    arrow.line(22, 16, 18, 12, "!").line(22, 16, 18, 20, "!")
    arrow.px(19, 12, "?").px(19, 20, "?")
    marks.append(arrow)

    cross = G()
    cross.vline(16, 9, 23, "!").vline(15, 10, 22, "?")
    cross.hline(10, 22, 15, "!").hline(11, 21, 16, "?")
    marks.append(cross)

    circle = G()
    for a in range(0, 360, 6):
        x = round(15.5 + math.cos(math.radians(a)) * 6.5)
        y = round(15.5 + math.sin(math.radians(a)) * 6.0)
        circle.px(x, y, "!" if a % 48 else "?")
    marks.append(circle)

    skull = G()
    skull.stamp("""
    ...!!!!!...
    .!!.....!!.
    !.........!
    !..!!.!!..!
    !..!!.!!..!
    .!.......!.
    ..!..!..!..
    ..!.....!..
    ...!!!!!...
    ...!.!.!...
    """, 11, 10)
    skull.line(8, 22, 23, 26, "?").line(8, 26, 23, 22, "?")
    marks.append(skull)

    tally = G()
    for x in (10, 13, 16, 19):
        tally.line(x, 10, x + 1, 21, "!")
    tally.line(8, 19, 23, 12, "!")
    tally.px(22, 13, "?")
    marks.append(tally)

    ex = G()
    ex.line(9, 9, 22, 22, "!").line(10, 9, 23, 22, "?")
    ex.line(22, 9, 9, 22, "!")
    marks.append(ex)
    return marks


# ------------------------------------------------------------ sheets

def build() -> dict[str, Image.Image]:
    sheets = {
        "stuck_door": pairs(stuck_door()),
        "portcullis": pairs(portcullis()),
        "bricked_wall": pairs(bricked_wall()),
        "rubble": pairs(rubble(), [True, True, False]),
        "shaft": pairs(shaft()),
        "pit": pairs(pit()),
        "rope_anchor": pairs(rope_anchor(), False),
        "rope_up": pairs(rope_up(), False),
        "capstone": pairs(capstone()),
        "buried_entrance": pairs(buried_entrance()),
        # Animation: each frame twice so the pair layout holds.
        "flooded": [s for g in flooded() for s in (g.sprite(), g.sprite())],
        # Slabs fill the doorway; the ward fills the door; the rest are
        # small marks on the floor or wall and get an outline instead.
        "traps": pairs(traps(), [False] * 10 + [True] * 4),
    }
    out = {f"obstacles/{name}.png": strip(frames) for name, frames in sheets.items()}
    out["obstacles/chalk_marks.png"] = strip([g.sprite() for g in chalk_marks()])
    return out


# ----------------------------------------------------------- preview

def _under(key: str, state: int, art) -> Image.Image:
    tiles = Image.open(art / "spr_wall_tileset.png").convert("RGBA")
    floor = tiles.crop((0, 0, 32, 32))
    wall = tiles.crop((4 * 32, 0, 5 * 32, 32))
    doorway = tiles.crop((13 * 32, 0, 14 * 32, 32))
    grass = Image.open(art / "spr_grass_new.png").convert("RGBA").crop((0, 0, 32, 32))
    if key == "bricked_wall" or (key == "traps" and state in (6, 7)):
        return wall
    if key in ("stuck_door", "portcullis") or (key == "traps" and state in (10, 11)):
        return doorway
    if key == "buried_entrance":
        return grass
    if key == "traps" and state in (12, 13):
        base = floor.copy()
        base.alpha_composite(Image.open(art / "spr_door.png").convert("RGBA").crop((0, 0, 32, 32)))
        return base
    return floor


def preview(path: str = "/tmp/look/structures_obstacles.png", scale: int = 4,
            only: str | None = None, per_row: int = 8) -> None:
    """Every strip at `scale` on the tile it sits on, wrapped at `per_row`
    frames, with the same frames at 1x down the right."""
    from pathlib import Path

    art = Path(__file__).resolve().parent.parent.parent / "godot" / "art"
    sheets = build()
    rows = []
    for name, im in sheets.items():
        key = name.split("/")[-1][:-4]
        if only and key not in only.split(","):
            continue
        n = im.size[0] // 32
        paired = key != "chalk_marks"
        for start in range(0, n, per_row):
            rows.append((key, im, start, min(n, start + per_row), paired))
    gap = 6
    cell = 32 * scale + gap
    out = Image.new("RGBA", (per_row * cell + gap + per_row * 34 + 20, len(rows) * cell + gap),
                    (30, 26, 26, 255))
    for r, (key, im, a, b, paired) in enumerate(rows):
        for i in range(a, b):
            t = _under(key, i // 2 if paired else 0, art).copy()
            t.alpha_composite(im.crop((i * 32, 0, i * 32 + 32, 32)))
            out.alpha_composite(t.resize((32 * scale, 32 * scale), Image.NEAREST),
                                (gap + (i - a) * cell, gap + r * cell))
            out.alpha_composite(t, (per_row * cell + 14 + (i - a) * 34, gap + r * cell))
    out.save(path)
    print("preview:", path)


if __name__ == "__main__":
    import os
    import sys

    preview(sys.argv[1] if len(sys.argv) > 1 else "/tmp/look/structures_obstacles.png",
            only=os.environ.get("ONLY_SHEET"))
