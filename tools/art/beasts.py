"""What walks below, in the manner of `heroes.py`: bone, dead flesh and
black cloth in torchlight, with one cold or burning spot each."""
import math
import random

import heroes
from folk import legs
from heroes import (FIRE, GHOST, Fig, GOLD, HEX, arm, belt, chest, closed, fist_at, fore, hang, held, keys, leg, neck, shoe,
                    sleeve)

SKULL = """
...2345566...
..234566677..
.23456677777.
.234566677777
1234556677777
1233456667776
123345566k667
.22kkk45kkk66
.2kkGgk5kGgk6
.12kkkk46kkk.
..2334k4kk56.
..k123kk4456.
..1k23455666.
...1kb4b5b6..
...1kkkkkkk..
...1kb.b.bk..
...1223456...
....12345....
"""


def ribcage(f, x, y, rows, w, dark="black"):
    """Ribs hung from a breastbone, the hollow dark behind them."""
    f.limb("body", [(x, y, w * .95), (x, y + 2.3 * rows * .6, w), (x, y + 2.3 * rows, w * .55)], dark, (), bias=-.28)
    f.limb("spine", [(x + .4, y + 2, 1.2), (x + .2, y + 2.3 * rows + 6, 1.2)], "bone", ("body",), bias=-.08)
    for k in range(rows):
        j = y + 2.3 * k
        r = w * (1, 1.06, 1, .86, .66, .5)[k]
        f.limb("ribs", [(x + .4 - r, j + .4, .62), (x + .4 - r * .55, j + 1.7, .72), (x + .2, j + 1.1, .6)], "bone", ("body", "ribs", "spine"), bias=-.04, line=1)
        f.limb("ribs", [(x + .6, j + 1.1, .6), (x + .4 + r * .55, j + 1.7, .72), (x + .4 + r, j + .4, .62)], "bone", ("body", "ribs", "spine"), bias=.14, line=1)
    f.limb("ribs", [(x + .5, y - 1, 1), (x + .5, y + 2.1 * rows, .8)], "bone", ("body", "ribs"), bias=.08, line=1)


def bones(f, part, pts, bias=0., knob=1.):
    """A jointed limb: thin shafts, swollen ends."""
    for a, b in zip(pts, pts[1:]):
        m = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        f.limb(part, [(*a, 1.5 * knob), (*m, .95), (*b, 1.5 * knob)], "bone", (), bias=bias)
    for x, y in pts[1:-1]:
        f.lump(part, x, y, 2 * knob, 1.9 * knob, "bone", bias=bias + .06)


def bone_walker():
    """Up out of the niche with the shroud still on it."""
    f = Fig(41)
    f.cloth("cape", [(20, 19), (13, 30), (9, 42), (8, 51)], [(30, 19), (26, 31), (22, 42), (18, 53)], "leather", 3, .2, bias=-.06, ragged=.34, sway=.5)
    for p, pts, b in (("farleg", ((35, 39.6), (44.6, 46), (43.4, 57.4)), .06), ("leg", ((27.6, 39.6), (22, 48), (14.6, 57.4)), -.02)):
        bones(f, p, pts, b)
        x, y = pts[-1]
        for k, d in enumerate((0, .9, 1.7)):
            f.limb(p + "t", [(x - 1, y + .4 + d * .3, .9), (x + 3.4, y + .6 + d * .5, .7), (x + 6.6 - k, y + 1.4 + d * .4, .5)], "bone", (p + "t",), bias=b + .05, line=1)
    ribcage(f, 31.4, 20.6, 6, 7.8)
    f.limb("hip", [(26.4, 37.6, 1.8), (31.4, 40, 1.7), (36.8, 37.4, 1.8)], "bone", (), bias=.0)
    f.shade(29, 38.6, 1.1, 1, -.5, 0, "hip"); f.shade(34, 38.6, 1.1, 1, -.5, 0, "hip")
    f.cloth("rag", [(26, 38.6), (24.4, 45), (26, 53)], [(36, 38.6), (37, 45), (32, 52)], "red", 2.8, .1, bias=.0, ragged=.36)
    belt(f, [(25.4, 37.2, 1), (31, 39, 1.1), (37.4, 37, 1)], "leather", bias=.14)
    f.limb("wrap", [(25, 20.6, 1.1), (31, 28.6, 1.2), (37.4, 36.6, 1)], "leather", ("body",), bias=.10, line=2)
    f.dot(30, 27, HEX["gold"][5]); f.dot(31, 27, HEX["gold"][6]); f.dot(30, 28, HEX["gold"][3])
    if heroes.KIT.strike:
        bones(f, "far", ((39.4, 21.4), (46, 18), (54, 23)), .12)
        f.art(51, 20, "3344....\n.45556..\n34556667\n.4556...\n..45.667\n...4556.\n....5...", keys("bone"), "claw")
    else:
        bones(f, "far", ((39.4, 21.4), (46, 27), (51, 22)), .12)
        f.art(48, 12, CLAW, keys("bone"), "claw")
    bones(f, "arm", ((22.4, 22), (15.6, 30.6), (20, 39)), .0)
    f.art(18, 38, "2345.\n234556\n3.4.5.\n3.4..5\n.3.4.5\n....4.", keys("bone"), "hand")
    f.limb("pauld", [(18.6, 24.4, 2.4), (21.4, 20.6, 3), (25.4, 19.6, 2)], "iron", (), bias=.06)
    f.stroke([(17, 23), (21, 23.6), (26, 21.6)], -.3, .4, "pauld"); f.dot(20, 21, HEX["fur"][5]); f.dot(23, 19, HEX["fur"][6])
    f.limb("neck", [(33, 15.6, 1.2), (31.8, 20, 1.3)], "bone", (), bias=-.12)
    f.art(27, 2, SKULL, {**keys("bone"), "k": "0c070b", "g": "c8481e", "G": "ffb04a"}, "head")
    return f


def ghoul():
    """On all fours over what it has found."""
    f = Fig(43)
    c = "corpse"
    # far limbs
    f.limb("farleg", [(22, 36, 5), (27.4, 44, 3.8), (22.6, 50, 2.4), (24, 57, 1.7)], c, (), bias=-.24)
    f.limb("farleg", [(23.4, 57.6, 1.6), (29, 58.6, 1.1)], c, (), bias=-.20)
    f.limb("fararm", [(41, 30, 3.4), (47.6, 38, 2.5), (47, 47, 2), (51, 55, 1.6)], c, (), bias=-.18)
    for d in (-1.4, .6, 2.6):
        f.limb("fararm", [(51, 55, 1), (52.6 + d, 58, .8), (54.6 + d * 1.3, 59.4, .4)], c, ("fararm",), bias=-.04, line=1)
    # arched back, the ribs showing, a hollow belly
    f.limb("body", [(15.6, 38, 6), (20, 28, 7), (28, 22.4, 7.6), (36, 24, 7), (40.6, 27, 5)], c, (), bias=-.12, gain=.86)
    f.swell("body", 19.6, 33, 5, 5, .4, -.02)
    f.swell("body", 38, 26, 4.4, 5, .3, .06)
    for k in range(6):
        x = 23.4 + 2.7 * k
        f.stroke([(x - 1.4, 21.4 + abs(k - 2.4) * .5), (x + .4, 25.4), (x - .4, 30 - k * .2)], -.34, .45, "body")
        f.stroke([(x, 21.6 + abs(k - 2.4) * .5), (x + 1.6, 25.4)], .16, .4, "body")
    for k, (x, y) in enumerate(((13.4, 30.4), (16.2, 25), (20, 20.4), (24.8, 17), (30, 15.8), (35, 17))):       # spine
        f.lump("knob", x, y, 1.7, 1.6, c, bias=.02 + .02 * k, joins=("body",))
    # haunch
    f.limb("leg", [(17.6, 38, 6.4), (25, 43.4, 4.6), (17, 49.6, 2.8), (15.4, 57, 1.9)], c, ("body",), bias=-.08)
    f.swell("leg", 20, 40, 5.6, 4, .5, -.03)
    f.stroke([(25.4, 46), (19, 49)], -.3, .5, "leg")
    for k in range(3):
        f.limb("legf", [(15, 57.4, 1.3), (19 + k, 58 + k * .4, .9), (22.6 - k * .6, 59 + k * .3, .4)], c, ("legf",), bias=.06, line=1)
    for x in (21, 23.6):
        f.dot(x, 60, HEX["bone"][5]); f.dot(x + 1, 60, HEX["bone"][3])
    f.cloth("rag", [(12, 35), (13.6, 42), (12, 50)], [(23, 37), (23.6, 42), (20, 49)], "red", 2.2, .2, bias=-.06, ragged=.3)
    f.limb("rope", [(12.4, 35, 1), (18, 37.6, 1.1), (24, 37, 1)], "leather", (), bias=.16)
    # near arm, long as a leg
    if heroes.KIT.strike:
        f.limb("arm", [(35.6, 28, 4.6), (43, 35, 3.4), (52, 33, 2.2)], c, ("body",), bias=.0)
        f.swell("arm", 35.4, 28.4, 4.4, 4.6, 0, .0)
        f.stroke([(41, 37), (45, 32)], -.26, .4, "arm")
        f.art(51, 28, "34....6.\n.4556667\n3455667.\n34556667\n.3455.67\n..34556.\n....45.6", keys(c), "claw")
    else:
        f.limb("arm", [(35.6, 28, 4.6), (34.4, 36, 3.4), (37.4, 42.6, 2.5), (40.6, 49, 2.6), (40, 55.4, 1.7)], c, ("body",), bias=-.02)
        f.swell("arm", 35.4, 28.4, 4.4, 4.6, 0, .0)
        f.stroke([(32.6, 33), (37.6, 34)], -.24, .45, "arm"); f.stroke([(35.4, 42.6), (39.6, 41.4)], -.26, .4, "arm")
        for d in (-2.6, -.4, 1.8, 3.6):
            f.limb("claw", [(40, 55.4, 1.1), (41 + d, 58, .9), (43.4 + d * 1.2, 60, .4)], c, ("claw",), bias=.10, line=1)
            for k in range(3):
                f.dot(43.4 + d * 1.5 + k, 59 + k // 2, HEX["bone"][(6, 5, 3)[k]])
    # head thrust forward and low
    f.limb("neck", [(39, 25, 4), (45, 24.6, 3.2)], c, (), bias=-.06)
    f.stroke([(40, 27.4), (45, 27)], -.3, .5, "neck")
    f.art(42, 13, """
.....2344445....
...22334455566..
..2233444555666.
.122334445556667
k122334445556667
kk1223kkk55kkk6.
.kk12kkkkk5kkkk.
..k12kkgGk5kgGk.
...112kkkk5kkk6.
...1122334k5k6..
...11kk2344566..
..11kbkbkbkbkbk.
..1kkkkRRRRRkk..
..1kkRRrRrRRk...
...1kbkbkbkbk...
...112kkkkkk....
....112233445...
.....1122334....
""", {**keys(c), "k": "120a10", "g": "e8c04a", "G": "fff0a0", "b": HEX["bone"][7], "r": HEX["red"][2], "R": HEX["red"][4]}, "head")
    for x, y in ((53, 27), (53, 28), (52, 31), (48, 32), (48, 33), (51, 33)):
        f.dot(x, y, HEX["red"][3])
    for k, (x, y) in enumerate(((44, 15), (43, 17), (42, 19))):   # what hair is left
        f.lock("mane", [(x, y, .9), (x - 3, y + 3, .8), (x - 3.6, y + 8, .2)], "black", bias=.05)
    return f


def wight():
    """A captain of the old war, still under orders."""
    f = Fig(45)
    f.cloth("cape", [(20, 18), (12, 31), (7, 46), (4, 59)], [(38, 18), (34, 36), (31, 50), (27, 61)], "hair", 5.2, .1, bias=-.10, ragged=.2, sway=.5)
    for p, a, b, bi in (("farleg", 35, 41.4, .04), ("leg", 27, 21, -.02)):
        f.limb(p, [(a, 39, 3.6), ((a + b) / 2 + .4, 44, 3), (b + .6, 48, 2.4), (b, 57, 1.9)], "iron", (), bias=bi)
        f.lump(p + "k", b + .8, 48, 2.7, 2.6, "steel", bias=bi - .10)
        f.stroke([(b + 1.4, 51), (b + .8, 56)], .3, .45, p)
        f.limb(p + "b", [(b - .6, 55, 2.1), (b - .2, 57.8, 2.1), (b + 3, 58.6, 1.6), (b + 7, 59.2, .8)], "iron", (), bias=bi + .05)
        f.stroke([(b + 2.4, 57), (b + 2.8, 60)], -.3, .35, p + "b")
    f.limb("body", [(31, 21, 7.4), (31.2, 26, 8), (31.2, 32, 5.8), (31, 37, 6)], "iron", (), bias=-.04, gain=.9)
    f.stroke([(31.8, 19), (31.6, 34)], .28, .5, "body")
    f.stroke([(24, 28), (31.4, 31), (38.4, 28)], -.4, .5, "body"); f.stroke([(24.6, 32), (31.4, 34.6), (37.6, 32)], -.34, .45, "body")
    f.shade(27.6, 24, 2.4, 2, -.4, .3, "body")                     # the wound that did it
    f.stroke([(25, 22), (30, 26.6)], -.6, .6, "body"); f.dot(27, 24, HEX["teal"][5]); f.dot(28, 25, HEX["teal"][6])
    f.cloth("mail", [(25, 37), (22.4, 43), (22, 49)], [(37.4, 37), (40.6, 43), (40, 49)], "iron", 5, 0, deep=.22, bias=.06, ragged=.25)
    f.cloth("tab", [(28.4, 38), (27.4, 47), (28, 57)], [(35, 38), (36, 46), (33.6, 57)], "violet", 2.2, .1, bias=.0, ragged=.3)
    belt(f, [(24.4, 36, 1.4), (31, 37.8, 1.6), (38, 36, 1.4)], "leather", bias=.06)
    f.art(30, 35, ".45.\n4kk6\n4kk6\n.56.", {**keys("steel"), "k": "0c0a10"})
    # the blade, cold
    if heroes.KIT.strike:
        x, y = fist_at()
        f.limb("far", [(40, 21.6, 3), (43, 23, 2.4), (x - 1, y + .4, 1.7)], "iron", (), bias=.06)
        f.blade(x + 2.6, y + 3.4, x + 15, y + 21, 2., 6, "teal", waist=.08)
        f.stroke([(x + 4, y + 4.6), (x + 14, y + 18)], .34, .35, "blade")
        f.limb("guard", [(x - 1.6, y + 6.4, .8), (x + 2, y + 3, 1.4), (x + 6, y - .4, .8)], "steel", bias=-.06)
        f.limb("hilt", [(x + 1, y + 1.4, .9), (x - 3, y - 4, .9)], "leather"); f.lump("pommel", x - 3.6, y - 4.6, 1.5, 1.5, "steel")
        closed(f, "corpse")
    else:
        f.limb("far", [(40, 21.6, 3), (46, 26, 2.3), (44.6, 31, 1.7)], "iron", (), bias=.06)
        f.limb("cuff", [(46, 27.6, 2.4), (45, 30.2, 2)], "steel", ("far",), bias=-.12)
        f.blade(44.5, 27, 44.5, 1.6, 2., 6, "teal", waist=.08)
        f.stroke([(45.2, 25), (45.2, 6)], .34, .35, "blade")
        for y in (8, 12, 16, 20):
            f.dot(44, y, "e8fff4")
        f.limb("guard", [(39.4, 26, .8), (44.5, 27.6, 1.4), (49.6, 26, .8)], "steel", bias=-.06)
        f.limb("hilt", [(44.4, 30, .9), (44.4, 37, .9)], "leather"); f.lump("pommel", 44.5, 38.2, 1.7, 1.7, "steel")
        f.art(42, 30, "45.67\n34567\n1.1.1\n45667\n1.1.1\n.4566", keys("corpse"), "fist")
    f.limb("arm", [(20.6, 22.4, 3), (15.6, 30, 2.6), (18, 38, 1.7)], "iron", (), bias=.0)
    f.limb("cuffn", [(15.8, 32.6, 2.8), (17.6, 37, 2.2)], "steel", ("arm",), bias=-.16)
    f.art(16, 38, "3454..\n.34554\n3.34.5\n3.4.5.\n.3.4.5\n.3..4.", keys("corpse"), "hand")
    f.limb("pauld", [(15.6, 26, 2.6), (17.8, 22.2, 4), (22.4, 20, 3.8), (26.4, 20, 2.2)], "iron", (), bias=.08)
    f.stroke([(14, 24.6), (18.4, 26.4), (24.4, 23.6)], -.36, .45, "pauld"); f.stroke([(15.4, 21), (21, 17.4)], .3, .5, "pauld")
    f.limb("pauldf", [(36.6, 19.8, 2), (40.4, 20.4, 3.4), (43.4, 23.6, 2.4)], "iron", (), bias=.08)
    f.fur("collar", [(22, 20, 2.4), (28, 20, 2.6), (35, 20, 2.4)], "black", ang=1.6, spread=.4, length=4, w=.9, bias=.16)
    # a helm with the crown beaten into it, hair still growing under it
    f.lock("mane", [(29, 12, 2), (25, 18, 2), (24, 25, 1.4), (21.6, 31, .3)], "corpse", bias=.06)
    f.art(25, 0, """
...a....c....e..
...a..b.c.d..e..
.a.ab.b.c.d.de.e
.a.ab.bcc.d.dee.
.aabbbbccdddde..
.abRbbcRccdRde..
.223344555667...
.1223344556677..
.12kkkk44kkkkk..
.12kkGGk5kkGGk..
.122kkkk5kkkk6..
..12ppqk1kqrr...
..12ppqqrqrss...
..1.pbkbkbkbk...
..1..kkkkkkk....
.....pbqbrb.....
......ppqr......
""", {**keys("steel"), **dict(zip("abcde", HEX["gold"][1:6])), **dict(zip("pqrs", HEX["corpse"][2:6])), "b": HEX["gold"][2], "R": HEX["teal"][5], "k": "08060c", "g": "4eaaa0", "G": "d8fff0"}, "head")
    return f


def shambler():
    """Too long in the wet: swollen, split and sewn."""
    f = Fig(47)
    c = "bog"
    f.limb("farleg", [(36, 42, 5.4), (41, 49, 4), (40.6, 57, 2.8)], c, (), bias=-.08)
    f.limb("farleg", [(40, 57.6, 2.2), (47, 59, 1.4)], c, (), bias=-.04)
    f.limb("body", [(26.6, 22, 8.4), (30, 29, 11), (32.4, 36, 11.4), (31, 42, 8.4)], c, (), bias=-.10, gain=.88)
    f.swell("body", 34, 35.6, 9, 7.6, .2, .0)                    # the belly
    f.swell("body", 34, 25.4, 5, 3.4, .1, .05); f.swell("body", 25.4, 26, 4.6, 3.8, .2, .0)
    f.stroke([(21, 29), (27, 30), (31, 29), (38.6, 28.4)], -.34, .5, "body")
    f.stroke([(24, 42.6), (32, 45), (40, 41)], -.3, .5, "body")
    # split and laced
    f.stroke([(29, 31), (32.4, 35), (31.6, 40), (35.4, 44)], -.9, .8, "body")
    for x, y in ((30, 32), (32, 34), (33, 36), (32, 38), (32, 40), (34, 42)):
        f.dot(x, y, HEX["red"][3])
    for x, y in ((28, 33), (30, 35), (30, 38), (31, 42)):
        f.limb("lace", [(x, y + .4, .45), (x + 6, y - .8, .45)], "bone", ("body",), bias=.0, line=0)
    for x, y in ((25, 36), (38, 33), (27, 40), (39.4, 39), (24.6, 31)):        # sores
        f.shade(x, y, 1.5, 1.3, -.34, 0, "body"); f.dot(x, y, HEX["auburn"][4])
    f.cloth("rag", [(22, 42), (20.6, 48), (22, 54)], [(40.6, 41), (43, 47), (39.6, 53)], "leather", 4.2, .1, bias=-.06, ragged=.32)
    f.limb("rope", [(21.6, 41, 1.1), (31, 45.6, 1.2), (41.4, 40.4, 1)], "fur", (), bias=.16)
    f.limb("leg", [(26, 45, 5.4), (21.4, 50.4, 4.2), (19.6, 57, 3)], c, ("body",), bias=-.02)
    f.limb("leg", [(19, 57.8, 2.4), (26, 59.2, 1.5)], c, ("leg",), bias=.04)
    f.cloth("rag2", [(21, 42.6), (18.6, 48), (19, 53)], [(31, 45), (29, 50), (27, 54)], "leather", 2, .3, bias=.0, ragged=.3)
    # arms, one reaching
    if heroes.KIT.strike:
        f.limb("far", [(39, 26, 4.8), (46, 18, 3.8), (51.4, 10, 2.6)], c, ("body",), bias=-.03)
        f.stroke([(43, 17), (48, 20)], -.26, .5, "far")
        f.art(48, 2, CLAW, keys(c), "claw")
    else:
        f.limb("far", [(39, 26, 4.8), (46.4, 31, 3.6), (52.4, 30.6, 2.4)], c, ("body",), bias=-.03)
        f.stroke([(44.4, 28), (46, 34)], -.26, .5, "far")
        f.art(52, 26, "..5.....\n..56.66.\n34.566..\n34566777\n345566..\n34556677\n.344.56.\n...456..", keys(c), "claw")
    f.limb("arm", [(20.4, 26, 5.6), (14, 34.4, 4.2), (13.4, 43, 3), (15.6, 48, 2.2)], c, ("body",), bias=-.08)
    f.swell("arm", 19.4, 26.6, 5.2, 5, .3, -.04)
    f.stroke([(11, 33), (17, 36)], -.28, .5, "arm")
    f.limb("wrap", [(13.2, 39, 3.6), (13.8, 43.4, 3)], "bone", ("arm",), bias=-.12); f.stroke([(10, 41), (17, 41.8)], -.4, .4, "wrap")
    f.art(13, 48, "23455.\n234556\n2.34.5\n2.3.45\n..3.4.\n....4.", keys(c), "hand")
    # weed over the shoulder
    f.fur("cape", [(17, 22, 2.6), (22, 18.6, 3), (28, 18, 2.4)], c, ang=1.8, spread=.5, length=6, w=.9, bias=-.12)
    # head sunk between the shoulders
    f.art(27, 8, """
....2234455...
..1223344556..
.1122334455566
.1122334445566
112223344k5566
11223kkk4kkk6.
1122kkwk4kkkk.
1122kkkk5kkw5.
.112234k4k455.
.1122k33455k..
.112kkkkkkkk..
.112kbkRkbkk..
..12kkRRrkkk..
..12kkrrkkk...
...1kkbkbk4...
...1122334....
....11223.....
""", {**keys(c), "k": "0e0c0a", "w": "f0e08a", "b": HEX["bone"][5], "r": HEX["red"][2], "R": HEX["red"][3]}, "head")
    for x, y0, n in ((29, 9, 11), (28, 12, 12), (31, 7, 5), (33, 7, 3), (27, 14, 8)):        # wet hair
        for k in range(n):
            f.dot(x - k // 4, y0 + k, HEX["black"][1 if k % 3 else 3])
    return f


def crypt_spider():
    """It has made itself a shell of finger bones."""
    f = Fig(49)
    legs = (((39, 34), (45, 17), (56, 13), (61.6, 24)), ((38, 37), (44.6, 26), (55, 37), (58, 58.6)),
            ((32.6, 38), (28, 43), (26, 50), (28, 59)), ((31, 36), (12, 39.6), (6.4, 47), (3.4, 58)))
    behind = (((37, 33), (38, 10), (47, 4), (53, 10)), ((29, 34), (14, 15), (5.4, 28), (2.6, 50)), ((37, 38), (41, 46), (43, 55), (43, 56)))
    if heroes.KIT.strike:                                        # both pairs go up, and it comes down on you
        legs = (((39, 34), (46, 12), (55, 3), (62, 9)), ((38, 37), (47, 22), (57, 20), (62, 31))) + legs[2:]
        behind = (((37, 33), (36, 8), (44, 2), (51, 2)),) + behind[1:]
    for pts in behind:
        for a, b, w in zip(pts, pts[1:], (1.4, 1.2, .9)):
            f.limb("back", [(*a, w), (*b, w * .6)], "bone", (), bias=-.24, line=2)
    f.lump("abd", 21, 27, 13.4, 11.6, "black", -.22, bias=.06, gain=1.15)
    f.swell("abd", 24, 21.6, 7, 5, .2, .14)
    for x, y in ((10, 24), (13, 19), (17, 16.4), (22, 15.4), (27, 17)):       # bristles
        f.limb("hair", [(x + .6, y + 1, .6), (x - 1.6, y - 2.6, .3)], "black", ("abd",), bias=.2, line=1)
    f.art(16, 20, """
..345566..
.34566677.
.34566777.
3kkk5kkk66
3kRk5kRk66
.3kk5kk56.
..345k56..
..3k4k5...
..3k4k5k..
""", {**keys("bone"), "k": "0c070b", "R": HEX["red"][5]}, "mark")
    f.lump("ches", 36, 36, 7.6, 6, "black", .1, bias=.10, joins=())
    f.fur("ches2", [(32, 32.6, 2), (37, 31.4, 2.2)], "black", ang=2.4, spread=.5, length=3, w=.7, bias=.2)
    for k, pts in enumerate(legs):
        b = .10 if k < 2 else .0
        for a, c, w in zip(pts, pts[1:], (1.8, 1.5, 1.2)):
            m = ((a[0] + c[0]) / 2, (a[1] + c[1]) / 2)
            f.limb("leg%d" % k, [(*a, w), (*m, w * .7), (*c, w * (.3 if c is pts[3] else .9))], "bone", (), bias=b)
        for x, y in pts[1:3]:
            f.lump("leg%d" % k, x, y, 1.9, 1.8, "bone", bias=b + .06)
    # face: eight coals and two hooks
    f.lump("head", 45.4, 41, 5.4, 5, "black", .2, bias=-.02)
    f.art(42, 36, """
..R..R..
.RSR.RR.
kRYSkRYS
.RSRkRSR
..RkkkR.
.k.RkR..
""", {"R": HEX["red"][4], "S": HEX["red"][6], "Y": "fff0c0", "k": "0a070c"}, "eyes")
    for x, b in ((43.6, .02), (47.6, .16)):
        f.limb("fang", [(x - .6, 44, 1.9), (x + 1.6, 47.6, 1.6), (x + 1, 51, 1), (x - .6, 53.4, .3)], "bone", (), bias=b)
        f.dot(x - .4, 54, HEX["moss"][6]); f.dot(x - .4, 56, HEX["moss"][5])
    return f


def tomb_cultist():
    """A knife in one hand, a corpse candle in the other, no face at all."""
    f = Fig(51)
    f.cloth("robe", [(23.6, 24), (18.4, 42), (10.6, 60)], [(39.6, 24), (43.4, 42), (49.6, 60)], "black", 7, .1, deep=.34, bias=-.12, ragged=.2, sway=.5)
    f.cloth("front", [(28.6, 36), (27.4, 48), (26, 60)], [(35.6, 36), (36.6, 48), (37, 59)], "red", 2.4, .1, bias=-.02, ragged=.18)
    f.limb("body", [(31, 22, 7), (31, 29, 6.4), (31, 36, 6)], "black", (), bias=-.16, gain=.95)
    f.stroke([(26, 23), (31, 34)], -.3, .5, "body"); f.stroke([(37, 23), (32, 34)], -.3, .5, "body")
    belt(f, [(24.6, 35.4, 1.7), (31, 37.4, 1.9), (38, 35.4, 1.7)], "red", bias=.04)
    f.cloth("sash", [(34, 37), (35.4, 44), (35, 52)], [(38, 36), (40, 43), (39.6, 51)], "red", 1.4, .1, bias=.08, ragged=.2)
    f.art(29, 34, ".3456.\n345667\n3k4k66\n234565\n.1k1k.", {**keys("bone"), "k": "0c070b"})
    sleeve(f, (39, 23), "black", "pale", "red", bias=-.04)
    if heroes.KIT.strike:
        x, y = fist_at()
        f.limb("knife", [(x - 3.4, y - .6, .9), (x + 3, y + .4, .9)], "fur", (), bias=.05)
        f.limb("guard", [(x + 3, y - 2.6, .8), (x + 3, y + 3.4, .8)], "gold", (), bias=.0)
        f.limb("edge", [(x + 4, y + .4, 1.5), (x + 9, y + 1.6, 1.7), (x + 13.6, y - 1, .3)], "steel", (), bias=.08)
        f.stroke([(x + 4, y + 1), (x + 10, y + 2)], -.34, .5, "edge")
    else:
        f.limb("knife", [(44.4, 36, .9), (44.4, 28, .9)], "fur", (), bias=.05)
        f.limb("guard", [(41.6, 28, .8), (47.4, 28, .8)], "gold", (), bias=.0)
        f.limb("edge", [(44.4, 26.6, 1.5), (45.4, 20, 1.8), (43.6, 14.6, 1.5), (40, 11.4, .3)], "steel", (), bias=.08)
        f.stroke([(43.6, 26), (44.2, 20), (42.4, 15.6)], -.34, .5, "edge")
        for x, y in ((46, 22), (46, 24), (45, 26)):
            f.dot(x, y, HEX["red"][4])
    closed(f, "pale", bias=-.06)
    f.cloth("sleeven", [(18, 23), (12, 31), (10.4, 45)], [(26, 23), (21.4, 31), (21, 42)], "black", 3, .2, bias=-.06, hem="red", ragged=.08)
    f.limb("wrist", [(16, 34, 1.7), (16.4, 31.4, 1.7)], "pale", (), bias=-.05)
    f.limb("candle", [(16.6, 30, 1.9), (16.6, 20, 1.8)], "bone", (), bias=.12)
    f.limb("wax", [(15.2, 22, .8), (15, 27.6, .9)], "bone", ("candle",), bias=.2, line=1)
    f.art(14, 29, "3455.\n34566\n1111.\n34556\n1111.\n.345.", keys("pale"), "handn")
    f.art(14, 11, "...r..\n..rS..\n..SYr.\n.rSYS.\n.SYWS.\n.SWWY.\n..YWS.\n...k..", {"r": "8c2220", "S": "ee7034", "Y": "fbcf5e", "W": "fffbe0", "k": "0e080d"}, "fire", True)
    f.limb("mantle", [(19.6, 25, 3.2), (25, 21, 3.4), (31, 22.4, 2.6), (37.4, 21.4, 3.2), (41.6, 24.6, 2.6)], "black", (), bias=-.06)
    f.stroke([(18.6, 28), (25, 24.4), (31, 25.4), (42, 27)], -.4, .5, "mantle")
    f.limb("chain", [(26, 23.4, .6), (31, 28.6, .6), (36.4, 23.4, .6)], "gold", (), bias=.05, line=1)
    f.art(29, 28, ".cd.\ncRSe\n.de.", {**GOLD, "R": HEX["red"][4], "S": HEX["red"][7]})
    for x, y in ((20, 24), (21, 23), (22, 22), (23, 21), (19, 26), (21, 25), (18, 30), (19, 31), (20, 33)):   # candlelight
        f.dot(x, y, HEX["auburn"][4 if x > 19 else 5])
    f.art(23, 0, """
........45......
......23455.....
.....r1234455...
....rs12233445..
...rs1122334455.
...rs11kkkkkk45.
..rs11kkkkkkkk4.
..rs1kkkbbbckkk5
..rs1kkbccddekk5
..rs1kkbkkdkkkk5
..rs1kkbkGdkGkk4
..rs1kkkbckdekk4
..rrs1kkkbkekkk.
...rs11kkbcekk4.
...rrs11kkkkk44.
....rrs11223344.
.....rr1112233..
""", {**keys("black"), "k": "07050a", "r": HEX["auburn"][2], "s": HEX["auburn"][4], "G": "ffb04a", **dict(zip("bcde", HEX["bone"][3:7])), "R": HEX["red"][5], "S": HEX["red"][7]}, "head")
    return f


CLAW = """
..5....6.
.45..6.6.
.4..56.56
.45.5..6.
3.4556667
34.45566.
.344556..
...456...
"""
LIMP = """
2345..
.34556
3.34.5
3.4.5.
.3.4.5
.3..4.
"""


def reach(f, sh, ramp, rest, blow, size=0., bias=.06, joins=("body",)):
    """The forward arm and its open claw, bone when it has no `size`."""
    el, wr = blow if heroes.KIT.strike else rest
    if size:
        f.limb("far", [(*sh, 4.4 * size), (*el, 2.9 * size), (*wr, 1.8 * size)], ramp, joins, bias=bias)
        f.stroke([(el[0] - 2, el[1] - 2), (el[0] + 1, el[1] + 2)], -.24, .5, "far")
    else:
        bones(f, "far", (sh, el, wr), bias)
    f.art(round(wr[0]) - 3, round(wr[1]) - 8, CLAW, keys(ramp), "claw")


def weeds(f, y, x0, x1, ramp="moss", tall=9, step=2.6, seed=3):
    """Rushes and wet grass, thick at the foot."""
    rng = random.Random(seed)
    x = x0
    while x < x1:
        h = tall * rng.uniform(.5, 1.1)
        f.limb("weed", [(x, y, 1.1), (x + rng.uniform(-1.5, 1.5), y - h * .6, .8), (x + rng.uniform(-3, 3), y - h, .2)], ramp, ("weed",), bias=rng.uniform(-.18, .16), line=1)
        x += step * rng.uniform(.6, 1.3)


def blood_bound():
    """Shaved, cut with her signs, and glad of it."""
    f = Fig(61)
    leg(f, "farleg", (35.6, 38), (41.6, 46.6), (43, 56), "black", .94, .10)
    leg(f, "leg", (26.8, 38), (21, 46.6), (16.6, 56), "black", 1.02, .04)
    for p, x in (("farboot", 43.2), ("boot", 16.6)):
        shoe(f, p, x, 58, "leather", 0, 6.2)
        f.limb(p, [(x, 50, 2.9), (x, 56, 2.2)], "leather", (p,), bias=0)
        for y in (50, 53):
            f.stroke([(x - 3, y), (x + 3, y + 1)], -.3, .4, p)
    chest(f, "pale", w=1.06)
    f.shade(31, 27, 11, 13, -.10, 0, "body")
    for pts in (((26, 20), (29, 23), (26, 26), (29, 29)), ((36, 20), (34, 23), (37, 26)), ((31, 27), (33, 30), (31, 33), (32, 36))):
        for (x, y), (u, v) in zip(pts, pts[1:]):                   # her signs, still wet
            f.limb("sign", [(x, y, .5), (u, v, .5)], "red", ("body",), bias=.14, line=0)
    f.cloth("loin", [(26, 37), (24.6, 43), (25.6, 50)], [(36.4, 37), (38, 43), (35, 51)], "red", 3, .1, bias=-.06, ragged=.24)
    belt(f, [(24.8, 36, 1.4), (31, 37.6, 1.6), (37.6, 36, 1.4)], bias=-.02)
    f.art(29, 35, ".bcd.\nbRSRe\n.cde.", {**GOLD, "R": HEX["red"][4], "S": HEX["red"][6]})
    neck(f, "pale", w=1.15)
    fore(f, (40, 21.4), (47, 26), (45.2, 31), "pale", 1.02, cuff="red", r=2.2, bias=-.04)
    held(f, "sword")
    closed(f, "pale", bias=-.04)
    arm(f, "arm", (20.4, 21.8), (14.4, 29.6), (17.4, 37.4), "pale", 1.16, bias=-.10)
    f.limb("rag", [(15.2, 32, 2.7), (16.8, 36.6, 2.3)], "red", ("arm",), bias=-.04)
    hang(f, 18.4, 40, "pale", bias=-.08)
    for x, y in ((18, 43), (18, 44), (19, 46), (18, 49)):
        f.dot(x, y, HEX["red"][4])
    f.art(28, 2, """
...23445....
..2344556 6..
.223445566 7.
.22344R5R66.
.2233R45R667
.22kkkk5kkk.
.22kwwk5kww.
.1223345R66.
.112R345R56.
..12kbkbkbk.
..112kbkbk5.
...1122345..
....112234..
""".replace(" ", ""), {**keys("pale"), "k": "1a0a10", "w": "ffe9e0", "R": HEX["red"][4], "b": HEX["bone"][6]}, "head")
    return f


def bog_dead():
    """Tanned by the peat, with the rope still round the neck."""
    f = Fig(63)
    up = heroes.KIT.strike
    f.limb("farleg", [(34, 40, 3.6), (40, 48, 2.8), (39, 58, 2.4)], "tan", (), bias=-.24)
    f.limb("leg", [(27, 40, 3.8), (22, 48, 3), (20, 58, 2.6)], "tan", (), bias=-.20)
    f.limb("body", [(29, 20, 6.4), (31, 25, 7), (32, 31, 4.6), (31, 37, 5.2)], "tan", (), bias=-.18, gain=.85)
    for k in range(5):
        f.stroke([(25 + k * .5, 22.4 + 2.2 * k), (30, 24 + 2.2 * k), (36 - k * .4, 22 + 2.2 * k)], -.32, .4, "body")
        f.stroke([(26 + k * .5, 23.4 + 2.2 * k), (30, 25 + 2.2 * k)], .14, .35, "body")
    f.cloth("rag", [(25, 36), (21, 46), (19, 58)], [(37, 36), (41, 46), (42, 57)], "moss", 4.6, .2, deep=.3, bias=-.12, ragged=.34)
    f.fur("cape", [(20, 23, 3), (24, 19, 3.2), (30, 18.6, 2.4)], "moss", ang=1.8, spread=.5, length=8, w=.9, bias=-.02)
    f.limb("arm", [(21.6, 22.6, 3.2), (15, 31, 2.5), (16.4, 40, 1.8)], "tan", ("body",), bias=-.10)
    f.art(14, 39, LIMP, keys("tan"), "hand")
    reach(f, (37, 22), "tan", ((44, 30), (51, 32)), ((44, 17), (52, 14)), .82, -.04)
    f.limb("neck", [(32, 15, 2.2), (31, 20, 2.6)], "tan", ("body",), bias=-.24)
    f.limb("noose", [(28, 18, 1), (31.6, 19.8, 1.1), (35.4, 17.6, 1)], "fur", (), bias=.22)
    f.limb("noose", [(32.4, 20, .9), (33.6, 26, .8), (33, 31, .7)], "fur", (), bias=.2)
    f.art(26, 3, """
....11233.....
..1122334455..
.11223344556..
.1122334455566
112233445k5566
11223kkk4kkk6.
11223kwk4kkwk.
.1122kkk54kk5.
..1123345k455.
...112234kk5..
...11kkkkkkk..
...11kbkbkbk..
...112kkkkk...
....112334....
.....11223....
""", {**keys("tan"), "k": "100806", "w": "c6e0a0", "b": HEX["bone"][5]}, "head")
    for x, y, n in ((28, 3, 12), (26, 5, 14), (30, 2, 8), (33, 2, 4), (25, 9, 14), (36, 3, 3)):
        f.lock("mane", [(x + 2, y, 1.3), (x, y + n * .5, 1.2), (x - 1, y + n, .2)], "moss", bias=-.06)
    weeds(f, 60.4, 11, 52, tall=12)
    f.limb("pool", [(10, 60.6, 1), (52, 60.6, 1)], "moss", (), bias=-.2)
    return f


def bogwalker():
    """It carries the mire about with it."""
    f = Fig(65)
    for x0, y0, x1, y1 in ((20, 26, 12, 7), (22, 24, 18, 4), (18, 28, 7, 13), (25, 22, 25, 3)):    # rushes in the back
        f.limb("rush", [(x0, y0, .7), (x1, y1, .6)], "moss", (), bias=.02, line=1)
        f.limb("mace", [(x1 + (x0 - x1) * .05, y1 + 1, 1.3), (x1 + (x0 - x1) * .22, y1 + (y0 - y1) * .22, 1.3)], "leather", (), bias=.10, line=1)
    f.cloth("cape", [(18, 22), (12, 34), (9, 47)], [(31, 20), (25, 34), (21, 46)], "red", 3.6, .1, bias=-.14, ragged=.34, sway=.4)
    leg(f, "farleg", (36, 40), (42, 48), (41.6, 57), "bog", 1., -.10)
    leg(f, "leg", (27, 40), (21, 48), (18, 57), "bog", 1.08, -.14)
    for p, x in (("farfoot", 42), ("foot", 18.4)):
        f.limb(p, [(x, 57.6, 2), (x + 6, 59, 1.4)], "bog", (), bias=-.04)
    f.limb("body", [(28, 21, 7.6), (31, 27, 8.8), (32, 33, 7), (31, 39, 6.4)], "bog", (), bias=-.12, gain=.88)
    f.swell("body", 27, 24, 4.6, 3.8, .1, -.04); f.swell("body", 36, 25, 4.4, 3.8, -.1, .0)
    f.stroke([(32, 21), (32.4, 37)], -.3, .5, "body")
    for y in (29, 32, 35):
        f.stroke([(27, y), (37, y)], -.18, .4, "body")
    f.cloth("rag", [(25, 38), (23, 44), (24, 51)], [(38, 38), (40, 44), (37, 50)], "leather", 3.4, .1, bias=-.14, ragged=.36)
    f.limb("rope", [(24.4, 37.6, 1.1), (31, 39.6, 1.2), (38.4, 37.4, 1.1)], "fur", (), bias=.14)
    arm(f, "arm", (20.4, 23.6), (14, 32), (15, 41), "bog", 1.14, bias=-.16)
    f.art(13, 41, LIMP, keys("bog"), "hand")
    reach(f, (39.6, 23.4), "bog", ((46.6, 30), (51.6, 27)), ((46, 18), (53, 15)), 1.04, -.04)
    f.limb("mantle", [(18.6, 24, 2.8), (24, 20.4, 3), (30, 21.4, 2)], "red", (), bias=-.08)
    f.dot(29, 21, HEX["gold"][5]); f.dot(30, 22, HEX["gold"][3])
    f.art(27, 4, """
...2234455...
..223344556..
.22334455566.
.223344556667
12233445k5667
1223kkk5kkkk.
122kkyk5kykk.
1122kkk56kk6.
.112234k4k55.
.11kkkkkkkkk.
.11kbkbkbkbk.
.112kkRRkkk5.
..1kbkbkbkb4.
..112k3k4k5..
...1.23.4.5..
.....2..4....
""", {**keys("bog"), "k": "0c0d0a", "y": "f6e27a", "b": HEX["bone"][5], "R": HEX["red"][2]}, "head")
    for x, y, c in ((29, 4, 3), (30, 3, 4), (32, 3, 5), (34, 4, 4), (28, 6, 3), (27, 9, 2), (27, 12, 3), (27, 15, 2)):    # duckweed
        f.dot(x, y, HEX["moss"][c + 1])
    return f


def bone_heap():
    """No one's in particular, all at once."""
    f = Fig(67)
    up = heroes.KIT.strike
    rng = random.Random(5)
    f.lump("core", 32, 46, 23, 16, "bone", bias=-.46)
    for k in range(34):                                          # shafts sticking out all ways
        a = rng.uniform(-3.0, -.1)
        r = rng.uniform(9, 19)
        x, y = 32 + math.cos(a) * r * 1.15, 54 + math.sin(a) * r * 1.35
        b, L = rng.uniform(-3.1, 3.1), rng.uniform(4, 8)
        p = [(x - math.cos(b) * L, min(59, y - math.sin(b) * L)), (x + math.cos(b) * L, min(59, y + math.sin(b) * L))]
        f.limb("b%d" % k, [(*p[0], 1.5), (x, y if y < 59 else 58, .9), (*p[1], 1.5)], "bone", (), bias=-.20 + .012 * (x - 14), line=2)
    lift = [((13, 34), (7, 22), (12, 13)), ((44, 32), (51, 24), (55, 15))]
    if up:
        lift = [((14, 32), (11, 18), (20, 9)), ((44, 32), (52, 20), (56, 12))]
    for k, pts in enumerate(lift):
        bones(f, "arm%d" % k, pts, .08 * k - .02)
        x, y = pts[-1]
        f.art(round(x) - 3, round(y) - 8, CLAW, keys("bone"), "claw")
    small = """
..34566..
.3456677.
234566777
23kk5kk67
2kRk5kRk6
.3kk5kk6.
..34k56..
..k4k5k..
"""
    for x, y, tone in ((8, 45, 0), (47, 41, 1), (16, 32, 0), (37, 28, 1), (26, 40, 0), (37, 50, 1), (19, 52, 0), (27, 21, 1)):
        ramp = HEX["bone"] if tone else HEX["bone"][:1] + HEX["bone"][:7]
        f.art(x, y - (3 if up and y < 33 else 0), small, {**{str(i): c for i, c in enumerate(ramp)}, "k": "0c070b", "R": "e8752e" if (x + y) % 3 == 0 else "0c070b"}, "sk%d%d" % (x, y))
    return f


def ghoul_guest():
    """At table, and minding its manners."""
    f = Fig(69)
    c = "corpse"
    f.limb("stool", [(17, 49, 1.6), (33, 49, 1.6)], "leather", (), bias=.02)
    for x, u in ((18, 15), (31, 33)):
        f.limb("stool", [(x, 50, 1), (u, 60, 1)], "leather", (), bias=-.04)
    f.limb("farleg", [(28, 44, 3.8), (41, 44, 3), (41.4, 57, 1.9)], c, (), bias=-.20)
    f.limb("farleg", [(41, 58, 1.7), (47, 59.2, 1.2)], c, (), bias=-.14)
    f.limb("body", [(22.6, 26, 6.6), (24, 33, 6), (24.6, 40, 5), (25, 45, 5.4)], c, (), bias=-.12, gain=.88)
    for k in range(4):
        f.stroke([(19, 28 + 2.6 * k), (23.6, 30 + 2.6 * k), (29, 28 + 2.6 * k)], -.28, .4, "body")
    for k, (x, y) in enumerate(((17, 24), (17, 29), (17.6, 34), (18.4, 39))):
        f.lump("knob", x, y, 1.5, 1.5, c, bias=-.02, joins=("body",))
    f.limb("leg", [(25, 45, 4.6), (37.4, 46, 3.4), (37, 57, 2)], c, ("body",), bias=-.04)
    f.limb("leg", [(36.6, 58, 1.8), (43, 59.4, 1.2)], c, ("leg",), bias=.0)
    f.cloth("bib", [(22, 24), (22, 31), (24, 38)], [(33, 23), (34, 30), (31, 38)], "bone", 2.2, .1, bias=.22, ragged=.12)
    for x, y in ((28, 29), (29, 31), (30, 28), (28, 33)):
        f.dot(x, y, HEX["red"][3 + x % 2])
    f.limb("farm", [(29, 27, 2.8), (37, 34, 2), (42.6, 30, 1.5)], c, (), bias=-.12)
    f.limb("arm", [(22, 27.4, 3.6), (28, 38, 2.4), (39, 35, 1.6)], c, ("body",), bias=.0)
    f.limb("fork", [(41, 37, .7), (43.6, 24, .7)], "bone", (), bias=.12)
    f.art(41, 19, "5.5.6\n5.5.6\n5.5.6\n45566\n..5..", keys("bone"), "fork")
    f.art(40, 31, "4566\n3k5k\n4566\n.k5.", {**keys(c), "k": HEX[c][1]}, "fist")
    f.limb("neck", [(24, 25, 3), (28, 20, 2.8)], c, ("body",), bias=-.10)
    f.art(23, 6, GHOUL_HEAD, {**keys(c), **MAW}, "head")
    return f


MAW = {"k": "120a10", "g": "e8c04a", "G": "fff0a0", "b": HEX["bone"][7], "r": HEX["red"][2], "R": HEX["red"][4]}
GHOUL_HEAD = """
.....234455....
...2233445566..
..223344555666.
.12233444555667
.12233444555667
.1223kkk55kkk6.
..12kkkkk5kkkk.
..112kgGk5kgGk.
...112kkk5kkk..
...112234k4k6..
...11kk2345566.
..11kbkbkbkbkb.
...1kkkRRRkkk..
...112kbkbkbk..
....11223345...
......11234....
"""


def ghoul_king():
    """He has the crown, the apron and the good knife."""
    f = Fig(71)
    c = "corpse"
    leg(f, "farleg", (35.4, 40), (41, 48), (40, 57), c, .84, -.16)
    leg(f, "leg", (27, 40), (22, 48.6), (19, 57), c, .92, -.10)
    for p, x in (("farfoot", 40.4), ("foot", 19.4)):
        f.limb(p, [(x, 57.8, 1.8), (x + 6.4, 59.2, 1.2)], c, (), bias=-.04)
    f.cloth("cape", [(20, 20), (12, 34), (8, 52)], [(30, 19), (26, 34), (21, 53)], "red", 3.6, .1, bias=-.10, ragged=.24, sway=.4)
    f.limb("body", [(30, 21, 7), (31.4, 28, 7.4), (32, 34, 7.6), (31, 40, 6.2)], c, (), bias=-.12, gain=.88)
    f.cloth("apron", [(26, 23), (24.4, 38), (24.4, 53)], [(37.6, 23), (40.4, 38), (39.4, 52)], "bone", 3, .2, deep=.24, bias=.12, ragged=.10)
    for x, y, r in ((33, 33, 3), (30, 38, 2.2), (36, 41, 2.4), (31, 46, 1.8), (35, 29, 1.4)):    # he carves
        d, *_ = f.egg(x, y, r, r * .9, .3)
        m = (d <= 1) & (f.part == f.pid("apron"))
        f.lay(m, .42 - d * .1, "red", "stain")
    f.limb("strap", [(27, 24, .8), (26, 18.6, .8)], "bone", (), bias=.0)
    f.limb("tie", [(24, 36, 1), (31.4, 37.8, 1), (40, 36, 1)], "leather", (), bias=.10)
    fore(f, (39, 22.4), (46.4, 27.4), (45.2, 31.4), c, .84, bias=-.02)
    x, y = fist_at()
    if heroes.KIT.strike:
        f.limb("haft", [(x - 3, y + 1, 1), (x + 3, y - 1, 1)], "leather", bias=.1)
        f.poly("knife", [(x + 3, y - 3), (x + 14, y - 6), (x + 15, y - 1), (x + 3, y + 1.6)], "steel", lambda X, Y: .5 + .05 * (Y - y))
    else:
        f.limb("haft", [(x, y + 4, 1), (x, y - 4, 1)], "leather", bias=.1)
        f.poly("knife", [(x - 2, y - 4), (x - 2.4, y - 17), (x + 1, y - 21), (x + 3.4, y - 16), (x + 3, y - 4)], "steel", lambda X, Y: .52 + .07 * (X - x))
        for k in (8, 11, 12, 15):
            f.dot(x + 2, y - k, HEX["red"][4])
    closed(f, c, bias=-.02)
    arm(f, "arm", (20.8, 23), (15, 31), (17, 39), c, .98, bias=-.10)
    f.art(15, 39, LIMP, keys(c), "hand")
    f.limb("neck", [(29, 20, 3.4), (32.4, 16, 3)], c, ("body",), bias=-.12)
    f.art(26, 2, GHOUL_HEAD, {**keys(c), **MAW}, "head")
    f.art(28, 0, "a..b..c..d..e\nab.bb.cd.dd.e\naabbRccdRddde\n.abbbccccddd.", {**GOLD, "R": HEX["red"][5]}, "crown")
    return f


def hand_of_the_lich():
    """One of the five that sealed him in, and stayed to hold the door."""
    f = Fig(73)
    f.cloth("cape", [(19, 18), (9, 32), (4, 47), (2, 60)], [(38, 18), (34, 36), (31, 50), (28, 61)], "hair", 5.4, .1, bias=-.14, ragged=.2, sway=.5)
    f.cloth("robe", [(24, 26), (18.6, 43), (12, 60)], [(39, 26), (43.6, 43), (50, 60)], "black", 7, .1, deep=.32, bias=-.08, hem="gold", sway=.4)
    f.cloth("front", [(28.6, 36), (27.6, 48), (26.4, 60)], [(35, 36), (36, 48), (36.6, 60)], "teal", 2.4, .1, bias=-.04, hem="gold")
    ribcage(f, 31.4, 20.4, 5, 7)
    f.limb("band", [(24.6, 35, 1.5), (31.4, 37, 1.8), (38.6, 35, 1.5)], "gold", (), bias=-.04)
    f.art(29, 34, ".cde.\nbtTUe\nbTUUe\n.bcd.", {**GOLD, "t": HEX["ghost"][3], "T": HEX["ghost"][5], "U": HEX["ghost"][7]})
    if heroes.KIT.strike:
        bones(f, "far", ((39.4, 21.4), (45, 25), (50, 21)), .12)
        f.art(46, 13, CLAW, keys("bone"), "claw")
        f.art(48, 1, FIRE, GHOST, "fire", True)
        for x, y in ((57, 15), (59, 12), (60, 17), (56, 19)):
            f.dot(x, y, HEX["ghost"][5])
    else:
        bones(f, "far", ((39.4, 21.4), (46, 30), (49, 25)), .12)
        f.art(45, 21, "3....6.\n34..566\n.455667\n..4566.\n...45..", keys("bone"), "claw")
        f.art(44, 8, FIRE, GHOST, "fire", True)
    f.cloth("sleeve", [(38, 20), (42, 26), (41, 34)], [(43, 22), (47, 28), (46, 35)], "black", 1.4, .2, bias=.02, hem="gold")
    bones(f, "arm", ((21.4, 22), (15, 31), (18.4, 39)), .0)
    f.cloth("sleeven", [(16, 21), (10.4, 31), (10, 42)], [(25, 21), (20, 30), (19, 38)], "black", 2.4, .2, bias=-.04, hem="gold")
    f.limb("ringn", [(16.6, 35, 2), (17.8, 37.6, 1.8)], "gold", (), bias=.0)
    f.art(16, 38, LIMP, keys("bone"), "hand")
    f.limb("yoke", [(17, 24, 2.6), (23, 20, 3), (31, 21.6, 2.2), (38, 20, 2.8), (43, 23, 2.2)], "gold", (), bias=-.10)
    f.stroke([(16, 26), (23, 23), (31, 24), (43, 25.4)], -.34, .4, "yoke")
    for x in (20, 25, 36, 40):
        f.dot(x, 21, HEX["ghost"][5])
    f.art(26, 5, SKULL, {**keys("corpse"), "k": "06080c", "g": "45b0a2", "G": "f4fff6", "b": HEX["corpse"][7]}, "head")
    f.art(23, 0, """
......c....d......
..a...c....d...e..
..a..bc.cd.de..e..
.ab..bc.cd.de.de..
.aab.bcccdddee.e..
..aabbcTUddddee...
...abbbctcddde....
""", {**GOLD, "t": HEX["ghost"][3], "T": HEX["ghost"][5], "U": HEX["ghost"][7]}, "crown")
    return f


def masked_dead():
    """They buried her smiling."""
    f = Fig(75)
    for x, w in ((23, 2.4), (26, 2.2), (38, 1.8)):
        f.lock("mane", [(31 + (x - 31) * .5, 8, w), (x, 16, w), (x - 1.4, 26, w * .8), (x - 2, 34, .3)], "gold", bias=-.20)
    f.limb("farleg", [(35, 40, 3.2), (41, 48, 2.6), (41, 57, 1.9)], "corpse", (), bias=-.20)
    f.limb("leg", [(27.4, 40, 3.4), (22, 48, 2.8), (18.6, 57, 2)], "corpse", (), bias=-.14)
    for p, x in (("farfoot", 41.4), ("foot", 19)):
        f.limb(p, [(x, 57.8, 1.8), (x + 6, 59.2, 1.2)], "corpse", (), bias=-.06)
    f.limb("body", [(30.6, 20, 6), (31.4, 25, 6.6), (31.4, 31, 4.8), (31, 37, 6)], "moss", (), bias=-.10, gain=.85)
    f.swell("body", 28, 24.4, 3.6, 3.2, 0, -.02); f.swell("body", 35, 24.4, 3.2, 3.2, 0, .02)
    f.cloth("gown", [(25.6, 36), (20.6, 46), (17, 57)], [(37, 36), (41.4, 46), (43, 55)], "moss", 5.2, .2, deep=.30, bias=-.08, ragged=.42)
    f.limb("girdle", [(25.4, 34.6, 1.3), (31.4, 36.4, 1.5), (37, 34.6, 1.3)], "gold", (), bias=-.04)
    f.cloth("sash", [(30, 37), (29, 46), (30, 55)], [(33.6, 37), (34, 46), (33, 54)], "gold", 1.2, .1, bias=-.14, ragged=.2)
    for x, y in ((26, 21), (28, 23), (31, 24), (34, 23), (36, 21)):
        f.dot(x, y, HEX["gold"][5]); f.dot(x, y + 1, HEX["ghost"][4])
    f.limb("arm", [(22.4, 22, 2.9), (16.4, 30, 2.2), (18.6, 38.4, 1.5)], "corpse", ("body",), bias=-.10)
    f.limb("ringn", [(17.2, 33.6, 2.3), (18, 36, 2)], "gold", ("arm",), bias=-.06)
    f.art(17, 38, LIMP, keys("corpse"), "hand")
    reach(f, (39, 22), "corpse", ((45.6, 29), (51, 25)), ((45, 17), (52, 14)), .74, .0)
    f.limb("neck", [(32, 15, 1.9), (31.4, 20, 2.3)], "corpse", ("body",), bias=-.24)
    f.art(26, 1, """
....bccdde....
..abbccdddee..
.aabccRcdddee.
.abbcdddddeee.
.abcdddeddeeef
.abdddddeeeeff
.abkkkdddkkkef
.abkwkkdkkwkef
.abcdddkeeeef.
.abcdddkdeeef.
..abcdkkkeee..
..abkcdddekf..
..abckkkkkee..
...abcdddee...
....abcdde....
.....abcd.....
""", {"a": HEX["gold"][2], "b": HEX["gold"][3], "c": HEX["gold"][4], "d": HEX["gold"][5], "e": HEX["gold"][6], "f": HEX["gold"][7], "k": "160a0c", "w": HEX["ghost"][6], "R": HEX["ghost"][5]}, "head")
    return f


def mourning_shade():
    """She has forgotten whom. She has not stopped."""
    f = Fig(77)
    up = heroes.KIT.strike
    f.cloth("train", [(22, 24), (17, 38), (12, 50), (4, 60)], [(38, 24), (40, 38), (34, 50), (22, 61)], "violet", 6, .2, deep=.34, bias=-.12, ragged=.36, sway=.7)
    f.limb("body", [(30, 21, 6), (31, 27, 6), (31, 34, 6.4)], "violet", (), bias=-.08, gain=.85)
    f.cloth("veil", [(24, 6), (18, 20), (13, 36), (9, 50)], [(33, 3), (30, 16), (27, 32), (22, 48)], "hair", 4, .2, deep=.3, bias=-.06, ragged=.22, sway=.5)
    if up:
        for sh, el, wr in (((36, 21), (44, 19), (51, 15)), ((33, 24), (43, 28), (52, 27))):
            f.limb("far", [(*sh, 2.8), (*el, 1.9), (*wr, 1.2)], "corpse", (), bias=.0)
            f.art(round(wr[0]) - 3, round(wr[1]) - 8, CLAW, keys("corpse"), "claw")
    else:
        f.limb("arm", [(24, 23, 3), (27, 32, 2.4), (37, 24, 1.6)], "corpse", ("body",), bias=-.08)
        f.limb("far", [(37, 23, 2.8), (43, 29, 2), (40, 21, 1.5)], "corpse", ("body",), bias=.04)
        f.art(35, 15, "..45.6.\n.455667\n.345667\n345566.\n.34556.\n..445..", keys("corpse"), "hand")
    f.art(27, 3, """
...hhHHHJJ....
..hhHHHJJJJ...
.hhHHJJJ4JJJ..
.hhHJ23445JJ..
.hhH2234455J..
.hhH2kkk5kk6..
.hhH2kgGkkgG..
.hhH22GG55G6..
.hhH12GG45G...
.hhHh1G34kG...
.hhHh12kkk5...
.hhHHh1kkk4...
..hhHhh1234...
..hhHHhhh.....
""", {**keys("corpse"), "h": HEX["hair"][1], "H": HEX["hair"][2], "J": HEX["hair"][4], "k": "0a0a16", "g": HEX["ghost"][4], "G": HEX["ghost"][6]}, "head")
    if not up:
        f.art(36, 15, "..4.6.\n.4556.\n.4566.\n.455..", keys("corpse"), "hand")
    return f


def niche_lurker():
    """Folded for a thousand years into a hole meant for a jar."""
    f = Fig(79)
    up = heroes.KIT.strike
    bones(f, "farleg", ((36, 47), (45, 32), (46, 57)), -.14)
    f.limb("farleg", [(46, 58, 1.2), (52, 59.6, .7)], "bone", (), bias=-.10)
    if not up:
        bones(f, "fararm", ((36, 21), (51, 33), (49, 52)), -.10)
        f.art(46, 52, "34556.\n.4.5.6\n4.5.56\n4.5..6", keys("bone"), "fclaw")
    f.limb("body", [(23, 40, 5.4), (21, 32, 7), (25, 24, 7), (33, 20, 5.4)], "leather", (), bias=-.30, gain=.7)
    for k in range(7):                                           # ribs along the bend
        a = -2.8 + k * .34
        x, y = 29 + math.cos(a) * 11.4, 34 + math.sin(a) * 13
        u, v = 30 + math.cos(a) * 4, 35 + math.sin(a) * 5
        f.limb("ribs", [(x, y, 1), ((x + u) / 2 + 1, (y + v) / 2, .85), (u, v, .6)], "bone", ("body",), bias=-.06 + .03 * k, line=1)
        f.lump("knob", x - math.cos(a) * -1.6, y + math.sin(a) * 1.6, 1.6, 1.5, "bone", bias=-.04 + .03 * k)
    f.limb("hip", [(20, 45, 3), (27, 47, 2.8)], "bone", (), bias=-.12)
    bones(f, "leg", ((26, 47), (35, 33), (32, 57)), .06, 1.15)
    f.limb("leg", [(32, 58, 1.4), (38, 59.6, .9)], "bone", (), bias=.10)
    if up:
        bones(f, "arm", ((30, 22), (43, 19), (53, 26)), .12, 1.1)
        f.art(50, 18, CLAW, keys("bone"), "claw")
        bones(f, "arm2", ((28, 23), (14, 34), (15, 53)), -.02, 1.1)
        f.art(12, 53, "34556.\n.4.5.6\n4.5.56\n4.5..6", keys("bone"), "claw2")
    else:
        bones(f, "arm", ((28, 22), (13, 36), (17, 53)), .02, 1.15)
        f.art(14, 53, "34556.\n.4.5.6\n4.5.56\n4.5..6", keys("bone"), "claw2")
    f.cloth("rag", [(17, 41), (15, 48), (17, 56)], [(28, 45), (28, 51), (25, 57)], "leather", 2.4, .1, bias=-.10, ragged=.4)
    f.limb("neck", [(33, 20, 1.6), (38, 19, 1.4)], "bone", (), bias=-.10)
    f.art(36, 10, SKULL, {**keys("bone"), "k": "0c070b", "g": "c8481e", "G": "ffb04a"}, "head")
    for x, n in ((38, 8), (36, 12), (40, 4)):
        f.lock("mane", [(x + 1, 12, 1), (x - 1.4, 12 + n * .6, .9), (x - 2, 12 + n, .2)], "black", bias=.08)
    return f


def poltergeist():
    """All temper, and whatever comes to hand."""
    f = Fig(81)
    up = heroes.KIT.strike
    f.cloth("train", [(20, 27), (17, 40), (10, 50), (3, 55)], [(41, 27), (43, 38), (36, 51), (23, 61)], "ghost", 5, .2, deep=.32, bias=-.16, ragged=.42, sway=.9)
    f.limb("body", [(29, 24, 7.4), (32, 30, 6.6), (31, 36, 5)], "ghost", (), bias=-.16, gain=.8)
    for k in range(4):
        f.stroke([(24, 26 + 2.6 * k), (30, 28 + 2.6 * k), (37, 26 + 2.6 * k)], -.26, .45, "body")
    arms = [((22, 25), (12, 28), (9, 19)), ((38, 25), (48, 30), (53, 21))]
    if up:
        arms = [((22, 25), (13, 20), (17, 10)), ((38, 25), (47, 20), (54, 23))]
    for k, (a, b, c) in enumerate(arms):
        f.limb("arm%d" % k, [(*a, 3), (*b, 2.1), (*c, 1.4)], "ghost", ("body",), bias=-.10 + .08 * k)
        f.art(round(c[0]) - 4, round(c[1]) - 8, CLAW, keys("ghost"), "claw")
    f.art(23, 3, """
.3..4...5...6..
.33.44.55..56..
..33444555566..
.233444555566.6
.2334445556666.
223kk4455kk666.
233kkkk5kkkk66.
23kkyYk5kyYkk6.
233kkkk5kkkk66.
.22334kkk55666.
.2kkkkkkkkkkk6.
.2kWkWkWkWkWk6.
.2kkkkkkkkkkk5.
.2kkkrRRrkkkk5.
..2kkkkkkkkk5..
..2kWkWkWkWk5..
...2kkkkkkk5...
....2233445....
.....22334.....
""", {**keys("ghost"), "k": "04090e", "y": "f0a83a", "Y": "fff2b0", "W": "e6f6e4", "r": HEX["red"][2], "R": HEX["red"][3]}, "head")
    for (x, y, r), ramp in zip(((50, 8, 3) if not up else (57, 14, 3), (7, 40, 2.4), (45, 45, 2.6), (27, 56, 2)), ("stone", "stone", "leather", "stone")):
        f.lump("debris%d" % x, x, y, r, r * .8, ramp, .4, bias=.02)
        f.stroke([(x - r, y + .6), (x + r * .6, y + 1)], -.3, .4, "debris%d" % x)
    bones(f, "thrown", ((42, 54), (51, 50)), .0)
    return f


def stone_warden():
    """Carved to stand here. Nobody said it could not walk."""
    f = Fig(83)
    c = "stone"
    for p, x, b in (("farleg", 39.6, .0), ("leg", 24, -.10)):
        f.limb(p, [(x, 42, 5.4), (x, 50, 5), (x, 57, 5)], c, (), bias=b, gain=.8)
        f.limb(p + "k", [(x - 4.4, 48, 1.7), (x + 4.4, 48, 1.7)], c, (), bias=b + .12)
        f.poly(p + "f", [(x - 5.6, 55), (x + 6.6, 55), (x + 8.6, 60.4), (x - 5.8, 60.4)], c, lambda X, Y, b=b: .46 + b - .05 * (Y - 55))
        f.stroke([(x - 5, 57.8), (x + 8, 57.8)], -.26, .4, p + "f")
    f.limb("body", [(31, 22, 11), (31.6, 30, 11), (31.6, 38, 9.4)], c, (), bias=-.06, gain=.82)
    for k, y in enumerate((36, 39.6)):
        f.limb("belt", [(21.6 + k, y, 1.6), (31.6, y + 1.6, 1.8), (41.8 - k, y, 1.6)], c, (), bias=.06)
    f.cloth("kilt", [(23, 41), (22, 46), (22, 51)], [(41, 41), (42, 46), (42, 51)], c, 6, 0, deep=.18, bias=-.06)
    f.lump("ring", 32, 28.6, 5.4, 5.4, c, bias=.10); f.lump("well", 32, 28.6, 3.8, 3.8, c, bias=-.24)
    f.art(30, 26, ".gG.\ngGWG\ngGGG\n.gG.\n", {"g": HEX["ghost"][3], "G": HEX["ghost"][5], "W": HEX["ghost"][7]}, "rune")
    f.limb("far", [(43, 22, 5), (48, 28, 4), (45.6, 32, 3)] if not heroes.KIT.strike else [(43, 22, 5), (45, 23, 4), (45, 21, 3)], c, ("body",), bias=.06)
    x, y = fist_at()
    held(f, "maul")
    f.lump("fist", x, y, 3.4, 3.1, c, bias=.10)
    for k in (-1.2, .4, 1.9):
        f.stroke([(x - .6, y + k), (x + 3, y + k)], -.3, .35, "fist")
    f.limb("arm", [(18.6, 22, 5.6), (12.6, 31, 4.6), (14, 39, 3.8)], c, ("body",), bias=-.08)
    f.limb("bracer", [(11.6, 33, 4.9), (13.6, 38, 4.4)], c, ("arm",), bias=.0)
    f.lump("fistn", 14.6, 42, 3.8, 3.4, c, bias=-.02)
    for y0 in (41, 43):
        f.stroke([(14, y0), (18, y0)], -.3, .4, "fistn")
    f.limb("pauld", [(13.4, 23, 3.6), (18.6, 18.4, 5), (24.4, 18, 3.4)], c, (), bias=.02)
    f.limb("pauldf", [(38.4, 17.6, 3.2), (43.6, 18.6, 4.6), (47.6, 22.6, 3)], c, (), bias=.08)
    f.stroke([(12, 22.6), (18, 23), (25, 20.8)], -.3, .5, "pauld"); f.stroke([(39, 21), (47, 24.6)], -.3, .5, "pauldf")
    f.art(24, 2, """
.....34566.....
...233455667...
..22334455667..
.2233344555667.
.1111111122222.
.3344455566677.
.2kkkkk5kkkkk6.
.2kGWGk5kGWGk6.
.2233445 566667.
.22334k4k55667.
.2233444455666.
.12kkkkkkkkk56.
.1223344555666.
.1122334455566.
..12132435465..
..1121324354...
...11213243....
""".replace(" ", ""), {**keys(c), "k": "0c0c12", "G": HEX["ghost"][5], "W": HEX["ghost"][7]}, "head")
    for pts in (((20, 24), (24, 28), (23, 33)), ((38, 32), (41, 36)), ((36, 5), (34, 8)), ((12, 28), (15, 31))):    # cracks
        f.stroke(pts, -.5, .4)
    f.fur("moss", [(14, 20, 1.6), (19, 16.6, 1.8)], "moss", ang=1.7, spread=.5, length=3.4, w=.8, bias=-.02)
    return f


def waiting_husband():
    """Dressed for it. Any night now."""
    f = Fig(85)
    f.cloth("cape", [(20, 19), (12, 32), (8, 46), (7, 57)], [(31, 18), (27, 32), (24, 46), (22, 58)], "leather", 3.6, .1, bias=-.14, ragged=.26, sway=.5)
    bones(f, "farleg", ((35.4, 40), (41, 48), (40.6, 57)), .02)
    bones(f, "leg", ((27.4, 40), (22.6, 48), (19.6, 57)), -.06)
    for p, x in (("farboot", 41), ("boot", 19.8)):
        shoe(f, p, x, 58, "black", .08, 6)
        f.limb(p, [(x, 51, 2.8), (x, 56, 2.1)], "black", (p,), bias=.06)
    ribcage(f, 31.4, 20.6, 5, 7)
    f.cloth("coat", [(22.6, 20), (21, 31), (20.6, 42), (19, 52)], [(29, 21), (27.6, 31), (27, 42), (26, 51)], "auburn", 2, .1, bias=-.10, hem="gold", ragged=.12)
    f.cloth("coatf", [(35, 21), (35.6, 31), (36, 42), (37, 51)], [(40.4, 20), (40.6, 31), (42, 42), (43.6, 50)], "auburn", 1.8, .3, bias=-.02, hem="gold", ragged=.12)
    for y in (24, 28, 32, 36):
        f.dot(28, y, HEX["gold"][5]); f.dot(35, y, HEX["gold"][6])
    f.limb("sash", [(24, 35.6, 1.7), (31.4, 37.6, 1.9), (39, 35.6, 1.7)], "red", (), bias=-.02)
    f.cloth("sashd", [(33, 37), (34, 44), (33, 51)], [(36.4, 37), (38, 44), (36.4, 50)], "red", 1.2, .1, bias=.0, ragged=.2)
    f.limb("ruff", [(26, 19.4, 1.8), (31.6, 21, 1.8), (37, 19, 1.7)], "bone", (), bias=.10)
    f.lump("rose", 26.4, 25, 1.9, 1.9, "red", bias=.10); f.dot(26, 25, HEX["red"][2]); f.dot(25, 27, HEX["moss"][4])
    # the hand held out, with the ring in it
    if heroes.KIT.strike:
        bones(f, "far", ((39.6, 21.6), (46, 24), (52, 21)), .12)
        f.art(49, 13, CLAW, keys("bone"), "claw")
    else:
        bones(f, "far", ((39.6, 21.6), (45, 30), (51, 30)), .12)
        f.art(49, 27, "..cd....\n..d.e...\n..cd..6.\n34455667\n.3445566\n...45...", {**keys("bone"), **GOLD}, "palm")
    f.limb("sleeve", [(39, 21, 3.4), (44.4, 27.4 if not heroes.KIT.strike else 23.4, 2.8)], "auburn", (), bias=.0)
    bones(f, "arm", ((21.6, 22), (15.6, 30.6), (17.6, 39)), .0)
    f.limb("sleeven", [(21.4, 22, 3.8), (16.4, 29, 3.2)], "auburn", (), bias=-.10)
    f.limb("cuffn", [(16, 29.4, 3.4), (15.4, 31, 3.2)], "gold", (), bias=-.10)
    f.art(15, 39, LIMP, keys("bone"), "hand")
    for x, y, L in ((29, 8, 18), (27, 9, 22), (31, 6, 12)):
        f.lock("mane", [(x + 1, y, 1.8), (x - 2, y + L * .5, 1.7), (x - 2.6, y + L, .3)], "fur", bias=-.08)
    f.limb("neck", [(32.4, 16, 1.2), (31.6, 20, 1.3)], "bone", (), bias=-.12)
    f.art(27, 2, SKULL, {**keys("bone"), "k": "0c070b", "g": "6a86c8", "G": "dfe8ff"}, "head")
    f.art(27, 1, "..hhHHJ....\n.hhHHJJJJ..\nhhHHJ...J..\nhHH........\nhH.........\nhH.........\nhH", {"h": HEX["fur"][2], "H": HEX["fur"][3], "J": HEX["fur"][5]}, "hair")
    return f


def half_hand():
    """Nobody has told her she can stand down."""
    f = Fig(143)
    legs(f, "leather", "leather", cuff="fur", bias=-.10)
    ribcage(f, 31.4, 20.6, 5, 6.6)
    f.cloth("coat", [(22.8, 20), (22.4, 31), (22, 40), (20.6, 47)], [(30, 21), (29, 31), (29, 40), (28, 46)], "umber", 2, .1, bias=.02, ragged=.18)
    f.cloth("coatf", [(34, 21), (34.6, 31), (34.4, 40), (35, 46)], [(40, 20.4), (39.4, 31), (40, 40), (41.4, 46)], "umber", 1.8, .3, bias=.10, ragged=.18)
    for pts in (((25, 23), (24.6, 45)), ((27.4, 23), (27, 45)), ((36.4, 23), (37, 44)), ((38.4, 23), (39, 44))):
        f.stroke(pts, -.30, .4, "coat" if pts[0][0] < 31 else "coatf")
    belt(f, [(24, 35, 1.4), (31, 37, 1.5), (38.4, 35, 1.4)], studs=((28, 36), (35, 36)))
    f.limb("ruff", [(26, 19.6, 1.6), (31.6, 21, 1.6), (37, 19.4, 1.5)], "red", (), bias=.0)
    if heroes.KIT.strike:
        bones(f, "far", ((39.4, 21.4), (45, 24), (51, 27)), .12)
    else:
        bones(f, "far", ((39.4, 21.4), (46, 26.4), (45.4, 32)), .12)
    f.limb("sleeve", [(39, 21, 3.2), (44, 24.6 if not heroes.KIT.strike else 23, 2.6)], "umber", (), bias=.10)
    heroes.held(f, "sword")
    heroes.closed(f, "bone")
    # The hand that is short of three.
    bones(f, "arm", ((21.8, 22), (15.6, 30.4), (18.6, 38.6)), .0)
    f.limb("sleeven", [(21.6, 21.8, 3.6), (17, 28.4, 2.9)], "umber", (), bias=-.02)
    f.art(17, 38, "2345.\n3456.\n34.5.\n.3.45\n.3..4", keys("bone"), "hand")
    f.limb("neck", [(32.8, 15.8, 1.2), (31.8, 20, 1.3)], "bone", (), bias=-.12)
    f.art(27, 2, SKULL, {**keys("bone"), "k": "0c070b", "g": "3f7f78", "G": "b8f0e2"}, "head")
    f.art(26, 1, "...hHJ.k...\n..hHHJ.kk..\n.hHHJ...k..\n.hHJ....k..\nhHJ........\nhH.........\nhH.........\n.h", {"h": HEX["iron"][2], "H": HEX["iron"][4], "J": HEX["iron"][6], "k": "0c070b"}, "hair")
    return f


def wraith():
    """An empty hood, and the cold that fills it."""
    f = Fig(87)
    up = heroes.KIT.strike
    f.cloth("train", [(19, 22), (13, 36), (9, 49), (6, 61)], [(43, 22), (46, 36), (46, 49), (44, 61)], "black", 7, .1, deep=.32, bias=-.16, ragged=.44, sway=.8)
    f.limb("body", [(31, 22, 8.6), (31.6, 30, 7.4), (31.6, 40, 6)], "black", (), bias=-.24, gain=.7)
    f.cloth("tatter", [(25, 24), (23, 40), (22, 56)], [(38, 24), (39, 40), (37, 54)], "ghost", 3, .2, deep=.24, bias=-.32, ragged=.5)
    for pts in (((20, 30), (15, 44), (12, 58)), ((42, 30), (44.4, 44), (43.6, 57))):
        f.stroke(pts, .36, .45, "train")
    arms = [((22, 24), (13, 32), (14, 41)), ((40, 24), (48, 29), (53, 23))]
    if up:
        arms[1] = ((40, 24), (48, 17), (55, 14))
    for k, (a, b, c) in enumerate(arms):
        f.limb("sl%d" % k, [(*a, 5), ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, 4), (*b, 3.4)], "black", (), bias=-.12 + .08 * k)
        f.limb("arm%d" % k, [(*b, 1.7), (*c, 1.2)], "ghost", (), bias=.0)
        if k:
            f.art(round(c[0]) - 3, round(c[1]) - 8, CLAW, keys("ghost"), "claw")
        else:
            f.art(round(c[0]) - 2, round(c[1]), LIMP, keys("ghost"), "hand")
    for x0, y0, x1, y1 in ((20, 21, 13, 13), (23, 18, 18, 9), (41, 20, 48, 13), (39, 18, 43, 9)):
        f.limb("spike", [(x0, y0, 1.5), (x1, y1, .3)], "iron", (), bias=.10)
    f.limb("mantle", [(17, 24, 3), (23, 19.6, 4), (31, 21.6, 3), (39.4, 19.6, 4), (44, 24, 2.8)], "iron", (), bias=-.06)
    f.stroke([(16, 27), (23, 24), (31, 25), (45, 27)], -.34, .5, "mantle"); f.stroke([(18, 21), (24, 17)], .3, .45, "mantle")
    f.art(23, 1, """
........23......
......12334.....
.....1223344....
....112233445...
...11223334455..
..112233kkkk45..
..11223kkkkkk45.
.11223kkkkkkkk5.
.1122kkkkkkkkk5.
.1122kkGWkkGWk4.
.1122kkgGkkgGk4.
.1122kkkkkkkkk4.
.11223kkkggkk45.
..11223kkkkkk4..
..111223kkkk45..
...1112223344...
....11122233....
""", {**keys("black"), "k": "04060a", "g": HEX["ghost"][3], "G": HEX["ghost"][5], "W": HEX["ghost"][7]}, "head")
    return f


def grave_beetle():
    """Fat on what the ghouls leave."""
    f = Fig(89)
    up = heroes.KIT.strike
    for pts in (((39, 44), (46, 38), (52, 57)), ((30, 46), (35, 40), (37, 57)), ((18, 45), (10, 40), (5, 56))):
        for a, b, w in zip(pts, pts[1:], (1.7, 1.3)):
            f.limb("back", [(*a, w), (*b, w * .7)], "black", (), bias=-.06)
    f.lump("shell", 23, 36, 19, 14.4, "teal", -.10, bias=-.16, gain=1.15)
    f.swell("shell", 25, 29, 12, 6, -.05, -.02)
    f.stroke([(5, 38), (22, 33.6), (41, 33)], -.44, .7, "shell"); f.stroke([(6, 36.4), (22, 32), (40, 31.4)], .26, .5, "shell")
    for k in range(4):
        f.stroke([(12 + 7 * k, 24 + abs(k - 1.4) * 1.6), (10 + 7 * k, 31.6)], -.16, .45, "shell")
        f.stroke([(12 + 7 * k, 37), (13 + 7 * k, 47)], -.16, .45, "shell")
    f.stroke([(17, 25), (26, 23)], .55, .8, "shell"); f.stroke([(29, 24), (33, 26)], .4, .6, "shell")
    f.limb("under", [(8, 45, 2), (23, 49.6, 2.4), (39, 46, 2)], "leather", ("shell",), bias=-.08)
    f.lump("neck", 42, 37, 6.4, 8, "teal", .1, bias=-.12)
    f.stroke([(39, 30.6), (43, 34), (47, 33)], .3, .5, "neck")
    for x, y, u, v in ((37, 30, 34, 25), (41, 29, 41, 23), (45, 31, 48, 26)):
        f.limb("horn", [(x, y, 1.2), (u, v, .3)], "gold", (), bias=-.04)
    f.lump("head", 49, 40, 4.8, 4.6, "black", 0, bias=.08)
    f.art(48, 37, ".RS.\nRSYS\n.RS.", {"R": HEX["red"][3], "S": HEX["red"][5], "Y": "fff0c0"}, "eye")
    jaws = (((51, 38), (58, 32), (61, 37)), ((51, 43), (58, 48), (61, 42))) if not up else (((51, 37), (56, 27), (62, 26)), ((51, 43), (57, 51), (62, 50)))
    for a, b, c in jaws:
        f.limb("jaw", [(*a, 1.8), (*b, 1.7), (*c, .4)], "gold", (), bias=.04)
    for a, b in (((47, 35), (53, 22)), ((49, 35), (59, 25))):
        f.limb("feel", [(*a, .6), ((a[0] + b[0]) / 2 - 1, (a[1] + b[1]) / 2 - 3, .5), (*b, .5)], "black", (), bias=.16, line=1)
    for pts in (((36, 48), (43, 45), (46, 59)), ((25, 50), (29, 45.6), (29, 59.4)), ((14, 48), (7, 47), (11, 59.4))):
        for a, b, w in zip(pts, pts[1:], (2.2, 1.7)):
            f.limb("leg", [(*a, w), (*b, w * .55)], "black", (), bias=.14)
        f.lump("leg", *pts[1], 1.9, 1.8, "black", bias=.2)
        for k in (.4, .7):
            x, y = (pts[1][i] + (pts[2][i] - pts[1][i]) * k for i in (0, 1))
            f.limb("hook", [(x, y, .7), (x - 2, y + 1.4, .3)], "black", (), bias=.10, line=1)
    return f


def grave_mold():
    """It looks like a good thing to rest your head on."""
    f = Fig(91)
    rng = random.Random(8)
    for x, y, r in ((12, 55, 7), (24, 57, 8), (38, 56, 8.4), (51, 57, 6.6), (18, 50, 5), (32, 50, 6), (45, 50, 5)):
        f.lump("bed%d" % x, x, y, r, r * .52, "bog", bias=-.06)
        for _ in range(5):
            f.shade(x + rng.uniform(-r, r) * .7, y + rng.uniform(-2, 2), 1.3, 1, rng.choice((-.3, .24)), 0, "bed%d" % x)
    skulltop = "..3456..\n.345667.\n34566777\n3kk5kk67\n3kk5kk6.\n.34k56.."
    f.art(41, 49, skulltop, {**keys("bone"), "k": "0c070b"}, "skull")
    caps = ((11, 41, 4), (20, 31, 5.4), (30, 38, 4.4), (38, 26, 6), (50, 37, 4.8), (45, 44, 3), (16, 47, 2.8), (27, 47, 3))
    for k, (x, y, r) in enumerate(caps):
        foot = x + (32 - x) * .12
        f.limb("stem%d" % k, [(foot, 55, 1.6), (x + .6, (y + 55) / 2, 1.2), (x, y + 1, 1.3)], "pale", (), bias=-.18)
        f.lump("gill%d" % k, x, y + 1.4, r * .92, r * .34, "leather", bias=-.12)
        f.lump("cap%d" % k, x, y - .4, r, r * .62, "auburn", bias=.02, joins=("gill%d" % k,), line=1)
        for _ in range(int(r)):
            f.dot(x + rng.uniform(-r, r) * .6, y - 1 - rng.uniform(-.5, r * .3), HEX["pale"][6], "cap%d" % k)
    if heroes.KIT.strike:
        for _ in range(46):
            a, d = rng.uniform(0, 6.3), rng.uniform(6, 20)
            f.dot(32 + math.cos(a) * d * 1.3, 24 + math.sin(a) * d * .9, HEX["gold"][rng.choice((4, 5, 6))], "spore", True)
    return f


def rat(f, x, y, s, tone, k, open_=False, b=0.):
    """One rat running right: `s` from rump to nose, feet at `y`."""
    p = "rat%d" % k
    u = s / 22
    q = lambda a, c, w: (x + a * u, y - c * u, w * u)
    f.limb(p + "t", [q(1, 4, 1), q(-5, 6.4, .9), q(-9, 3, .7), q(-13, 5, .4)], "pale", (), bias=-.16, line=2)
    for a in (4, 14.6):                                          # feet on the far side
        f.limb(p + "g", [q(a, 3, 1.4), q(a + 2.6, .4, .8)], "pale", (), bias=-.30, line=1)
    f.limb(p, [q(2.6, 5, 4.2), q(6, 6.2, 5), q(11, 5.4, 4), q(15, 5, 3.4)], tone, (), bias=b, line=3)
    f.swell(p, x + 4.4 * u, y - 4.6 * u, 4 * u, 3.8 * u, 0, b + .06)
    f.limb(p + "h", [q(16, 5.4, 3.2), q(19.4, 4.4, 2.1), q(23, 3, .9)], tone, (p,), bias=b + .10, line=2)
    f.lump(p + "e", x + 15 * u, y - 9 * u, 1.9 * u, 2 * u, "pale", bias=-.02, line=2)
    f.lump(p + "e", x + 17.4 * u, y - 8.4 * u, 1.4 * u, 1.6 * u, "pale", bias=.10, line=2)
    for a in (3, 13):
        f.limb(p + "f", [q(a, 3.4, 2 if a < 5 else 1.5), q(a + 1, .8, 1), q(a + 3.4, .2, .7)], "pale" if a > 5 else tone, (p,), bias=b - .04, line=1)
    for a in range(4):                                           # wet fur down the back
        f.stroke([q(2 + 3.4 * a, 10 - .5 * a, .4), q(.6 + 3.4 * a, 6.4, .4)], -.24, .4, p)
    f.dot(round(x + 18.6 * u), round(y - 5.4 * u), "ffb04a"); f.dot(round(x + 23.4 * u), round(y - 3 * u), HEX["pale"][6])
    if open_:
        a, c = round(x + 20 * u), round(y - 1.6 * u)
        f.art(a, c, "bRb\nRR.", {"b": HEX["bone"][7], "R": HEX["red"][3]}, p + "m")


def rat_pack():
    """One would be a nuisance."""
    f = Fig(93)
    up = heroes.KIT.strike
    spots = ((27, 34, 19, "black", -.06), (12, 40, 20, "fur", -.10), (34, 44, 20, "leather", -.04), (13, 51, 22, "black", .0), (35, 55, 21, "fur", .02), (10, 60, 22, "leather", .02), (36, 61, 18, "black", .08))
    for k, (x, y, s, tone, b) in enumerate(spots):
        if up:
            x, y = min(x + 4, 38), y - (14, 2, 9, 5, 0, 1, 0)[k]
        rat(f, x, y - 1, s, tone, k, up or k in (2, 5), b)
    return f


def urn_swarm():
    """The lid was on for a reason."""
    f = Fig(95)
    f.limb("urn", [(29, 45, 5), (29, 49, 9), (29, 54, 10), (29, 58.6, 6)], "auburn", (), bias=-.04)
    f.limb("lip", [(22.4, 43, 1.4), (29, 44, 1.6), (35.8, 43, 1.4)], "auburn", (), bias=.10)
    f.lump("mouth", 29, 42.8, 5.6, 1.4, "black", bias=-.2)
    for y in (49, 56):
        f.stroke([(19, y), (29, y + 1.6), (39, y)], -.4, .5, "urn")
    for x in range(21, 38, 4):
        f.dot(x, 52, HEX["gold"][5]); f.dot(x + 1, 53, HEX["gold"][4]); f.dot(x + 2, 52, HEX["gold"][6])
    f.stroke([(33, 47), (35, 52), (33, 57)], -.6, .4, "urn")
    f.limb("lid", [(43, 58.6, 1.6), (50, 59, 1.8)], "auburn", (), bias=.04); f.lump("knob", 47, 56.6, 1.4, 1.3, "gold")
    rng = random.Random(12)
    up = heroes.KIT.strike
    wings = ("56...56\n5665665\n.56k65.\n..5k5..", ".56.56.\n5566655\n..k6k..\n...k...", "566..\n5566k.\n.55k65\n..5.65", "..55.\n56k65\n.5k5.")
    for k in range(24):
        t = (k + 1) / 24
        a = k * 2.4
        r = (3 + 19 * t ** .8) * rng.uniform(.5, 1.05)
        x, y = 31 + math.sin(a) * r + (10 * t if up else 0), 39 - 34 * t + rng.uniform(-3, 3) + (8 * t if up else 0)
        dim = 0 if k % 3 else 1
        f.art(round(min(55, max(2, x - 3))), round(max(1, y - 1)), wings[k % 4], {**{str(i): HEX["corpse"][max(0, i - dim)] for i in range(8)}, "k": HEX["black"][2]}, "moth%d" % k)
    face = "..3456..\n.345667.\n34566777\n3kk5kk67\n3kGkGk6.\n.34k56..\n..k5k6.."
    f.art(28 + 10 * up, 13 + 6 * up, face, {**keys("corpse"), "k": "0c0a10", "G": "ffb04a"}, "mothface")
    return f


def press(f, height, turned=False, foot=60, lean=0.):
    """The figure sunk to `height` of what it was, or `turned` on its back."""
    import numpy as np
    from sculpt import Fig as Clay, K, M
    out = Clay()
    out.names = f.names
    row, col = np.mgrid[0:M, 0:M]
    up = (foot * K - row) / height                               # how high that pixel stood
    top = np.nonzero((f.mat >= 0).any(1))[0][0]
    sy = np.rint(top + up if turned else foot * K - up).astype(int)
    sx = np.rint(col - lean * up).astype(int)
    ok = (sy >= 0) & (sy < M) & (row <= (foot + 1) * K) & (sx >= 0) & (sx < M) & (up >= 0)
    sy, sx = np.clip(sy, 0, M - 1), np.clip(sx, 0, M - 1)
    for name in ("mat", "tone", "part", "raw"):
        getattr(out, name)[ok] = getattr(f, name)[sy, sx][ok]
    out.tone -= .08
    return out


def wisps(ramp, rag=None):
    """What a shade leaves: damp on the flags, and it goes too."""
    f = Fig(3)
    if rag:
        f.cloth("rag", [(14, 55), (12, 57), (9, 60)], [(46, 54), (50, 57), (54, 60)], rag, 7, .2, deep=.34, bias=-.12, ragged=.3)
        f.limb("fold", [(18, 55, 2), (30, 53, 2.6), (43, 55, 2)], rag, (), bias=-.06)
    for x, y, h in ((14, 57, 7), (25, 52, 9), (36, 58, 8), (48, 54, 7)):
        f.limb("w%d" % x, [(x, y, 2.4), (x + 1, y - h * .5, 1.4), (x - .6, y - h, .3)], ramp, (), bias=.02)
        f.dot(x, y - 1, HEX[ramp][7], "w%d" % x)
    return f


def dead_mold():
    f = Fig(5)
    for x, y, r in ((13, 57, 6), (26, 58, 7), (40, 57, 7.4), (52, 58, 5)):
        f.lump("bed%d" % x, x, y, r, r * .42, "bog", bias=-.14)
    for x, y, u, v in ((16, 55, 9, 52), (28, 55, 36, 51), (42, 55, 50, 53)):    # trodden flat
        f.limb("stem%d" % x, [(x, y, 1.2), (u, v, 1)], "pale", (), bias=-.24)
        f.lump("cap%d" % x, u, v, 3.4, 2, "auburn", .3, bias=-.12)
    return f


def dead_rats():
    f = Fig(7)
    for k, (x, y, s, tone) in enumerate(((8, 53, 20, "black"), (32, 54, 19, "fur"), (16, 60, 21, "leather"))):
        rat(f, x, y - 1, s, tone, k, False, -.06)
    return press(f, .92, True)


def dead_urn():
    f = Fig(9)
    f.limb("urn", [(20, 57, 5.4), (29, 56, 5), (34, 58, 3)], "auburn", (), bias=-.10)
    f.lump("mouth", 35, 56, 3, 3.6, "black", bias=-.2)
    for x, y, r in ((44, 58, 3), (51, 59, 2.2), (11, 59, 2.6), (40, 54, 2)):
        f.poly("shard%d" % x, [(x - r, y + r * .4), (x - r * .2, y - r), (x + r, y - r * .2), (x + r * .5, y + r * .7)], "auburn", .46 + (x % 3) * .07)
    for x, y in ((16, 50), (24, 48), (43, 51), (48, 55), (30, 60), (37, 61)):    # and moths that will not get up
        f.art(x - 2, y, "56k65\n.5k5.", {**keys("corpse"), "k": HEX["black"][2]}, "moth%d" % x)
    return f


# Those who do not fall like a man on his back.
FALLEN = {
    "ghoul": lambda f: press(f, .42), "crypt_spider": lambda f: press(f, .55, True), "grave_beetle": lambda f: press(f, .72, True),
    "bone_heap": lambda f: press(f, .5), "niche_lurker": lambda f: press(f, .42), "bog_dead": lambda f: press(f, .40),
    "poltergeist": lambda f: wisps("ghost"), "wraith": lambda f: wisps("ghost", "black"), "mourning_shade": lambda f: wisps("corpse", "violet"),
    "grave_mold": lambda f: dead_mold(), "rat_pack": lambda f: dead_rats(), "urn_swarm": lambda f: dead_urn(),
}

ALL = {f.__name__: f for f in (
    bone_walker, ghoul, wight, shambler, crypt_spider, tomb_cultist, blood_bound, bog_dead, bogwalker, bone_heap, ghoul_guest,
    ghoul_king, hand_of_the_lich, masked_dead, mourning_shade, niche_lurker, poltergeist, stone_warden, waiting_husband, half_hand, wraith,
    grave_beetle, grave_mold, rat_pack, urn_swarm)}
