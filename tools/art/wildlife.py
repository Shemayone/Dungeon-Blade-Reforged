"""The animals of the woods, in the manner of `beasts.py`: warm hide in
low light, a cold line down the back, long shadows under the belly.

    python3 tools/art/wildlife.py              # writes godot/art/creatures
    python3 tools/art/wildlife.py --board X    # and a proof sheet at X

Five frames each, looking right: at ease, the breath, at a run, dead on its
side, and head down feeding. There is one set for both art styles, because
the old style never had any.
"""
import sys
from pathlib import Path

from PIL import Image

from heroes import HEX, keys
from sculpt import Fig

OUT = Path(__file__).resolve().parents[2] / "godot" / "art" / "creatures"
EASE, RUN, DEAD, FEED = "ease", "run", "dead", "feed"


HORN = {"d": HEX["fur"][2], "e": HEX["fur"][4], "a": HEX["bone"][3], "b": HEX["bone"][5], "c": HEX["bone"][7]}
ANTLERS = """
.c........c.....
.b..c.....b..c..
.b..b.....b..b..
.ab.b.c...eb.b.c
..b.b.b....b.b.b
..ab.ab....ebeb.
...bbb......bb..
....ab......be..
.....b.....be.c.
.....ab....b..b.
..c...b...be.b..
..bb..ab..bbb...
....bbbb.be.....
......abbb......
.......ab.......
"""
ANTLERS_BACK = """
..c......c......
..b...c..b...c..
c.ab..b..eb..b..
bb.b.b.c..b.b...
.abbbb.b..bbb...
...abbbb...ebb..
......abb....b..
........bb..be..
.......c.ab.b.c.
.......bb.bbb.b.
.........bbbabb.
...........abb..
"""
ANTLERS_LOW = """
......c.....c.
..c..b.c...b..
..b..b.b..b.c.
..ab.bb..eb.b.
...b.b...b.b..
...abb...bbe..
....b....b....
....b...be....
....ab..b..cc.
.....b.be.bb..
.cb..b.b.bb...
...bbb.bbb....
.....abb......
.....abb......
......ab......
......ab......
"""


def shank(f, part, pts, widths, ramp, bias, joins=(), hoof="black"):
    """A leg from the joint at the body down to a hoof."""
    f.limb(part, [(*p, w) for p, w in zip(pts, widths)], ramp, joins, bias=bias, line=2)
    (a, b), (x, y) = pts[-2], pts[-1]
    lean = max(-1.6, min(1.6, (x - a) * .2))
    f.limb(part + "h", [(x - lean * .3, y - .6, widths[-1] * 1.05), (x + 1 + lean, y + .8, widths[-1] * 1.1)], hoof, (), bias=bias + .12, line=1)


def deer(pose, stag=True):
    """A red stag, or the hind beside him."""
    f = Fig(11)
    c = "leather"
    k = 1. if stag else .93
    thin = (4.6 * k, 2.6, 1.5, 1.2, 1.1)
    fore = (3.6 * k, 2.2, 1.4, 1.15, 1.1)
    if pose == RUN:                                              # all four gathered off the ground
        shank(f, "farhind", [(17, 35), (12, 42), (5, 43), (1.8, 48)], (4.4, 2.4, 1.4, 1.1), c, -.24)
        shank(f, "farfore", [(38, 36), (46, 40), (53, 38), (58, 42)], (3.4, 2, 1.3, 1.1), c, -.22)
        top, rear = (39.6, 28), (15.6, 30.6)
        body = [(*rear, 6.4 * k), (22, 29.4, 6.9 * k), (31, 29.6, 6.7 * k), (*top, 6.8 * k)]
    else:
        shank(f, "farhind", [(20, 36), (22.4, 43), (18.6, 49), (20.6, 58.4)], thin, c, -.26)
        shank(f, "farfore", [(41, 37), (42.4, 45), (42, 51), (42.6, 58.4)], fore, c, -.24)
        top, rear = (39.6, 32), (16, 33)
        body = [(*rear, 6.4 * k), (22, 31.6, 7 * k), (31, 32.4, 6.9 * k), (*top, 7 * k)]
    x0, y0 = top
    f.limb("body", body, c, (), bias=-.05)
    f.lump("rump", rear[0] - 3.8, rear[1] - 1, 3.2, 4.4, "bone", .2, ("body",), bias=-.06, line=1)
    f.limb("tail", [(rear[0] - 5.4, rear[1] - 5, 1.5), (rear[0] - 7, rear[1] - (7.6 if pose == RUN else 1), .9)], "bone", ("rump",), bias=.06, line=2)
    f.swell("body", rear[0] + 2, rear[1] + 1, 6, 6.4, .2, .02)
    f.swell("body", x0 - 1.6, y0 + 1, 5.6, 6.2, 0, .02)
    f.stroke([(rear[0] + 8, rear[1] + 5.4), (x0 - 9, y0 + 5.8)], .30, 1.1, "body")     # pale belly
    f.stroke([(rear[0] + 7.6, rear[1] - 3), (rear[0] + 9.4, rear[1] + 3)], -.20, .5, "body")
    f.stroke([(x0 - 7.4, y0 - 3), (x0 - 6, y0 + 4)], -.20, .5, "body")
    if not stag:
        for x, y in ((21, 28), (25, 27.6), (29, 28.4), (23, 31), (27.4, 31), (32, 29)):
            f.dot(x, y + (rear[1] - 33), HEX["fur"][7])
    if pose == RUN:
        shank(f, "hind", [(16.4, 33), (13, 41), (6.4, 46), (4.6, 52)], (5.4 * k, 2.8, 1.6, 1.2), c, .0, ("body",))
        shank(f, "fore", [(40, 32), (48.6, 34), (52, 41), (47.6, 44.6)], (4 * k, 2.3, 1.4, 1.15), c, .06, ("body",))
        hx, hy, bend = 52, 19, (47.4, 22.6)
    else:
        shank(f, "hind", [(16.6, 36), (18, 43.6), (13, 49.6), (14.6, 59)], (5.8 * k, 3, 1.7, 1.25, 1.2), c, .0, ("body",))
        shank(f, "fore", [(38.6, 36), (38.4, 45), (37.6, 51), (37.8, 59)], (4.2 * k, 2.4, 1.5, 1.2, 1.2), c, .06, ("body",))
        hx, hy, bend = (49, 18, (45.6, 23)) if pose == EASE else (52, 47, (49.6, 36.6))
    # neck, with the stag's ruff
    f.limb("neck", [(x0 + .6, y0 - 1.6, 6.4 * k), (*bend, 4.5 * k if stag else 3.6), (hx - 1, hy + (1 if pose != FEED else -2), 3)], c, ("body",), bias=.0)
    if stag:
        if pose == FEED:
            f.fur("ruff", [(x0 + 3, y0 + 3, 3.4), (bend[0] - 2, bend[1] + 2.4, 2.4)], "fur", ("neck", "body"), ang=1.5, length=3.6, w=.8, bias=-.10)
        else:
            f.fur("ruff", [(x0 + 4.6, y0 - .6, 3.4), (bend[0] + 1, bend[1] + 2.6, 2.6)], "fur", ("neck", "body"), ang=1.5, length=3.8, w=.8, bias=-.10)
    down = pose == FEED
    tip = (hx + 8.6, hy + 3.4) if not down else (hx + 4.2, hy + 9)
    mid = (hx + 4, hy + 1.4) if not down else (hx + 2.2, hy + 4)
    ear = (hx - 4.8, hy - 4.6) if not down else (hx - 5, hy - 3)
    f.limb("farear", [(hx + .4, hy - 1.6, 1.2), (hx + 1.6, hy - 6.4, .5)], c, (), bias=-.2, line=1)
    if stag:
        x, y = round(hx), round(hy)
        if down:
            f.art(x - 4, y - 19, ANTLERS_LOW, HORN, "horn")
        elif pose == RUN:
            f.art(x - 15, y - 14, ANTLERS_BACK, HORN, "horn")
        else:
            f.art(x - 10, y - 16, ANTLERS, HORN, "horn")
    f.limb("head", [(hx, hy, 3.3 * k), (*mid, 2.3), (*tip, 1.4)], c, ("neck",), bias=.08, line=2)
    f.limb("ear", [(hx - 1.6, hy - 1.8, 1.4), (*ear, .6)], c, (), bias=.12, line=1)
    ex, ey = (hx + 2, hy - 1) if not down else (hx + 1.6, hy + .6)
    f.dot(ex, ey, "0c070b"); f.dot(ex + 1, ey, "0c070b"); f.dot(ex, ey - 1, HEX["leather"][7])
    f.dot(round(tip[0]) + (0 if down else 1), round(tip[1]) + (1 if down else 0), "0c070b"); f.dot(round(tip[0]), round(tip[1]) + (1 if not down else 0), HEX["bone"][5])
    return f


def boar(pose):
    """All shoulder. The bristles go up before it comes."""
    f = Fig(23)
    c = "fur"
    run = pose == RUN
    down = pose == FEED
    if run:
        legs = (("farhind", [(17, 44), (10, 49), (5, 53)], -.26), ("farfore", [(38, 45), (46, 49), (53, 52)], -.24),
                ("hind", [(14, 44), (9, 51), (3.4, 57)], -.04), ("fore", [(35, 46), (41, 52), (47.4, 57)], .02))
    else:
        legs = (("farhind", [(18, 46), (20, 52), (19, 58)], -.26), ("farfore", [(40, 47), (41, 53), (41.4, 58)], -.24),
                ("hind", [(13, 45), (14, 52), (11.6, 58.6)], -.04), ("fore", [(35, 47), (35, 53), (34.6, 58.6)], .02))
    for part, pts, b in legs[:2]:
        shank(f, part, pts, (4.6, 2.6, 1.7), "black", b)
    lift = -2 if run else 0
    f.limb("body", [(12, 41 + lift, 7.4), (20, 37.6 + lift, 9.4), (30, 35 + lift, 11.4), (37.6, 37 + lift, 10.2)], c, (), bias=-.20)
    f.swell("body", 13, 42 + lift, 6.6, 6.6, .2, -.12)
    f.swell("body", 33, 38 + lift, 8, 8.6, 0, -.10)
    for k in range(9):                                           # coarse hair lying back
        x = 13 + 3 * k
        f.stroke([(x, 34 - .5 * k + lift + (k % 3)), (x - 2.4, 39 - .4 * k + lift + (k % 2))], -.17 if k % 2 else .13, .45, "body")
        f.stroke([(x + 2, 42 + lift + (k % 2)), (x - .4, 46 + lift)], -.15 if k % 2 else .10, .45, "body")
    for part, pts, b in legs[2:]:
        shank(f, part, pts, (5.4, 3, 1.9), c, b - .12, ("body",))
        f.stroke([(pts[-1][0], pts[-1][1] - 5), pts[-1]], -.34, 1.6, part)
    f.limb("tail", [(5.4, 38 + lift, .9), (2.6, (33 if run else 43), .7), (3, (31 if run else 47), .5)], "black", (), bias=.1, line=1)
    up = 4.8 if run else 2.8                                     # the crest
    for k in range(19):
        x, y = 12 + 1.6 * k, 31.6 + lift - 8.6 * (1 - ((k - 11) / 12) ** 2) + 1.6
        f.limb("mane", [(x, y + 3, 1.3), (x - 1.8, y - up * (.6 + .4 * (k % 2)), .3)], "black", ("mane",), bias=-.06 + .05 * (k % 3), line=1)
    hx, hy = (43, 39.6 + lift) if not down else (43, 44)
    tip = (hx + 10.8, hy + 6.4) if not down else (hx + 8, hy + 10.6)
    if run:
        tip = (hx + 10.8, hy + 7.6)
    mid = ((hx + tip[0]) / 2 + .6, (hy + tip[1]) / 2)
    f.limb("farear", [(hx + 1, hy - 6, 2), (hx + 3.4, hy - 11.6, .5)], "black", (), bias=.0, line=1)
    f.limb("head", [(hx - 2, hy, 8.2), (*mid, 5.6), (*tip, 3.1)], c, ("body",), bias=-.12, line=3)
    f.swell("head", hx, hy + 1, 5, 5, 0, -.06)
    f.stroke([(hx + 1, hy + 6), (tip[0] - 3, tip[1] + 1.4)], -.26, .7, "head")
    f.limb("snout", [(tip[0] + .6, tip[1] - 1.8, 1.1), (tip[0] + 1.4, tip[1] + 1.8, 1.1)], "pale", (), bias=-.14, line=1)
    f.limb("ear", [(hx - 3, hy - 5, 2.3), (hx - 4.6, hy - 11, .5)], c, ("head",), bias=.10, line=2)
    f.dot(tip[0] + 2, tip[1], "0c070b")
    ex, ey = round(hx + 3), round(hy - 2)
    f.art(ex - 1, ey - 1, "kkk\nkoY", {"k": "0c070b", "o": "c8481e", "Y": "ffb04a"}, "eye")
    a, b = (round(tip[0]) - 4, round(tip[1]) - 1) if not down else (round(tip[0]) - 5, round(tip[1]) - 4)
    f.art(a, b - 3, "..W\n..W\n.VW\nVV.", {"W": HEX["bone"][7], "V": HEX["bone"][5]}, "tusk")
    return f


def fox(pose):
    """Red as a coal, and thinking."""
    f = Fig(31)
    c = "auburn"
    run, down = pose == RUN, pose == FEED
    if run:
        shank(f, "farhind", [(22, 48), (15, 51), (9, 54)], (2.8, 1.6, 1.1), "black", -.2)
        shank(f, "farfore", [(37, 48), (44, 51), (50, 52)], (2.4, 1.4, 1), "black", -.2)
        f.limb("tail", [(17, 44, 1.8), (10, 41, 3.4), (3.6, 40, 2)], c, (), bias=-.04)
        f.limb("tag", [(4.6, 40, 2), (1.8, 39.6, .8)], "bone", ("tail",), bias=.1, line=1)
        body, head = [(19, 45, 4.8), (28, 44.4, 4.7), (37, 43.6, 5)], (46, 39)
    else:
        shank(f, "farhind", [(22, 49), (23.4, 53.6), (21.6, 58.6)], (2.8, 1.5, 1.1), "black", -.2)
        shank(f, "farfore", [(37, 49), (37.4, 54), (37.6, 58.6)], (2.4, 1.3, 1), "black", -.2)
        f.limb("tail", [(17, 45.6, 1.9), (10.6, 50, 3.6), (5.4, 55.6, 2.2)], c, (), bias=-.04)
        f.limb("tag", [(6, 55, 2.2), (2.8, 57.8, .8)], "bone", ("tail",), bias=.1, line=1)
        body = [(19, 46, 4.9), (28, 45.4, 4.6), (36, 45, 5)]
        head = (43.4, 36) if not down else (45, 48)
    f.limb("body", body, c, (), bias=-.02)
    f.swell("body", body[0][0], body[0][1], 4.6, 4.8, 0, .03)
    f.stroke([(23, body[1][1] + 4), (33, body[1][1] + 4.2)], .24, .9, "body")
    for k in range(5):
        f.stroke([(20 + 3.4 * k, body[1][1] - 3.6), (18.6 + 3.4 * k, body[1][1])], -.14, .4, "body")
    x, y = body[-1][0], body[-1][1]
    hx, hy = head
    f.limb("neck", [(x + 1, y - 1, 4.8), ((x + hx) / 2 + .6, (y + hy) / 2, 4), (hx - .6, hy + .6, 3.2)], c, ("body",), bias=.02)
    f.limb("bib", [(hx + .4, hy + 3.4, 1.7), (x + 4, y + 1.4, 2.1)] if not down else [(x + 3, y + 3.4, 1.8), (hx - 2, hy + 3, 1.4)], "bone", ("neck", "body"), bias=-.04, line=1)
    if run:
        shank(f, "hind", [(19.4, 46.6), (14, 52), (7, 57)], (3.8, 1.9, 1.2), c, .0, ("body",))
        shank(f, "fore", [(37, 46), (43, 50.6), (48, 56)], (3, 1.7, 1.2), "black", -.08, ("body",))
    else:
        shank(f, "hind", [(19, 48), (20.4, 53), (17, 59)], (4, 1.9, 1.2), c, .0, ("body",))
        shank(f, "fore", [(35.6, 48), (35.4, 53), (34.6, 59)], (3, 1.6, 1.2), "black", -.08, ("body",))
        f.stroke([(18.4, 55), (17, 59)], -.4, 1.2, "hind")
    for part, a, b, t in (("farear", (hx + 1.6, hy - 2.4), (hx + 3.2, hy - 7.6), .0), ("ear", (hx - 2, hy - 2.2), (hx - 2.8, hy - 8), .10)):
        f.limb(part, [(*a, 1.7), (*b, .4)], c, (), bias=t, line=1)
        f.dot(b[0], b[1], HEX["black"][2]); f.dot(b[0], b[1] + 1, HEX["black"][3])
    tip = (hx + 8.4, hy + 2.6) if not down else (hx + 6.6, hy + 6)
    f.limb("head", [(hx, hy, 3.6), (hx + 3.6, hy + 1.2 + (1.2 if down else 0), 2.3), (*tip, 1)], c, ("neck",), bias=.10, line=2)
    f.stroke([(hx + 1, hy + 2.8), (tip[0] - 1, tip[1] + .7)], .34, .9, "head")
    f.dot(tip[0] + 1, tip[1], "0c070b")
    f.art(round(hx + 1), round(hy - 1), "kY\n.k", {"k": "0c070b", "Y": "f6d25a"}, "eye")
    return f


def rabbit(pose):
    """Ears first."""
    f = Fig(37)
    c = "fur"
    if pose == RUN:
        f.limb("farleg", [(24, 51, 2.2), (17, 54, 1.4), (12, 55, 1)], c, (), bias=-.18)
        f.limb("farfore", [(38, 50, 1.7), (44, 53, 1.1), (48, 53, .8)], c, (), bias=-.18)
        f.limb("body", [(24, 49, 5), (31, 46.4, 5.2), (37, 47, 4.2)], c, (), bias=.04)
        f.limb("leg", [(23.6, 50, 3.6), (17, 55, 1.8), (10.6, 57.4, 1.1)], c, ("body",), bias=.12)
        f.limb("fore", [(37.4, 49.6, 2), (42.6, 54, 1.2), (47, 56, .8)], c, ("body",), bias=.10)
        f.lump("scut", 18.6, 46, 2.4, 2.2, "bone", bias=.16, line=1)
        hx, hy, ears = 42.4, 43.4, ((-4.6, -4), (-8.6, -5.6))
    else:
        f.limb("farfore", [(38, 52, 1.7), (39.6, 58.4, 1)], c, (), bias=-.20)
        f.limb("body", [(26, 52, 6.4), (31, 49, 6), (36.6, 48.6, 4.4)], c, (), bias=.04)
        f.limb("fore", [(36.4, 51, 2), (36.8, 56, 1.2), (38.6, 59, .9)], c, ("body",), bias=.08)
        f.limb("leg", [(27, 53.4, 4.8), (24, 57.6, 2.2), (31, 59, 1.4)], c, ("body",), bias=.12)
        f.lump("scut", 19.4, 54.4, 2.5, 2.3, "bone", bias=.16, line=1)
        hx, hy, ears = (39.6, 43, ((-1.6, -5), (-2.6, -11))) if pose == EASE else (42, 51.4, ((-4, -4), (-8, -6.4)))
    f.stroke([(24, 47), (34, 44.6)], .12, 1.4, "body")
    f.stroke([(29, 56), (35, 53)], .22, 1, "body")
    for part, d, b in (("farear", 2, -.12), ("ear", 0, .14)):
        (a, q), (u, v) = ears
        f.limb(part, [(hx - .6 + d, hy - 2, 1.1), (hx + a + d, hy + q, 1.4), (hx + u + d * 1.3, hy + v, .5)], c, (), bias=b, line=1)
    f.stroke([(hx - .6, hy - 3), (hx + ears[0][0], hy + ears[0][1]), (hx + ears[1][0] * .9, hy + ears[1][1] * .9)], .16, .4, "ear")
    f.limb("head", [(hx - .6, hy, 3.5), (hx + 3.4, hy + 1.6, 2.2)], c, ("body",), bias=.12, line=2)
    f.art(round(hx + .6), round(hy - 1), "kk\nkk", {"k": "0c070b"}, "eye"); f.dot(hx + 1.4, hy - 1, HEX["bone"][7])
    f.dot(hx + 6, hy + 1.4, HEX["pale"][3])
    return f


def dead(name):
    """On its side, the legs stiff before it and the head on the grass."""
    f = Fig(41)
    if name.startswith("deer"):
        c, stag = "leather", name == "deer"
        for part, pts, b in (("farleg", [(16, 52), (24, 53.6), (31, 52.4)], -.26), ("farfore", [(38, 53), (46, 55), (53, 54)], -.24)):
            shank(f, part, pts, (3, 1.6, 1.1), c, b)
        if stag:
            f.art(41, 37, ANTLERS_BACK, HORN, "horn")
        f.limb("body", [(13, 52, 6.4), (21, 51, 7), (30, 51, 6.8), (37, 52, 6)], c, (), bias=-.05)
        f.lump("rump", 7.6, 52, 2.8, 4, "bone", .1, ("body",), bias=-.06, line=1)
        f.swell("body", 14, 52, 5.6, 5.6, 0, .02); f.swell("body", 36, 51.6, 5, 5.4, 0, .02)
        f.stroke([(17, 57), (33, 57.4)], .24, 1, "body")
        shank(f, "leg", [(14, 54.6), (21, 58.6), (29, 59)], (4.4, 2, 1.2), c, .02, ("body",))
        shank(f, "fore", [(36, 55), (43, 59), (50, 59.4)], (3.4, 1.7, 1.2), c, .04, ("body",))
        f.limb("neck", [(38, 50.4, 5), (45, 51.6, 3.4), (50, 53.4, 2.8)], c, ("body",), bias=.0)
        f.limb("ear", [(49.6, 51, 1.3), (46.6, 48, .5)], c, (), bias=.1, line=1)
        f.limb("head", [(51, 54, 3), (55, 56, 2.2), (59.4, 57.6, 1.3)], c, ("neck",), bias=.06, line=2)
        f.dot(53, 54, "0c070b"); f.dot(54, 54, "0c070b"); f.dot(60, 57, "0c070b")
        x, y = 27, 50
    elif name == "boar":
        c = "fur"
        for part, pts in (("farleg", [(16, 52), (22, 55), (28, 54)]), ("farfore", [(36, 53), (42, 56), (48, 55)])):
            shank(f, part, pts, (3.4, 2, 1.5), "black", -.24)
        f.limb("body", [(12, 52, 7), (21, 50, 8.8), (31, 49.6, 9.6), (37, 51.4, 8)], c, (), bias=-.20)
        f.swell("body", 13, 52, 6, 6, 0, -.12); f.swell("body", 32, 50, 7, 7.4, 0, -.10)
        for k in range(16):
            x = 12 + 1.7 * k
            y = 47.4 - 6.4 * (1 - ((k - 10) / 10) ** 2)
            f.limb("mane", [(x, y + 3, 1.2), (x - 2, y - .6 - (k % 2), .3)], "black", ("mane",), bias=-.06 + .05 * (k % 3), line=1)
        shank(f, "leg", [(13, 55), (19, 59), (25.6, 59)], (4.6, 2.4, 1.7), c, -.10, ("body",))
        shank(f, "fore", [(34, 55), (40, 59), (46, 59.4)], (4.2, 2.3, 1.7), c, -.08, ("body",))
        f.limb("head", [(41, 51.6, 6.8), (47, 54.4, 4.8), (52.6, 57, 2.9)], c, ("body",), bias=-.12)
        f.limb("ear", [(39.6, 47.6, 2), (37, 43, .5)], c, ("head",), bias=.08, line=2)
        f.limb("snout", [(54, 55.6, 1.1), (54.4, 58.6, 1.1)], "pale", (), bias=-.14, line=1)
        f.dot(46, 51, "0c070b"); f.dot(47, 51, "0c070b"); f.dot(48, 52, "0c070b")
        f.art(49, 53, "..W\n.VW\nVV.", {"W": HEX["bone"][7], "V": HEX["bone"][5]}, "tusk")
        x, y = 29, 49
    elif name == "fox":
        c = "auburn"
        f.limb("tail", [(17, 54, 1.9), (10, 55.4, 3.2), (4.6, 57, 1.9)], c, (), bias=-.06)
        f.limb("tag", [(5, 57, 1.9), (2.2, 57.8, .7)], "bone", ("tail",), bias=.1, line=1)
        for part, pts in (("farleg", [(21, 55), (27, 56), (32, 55.4)]), ("farfore", [(36, 55), (42, 56.6), (47, 56)])):
            shank(f, part, pts, (2, 1.2, .9), "black", -.2)
        f.limb("body", [(20, 54, 4.6), (28, 53.4, 4.7), (35, 53.6, 4.6)], c, (), bias=-.02)
        f.stroke([(23, 57), (33, 57)], .24, .8, "body")
        shank(f, "leg", [(20.6, 56), (26, 59), (31, 59.4)], (2.8, 1.5, 1), c, .0, ("body",))
        shank(f, "fore", [(35, 56), (40, 59), (45, 59.6)], (2.4, 1.4, 1), "black", -.08, ("body",))
        f.limb("ear", [(40, 52, 1.6), (37.4, 48.4, .4)], c, (), bias=.08, line=1)
        f.dot(37, 48, HEX["black"][2])
        f.limb("head", [(41, 54.6, 3.3), (44.6, 56.4, 2.2), (49, 58, 1)], c, ("body",), bias=.08, line=2)
        f.stroke([(42, 57.4), (48, 58.8)], .34, .8, "head")
        f.dot(43, 54, "0c070b"); f.dot(44, 55, "0c070b"); f.dot(50, 58, "0c070b")
        x, y = 29, 53
    else:
        c = "fur"
        f.limb("farleg", [(24, 55, 2), (29, 57, 1.1), (34, 56.4, .9)], c, (), bias=-.2)
        f.limb("body", [(22, 55, 4.4), (28, 54.4, 4.6), (34, 55, 3.6)], c, (), bias=.04)
        f.lump("scut", 17.4, 55, 2.2, 2, "bone", bias=.16, line=1)
        f.stroke([(24, 58), (33, 58)], .22, .9, "body")
        f.limb("leg", [(23, 57, 2.6), (29, 59.4, 1.2), (34, 59.6, .9)], c, ("body",), bias=.10)
        f.limb("fore", [(34, 57, 1.5), (39, 59.6, .8)], c, ("body",), bias=.08)
        f.limb("farear", [(36, 53, 1), (30, 50, 1.2), (26.6, 49.6, .5)], c, (), bias=-.12, line=1)
        f.limb("ear", [(37, 53.4, 1), (31, 52, 1.3), (27, 52.4, .5)], c, ("farear",), bias=.16, line=1)
        f.limb("head", [(38, 55.4, 3), (41.4, 57, 1.9)], c, ("body",), bias=.12, line=2)
        f.dot(39, 55, "0c070b"); f.dot(40, 55, "0c070b")
        x, y = 28, 54
    f.art(x, y, ".R.\nRrR\n.RR\n..R", {"R": HEX["red"][2], "r": HEX["red"][4]}, "wound")
    return f


ALL = {
    "deer": lambda p: deer(p), "deer_hind": lambda p: deer(p, False),
    "boar": boar, "fox": fox, "rabbit": rabbit,
}


def sheet(name, animals=ALL, fallen=dead):
    make = animals[name]
    ease = make(EASE)
    frames = [ease.done(0), ease.done(3), make(RUN).done(), fallen(name).done(), make(FEED).done()]
    out = Image.new("RGBA", (64 * len(frames), 64))
    for n, frame in enumerate(frames):
        out.paste(frame, (64 * n, 0))
    return out


def board(sheets, path, scale=4):
    from PIL import ImageDraw
    out = Image.new("RGBA", (320 * scale, 64 * scale * len(sheets)), (58, 66, 44, 255))
    for n, s in enumerate(sheets.values()):
        big = s.resize((s.width * scale, s.height * scale), Image.NEAREST)
        out.alpha_composite(big, (0, 64 * scale * n))
    out.convert("RGB").save(path)


def main(args, animals=ALL, fallen=dead):
    sheets = {name: sheet(name, animals, fallen) for name in animals}
    if "--board" in args:
        board(sheets, args[args.index("--board") + 1])
    if "--dry" not in args:
        for name, s in sheets.items():
            s.save(OUT / f"{name}.png")


if __name__ == "__main__":
    main(sys.argv[1:])
