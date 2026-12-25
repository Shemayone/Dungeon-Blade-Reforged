"""The animals further out: wolf, bear, elk, black grouse, duck and sheep, drawn as
`wildlife.py` draws the deer and with the same five frames, looking right:
at ease, the breath, at a run or on the wing, dead, and the last by kind (a
wolf with its head down, a bear on its hind legs, the others feeding).

    python3 tools/art/wildlife_more.py              # writes godot/art/creatures
    python3 tools/art/wildlife_more.py --board X    # and a proof sheet at X
"""
import math
import sys

import wildlife
from heroes import HEX
from sculpt import Fig
from wildlife import EASE, FEED, RUN, shank

PALMS = """
.cc.........cc..
.bcc.c...c.ccb..
..bbcbc.cbcbb...
..abbbb.bbbba...
...abbb.bbba....
....abb.bba.....
.....abeb.......
......aeb.......
"""
HORN = wildlife.HORN


def wolf(pose):
    """Grey, high in the shoulder, and looking at you already."""
    f = Fig(53)
    c = "stone"
    run, low = pose == RUN, pose == FEED
    if run:
        shank(f, "farhind", [(18, 43), (10, 47), (3.4, 50)], (3.8, 2.1, 1.4), c, -.26)
        shank(f, "farfore", [(38, 43), (47, 46), (54, 48)], (3.2, 1.8, 1.3), c, -.24)
        f.fur("tail", [(13, 38, 2.4), (6, 36, 3), (1.6, 36.6, 1.6)], c, (), ang=2.9, length=3, w=.8, bias=-.10)
        body, head = [(15, 40, 5.8), (26, 39, 6.2), (37, 38, 7.4)], (49, 33.6)
    else:
        shank(f, "farhind", [(19, 45), (21.6, 51), (18.6, 58.4)], (4, 2, 1.4), c, -.28)
        shank(f, "farfore", [(39, 45), (39.6, 52), (40, 58.4)], (3.2, 1.7, 1.3), c, -.26)
        f.fur("tail", [(12, 41, 2.4), (8.4, 47, 3), (8, 53, 1.7)], c, (), ang=1.7, length=3, w=.8, bias=-.12)
        body = [(15, 41.6, 5.8), (26, 40.6, 6), (36.6, 39.6, 7.4)]
        head = (46.4, 30.6) if not low else (49.4, 41)
    f.limb("body", body, c, (), bias=-.06)
    x, y = body[-1][:2]
    f.swell("body", body[0][0], body[0][1], 5.4, 5.6, 0, .03)
    f.stroke([(20, body[1][1] + 5), (33, body[1][1] + 5.6)], .22, 1, "body")
    f.fur("saddle", [(x + 1, y - 4.6, 3.2), (27, body[1][1] - 4, 2.4), (17, body[0][1] - 4, 1.8)], "black", ("body",), ang=2.7, length=3.4, w=.8, bias=.10)
    if run:
        shank(f, "hind", [(15.6, 42), (10, 48.6), (5, 55)], (5, 2.4, 1.5), c, .0, ("body",))
        shank(f, "fore", [(37, 42), (44.6, 47.6), (50, 54.6)], (4, 2.1, 1.5), c, .06, ("body",))
    else:
        shank(f, "hind", [(15.6, 44), (17.8, 51), (13.6, 59)], (5.2, 2.4, 1.5), c, .0, ("body",))
        shank(f, "fore", [(36.6, 44), (36.4, 51.6), (36, 59)], (4, 2, 1.5), c, .06, ("body",))
    hx, hy = head
    f.limb("neck", [(x + .4, y - 1.6, 6.6), ((x + hx) / 2 + .4, (y + hy) / 2, 5.6), (hx - 1, hy + .8, 4.2)], c, ("body",), bias=.0)
    f.fur("ruff", [(x + 4.6, y + 1.6, 3), ((x + hx) / 2 + 2, (y + hy) / 2 + 3.4, 2.8), (hx - 1.4, hy + 3.4, 2)], c, ("neck", "body"), ang=1.7, length=3.4, w=.9, bias=.10)
    for part, a, b, t in (("farear", (hx + 1.4, hy - 3), (hx + 2.6, hy - 8), -.1), ("ear", (hx - 2.4, hy - 2.6), (hx - 3.6, hy - 8.4), .08)):
        f.limb(part, [(*a, 1.9), (*b, .4)], c, (), bias=t, line=1)
    tip = (hx + 10, hy + 3) if not low else (hx + 9.6, hy + 4.4)
    f.limb("head", [(hx, hy, 4.3), (hx + 4.4, hy + 1.2, 2.9), (*tip, 1.5)], c, ("neck",), bias=.08, line=2)
    f.stroke([(hx + 1, hy + 3.2), (tip[0] - 1, tip[1] + 1)], .30, 1, "head")
    f.stroke([(hx + 2, hy - 2.4), (tip[0] - 1, tip[1] - 1.4)], -.20, .7, "head")
    f.dot(tip[0] + 1, tip[1] - .6, "0c070b"); f.dot(tip[0] + 1, tip[1] + .4, "0c070b")
    f.art(round(hx + 2), round(hy - 1), "kYk\n.k.", {"k": "0c070b", "Y": "f6d25a"}, "eye")
    if low or run:                                               # the teeth
        f.art(round(tip[0]) - 4, round(tip[1]) + 1, "WkWk\n.kk.", {"k": "2d0d0c", "W": HEX["bone"][7]}, "teeth")
    return f


def bear(pose):
    """A hill with a mouth."""
    f = Fig(59)
    c = "umber"
    if pose == FEED:                                             # up on its hind legs
        f.limb("farleg", [(36, 48, 6.4), (39, 54, 4.6), (40.4, 58.6, 3.4)], c, (), bias=-.26)
        f.limb("fararm", [(40, 26, 5), (48, 29, 3.8), (51.4, 35, 3)], c, (), bias=-.24)
        f.limb("body", [(28, 47, 10), (30, 37, 11.6), (33, 25, 9)], c, (), bias=-.10)
        f.swell("body", 28, 46, 8, 8, 0, .03); f.swell("body", 33, 28, 7, 7, 0, .02)
        for k in range(16):
            x, y = 21 + (k * 5) % 21, 22 + (k * 7) % 30
            f.stroke([(x, y), (x - 1, y + 3.6)], -.16 if k % 2 else .10, .5, "body")
        f.limb("leg", [(26, 49, 7.4), (28, 55, 5.4), (30, 59, 3.8)], c, ("body",), bias=.0)
        f.limb("arm", [(31, 26, 5.8), (39, 32, 4.6), (43.4, 38.6, 3.6)], c, ("body",), bias=.04)
        for n in range(3):
            f.limb("claw", [(42 + 2 * n, 41, .7), (42.6 + 2 * n, 44, .3)], "bone", (), bias=.0, line=1)
            f.limb("claw", [(50 + 1.6 * n, 37, .6), (50.6 + 1.6 * n, 39.6, .3)], "bone", (), bias=-.2, line=1)
        hx, hy = 37, 13.6
        neck = [(33, 22, 8), (36, 17, 6.4)]
    else:
        run = pose == RUN
        lift = -1.6 if run else 0
        if run:
            legs = (("farhind", [(17, 45), (10, 50), (5, 54)], -.28), ("farfore", [(40, 45), (47, 50), (53, 53)], -.26),
                    ("hind", [(13, 45), (8, 52), (4, 57.6)], -.04), ("fore", [(36, 46), (43, 52), (49, 57.4)], .02))
        else:
            legs = (("farhind", [(19, 47), (21, 53), (21, 58)], -.28), ("farfore", [(41, 47), (42, 53), (43, 58)], -.26),
                    ("hind", [(13, 46), (14, 53), (13, 58.4)], -.04), ("fore", [(35, 47), (35, 53), (35.6, 58.4)], .02))
        for part, pts, b in legs[:2]:
            shank(f, part, pts, (6, 4, 3), c, b, (), c)
        f.limb("body", [(12.6, 40 + lift, 9.4), (22, 36.6 + lift, 11), (31, 34 + lift, 12.4), (38, 35 + lift, 10.6)], c, (), bias=-.12)
        f.swell("body", 13, 40 + lift, 8, 8, 0, .02); f.swell("body", 34, 33 + lift, 8, 9, 0, .03)
        for k in range(22):
            x, y = 7 + (k * 7) % 34, 29 + (k * 5) % 16 + lift
            f.stroke([(x, y), (x - 2.4, y + 3.4)], -.16 if k % 2 else .11, .5, "body")
        for part, pts, b in legs[2:]:
            shank(f, part, pts, (7, 4.6, 3.3), c, b - .06, ("body",), c)
        for x, y in ((legs[2][1][-1]), (legs[3][1][-1])):
            for n in range(3):
                f.dot(x + 1.6 + n * 1.4, y + 1.6, HEX["bone"][6])
        hx, hy = (47, 33 + lift)
        neck = [(39, 33 + lift, 8.6), (44, 32.6 + lift, 6.8)]
    f.limb("neck", neck, c, ("body",), bias=-.06)
    f.lump("farear", hx + 1.6, hy - 6, 1.9, 1.9, c, bias=-.16, line=1)
    f.limb("head", [(hx, hy, 5.8), (hx + 4, hy + 1.6, 4)], c, ("neck",), bias=.02)
    f.limb("muzzle", [(hx + 5, hy + 2.6, 2.7), (hx + 9.4, hy + 3.4, 1.9)], "tan", ("head",), bias=.0, line=2)
    f.lump("ear", hx - 3, hy - 5.4, 2.3, 2.3, c, bias=.10, line=2)
    f.dot(hx + 11, hy + 2, "0c070b"); f.dot(hx + 10, hy + 2, "0c070b"); f.dot(hx + 11, hy + 3, "0c070b")
    f.art(round(hx + 3), round(hy - 1), "ko\n.k", {"k": "0c070b", "o": "e4934d"}, "eye")
    if pose in (FEED, RUN):
        f.art(round(hx + 5), round(hy + 5), "WkkW\n.rr.\n.kk.", {"k": "2d0d0c", "r": HEX["red"][3], "W": HEX["bone"][7]}, "teeth")
    return f


def elk(pose):
    """Taller than a horse, and it never looks as if it knew."""
    f = Fig(61)
    c = "fur"
    run, down = pose == RUN, pose == FEED
    lift = -2 if run else 0
    if run:
        legs = (("farhind", [(17, 34), (12, 43), (6, 46), (3, 53)], -.28), ("farfore", [(39, 34), (47, 40), (53, 42), (58, 47)], -.26),
                ("hind", [(14, 33), (12, 43), (7, 49), (5, 56)], -.02), ("fore", [(38, 34), (46, 38), (50, 46), (47, 51)], .04))
    else:
        legs = (("farhind", [(19, 35), (21.6, 43.6), (18, 50), (19.6, 58.4)], -.28), ("farfore", [(41, 35), (42, 44), (41.8, 51), (42.6, 58.4)], -.26),
                ("hind", [(15, 35), (17, 44), (12.4, 50), (14, 59)], -.02), ("fore", [(37, 35), (37.2, 45), (36.4, 51), (37, 59)], .04))
    for part, pts, b in legs[:2]:
        shank(f, part, pts, (4.6, 2.6, 1.6, 1.4), "bone", b)
    f.limb("body", [(14, 31 + lift, 7), (23, 29.6 + lift, 8), (32, 27.6 + lift, 9.2), (38.6, 27 + lift, 8.6)], c, (), bias=-.12)
    f.swell("body", 14, 31 + lift, 6, 6.4, 0, .02); f.swell("body", 35, 27 + lift, 7, 7.6, 0, .03)
    f.stroke([(21, 36 + lift), (32, 36 + lift)], .16, 1, "body")
    f.fur("crest", [(37, 19.6 + lift, 2.4), (31, 19.6 + lift, 2)], "black", ("body",), ang=2.6, length=3, w=.8, bias=.06)
    for part, pts, b in legs[2:]:
        shank(f, part, pts, (5.8, 3, 1.8, 1.5), c, b, ("body",))
        f.stroke([pts[1], pts[2], pts[3]], .26, 1.6, part)
    f.limb("tail", [(7.4, 28 + lift, 1.2), (6, 32 + lift, .8)], c, (), bias=.06, line=1)
    hx, hy, bend = (49, 20 + lift, (44.6, 23 + lift)) if not down else (50, 41, (47, 33))
    f.limb("neck", [(40, 25 + lift, 7), (*bend, 5.4), (hx - .6, hy, 4)], c, ("body",), bias=-.04)
    f.limb("farear", [(hx - .4, hy - 2, 1.4), (hx - 1, hy - 6.6, .5)], c, (), bias=-.2, line=1)
    f.art(round(hx) - 9, round(hy) - 11, PALMS, HORN, "horn")
    tip = (hx + 9.6, hy + 7) if not down else (hx + 5, hy + 12)
    mid = ((hx + tip[0]) / 2 + 1, (hy + tip[1]) / 2 - .4)
    f.limb("head", [(hx, hy, 3.9), (*mid, 3.1), (*tip, 3)], c, ("neck",), bias=.04, line=2)
    f.swell("head", tip[0], tip[1], 2.6, 2.6, 0, .08)
    f.fur("bell", [(hx + 1, hy + 4.6, 1.2), (hx, hy + 6.6, 1)], "black", (), ang=1.6, length=4, w=.7, bias=.05)
    f.limb("ear", [(hx - 2.4, hy - 2, 1.6), (hx - 7, hy - 4, .6)], c, (), bias=.12, line=1)
    f.dot(hx + 2.4, hy - .6, "0c070b"); f.dot(hx + 3.4, hy - .6, "0c070b")
    f.dot(tip[0] + 2, tip[1], "0c070b"); f.dot(tip[0] + 1, tip[1] + 2, HEX["black"][3])
    return f


def bird(pose, duck):
    """A blackcock with his lyre of a tail, or a drake on the mud."""
    f = Fig(67 if duck else 71)
    c = "stone" if duck else "black"
    head = "moss" if duck else "hair"
    if pose == RUN:                                              # on the wing
        f.limb("farwing", [(33, 36, 3.4), (37, 26, 3), (43, 18, 1)], c, (), bias=-.24)
        f.limb("tail", [(22, 42, 2.6), (14, 45, 2.4 if not duck else 1.4)], c if not duck else "bone", (), bias=-.08)
        f.limb("body", [(23, 41, 4), (30, 38.6, 5), (37, 36, 3.6)], c, (), bias=.0)
        f.stroke([(24, 44), (34, 42)], .30, 1.4, "body")
        f.limb("wing", [(31, 37, 4.4), (25, 26, 4), (18, 17, 1.2)], c, ("body",), bias=.10)
        for n in range(4):
            f.stroke([(29 - 2.6 * n, 36 - 4 * n), (22 - 2 * n, 34 - 4.6 * n)], -.24, .6, "wing")
        f.stroke([(30, 33), (24, 29)], .5, 1, "wing")
        hx, hy = 43, 32.4
        f.limb("neck", [(37, 35.6, 3), (hx - 1, hy + .6, 2.2)], head, ("body",), bias=.0)
    else:
        for x, b in ((31, -.2), (27.6, .0)):
            f.limb("leg", [(x, 54, 1.1), (x + .4, 58.6, .8)], "auburn", (), bias=b, line=1)
            f.limb("foot", [(x - 1, 59, .7), (x + 3, 59.2, .7)], "auburn", (), bias=b, line=1)
        if duck:
            f.limb("tail", [(19, 48, 2.4), (13.6, 45.6, 1)], "bone", (), bias=.0)
        else:                                                    # the lyre
            f.limb("tail", [(20, 47, 2.8), (13, 42, 2), (10, 36, 1.2), (12.4, 33.6, .8)], c, (), bias=.08)
            f.limb("under", [(20, 49.6, 2.2), (14.6, 47.6, 2), (12, 45, 1)], "bone", (), bias=.10, line=1)
        f.limb("body", [(20, 49.6, 4), (27, 49, 6.2), (34, 48, 5)], c, (), bias=.0)
        f.stroke([(22, 54), (33, 53.6)], .24, 1.2, "body")
        f.limb("wing", [(33, 47, 3.4), (26, 47.6, 3.4), (18.6, 49, 1.2)], c, ("body",), bias=.12, line=2)
        f.stroke([(29, 49.6), (23, 50.4)], .5, .9, "wing")
        hx, hy = (39.6, 37) if pose == EASE else (42, 55)
        mid = (37.6, 43) if pose == EASE else (39.6, 51)
        f.limb("neck", [(34.6, 46.6, 4), (*mid, 2.8), (hx, hy, 2.4)], head, ("body",), bias=.02)
        if duck:
            f.limb("ring", [(36, 45.6, 1.6), (38.6, 44.6, 1.6)] if pose == EASE else [(36.4, 50, 1.6), (38, 47.4, 1.6)], "bone", ("neck",), bias=.1, line=1)
    f.limb("head", [(hx, hy, 3), (hx + 1.6, hy + .4, 2.3)], head, ("neck",), bias=.12, line=2)
    dy = 0 if pose != FEED else 1.6
    bill = "gold" if duck else "black"
    f.limb("bill", [(hx + 3.8, hy + .6 + dy, 1.2), (hx + (7.4 if duck else 6), hy + 1.6 + dy * 1.6, .8)], bill, (), bias=.08, line=1)
    if not duck:                                                 # the red over the eye
        f.dot(hx, hy - 2, HEX["red"][5]); f.dot(hx + 1, hy - 2, HEX["red"][5]); f.dot(hx + 2, hy - 2, HEX["red"][4])
    f.dot(hx + 1, hy - .6, "f6d25a" if duck else HEX["bone"][7]); f.dot(hx + 2, hy - .6, "0c070b")
    return f


def fleece(f, name, spots, over=()):
    """Wool, in curls that lie over one another."""
    f.limb(name, spots, "bone", over, bias=.2, gain=.6)
    k = 0
    for x, y, r in spots:
        for step in range(9):
            a = step * 2.4
            d = r * (.25 + .75 * (step / 8) ** .5) * .86
            px, py = x + math.cos(a) * d, y + math.sin(a) * d * .9
            f.lump(f"{name}{k}", px, py, 2.6, 2.2, "bone", joins=(name,), bias=.40 - .34 * (py - y + r) / (2 * r), gain=.42, line=0)
            k += 1


def sheep(pose):
    """A cloud with a black face."""
    f = Fig(79)
    c = "black"
    run, down = pose == RUN, pose == FEED
    lift = -2 if run else 0
    if run:
        legs = [("farhind", [(21, 48), (14, 52), (9, 54)]), ("farfore", [(39, 48), (46, 51), (51, 53)]),
                ("hind", [(18, 48), (13, 53), (9, 58)]), ("fore", [(37, 48), (43, 53), (46, 58)])]
    else:
        legs = [("farhind", [(23, 50), (24, 54), (23.6, 58.4)]), ("farfore", [(40, 50), (40.6, 54), (40.8, 58.4)]),
                ("hind", [(18, 50), (18.4, 54.6), (17.6, 59)]), ("fore", [(36, 50), (36.2, 54.6), (36, 59)])]
    for part, pts in legs:
        shank(f, part, pts, (2.2, 1.6, 1.4), c, -.2 if part.startswith("far") else .06)
    fleece(f, "body", [(18, 43 + lift, 8.2), (27, 41.4 + lift, 9.2), (36, 42 + lift, 8.4)])
    f.lump("tail", 10, 43 + lift, 2.2, 3, "bone", bias=-.12)
    hx, hy = (45, 34.6 + lift) if not down else (47, 48)
    f.limb("neck", [(39, 39 + lift, 5.6), ((39 + hx) / 2 + .6, (39 + hy) / 2, 4.8), (hx - 1.4, hy, 4)], "bone", ("body",), bias=-.06)
    f.limb("farear", [(hx - .6, hy - 1.6, 1.3), (hx + 1.6, hy - 4.6, .6)], c, (), bias=-.05, line=1)
    tip = (hx + 6.4, hy + 5) if not down else (hx + 3.6, hy + 8)
    f.limb("head", [(hx, hy, 3.4), (*tip, 2.1)], c, ("neck",), bias=-.14, line=2)
    f.lump("cap", hx - 1.2, hy - 2.8, 3, 2.2, "bone", joins=("head", "neck"), bias=.06, line=1)
    f.limb("ear", [(hx - 1.6, hy - .4, 1.5), (hx - 5.6, hy + 1.6, .7)], c, (), bias=.2, line=1)
    f.dot(hx + 2, hy, "f6d25a"); f.dot(hx + 3, hy, "0c070b")
    f.dot(tip[0] + 1, tip[1], "0c070b")
    if down:
        for k in (-2, 0, 2):
            f.stroke([(tip[0] + k, tip[1] + 3), (tip[0] + k * 1.6, tip[1] + 1)], .3, .7, "head")
    return f


def dead(name):
    f = Fig(73)
    if name == "wolf":
        c = "stone"
        f.fur("tail", [(14, 53, 2.2), (7, 55, 2.8), (2.4, 57, 1.5)], c, (), ang=2.8, length=3, w=.8, bias=-.12)
        for part, pts in (("farleg", [(18, 54), (25, 56), (31, 55)]), ("farfore", [(38, 54), (45, 56), (51, 55.4)])):
            shank(f, part, pts, (2.8, 1.6, 1.2), c, -.26)
        f.limb("body", [(15, 53, 5.6), (25, 52, 6.2), (36, 52, 6.4)], c, (), bias=-.06)
        f.fur("saddle", [(35, 47.6, 2.6), (25, 48, 2.2), (15, 49, 1.7)], "black", ("body",), ang=2.7, length=3, w=.8, bias=.08)
        f.stroke([(18, 57.4), (34, 57.6)], .22, 1, "body")
        shank(f, "leg", [(16, 55), (23, 59), (30, 59.4)], (3.8, 2, 1.4), c, .0, ("body",))
        shank(f, "fore", [(36, 55), (43, 59), (49, 59.4)], (3.2, 1.8, 1.4), c, .05, ("body",))
        f.limb("ear", [(42, 50, 1.8), (39.6, 45.6, .4)], c, (), bias=.08, line=1)
        f.limb("head", [(43, 53, 4.2), (47.6, 55.6, 2.8), (53.6, 57.6, 1.4)], c, ("body",), bias=.06, line=2)
        f.dot(46, 53, "0c070b"); f.dot(47, 53, "0c070b"); f.dot(55, 57, "0c070b")
        x, y = 28, 51
    elif name == "bear":
        c = "umber"
        for part, pts in (("farleg", [(17, 51), (25, 55), (32, 54)]), ("farfore", [(38, 52), (46, 55), (52, 54)])):
            shank(f, part, pts, (5, 3.6, 2.8), c, -.26, (), c)
        f.limb("body", [(12, 50, 8.8), (22, 48, 10.6), (32, 47.6, 11), (38, 50, 9)], c, (), bias=-.12)
        for k in range(18):
            px, py = 6 + (k * 7) % 34, 41 + (k * 5) % 14
            f.stroke([(px, py), (px - 2.4, py + 3)], -.16 if k % 2 else .11, .5, "body")
        shank(f, "leg", [(13, 54), (20, 58), (27, 58.6)], (5.4, 3.8, 2.8), c, -.04, ("body",), c)
        shank(f, "fore", [(35, 54), (42, 58), (49, 58.6)], (5, 3.6, 2.8), c, .0, ("body",), c)
        f.lump("ear", 41, 46, 2.2, 2.2, c, bias=.08, line=1)
        f.limb("head", [(43, 51, 5.6), (47.6, 53.4, 4)], c, ("body",), bias=.02)
        f.limb("muzzle", [(49.6, 54.8, 2.6), (54, 57, 1.8)], "tan", ("head",), bias=.0, line=2)
        f.dot(47, 51, "0c070b"); f.dot(48, 51, "0c070b"); f.dot(56, 56, "0c070b"); f.dot(55, 56, "0c070b")
        x, y = 27, 47
    elif name == "elk":
        c = "fur"
        for part, pts, b in (("farleg", [(16, 50), (25, 53), (33, 51.4)], -.28), ("farfore", [(38, 51), (47, 53.6), (55, 52)], -.26)):
            shank(f, part, pts, (3.6, 1.9, 1.4), "bone", b)
        f.art(39, 38, PALMS, HORN, "horn")
        f.limb("body", [(12, 50.6, 7), (21, 49, 8.2), (31, 48.4, 8.6), (38, 50, 7.4)], c, (), bias=-.12)
        f.swell("body", 13, 50, 6, 6, 0, .02); f.swell("body", 36, 49, 6, 6.6, 0, .02)
        f.fur("crest", [(37, 43, 2), (30, 41.6, 1.8)], "black", ("body",), ang=2.6, length=3, w=.8, bias=.06)
        for part, pts in (("leg", [(13, 54), (21, 58.6), (30, 59)]), ("fore", [(36, 54), (44, 58.8), (53, 59.2)])):
            shank(f, part, pts, (4.8, 2.3, 1.5), c, .02, ("body",))
            f.stroke([pts[1], pts[2]], .26, 1.4, part)
        f.limb("neck", [(38, 48.6, 6), (45, 50, 4.6)], c, ("body",), bias=-.04)
        f.limb("ear", [(45, 48, 1.5), (41.6, 45, .5)], c, (), bias=.1, line=1)
        f.limb("head", [(47, 51, 3.8), (51.6, 53.8, 3), (56.6, 56.4, 2.7)], c, ("neck",), bias=.04, line=2)
        f.dot(49, 51, "0c070b"); f.dot(50, 51, "0c070b"); f.dot(58, 56, "0c070b")
        x, y = 27, 47
    elif name == "sheep":
        for part, pts in (("farleg", [(20, 53), (27, 57), (32, 56.4)]), ("farfore", [(37, 53), (44, 57), (49, 56.4)]),
                          ("leg", [(17, 55), (23, 59), (28, 59.4)]), ("fore", [(35, 55), (41, 59), (46, 59.4)])):
            shank(f, part, pts, (2.2, 1.6, 1.3), "black", -.1)
        fleece(f, "body", [(16, 51, 7), (25, 50, 7.8), (34, 51, 7)])
        f.limb("head", [(42, 53.6, 3.3), (48.6, 57.4, 2)], "black", ("body",), bias=-.14, line=2)
        f.lump("cap", 41, 51, 2.6, 2, "bone", joins=("head", "body"), bias=.04, line=1)
        f.limb("ear", [(42, 51.6, 1.3), (39.6, 48, .5)], "black", (), bias=.2, line=1)
        f.dot(45, 54, HEX["bone"][5])
        x, y = 26, 50
    else:
        duck = name == "duck"
        c = "stone" if duck else "black"
        head = "moss" if duck else "hair"
        f.limb("tail", [(21, 56, 2.4), (14, 57, 2)], "bone", (), bias=.0)
        f.limb("farwing", [(30, 53, 3), (35, 47, 2.2), (38, 43, .8)], c, (), bias=-.2)
        f.limb("body", [(22, 55.4, 3.8), (28, 54.8, 5), (34, 55.6, 4)], c, (), bias=.0)
        f.limb("wing", [(30, 54, 3.8), (23, 57.6, 3), (17, 59.4, 1)], c, ("body",), bias=.12)
        f.stroke([(28, 56), (22, 58)], .5, .9, "wing")
        f.limb("leg", [(27, 51, .9), (24, 47, .7)], "auburn", (), bias=.0, line=1)
        f.limb("neck", [(35.6, 56, 2.8), (41, 57.6, 2)], head, ("body",), bias=.0)
        f.lump("head", 43.4, 57.6, 2.8, 2.5, head, joins=("neck",), bias=.1, line=2)
        f.limb("bill", [(46.4, 58, 1.1), (49.6, 59, .8)], "gold" if duck else "black", (), bias=.05, line=1)
        f.dot(44, 57, "0c070b")
        x, y = 31, 54
    f.art(x, y, ".R.\nRrR\n.RR\n..R", {"R": HEX["red"][2], "r": HEX["red"][4]}, "wound")
    return f


ALL = {"wolf": wolf, "bear": bear, "elk": elk,
       "grouse": lambda p: bird(p, False), "duck": lambda p: bird(p, True), "sheep": sheep}

if __name__ == "__main__":
    wildlife.ALL, wildlife.dead = ALL, dead
    wildlife.main(sys.argv[1:])
