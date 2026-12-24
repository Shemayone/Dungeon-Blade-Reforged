"""The six dead of `data/barrow_dead.ron`, in the manner of `beasts.py`: the
hound, the bowman, the walker in its cairn, the keener, the burnt man and
the guard behind his shield. `heroes_build.py` makes their sheets."""
import math
import random

import heroes
from beasts import CLAW, SKULL, bones, press, ribcage
from heroes import FIRE, FIRES, GOLD, HEX, Fig, belt, fist_at, held, keys

HOUND = """
..45..............
.3456.............
.234566...........
..23455667........
.2234kk55667......
1223kkGk4556667...
12234kkk4455667766
.1223344kk4455k677
..1122kkbkkb4kkk7.
...1kkkkkkkkkkk...
...112kbkbkbkb....
....11223344556...
......112233445...
"""
HOUND_OPEN = """
..45..............
.3456.............
.234566....5667...
..23455667556677..
.2234kk5556667k7..
1223kkGk44556kk6..
12234kkk445kbkb...
.1223344kkkb.kk...
..1122kkRRk.......
...1kkkRRrkk......
....12kkrrkbkbk...
.....1223kkkkk45..
......1122334455..
........11223344..
"""


def paw(f, part, pts, bias):
    bones(f, part, pts, bias, .86)
    x, y = pts[-1]
    for k in range(3):
        f.limb(part + "t", [(x - .6, y + .3 + .4 * k, .9), (x + 2.8, y + .8 + .4 * k, .7), (x + 4.8 - .7 * k, y + 1.3 + .3 * k, .4)], "bone", (part + "t",), bias=bias + .05, line=1)


def barrow_hound():
    """At its master's feet, and up off them."""
    f = Fig(141)
    up = heroes.KIT.strike
    # the tail, joint by joint
    for k, (x, y) in enumerate(((12.6, 31), (9.8, 29.4), (7.4, 26.8), (5.8, 23.6), (5.4, 20.2))):
        f.lump("mane", x, y, 1.8 - .2 * k, 1.6 - .16 * k, "bone", bias=-.02)
    paw(f, "farleg", ((18, 34), (24.6, 41.6), (21, 48), (23.6, 57)), -.20)
    paw(f, "fararm", ((38, 34), (45, 41), (47, 48), (52, 53)) if up else ((38, 34), (41.6, 42), (40.6, 49), (43.6, 57)), -.18)
    # the barrel of the ribs, dark inside
    f.limb("body", [(20, 34, 3), (27, 36, 6), (34, 35.6, 7.2), (38, 33, 4)], "black", (), bias=-.28)
    for k in range(8):
        x = 23 + 2.5 * k
        r = (4.6, 6, 7.2, 8.2, 8.8, 8.8, 8, 6.4)[k]
        f.limb("ribs", [(x + .8, 29.4 - .2 * k, .7), (x - 1.6, 30 + r * .6, .8), (x + .8, 30.4 + r, .6)], "bone", ("body", "ribs"), bias=-.02 + .02 * k, line=1)
    f.limb("ribs", [(27, 39.6, .6), (35, 41.6, .9), (42, 38, 1)], "bone", ("body", "ribs"), bias=.06, line=1)
    # the spine, every knob of it
    f.limb("spine", [(14, 31.4, 1.6), (21, 29.4, 1.5), (30, 28.4, 1.5), (39, 27, 1.7), (44, 22.6, 1.6)], "bone", (), bias=.02)
    for k in range(9):
        x = 16.4 + 2.9 * k
        f.limb("knob", [(x, 29.6 - .35 * k, .9), (x - .8, 27 - .35 * k, .5)], "bone", ("spine", "knob"), bias=.12, line=1)
    f.lump("hip", 17, 33.4, 4, 3.2, "bone", .5, bias=.0)
    f.shade(16.6, 33.6, 1.3, 1.2, -.6, 0, "hip")
    paw(f, "leg", ((17, 34.6), (22, 42.6), (14.6, 48.6), (16.6, 57)), .04)
    f.limb("blade", [(37, 28, 1.6), (40.6, 34.6, 2.6)], "bone", (), bias=.08)
    paw(f, "arm", ((40.4, 34.6), (48.6, 37), (53, 43), (58, 45)) if up else ((40.4, 34.6), (36.6, 42.6), (38.6, 49.6), (37.6, 57)), .10)
    # what is left of a rough coat
    f.fur("coat", [(34, 27.4, 1.6), (38.6, 25.4, 2), (42, 22.4, 1.8)], "fur", ang=2.4, spread=.5, length=5.4, w=.8, bias=-.02)
    f.fur("coat2", [(13.6, 31, 1.4), (17, 30, 1.5)], "fur", ang=2.2, spread=.5, length=4.4, w=.8, bias=-.04)
    # the collar
    f.limb("collar", [(40.4, 20.6, 1.2), (43.4, 24.6, 1.4), (47.4, 26.6, 1.1)], "gold", (), bias=.04)
    f.dot(43, 27, HEX["gold"][6]); f.dot(43, 28, HEX["gold"][3])
    k = {**keys("bone"), "k": "0c070b", "G": "ffb04a", "b": HEX["bone"][7], "R": HEX["red"][4], "r": HEX["red"][2]}
    f.art(42, 11, HOUND_OPEN if up else HOUND, k, "head")
    return f


def barrow_bowman():
    """Yew, and a new string."""
    f = Fig(143)
    up = heroes.KIT.strike
    for k, (x, y) in enumerate(((12, 9), (15, 6.6), (18, 8))):                     # the quiver at the shoulder
        f.limb("shaft", [(21 + k, 24, .55), (x + 1, y + 3, .55)], "bone", (), bias=.06, line=1)
        f.limb("fletch", [(x + 2, y + 5, 1.1), (x + .4, y, 1)], "red" if k != 1 else "bone", (), bias=.04, line=1)
    f.limb("quiver", [(17.6, 15, 2.6), (22.6, 29, 3), (25, 36, 2.4)], "moss", (), bias=-.06)
    f.cloth("cape", [(20, 20), (14, 31), (11, 43), (9, 52)], [(31, 20), (27, 31), (23, 43), (20, 54)], "moss", 3.2, .2, bias=-.10, ragged=.32, sway=.5)
    for p, pts, b in (("farleg", ((35, 39.6), (43, 46.6), (42.6, 57.4)), .06), ("leg", ((27.6, 39.6), (21.6, 48), (16, 57.4)), -.02)):
        bones(f, p, pts, b)
        x, y = pts[-1]
        f.limb(p + "b", [(x, y - 7, 2.4), (x, y, 2)], "leather", (p,), bias=b)
        f.limb(p + "t", [(x - 1, y + .8, 1.6), (x + 5.4, y + 1.6, 1.1)], "leather", (p + "b",), bias=b + .04)
        for j in (5.6, 2.8):
            f.stroke([(x - 2.4, y - j), (x + 2.4, y - j + 1)], -.34, .4, p + "b")
    ribcage(f, 31.4, 20.6, 6, 7.2)
    f.limb("hip", [(26.4, 37.6, 1.8), (31.4, 40, 1.7), (36.8, 37.4, 1.8)], "bone", (), bias=.0)
    f.cloth("rag", [(25.6, 37.6), (24, 43), (25, 50)], [(37, 37.6), (38.6, 43), (34, 49)], "moss", 3.2, .1, bias=-.02, ragged=.3)
    belt(f, [(25.4, 37, 1.1), (31, 38.8, 1.2), (37.4, 36.8, 1.1)], "leather", bias=.12)
    f.limb("strap", [(24.4, 20, 1), (31, 29, 1), (37, 36.4, 1)], "leather", ("body",), bias=.14, line=2)
    f.dot(31, 28, HEX["gold"][5]); f.dot(31, 29, HEX["gold"][3])
    x, y = fist_at()
    bones(f, "far", ((39.4, 21.8), ((39.4 + x) / 2 + .6, 26 if not up else (21.8 + y) / 2 + 1.4), (x - 1, y)), .12)
    f.limb("guardarm", [((39.4 + x) / 2 + 1.6, 28 if not up else y + 1.4, 2), (x - 2, y - .4, 1.7)], "leather", ("far",), bias=.06)
    held(f, "bow")
    f.art(round(x) - 2, round(y) - 2, "4566\n34k6\n4566\n34k5\n.456", {**keys("bone"), "k": "18110f"}, "fist")
    if up:                                                        # the string hand, back by the jaw
        bones(f, "arm", ((22.4, 22), (24, 28.6), (35, 22.6)), .02)
        f.art(33, 20, "4556.\n34556\n4.455\n.445.", keys("bone"), "hand")
    else:
        bones(f, "arm", ((22.4, 22), (15.6, 30.6), (19, 38.6)), .0)
        f.art(17, 38, "2345.\n234556\n3.4.5.\n3.4..5\n.3.4.5", keys("bone"), "hand")
    f.limb("neck", [(33, 15.6, 1.2), (31.8, 20, 1.3)], "bone", (), bias=-.12)
    f.art(27, 2, SKULL, {**keys("bone"), "k": "0c070b", "g": "5a7a30", "G": "d8f08a"}, "head")
    # a hood, fallen half off
    f.limb("hood", [(35, 2.4, 1.3), (29, 1.8, 2.6), (25.4, 6, 3), (24.6, 12, 3), (26, 18.6, 3.6)], "moss", (), bias=.0)
    f.limb("hood", [(24, 20.4, 2.6), (31, 21.4, 2.2), (37.6, 19.4, 1.8)], "moss", ("hood",), bias=.04)
    f.stroke([(28, 2.6), (26, 8), (26, 16)], -.3, .6, "hood")
    return f


def rock(f, x, y, r, k, bias=0., rng=random.Random(7)):
    """One stone of the cairn, flat on top, with moss in its lee."""
    p = "rock%d" % k
    t = rng.uniform(-.5, .5)
    f.lump(p, x, y, r * rng.uniform(1.05, 1.3), r * rng.uniform(.74, .92), "stone", t, bias=bias)
    f.stroke([(x - r * .7, y - r * .2), (x, y + r * .1), (x + r * .8, y - r * .35)], -.2, .4, p)
    f.stroke([(x - r * .5, y - r * .55), (x + r * .5, y - r * .62)], .22, .45, p)
    if k % 3 == 0:
        f.lump(p + "m", x - r * .3, y - r * .62, r * .6, r * .24, "moss", t, bias=.04, line=1)


def cairn_walker(bare=False):
    """It did not wait to be dug out. `bare`: the stones knocked off it."""
    f = Fig(145)
    up = heroes.KIT.strike
    rng = random.Random(145)
    c = "bog"
    f.limb("farleg", [(36, 42, 5.4), (41, 49, 4.4), (41, 57, 3.4)], c, (), bias=-.12)
    f.limb("farleg", [(41, 57.8, 2.6), (47.4, 59.2, 1.6)], c, (), bias=-.08)
    f.limb("leg", [(26, 43, 5.6), (21, 50, 4.6), (19.4, 57, 3.4)], c, (), bias=-.06)
    f.limb("leg", [(19.4, 58, 2.6), (26, 59.4, 1.6)], c, (), bias=.0)
    f.limb("body", [(27, 21, 9), (30, 29, 12), (31, 37, 11), (31, 42, 8)], c, (), bias=-.2, gain=.8)
    if up:
        f.limb("far", [(41, 25, 5), (48.6, 19, 4), (54, 12, 2.8)], c, (), bias=-.02)
        f.limb("arm", [(20, 25, 5.4), (11.4, 20, 4.2), (6.6, 12, 2.8)], c, (), bias=-.10)
        f.art(51, 3, CLAW, keys(c), "claw")
        f.art(3, 4, "..5....\n5.5..6.\n5.45.6.\n.4456.6\n.344566\n..3456.\n...445.", keys(c), "clawn")
        arms = ((45, 22, 3.8), (50, 16, 2.8), (15, 23, 4), (9.6, 16.6, 2.8))
    else:
        f.limb("far", [(41, 25, 5), (48, 33, 4.2), (48.6, 42, 3)], c, (), bias=-.04)
        f.limb("arm", [(20, 25, 5.4), (12.6, 34, 4.4), (12.6, 44, 3)], c, (), bias=-.10)
        f.art(46, 42, "345566\n345567\n3.45.6\n3.4.56\n.3.4.5", keys(c), "claw")
        f.art(10, 44, "234556\n234556\n2.34.5\n2.3.45\n..3.4.", keys(c), "clawn")
        arms = ((46, 29, 3.8), (49, 36, 3.2), (14.6, 30, 4.2), (11.6, 38, 3.4))
    # the wall of it, laid course on course
    course = [(24, 44, 3.6), (31, 45.6, 3.8), (38, 43.6, 3.6), (21, 39, 4), (28, 40, 4.2), (35.6, 39.6, 4), (41.6, 38, 3.4),
              (20, 33.4, 4), (27, 34.4, 4.2), (34.6, 34, 4.4), (41.4, 32.4, 3.8), (21, 27.6, 4.2), (28.4, 28.4, 4),
              (35, 27.6, 4), (41.4, 26, 4), (18.6, 21.4, 4.4), (40.6, 20.4, 4)]
    for k, (x, y, r) in enumerate(course):
        if k in (8, 13) or (bare and k not in (0, 2, 6, 15)):     # where a man shows through
            continue
        rock(f, x, y, r, k, -.06 + .006 * k, rng)
    for x, y in ((27, 33), (28, 35), (35, 28), (36, 29)):
        f.dot(x, y, HEX["bone"][5])
    f.stroke([(24.6, 33), (29.4, 32.4)], -.3, .5, "body"); f.stroke([(24.8, 35.8), (29.6, 35)], -.3, .5, "body")
    for k, (x, y, r) in enumerate(arms[:1] if bare else arms):
        rock(f, x, y, r, 30 + k, .0, rng)
    if up:                                                        # and some of it is let go
        for k, (x, y, r) in enumerate(((58, 24, 2.2), (59, 36, 1.8), (4, 28, 2), (55, 46, 2), (14, 5, 1.8), (45, 5, 2))):
            rock(f, x, y, r, 50 + k, .06, rng)
    f.lump("cap", 30, 7.6, 7.6 - 1.4 * bare, 3.6, c if bare else "stone", -.10, bias=.02)
    f.art(23, 8, """
..223344555...
.22334455566..
.12233445556..
12233445k5566.
1223kkk4kkk56.
122kkwk4kwkk6.
122kkkk5kkk5..
.12233k4k455..
.112k33445k6..
.112kkkkkkk5..
..11kbkbkbk...
...112kkk45...
....1223345...
""", {**keys(c), "k": "0c0a0a", "w": "f0e08a", "b": HEX["bone"][5]}, "head")
    if bare:                                                      # ribs, where the stones had pressed
        for k in range(5):
            y = 23 + 3.4 * k
            f.limb("rib", [(23.4, y + .6, .8), (30, y + 2, .9), (38, y - .2, .8)], "bone", ("body", "rib"), bias=-.08, line=1)
        f.stroke([(24, 11), (27, 7.6), (33, 6.4), (37, 9)], -.3, .6, "cap")
        return f
    rock(f, 24.6, 9, 3.6, 60, .0, rng); rock(f, 35.6, 8, 3.8, 61, .06, rng); rock(f, 30, 5.6, 4.2, 63, .08, rng)
    rock(f, 23, 18.6, 3.4, 64, .0, rng); rock(f, 36, 19, 3.2, 66, .04, rng)
    for x, y in ((27, 22), (29, 23), (32, 22), (33, 24)):                        # earth between them
        f.dot(x, y, HEX["leather"][3])
    return f


def keener():
    """Paid to weep, and not yet told to stop."""
    f = Fig(147)
    up = heroes.KIT.strike
    f.cloth("robe", [(23, 24), (18, 40), (11.6, 60)], [(38.6, 24), (43, 42), (47.6, 60)], "iron", 7, .1, deep=.34, bias=-.06, ragged=.16, sway=.5)
    f.cloth("front", [(28.6, 34), (27, 47), (25, 60)], [(35, 34), (36.6, 47), (37.6, 60)], "black", 2.6, .1, bias=.0, ragged=.16)
    f.limb("body", [(31, 22, 6.4), (31, 29, 6), (31, 35, 5.6)], "iron", (), bias=-.12)
    f.limb("rope", [(25.4, 34.6, 1), (31, 36.4, 1.1), (36.8, 34.4, 1)], "bone", (), bias=.02)
    f.limb("rope", [(33, 36.4, .8), (34, 43, .8), (33.4, 48, .6)], "bone", (), bias=.0)
    if up:                                                        # her arms flung out, her head back
        f.cloth("sleeve", [(38, 21), (44, 23), (50, 28)], [(40, 18), (47, 13.4), (53, 11)], "iron", 2.4, .2, bias=.0, ragged=.2)
        f.cloth("sleeven", [(24, 21), (17, 24), (10.6, 29)], [(22, 18), (14, 13.6), (8, 11)], "iron", 2.4, .2, bias=-.08, ragged=.2)
        f.limb("far", [(46, 14.8, 1.8), (53, 8.6, 1.4)], "corpse", (), bias=.04)
        f.limb("arm", [(15, 14.8, 1.8), (8, 8.6, 1.4)], "corpse", (), bias=-.04)
        f.art(50, 1, CLAW, keys("corpse"), "claw")
        f.art(3, 2, "..5....\n5.5..6.\n5.45.6.\n.4456.6\n.344566\n..3456.\n...445.", keys("corpse"), "clawn")
    else:
        f.cloth("sleeven", [(21, 23), (15, 31), (16, 41)], [(27, 22), (24, 29), (25.6, 39)], "iron", 2.6, .2, bias=-.04, ragged=.12)
        f.cloth("sleeve", [(36, 22), (37, 29), (36, 39)], [(41, 23), (47, 31), (46, 41)], "iron", 2.6, .2, bias=.02, ragged=.12)
        f.limb("arm", [(20.6, 32, 2), (27, 24.6, 1.6)], "corpse", (), bias=-.02)
        f.limb("far", [(43, 32, 2), (37.6, 24.6, 1.6)], "corpse", (), bias=.08)
    hx, hy = (0, 0) if up else (0, 2)
    f.limb("mane", [(28 + hx, 5 + hy, 5), (23.6, 16, 4), (22, 28, 3), (19.6, 40, .6)], "black", (), bias=.10)
    f.lump("shawl", 31.4 + hx, 9.6 + hy, 8.8, 9.4, "iron", 0, bias=.04)
    f.limb("shawl", [(24.6, 17, 2.6), (24, 21, 3.4), (27.6, 25.6, 3.2), (31.6, 30, 1.2)], "iron", ("shawl", "body"), bias=-.02)
    f.limb("shawl", [(38, 17, 2.4), (38.6, 21, 3.2), (35.4, 25.6, 3), (31.8, 30, 1.2)], "iron", ("shawl", "body"), bias=.06)
    f.stroke([(26, 3 + hy), (24, 11 + hy), (25, 20)], -.3, .6, "shawl")
    f.art(26, 3 + hy, """
...3445566.
..344556667
.3344555666
.3kkk455kk6
3kkwkk4kwkk
34kkk455kk6
.3w455566w.
.3w45k5k5w.
..w4kkkk5w.
..3kkkkkk6.
..3kkrrkk6.
..3kkrrkk5.
...3kkkk5..
...344455..
....3445...
""", {**keys("corpse"), "k": "0a070d", "w": "bfe4ee", "r": HEX["red"][2]}, "head")
    for x, y0, n in ((26, 7, 20), (25, 10, 21), (37, 9, 14), (38, 12, 12)):        # hair let down for it
        for k in range(n):
            f.dot(x - (k // 6 if x < 30 else -(k // 6)), y0 + hy + k, HEX["black"][2 if k % 4 else 4], "strand")
    if not up:                                                   # her fingers at her cheeks
        f.art(24, 17, ".5..\n.45.\n3455\n3445\n.344", keys("corpse"), "handn")
        f.art(36, 17, "..6.\n.56.\n5566\n4556\n455.", keys("corpse"), "hand")
    return f


COAL = """
..R..S.R..
.RSRSYSR..
R.SYSRSYR.
.RSRSSYSR.
..RSYSRR.R
.R.RSRSR..
"""


def pyre_dead(out=False):
    """Taken off the fire too soon. `out`: and put out."""
    f = Fig(149)
    up = heroes.KIT.strike
    ember = lambda pts, w=.7, p="crack": f.limb(p, [(x, y, w) for x, y in pts], "black" if out else "auburn", ("body", "arm", "far", "leg", "farleg", p), bias=-.2 if out else .34, line=0)
    if not out:
        f.art(17, 7, FIRE, FIRES, "fire", True); f.art(12, 14, FIRE, FIRES, "fire", True); f.art(22, 3, FIRE, FIRES, "fire", True)
    f.limb("farleg", [(35.4, 39, 4), (42, 47, 3), (41.6, 57, 2.2)], "black", (), bias=-.10)
    f.limb("farleg", [(41.6, 58, 1.8), (48, 59.2, 1.1)], "black", (), bias=-.04)
    f.limb("body", [(28.6, 20, 7.4), (31, 25, 8.4), (32, 31, 5.8), (31, 38, 6)], "black", (), bias=-.06, gain=.95)
    f.swell("body", 27, 23.6, 4.6, 3.8, .1, .0); f.swell("body", 36, 24.6, 4.4, 3.8, -.1, .08)
    f.limb("leg", [(27.4, 39, 4.4), (21, 47, 3.4), (18.4, 57, 2.4)], "black", (), bias=-.04)
    f.limb("leg", [(18.4, 58, 2), (25, 59.2, 1.2)], "black", (), bias=.02)
    # the ribs, and what is still alight behind them
    f.lump("hole", 32, 27.4, 5.2, 5.6, "black" if out else "auburn", .1, bias=-.3 if out else .10)
    if not out:
        f.art(27, 25, COAL, {"R": "c0302a", "S": "ee7034", "Y": "ffe08a"}, "coal", True)
    for k in range(4):
        y = 23 + 2.7 * k
        f.limb("rib", [(26, y + .4, .8), (31.4, y + 1.6, .8), (38, y - .4, .8)], "black", ("body", "rib"), bias=.16, line=0)
    ember([(24, 34), (28, 36.4), (29, 40)]); ember([(36, 34.4), (34, 38)])
    ember([(25, 42), (22.4, 47), (20, 50)]); ember([(20.4, 50), (18.6, 55)], .6)
    ember([(38, 42), (41.6, 48), (41, 54)])
    f.cloth("rag", [(25.4, 37), (24, 43), (25, 50)], [(37.4, 37), (39, 43), (35, 49)], "umber", 3, .1, bias=-.14, ragged=.4)
    # the arms, open for you
    if up:
        f.limb("far", [(39, 22.4, 3.8), (47, 18, 2.9), (53.4, 11, 2)], "black", ("body",), bias=.04)
        f.limb("arm", [(21, 22.6, 4), (30, 33, 3.2), (42, 34, 2.4), (50, 30, 2)], "black", (), bias=.08)
        ember([(42, 21), (47, 17.4), (52, 12.6)]); ember([(24, 27), (31, 33), (40, 34)])
        f.art(50, 2, CLAW, keys("black"), "claw")
        f.art(48, 25, "34....6.\n.4556667\n3455667.\n34556667\n.3455.67\n..34556.", keys("black"), "clawn")
    else:
        f.limb("far", [(39, 22.4, 3.8), (46.4, 28, 2.9), (52, 26, 2)], "black", ("body",), bias=.04)
        f.limb("arm", [(20.6, 22.6, 4), (14, 31, 3.1), (14.4, 40, 2.2)], "black", ("body",), bias=-.02)
        ember([(42, 24.4), (46.4, 28.4), (51, 26.4)]); ember([(18, 25), (14.4, 31), (14.6, 38)])
        f.art(49, 17, CLAW, keys("black"), "claw")
        f.art(12, 40, "2345..\n.34556\n3.34.5\n3.4.5.\n.3.4.5", keys("black"), "hand")
        for x, y in () if out else ((13, 45), (17, 44), (55, 18), (50, 19)):
            f.dot(x, y, "ee7034")
    f.limb("neck", [(32.6, 15, 2.4), (31, 20, 3)], "black", ("body",), bias=-.04)
    ember([(33, 16), (32, 20)], .6)
    f.art(27, 3, """
...2334455...
..233445566..
.2334S455667.
.233SR4455666
2233445S56677
122kkk55Skk67
22kYYk4kYYk6.
22kkYk5kkYk6.
.1223k4k455..
.112k33S45k..
.11kkkkkkkk..
.11kRSYSRSk..
..1kbSbYbkk..
..12kkkkkk...
...1223345...
....11233....
""", {**keys("black"), "k": "09060a", "b": HEX["bone"][4],
          **(dict(Y="b8c4c8", S="2a2228", R="1c161c") if out else dict(Y="ffe08a", S="ee7034", R="c0302a"))}, "head")
    return f


def oathman(bare=False):
    """All there is to see: a helm, a shield, two feet. `bare`: the shield split."""
    f = Fig(151)
    up = heroes.KIT.strike
    f.cloth("cape", [(21, 19), (14, 32), (10, 46), (8, 58)], [(35, 19), (31, 34), (28, 48), (24, 60)], "blue", 4.4, .1, bias=-.12, ragged=.24, sway=.5)
    bones(f, "farleg", ((35, 40), (42.6, 47), (42, 57)), .02)
    bones(f, "leg", ((27.4, 40), (21.6, 48.6), (18, 57)), -.04)
    for p, x in (("farboot", 42), ("boot", 18.2)):
        f.limb(p, [(x, 50, 2.7), (x, 57, 2.2)], "iron", (), bias=.04)
        f.limb(p, [(x - .6, 58, 1.9), (x + 6.4, 59.2, 1.2)], "leather", (p,), bias=.04)
        f.stroke([(x + .6, 50), (x + .4, 56)], .3, .4, p)
    f.limb("body", [(31, 21, 7.4), (31.2, 27, 8), (31, 34, 6.4), (31, 38, 6.4)], "iron", (), bias=-.06, gain=.8)
    for y in range(17, 42):
        for x in range(22, 42):
            if (x + 2 * (y % 2)) % 4 < 2:
                f.shade(x, y, .8, .8, -.26, 0, "body")
    f.cloth("skirt", [(25, 36), (23, 42), (22, 48)], [(37.4, 36), (40, 42), (41, 48)], "iron", 5, 0, deep=.22, bias=-.02, ragged=.25)
    belt(f, [(24.6, 36.4, 1.4), (31, 38.2, 1.5), (38, 36.2, 1.3)], "leather", bias=.10)
    f.art(33, 36, ".cd.\ncRSe\n.de.", {**GOLD, "R": HEX["blue"][4], "S": HEX["blue"][6]})
    x, y = fist_at()
    if up:                                                       # the whole of him goes in behind it
        f.limb("far", [(24, 21, 3.4), (17, 19, 2.8), (12, 14, 2)], "iron", (), bias=-.04)
        f.limb("haft", [(6, 18, .9), (26, 5, .9)], "leather", (), bias=.10)
        f.blade(24, 6.4, 37, -2, 1.7, 6)
        f.art(9, 12, "4556\n34k6\n4556\n.456", {**keys("bone"), "k": "18110f"}, "fist")
        sx, sy = 43, 28
    else:
        bones(f, "far", ((39.6, 21.6), (46.6, 26.6), (45, 31)), .10)
        held(f, "spear")
        f.art(42, 30, "4566\n34k6\n4566\n34k5\n.456", {**keys("bone"), "k": "18110f"}, "fist")
        sx, sy = 23.6, 32
    f.limb("pauld", [(35.8, 20.6, 2.4), (40, 21, 3.2), (43, 24, 2.2)], "iron", (), bias=.08)
    f.limb("neck", [(33, 15.6, 1.4), (31.8, 20, 1.6)], "bone", (), bias=-.12)
    f.fur("collar", [(23, 20, 2.2), (30, 21, 2.4), (37, 19.6, 2)], "fur", ang=1.6, spread=.4, length=4, w=.9, bias=.0)
    f.art(27, 3, SKULL, {**keys("bone"), "k": "0c070b", "g": "3a78a8", "G": "bfeaff"}, "head")
    # a plain old helm with a bar down the nose
    f.lump("helm", 32.4, 6.6, 7.8, 6.6, "iron", 0, bias=.06)
    f.limb("brim", [(24.8, 9.8, 1.2), (32, 11, 1.3), (40, 9.4, 1.1)], "gold", (), bias=.0)
    f.limb("ridge", [(26, 2.8, .7), (32.6, .6, .9), (39.4, 4.4, .7)], "gold", ("helm",), bias=.02, line=1)
    f.limb("bar", [(35.4, 10.6, 1), (35.8, 15.4, .9)], "iron", (), bias=.16)
    f.limb("cheek", [(26.4, 11, 1.8), (27, 17, 1.4)], "iron", (), bias=.0)
    if bare:                                                     # the grip and a board of it, still in his hand
        ax, ay = (43, 28) if up else (18, 38)
        if up:
            f.limb("near", [(37, 22, 3.2), (42, 26, 2.4), (ax, ay, 1.8)], "iron", (), bias=.06)
        else:
            f.limb("near", [(23, 21.6, 3.6), (18, 30, 2.8), (ax, ay, 1.9)], "iron", (), bias=-.02)
        f.poly("face", [(ax - 2, ay - 6), (ax + 3, ay - 8), (ax + 4, ay + 5), (ax + 1, ay + 9), (ax - 1, ay + 3)], "blue", .42)
        f.stroke([(ax - 1, ay - 5), (ax + 2, ay + 6)], -.3, .5, "face")
        f.limb("rim", [(ax + 3.4, ay - 8, .8), (ax + 4.6, ay - 2, .9), (ax + 4, ay + 5, .8)], "iron", ("face",), bias=.1, line=1)
        f.art(round(ax) - 2, round(ay) - 1, "4556\n34k6\n4556", {**keys("bone"), "k": "18110f"}, "hand")
        return f
    # the shield, near as tall as his reach: red boards, white teeth round the rim
    f.lump("rim", sx, sy, 13.4, 14.6, "iron", bias=.04, gain=.95)
    f.lump("face", sx + .2, sy, 11.8, 13, "blue", bias=-.02)
    for k in range(4):                                           # the boards
        u = sx - 7 + 5 * k
        f.stroke([(u, sy - 11.6 + abs(k - 1.5) * 1.6), (u + .4, sy + 11.6 - abs(k - 1.5) * 1.6)], -.26, .4, "face")
    for k in range(10):
        a = k * math.pi / 5 + .2
        c, s = math.cos(a), math.sin(a)
        f.limb("tooth", [(sx + .2 + 10.6 * c, sy + 11.6 * s, 1.5), (sx + .2 + 6.4 * c, sy + 7.2 * s, .4)], "bone", ("face",), bias=-.02, line=0)
    f.limb("scar", [(sx - 8, sy - 5, .7), (sx - 2, sy + 1.6, .5)], "black", ("face", "tooth"), bias=-.1, line=0)
    f.lump("ring", sx + .6, sy - .2, 5, 5.4, "iron", bias=.02)
    f.lump("boss", sx + 1, sy - .6, 3.4, 3.7, "gold", bias=.04)
    f.dot(sx + 2, sy - 2, HEX["gold"][7])
    return f


def dead_stones(f):
    """The cairn again, with somebody under it."""
    out = press(f, .46)
    rng = random.Random(9)
    for k, (x, y, r) in enumerate(((9, 57, 3.4), (17, 58, 3), (50, 57, 3.6), (56, 59, 2.4), (44, 59, 3))):
        rock(out, x, y, r, 80 + k, .0, rng)
    return out


def heap_of_hound(f):
    """Nobody would think of a dog, until it gets up."""
    f = Fig(142)
    bones(f, "farleg", ((14, 53), (25, 50), (33, 55)), -.16)
    bones(f, "fararm", ((40, 57), (49, 50), (57, 55)), -.14)
    f.limb("mane", [(5, 57, .8), (9, 58.4, 1), (14, 57, 1.2), (18, 58, 1.4)], "bone", (), bias=-.06)
    f.limb("body", [(20, 55.6, 3.4), (28, 54, 5.4), (36, 55, 4.2)], "black", (), bias=-.28)
    for k in range(6):                                           # the ribs, still in a row
        x = 19.6 + 3.2 * k
        r = (4.4, 6.6, 8, 8, 6.6, 4.4)[k]
        f.limb("ribs", [(x - 1, 59, .8), (x - 1.8, 59 - r * .8, .9), (x + 1.4, 58 - r * 1.25, .8), (x + 3.4, 59 - r * .6, .6)], "bone", ("body", "ribs"), bias=-.04 + .03 * k, line=1)
    bones(f, "leg", ((10, 59), (20, 59.4), (27, 57.6)), .08)
    bones(f, "arm", ((34, 59.6), (43, 58.6), (52, 60)), .10)
    f.limb("collar", [(38.6, 50.6, 1), (41.4, 53.4, 1.3), (45, 53.8, 1)], "gold", (), bias=.02)
    k = {**keys("bone"), "k": "0c070b", "G": "0c070b", "b": HEX["bone"][6]}
    f.art(41, 45, HOUND, k, "head")
    for x, y in ((7, 53), (8, 53), (31, 47), (59, 59), (60, 58), (36, 48)):
        f.dot(x, y, HEX["bone"][4])
    return f


FALLEN = {"barrow_hound": heap_of_hound, "cairn_walker": dead_stones, "cairn_walker_bare": dead_stones, "keener": lambda f: press(f, .40)}
ALL = {f.__name__: f for f in (barrow_hound, barrow_bowman, cairn_walker, keener, pyre_dead, oathman)}
# As they are when a looter has got what they wore off them.
ALL.update(cairn_walker_bare=lambda: cairn_walker(True), pyre_dead_out=lambda: pyre_dead(True), oathman_bare=lambda: oathman(True))
