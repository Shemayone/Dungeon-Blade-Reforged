"""What is only in the Wyrm's hall: the Wyrm asleep, the hoard under it,
and the old shaft that fell in.

The hoard has three shapes, so that a few of them side by side do not
repeat. The Wyrm asleep is two beats of one slow breath, on frames of 64
pixels like the rest of it (creatures_bosses.py), and drawn as large.

    cd tools/art && ONLY=wyrm_hall python3 build.py --extra
"""

from __future__ import annotations

import random

from PIL import Image

from bestiary import CLAW, Creature, tint
from creatures_bosses import CHEST, CROWN, SKULL
from pixel import strip
import structures_obstacles as stones
from structures_tomb import G, pairs

CUP = """
GGOOo
OGOoo
.OGo.
..O..
.oOo.
"""
HILT = """
....4
...O.
.o3O.
..o..
.W.o.
G....
"""
COLLAR = """
.oGGo.
O....O
G....o
.OROo.
"""


def crust(seed: int, bumps: list[tuple[int, int, int]]) -> G:
    """Coin run together into one low mound: black at the foot, tarnished
    above, and here and there one that still catches the light. `bumps`
    are its humps, as middle, half width and height."""
    rng = random.Random(seed)
    g = G()
    for x in range(1, 31):
        rise = max(h * max(0.0, 1 - ((x - cx) / rx) ** 2) ** 0.5 for cx, rx, h in bumps)
        if rise < 1:
            continue
        # The near edge is round too, so that it lies on the floor.
        foot = 25 + round(4 * max(0.0, 1 - ((x - 15.5) / 15) ** 2) ** 0.5)
        top = round(25 - rise) + rng.choice((0, 0, 1))
        for y in range(top, foot + 1):
            depth = (y - top) / max(1, foot - top)
            roll = rng.random()
            if y == top:
                c = "G" if roll < 0.12 else "O" if roll < 0.7 else "o"
            elif depth < 0.3:
                c = "O" if roll < 0.14 else "o" if roll < 0.75 else "%"
            elif depth < 0.65:
                c = "o" if roll < 0.22 else "%" if roll < 0.8 else "K"
            else:
                c = "%" if roll < 0.18 else "K" if roll < 0.7 else "k"
            g.px(x, y, c)
    # The rims of coins lying flat in the crust.
    for _ in range(9):
        x, y = rng.randint(3, 26), rng.randint(14, 26)
        if all(g.get(x + i, y + j) != "." for i in (0, 2) for j in (-1, 1)):
            g.part("oOo\nk%k", x, y)
    return g


def hoard() -> list[G]:
    a = crust(3, [(12, 11, 11), (22, 8, 7)])
    a.part(CUP, 18, 14)
    a.part(HILT, 6, 12)
    b = crust(8, [(9, 8, 7), (20, 11, 12)])
    b.part(COLLAR, 17, 16)
    b.part("4\n3\nR", 8, 15)
    c = crust(14, [(15, 14, 8), (25, 5, 5)])
    c.part(HILT, 16, 12)
    c.part("GGO\nOoo", 8, 20)
    out = []
    for g in (a, b, c):
        # Loose ones at the foot of the heap.
        for x, y in ((2, 28), (28, 27), (20, 30)):
            g.part("GO\noo", x, y)
        g.ink("k")
        g.shadow()
        out.append(g)
    return out


def old_shaft() -> list[stones.G]:
    """Earth and stones heaped to the roof, with a little grey light
    coming down round the plug onto the top of the heap."""
    g, low = stones.G(), stones.G()
    stones.heap(g, 16, 12, 9, 9, seed=6)
    stones.heap(low, 16, 21, 15, 10.5, seed=11)
    for y in range(32):
        for x in range(32):
            if low.get(x, y) != ".":
                g.px(x, y, low.get(x, y))
    rng = random.Random(4)
    # Earth over the stones, in clods, darker toward the floor.
    for _ in range(46):
        x, y = rng.randint(2, 28), rng.randint(7, 30)
        for i, j in ((0, 0), (1, 0), (2, 0), (0, 1), (1, 1)):
            if g.get(x + i, y + j) != ".":
                g.px(x + i, y + j, "w" if y > 19 or j else "l")
    out = stones.drop_shadow(g)
    for x in range(7, 26):
        for y in range(0, 12):
            if out.get(x, y) in ".$" and (x + y) % 2 and x - 7 >= y // 3 and 25 - x >= y // 3:
                out.px(x, y, "?" if y < 3 else "/")
    return [out]


def asleep(beat: int) -> Creature:
    """Curled on its bed with its head on its tail and the crown still on.
    The cold fire is banked, and brightens as it breathes in."""
    f = Creature()
    up = 1 - beat
    # The far wing folded down over the back.
    f.bone((12, 44), (22, 26 + up), (40, 34 + up), far=True)
    f.bone((22, 26 + up), (47, 42 + up), far=True)
    for x in range(20, 45):
        top = 28 + up + max(0, (x - 24) // 2)
        for y in range(top, top + 12):
            f.stamp(x, y, "K" if (x + y) % 7 == 0 else "r" if (x - y) % 5 else "R")
    f.stroke("kIik", (22, 26 + up), (30, 44))
    f.stroke("kIik", (22, 26 + up), (39, 45))
    # The barrel of the ribs, and what is left burning behind them.
    glow = """
        ...xx
        .xxXXxx
        xXXXXXXx
        .xXXXXx
        ...xx
    """
    f.stamp(16, 42 + up, glow if beat else tint(glow, "X", "x"))
    f.stamp(6, 35 + up, tint(CHEST, "4F", "FI"))
    f.stamp(3, 47, CLAW)
    # The tail, all the way round in front of it.
    f.stroke("kIiwk", (6, 42), (3, 48), (4, 55), (10, 59), (24, 60), (42, 60), (54, 59), (59, 55), (58, 49))
    for x in range(8, 56, 5):
        f.stamp(x, 57 - (x % 2), ".F\nFIi")
    # Its head laid down on it, the jaws together and no light in the eye.
    skull = tint(SKULL, "XY4", "kkF")
    f.stamp(30, 37 + up, CROWN)
    f.stamp(33, 53 + up, ".i.Ii.Ii.Ii.Ii.Ii.I\n.iIIiIIIiIIIIiIIIiIi\n..iiiiiiwiiwwwwww")
    f.stamp(31, 40 + up, skull)
    return f


def build() -> dict[str, Image.Image]:
    return {
        "creatures/lich_dragon_asleep.png": strip([asleep(0).sprite(), asleep(1).sprite()]),
        "structures/hoard.png": strip(pairs(hoard())),
        "structures/old_shaft.png": strip(stones.pairs(old_shaft())),
    }
