"""The people of the village, in the manner of `folk.py`, and its geese,
hens and dog.

    python3 tools/art/villagers.py            # all of them
    python3 tools/art/villagers.py jenet      # one

`godot/art/village/<id>.png` has six frames of 64 pixels: two at
rest, two at work and two sitting down with something in the hand. All of
them asleep are in `village/asleep.png`, in the order of `PEOPLE`, and
the animals in `village/fowl.png`.
"""
import math
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

from heroes import GOLD, HEX, arm, belt, bracer, chest, grip, keys, leg, neck, shoe
from sculpt import INK, K, M, Fig, X, Y, rgb

ROOT_ART = Path(__file__).resolve().parents[2] / "godot/art"
OUT = ROOT_ART / "village"
HIP = (30.5, 38.5)
NEAR, FAR = (20.8, 23), (39, 22.4)
REST, WORK_A, WORK_B, SEAT = "rest", "a", "b", "seat"


def turned(p, deg):
    """Where a point above the hips goes when they bend forward."""
    a = math.radians(deg)
    x, y = p[0] - HIP[0], p[1] - HIP[1]
    return HIP[0] + x * math.cos(a) - y * math.sin(a), HIP[1] + x * math.sin(a) + y * math.cos(a)


def bend(f, g, deg):
    """Lays the upper body `g`, bent forward so many degrees, on `f`."""
    a = math.radians(-deg)
    x, y = X - HIP[0], Y - HIP[1]
    sx = np.rint((HIP[0] + x * math.cos(a) - y * math.sin(a) + .5) * K - .5).astype(int)
    sy = np.rint((HIP[1] + x * math.sin(a) + y * math.cos(a) + .5) * K - .5).astype(int)
    ok = (sx >= 0) & (sx < M) & (sy >= 0) & (sy < M)
    sx, sy = np.clip(sx, 0, M - 1), np.clip(sy, 0, M - 1)
    hit = ok & (g.mat[sy, sx] >= 0)
    for name in ("mat", "tone", "part", "raw"):
        getattr(f, name)[hit] = getattr(g, name)[sy, sx][hit]


def small(f, by, foot=59.5):
    """A child: the whole figure drawn in towards its feet."""
    sx = np.rint(((X - 31) / by + 31 + .5) * K - .5).astype(int)
    sy = np.rint(((Y - foot) / by + foot + .5) * K - .5).astype(int)
    ok = (sx >= 0) & (sx < M) & (sy >= 0) & (sy < M)
    sx, sy = np.clip(sx, 0, M - 1), np.clip(sy, 0, M - 1)
    for name in ("mat", "tone", "part", "raw"):
        a = getattr(f, name)[sy, sx].copy()
        if name == "mat":
            a[~ok] = -1
        setattr(f, name, a)


def trousers(f, cloth, boot, wide=0., bias=-.04, rolled=None):
    leg(f, "farleg", (34.8, 38), (38.4 + wide, 47), (38.8 + wide, 56), cloth, .88, bias + .05)
    leg(f, "leg", (27, 38), (23 - wide, 47), (20.4 - wide, 56), cloth, .94, bias)
    for p, x in (("farboot", 39 + wide), ("boot", 20.4 - wide)):
        shoe(f, p, x, 57.8, boot, .02, 6)
        f.limb(p, [(x + .2, 51, 2.7), (x, 56, 2.2)], boot, (p,), bias=.02)
        if rolled:
            f.limb(p + "t", [(x - 2.2, 50.4, .9), (x + 2.8, 50.2, .9)], rolled, (), bias=.08)


def dress(f, cloth, apron=None, boot="leather", long=57, bias=-.02, stain=()):
    for p, x in (("farboot", 36.6), ("boot", 25)):
        shoe(f, p, x, 58, boot, .0, 5.4)
    f.cloth("skirt", [(25, 35), (20.6, 46), (17.6, long)], [(37, 35), (41, 46), (43, long)], cloth, 5.6, .2, bias=bias, sway=.4, deep=.3)
    if apron:
        f.cloth("apron", [(26.6, 36.6), (24.6, 45), (23.4, long - 5)], [(36.6, 36.6), (39, 45), (39.4, long - 6)], apron, 3.6, .2, deep=.24, bias=.02, ragged=.04)
        for x, y in stain:
            f.shade(x, y, 2.2, 1.6, -.2, .2, "apron")


def bust(g, cloth, bodice=None, w=1., bias=-.02):
    """A woman's upper body in a smock, laced or not."""
    g.limb("body", [(30.4, 21, 6.4 * w), (31, 26, 7.8 * w), (31, 31, 6.2 * w), (31, 37, 6.8 * w)], cloth, (), bias=bias, gain=.82)
    g.swell("body", 27.6, 26, 4.4, 3.8, .1, .02)
    g.swell("body", 35.2, 26, 4., 3.8, -.1, .08)
    if bodice:
        g.limb("bodice", [(30.8, 31, 6.5 * w), (31, 36, 6.6 * w)], bodice, (), bias=-.02, gain=.85)
        g.stroke([(25.4, 29), (31, 30.4), (37.2, 29)], .3, .5, "bodice")
        g.stroke([(31.6, 29.6), (31.4, 37)], -.4, .4, "bodice")
        for y in (31, 33, 35):
            g.dot(30, y, HEX["bone"][5]); g.dot(33, y, HEX["bone"][6])


def tunic(g, cloth, w=1., bias=0.):
    g.limb("body", [(30.4, 20.4, 6.4 * w), (31, 25, 7.6 * w), (31.2, 31, 6.2 * w), (31, 37, 6.5 * w)], cloth, (), bias=bias, gain=.85)
    g.stroke([(31.6, 18.6), (31.8, 26)], -.34, .5, "body")
    g.stroke([(26.4, 27), (28.2, 34)], -.2, .5, "body")
    g.stroke([(35.6, 28), (34.6, 34)], -.16, .5, "body")


def hem(f, cloth, long=46, w=1., bias=0.):
    f.cloth("hem", [(25 - w, 35.6), (23.4 - w, 41), (22.6 - w, long)], [(37 + w, 35.6), (39 + w, 41), (39.6 + w, long - 1)], cloth, 4.4, .1, deep=.28, bias=bias, ragged=.08)


def along(a, b, t):
    return a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t


def tool(f, kind, a, b):
    """A haft from its end `a` to its head at `b`."""
    f.limb("haft", [(*a, .8), (*b, .8)], "leather", bias=.14)
    f.stroke([along(a, b, .1), along(a, b, .9)], .16, .3, "haft")
    ux, uy = b[0] - a[0], b[1] - a[1]
    n = math.hypot(ux, uy)
    ux, uy = ux / n, uy / n
    p = lambda s, v: (b[0] + ux * s - uy * v, b[1] + uy * s + ux * v)
    light = lambda X, Y: .46 + .06 * (X - b[0]) - .03 * (Y - b[1])
    if kind == "hoe":                         # the blade is turned back to whoever pulls it
        f.poly("iron", [p(-1, -.8), p(1.4, -1), p(2, 5.4), p(-3.4, 6.4), p(-3, 4)], "steel", light)
    elif kind == "spade":
        f.poly("iron", [p(-1, -3), p(7, -2.8), p(9.6, 0), p(7, 2.8), p(-1, 3)], "steel", light)
        f.poly("wood", [p(-3.4, -3), p(1.6, -3), p(.6, 0), p(1.6, 3), p(-3.4, 3)], "leather", .5)
        f.limb("grip", [(*along(a, (a[0] - uy * 3, a[1] + ux * 3), 1), .9), (*along(a, (a[0] + uy * 3, a[1] - ux * 3), 1), .9)], "leather", bias=.2)
    elif kind == "crook":
        f.limb("hook", [(*p(0, 0), .8), (*p(4, .6), .8), (*p(6, 3), .8), (*p(4.4, 5.4), .8), (*p(1.8, 4.8), .8)], "leather", (), bias=.2)


def arms(f, deg, sleeve, skin, near, far, size=1., bare=False, elbow=None, elbows=None):
    """Both arms from the bent shoulders to the hands at `near` and `far`.
    Call `first` before what is held and `second` after it."""
    ns, fs = turned(NEAR, deg), turned(FAR, deg)

    def reach(part, s, h, out, joins=()):
        d = math.hypot(h[0] - s[0], h[1] - s[1])
        fold = math.sqrt(max(0, 9.6 ** 2 - (d / 2) ** 2))
        m = ((s[0] + h[0]) / 2, (s[1] + h[1]) / 2)
        n = (-(h[1] - s[1]) / max(d, 1), (h[0] - s[0]) / max(d, 1))
        e = (m[0] + n[0] * fold * out, m[1] + n[1] * fold * out)
        cloth = skin if bare else sleeve
        arm(f, part, s, e, h, skin, size, joins=("body",))
        if not bare:                          # a sleeve pushed up to the elbow
            f.limb(part + "s", [(*s, 4.2 * size), (*along(s, e, .55), 3.7 * size), (*along(s, e, .98), 3. * size)], cloth, joins, bias=-.04 if part == "arm" else .04, gain=.84)
            q, r = along(s, e, .9), along(s, e, 1.02)
            f.stroke([(q[0] - 2, q[1] - 1), (r[0] + 2, r[1] + 1)], .2, .5, part + "s")

    def first():
        reach("far", fs, far, elbows if elbows is not None else .7)

    def second():
        grip(f, *far, skin, "fist")
        reach("arm", ns, near, elbow if elbow is not None else .7)
        grip(f, *near, skin, "fist2")
    return first, second


def stool_legs(cloth, boot, skirt=None):
    f = Fig(3)
    f.limb("stool", [(19, 50, 2.2), (37, 50, 2.2)], "leather", bias=-.02)
    for x in (21, 34):
        f.limb("peg", [(x, 51, 1.1), (x - .6, 58.6, .9)], "leather", (), bias=-.12)
    if skirt:
        shoe(f, "far", 44, 58, boot, 0, 5); shoe(f, "near", 41, 59, boot, .04, 5)
        f.limb("lap", [(26, 45.6, 5.4), (37, 45, 5.2), (42, 46.6, 4.4)], skirt, (), bias=-.02)
        f.cloth("skirt", [(35, 43), (38, 50), (37, 58)], [(45.4, 43.6), (47, 50), (47.4, 57)], skirt, 3.4, .1, deep=.28, bias=-.02)
        return f
    for part, y, b in (("far", 44, -.06), ("near", 46.6, .03)):
        d = 3 if part == "far" else 0
        f.limb(part, [(27 + d, y, 4.4), (36 + d, y - .6, 3.8), (42 + d, y + .6, 3)], cloth, bias=b)
        f.limb(part, [(42 + d, y + .6, 3), (42.2 + d, y + 6, 2.7), (41.6 + d, 57.4 - d / 2, 1.9)], boot, (part,), bias=b)
        shoe(f, part + "f", 41.6 + d, 58.4 - d / 2, boot, b, 5.6)
    return f


DOME = """
...33445...
..3344555..
.233444556.
23344445566
2334...4556
233......55
23.......5.
"""
SLEEPER = """
.234455.
23445566
2kkk4kkk
23344556
22344556
.hH334Hh
.hhkkkHH
..hHhHH.
...hHH..
"""

MUG = """
.eEEe..
eEFFEe.
bcddcee
bcddc.e
bkkkkee
bcddc..
.bbcc..
"""
MUGS = {"b": HEX["leather"][2], "c": HEX["leather"][3], "d": HEX["leather"][5], "e": HEX["bone"][5], "E": HEX["bone"][6], "F": HEX["bone"][7], "k": HEX["iron"][4]}


class Who:
    """One of them. `deg` is how far each pose bends."""
    seed, deg = 1, {REST: 0, WORK_A: 6, WORK_B: 14, SEAT: 0}
    skin, sleeve, cloth, boot, skirt = "skin", "bone", "leather", "leather", None
    size, bare, child = .96, False, None
    hair, beard = None, False               # of those who sleep without their hat

    def lower(self, f): trousers(f, self.cloth, self.boot)
    def upper(self, g): tunic(g, self.sleeve)
    def over(self, f, deg): pass
    def head(self, f, dx, dy): pass
    def hold(self, f, pose): return (22, 37.6), (43.6, 32), None

    def draw(self, pose, n=0):
        f, g = Fig(self.seed), Fig(self.seed + 1)
        g.names = f.names
        deg = self.deg[pose]
        if pose != SEAT:
            self.lower(f)
        self.upper(g)
        bend(f, g, deg)
        near, far, what = self.hold(f, pose)
        first, second = arms(f, deg, self.sleeve, self.skin, near, far, self.size, self.bare)
        first()
        if what:
            what()
        second()
        self.over(f, deg)
        at = turned((31, 18), deg)
        if self.child:
            small(f, self.child)
            at = ((at[0] - 31) * self.child + 31, (at[1] - 59.5) * self.child + 62)
        self.head(f, round(at[0] - 31), round(at[1] - 18))
        return f

    def frames(self):
        rest, seat = self.draw(REST), self.draw(SEAT)
        legs = stool_legs(self.cloth, self.boot, self.skirt)
        if self.child:
            small(legs, .8)
        legs = legs.done()
        out = [rest.done(0), rest.done(3), self.draw(WORK_A).done(), self.draw(WORK_B).done()]
        for n in (0, 3):
            p = Image.new("RGBA", (64, 64))
            cut = 41 if not self.child else 46
            p.alpha_composite(seat.done(n).crop((0, 0, 64, cut)), (0, 5 if not self.child else 2))
            back = Image.new("RGBA", (64, 64))
            back.alpha_composite(p)
            back.alpha_composite(legs)
            out.append(back)
        return out

    def asleep(self):
        """The head on its pillow and a blanket to the chin, lying in the
        beds of `village_art.py`."""
        f = Fig(5)
        if self.hair:                         # the hat hangs on the bedpost
            ramp = {str(i): c for i, c in enumerate(HEX[self.hair])}
            f.art(26, 8, DOME, ramp, "hair")
            f.art(28, 12, SLEEPER, {**keys(self.skin), "k": "1a0c10", "h": ramp["3" if self.beard else "0"], "H": ramp["5"]} if self.beard else
                  {**keys(self.skin), "k": "1a0c10", "h": HEX[self.skin][3], "H": HEX[self.skin][4]}, "head")
        else:
            self.head(f, 0, 4)
            for y in range(8, 24):            # and the eyes shut
                for x in range(22, 44):
                    at = (y * K, x * K)
                    if tuple(f.raw[at]) in (rgb("ece0c4"), rgb("e8dcb8")):
                        f.dot(x, y, "1a0c10", "head")
        return f.done()


def mug_at(f, x, y):
    f.art(round(x) - 2, round(y) - 5, MUG, MUGS, "mug")


def hoeing(f, pose, kind="hoe"):
    """Hands and tool of whoever works a row: up, then into the ground."""
    if pose == WORK_A:
        a, b = (24, 41), (53, 13)
        near, far = along(a, b, .16), along(a, b, .55)
    elif pose == WORK_B:
        a, b = (27, 29), (54, 55)
        near, far = along(a, b, .12), along(a, b, .5)
    else:
        a, b = (45, 9), (45, 56)
        return (22, 38), (45, 31), lambda: tool(f, kind, a, b)
    return near, far, lambda: tool(f, kind, a, b)


def digging(f, pose):
    if pose == WORK_A:
        a, b = (33, 22), (47, 52)
    elif pose == WORK_B:
        a, b = (25, 35), (50, 46)
    else:
        a, b = (45, 21), (45, 50)
        return (22, 38), (45, 30), lambda: tool(f, "spade", a, b)
    return along(a, b, .08), along(a, b, .55), lambda: tool(f, "spade", a, b)


def sitting(f, pose, lift=0):
    return (24, 38), (43, 31), lambda: mug_at(f, 45, 30)


class Farrier(Who):
    """Heavy in the arm, deaf on the anvil side, and nothing on his head."""
    seed, sleeve, bare, size, cloth, boot = 211, "bone", True, 1.24, "leather", "black"
    deg = {REST: 0, WORK_A: 2, WORK_B: 10, SEAT: 0}

    def lower(self, f):
        trousers(f, "black", "leather", 1.2)
        f.cloth("apron", [(26, 36), (24, 44), (23, 53)], [(37, 36), (39.6, 44), (39.4, 52)], "leather", 2.8, .2, deep=.22, ragged=.05)
        for x, y in ((28, 44), (35, 47), (31, 50)):
            f.shade(x, y, 1.6, 1.2, -.36, .3, "apron")

    def upper(self, g):
        chest(g, "skin", w=1.14)
        g.cloth("bib", [(26.6, 22.4), (25.4, 30), (25, 38)], [(36.6, 22.4), (37.4, 30), (37.6, 38)], "leather", 2.2, .2, deep=.2, bias=.02)
        g.stroke([(26.8, 23.2), (36.4, 23.2)], .3, .5, "bib")
        for x in (26.4, 36.4):
            g.limb("strap", [(x, 23, 1), (x - .6, 17.6, 1)], "leather", (), bias=.14)
        belt(g, [(24, 35.8, 1.4), (31, 37.6, 1.5), (38, 35.8, 1.4)], "fur", studs=((31, 37),))
        neck(g, "skin", w=1.2)

    def hold(self, f, pose):
        if pose == SEAT:
            return sitting(f, pose)
        tongs = lambda x, y: f.limb("tongs", [(x, y - 1, .8), (x + 7, y + 3, .8), (x + 13, y + 3, .7)], "iron", (), bias=.2)
        hot = lambda x, y: f.art(round(x) + 11, round(y) + 1, "rRSSr\nRSYWS\nrRSSr", {"r": "6a1420", "R": "c0302a", "S": "ee7034", "Y": "fbcf5e", "W": "fffbe0"}, "hot", True)

        def hammer(a, b):
            f.limb("haft", [(*a, .9), (*b, .9)], "leather", bias=.12)
            ux, uy = b[0] - a[0], b[1] - a[1]
            n = math.hypot(ux, uy)
            v = (-uy / n * 3.6, ux / n * 3.6)
            f.limb("head", [(b[0] - v[0], b[1] - v[1], 2.5), (b[0] + v[0], b[1] + v[1], 2.7)], "iron", bias=.1)
            f.limb("cap", [(b[0] + v[0] * 1.2 - 1, b[1] + v[1] * 1.2, 1), (b[0] + v[0] * 1.2 + 1, b[1] + v[1] * 1.2, 1)], "steel", (), bias=.1, line=1)
        if pose == WORK_A:
            tongs(26, 38); hot(26, 38)
            return (26, 37), (44, 16), lambda: hammer((42.6, 21), (48, 4))
        if pose == WORK_B:
            tongs(27, 39); hot(27, 39)
            return (27, 38), (45, 31), lambda: hammer((41, 29), (55, 36))
        return (20, 40), (44.4, 33), lambda: hammer((44.4, 29), (44.6, 46))

    def head(self, f, dx, dy):
        f.art(26 + dx, 4 + dy, """
...3445566..
..344555667.
.3445555666.
.3445666666.
2344hhhkhhh5
2334kwk4kwk.
2h3445566665
1hh334556655
.hhH334665J.
.hhHHhhhhJJ.
.hhHHJkkkJj.
..hHJHJJJJj.
..hhHJHJJj..
...hhHJJj...
""", {**keys("skin"), "h": HEX["iron"][2], "H": HEX["iron"][4], "J": HEX["iron"][5], "j": HEX["iron"][6], "k": "1a0c10", "w": "e8dcb8"}, "head")


class Alewife(Who):
    """Chalk on the sleeve and behind the ear."""
    seed, sleeve, skin, cloth, skirt, size = 223, "bone", "skin", "teal", "teal", .9
    deg = {REST: 0, WORK_A: 4, WORK_B: 8, SEAT: 0}

    def lower(self, f): dress(f, "teal", "bone", stain=((34, 46), (28, 50)))

    def upper(self, g):
        bust(g, "bone", "leather", 1.06)
        belt(g, [(24.4, 36.4, 1.2), (31, 38, 1.3), (37.8, 36.4, 1.2)], studs=((28, 37),))
        g.limb("shawl", [(24.6, 21, 2.6), (30.6, 23.2, 1.8), (37, 21, 2.4)], "red", (), bias=.0)
        neck(g, "skin")

    def hold(self, f, pose):
        if pose == WORK_B:                    # a cloth along the bar
            return (30, 38), (47, 37), lambda: f.cloth("rag", [(42, 37), (42, 40)], [(51, 37), (52, 41)], "bone", 3, .1, deep=.4, bias=.1)
        x, y = (45, 31) if pose != WORK_A else (47, 25)

        def jug():
            f.art(x - 3, y - 9, """
..eEEe...
.beFFed..
..bccd...
..bcdd.d.
.bcccdd.d
bbccddde.
bbccdded.
bbccddd..
.bbccd...
""", {**{"b": HEX["red"][2], "c": HEX["red"][3], "d": HEX["leather"][5], "e": HEX["bone"][6], "E": HEX["bone"][6], "F": HEX["bone"][7]}}, "jug")
        return (22, 38), (x, y), jug

    def over(self, f, deg):
        x, y = turned((17, 27), deg)
        for i, j in ((0, 0), (1, 1), (0, 2)):
            f.dot(x + i, y + j, "f4f0e4")

    def head(self, f, dx, dy):
        f.art(25 + dx, 3 + dy, """
....234455...
..2234455566.
.22334455566.
.123344555666
.11hh33kkkk6.
.1hhHJ456667.
.1hHJk34kk5..
..hWJw34wk5..
..hH2344566..
..hhH234566..
...h123RR5...
....122345...
.....1234....
......23.....
""", {**keys("gold"), "h": HEX["auburn"][1], "H": HEX["auburn"][2], "J": HEX["auburn"][3], "k": "2a1210", "w": "ece0c4", "R": HEX["red"][3], "W": "ffffff",
             **{str(i): c for i, c in enumerate(HEX["gold"])}}, "scarf")
        f.art(29 + dx, 8 + dy, """
344556667
.4k344kk5
.4kw24wk5
.23445566
.13344556
..123RR5.
..122345.
...12344.
....123..
""", {**keys("skin"), "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][4]}, "head")


class Hob(Who):
    """Eighty, or says so. He bends, and the stick bends with him."""
    seed, sleeve, skin, cloth, boot, size = 227, "bone", "tan", "leather", "fur", .8
    hair, beard = "corpse", True
    deg = {REST: 13, WORK_A: 13, WORK_B: 16, SEAT: 6}

    def lower(self, f):
        trousers(f, "fur", "leather", -.6)
        hem(f, "bone", 48)

    def upper(self, g):
        tunic(g, "bone", .94, -.04)
        for x in (28, 31, 34):                # the gathers of a smock
            g.stroke([(x, 21), (x + .2, 28)], -.2, .4, "body")
            g.stroke([(x + 1, 21), (x + 1.2, 28)], .14, .3, "body")
        g.limb("neckcloth", [(26, 20, 1.9), (31, 21.6, 1.9), (36, 19.8, 1.7)], "moss", (), bias=.02)
        neck(g, "tan")

    def hold(self, f, pose):
        if pose == SEAT:
            def withies():
                for k in range(5):
                    f.limb("w%d" % k, [(28 + 4 * k, 45, .7), (31 + 4 * k, 31, .6)], "leather", (), bias=.1 + .04 * k, line=2)
                for y in (35, 38, 41):
                    f.limb("weft", [(27, y + 2, .7), (37, y - .6, .7), (50, y - 1, .6)], "fur", (), bias=.16, line=2)
            return (29, 40), (45, 33), withies
        x = 49
        return (26, 39), (x, 33), lambda: f.limb("stick", [(x - 1, 27, 1), (x + 1, 28, .9), (x, 40, .8), (x + 1.4, 58.5, .8)], "leather", (), bias=.12)

    def head(self, f, dx, dy):
        f.art(23 + dx, 2 + dy, """
......34455.....
.....3445566....
....334455566...
....kkkkkkkkk...
.22333444555666.
12233444455556667
...wW23445556...
...wW2kk34kk5...
...WW23k44k45...
...wW234455556..
....W1kkWWWk5...
....wwWWkkWWV...
....wWWWWWWVV...
.....wWWWWVV....
......wWWVV.....
.......wVV......
........V.......
""", {**keys("gold"), "k": "1a0c10", "w": HEX["corpse"][4], "W": HEX["corpse"][6], "V": HEX["corpse"][7]}, "hat")
        f.art(28 + dx, 8 + dy, """
23445556
2kk34kk5
22k44k45
234455556
1kk...k5
""", {**keys("tan"), "k": "1a0c10"}, "head")


class Jenet(Who):
    """Sleeves to the shoulder. She runs the farm and one plough of two."""
    seed, sleeve, skin, cloth, boot, size, bare = 229, "red", "tan", "moss", "black", .98, True
    skirt = "moss"
    deg = {REST: 0, WORK_A: 6, WORK_B: 20, SEAT: 0}

    def lower(self, f):
        trousers(f, "leather", "black", .4)
        f.cloth("skirt", [(25, 35), (21.6, 42), (20.4, 50)], [(37, 35), (40.4, 41), (41, 48)], "moss", 5, .3, bias=.0, deep=.3)
        f.cloth("tuck", [(33, 36), (35, 40), (36.4, 45)], [(38, 36), (41, 40), (41.4, 43)], "moss", 2.6, .4, bias=.1, deep=.36)

    def upper(self, g):
        bust(g, "red", "leather", 1.02, .0)
        belt(g, [(24.4, 36.2, 1.4), (31, 37.8, 1.5), (37.8, 36.2, 1.4)], studs=((31, 37),))
        neck(g, "tan")

    def hold(self, f, pose):
        return sitting(f, pose) if pose == SEAT else hoeing(f, pose)

    def over(self, f, deg):
        for p in (NEAR, FAR):                 # what is left of the sleeve
            x, y = turned(p, deg)
            f.limb("roll", [(x - 2, y - 1.4, 2.6), (x + 2, y + .8, 2.6)], "red", (), bias=.02)

    def head(self, f, dx, dy):
        f.art(24 + dx, 3 + dy, """
.....hHHJJ....
...hhHHJJJJj..
..hHHJJJJJjj..
.hhHJJJHHJJjj.
.hHJJH23445Jj.
hhHJH2334455J.
hHHJ.2kk34kk5.
hHJ..2kw34kw5.
hHJ..22344556.
.hJ..12234566.
.hHJ...123RR5..
..hJ..112345..
..hHj..11234..
...hJ...112...
....hj........
""", {**keys("tan"), "h": HEX["auburn"][1], "H": HEX["auburn"][3], "J": HEX["auburn"][4], "j": HEX["auburn"][6], "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][3]}, "head")


class Corm(Who):
    """Nineteen, with a helmet under his cap."""
    seed, sleeve, skin, cloth, boot, size = 233, "moss", "skin", "leather", "leather", .92
    hair, beard = "auburn", False
    deg = {REST: 0, WORK_A: 10, WORK_B: 26, SEAT: 0}

    def lower(self, f):
        trousers(f, "fur", "leather", .2)
        hem(f, "moss", 44)

    def upper(self, g):
        tunic(g, "moss", .94, .02)
        belt(g, [(24.6, 36, 1.3), (31, 37.6, 1.4), (37.6, 36, 1.3)], studs=((31, 37),))
        g.lump("purse", 27, 40, 2.2, 2.4, "leather", bias=.08)
        neck(g, "skin")

    def hold(self, f, pose):
        return sitting(f, pose) if pose == SEAT else digging(f, pose)

    def head(self, f, dx, dy):
        f.art(25 + dx, 1 + dy, """
.....2344.....
...22344555...
..2233445556..
.223344455566.
.112233344555.
aabbccddeeffgg
.abbccddeeffg.
.a.23445566...
.a.2kk34kk56..
.a.2kw34kw55..
.a.22344556...
.b.12334566...
....123RR5....
....112345....
.....1234.....
......12......
""", {**{str(i): c for i, c in enumerate(HEX["fur"])}, **dict(zip("abcdefg", HEX["steel"][1:8]))}, "cap")
        f.art(28 + dx, 8 + dy, """
23445566
2kk34kk56
2kw34kw55
22344556
12334566
.123RR5
.112345
..1234
...12
""", {**keys("skin"), "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][4]}, "head")


class Sele(Who):
    """Five geese know where she is without looking."""
    seed, sleeve, skin, cloth, skirt, size = 239, "bone", "tan", "violet", "violet", .86
    deg = {REST: 0, WORK_A: 34, WORK_B: 42, SEAT: 0}

    def lower(self, f): dress(f, "violet", "leather", stain=((30, 46),))

    def upper(self, g):
        bust(g, "bone", None, .98, -.04)
        g.limb("shawl", [(23.4, 21.4, 3.4), (25.4, 27, 2.6), (30.6, 31, 2)], "stone", (), bias=.02)
        g.limb("shawl", [(38, 21, 2.8), (35.6, 27, 2.4), (31, 31, 2)], "stone", ("shawl",), bias=.1)
        g.dot(31, 31, HEX["gold"][6])
        neck(g, "tan")

    def hold(self, f, pose):
        if pose == SEAT:
            return sitting(f, pose)
        if pose == REST:
            return (22, 38), (45, 30), lambda: tool(f, "crook", (45, 58), (45, 14))
        return picking(f, pose, "moss")

    def head(self, f, dx, dy):
        f.art(25 + dx, 3 + dy, """
....hHHJJJ...
..hhHHJJJJj..
.hhHHJJJJJjj.
.hHJHJJHHJJj.
hhHJ2344455J.
hHJ23445566..
hHJ2kk34kk5..
hhJ2kw34kw5..
.hH22344556..
.HJ12234566..
.hHJ.123RR5..
..HJ.112345..
..hHJ.1234...
...HJ........
...hHJ.......
....Hj.......
""", {**keys("tan"), "h": HEX["iron"][3], "H": HEX["iron"][5], "J": HEX["iron"][6], "j": HEX["iron"][7], "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][3]}, "head")


def picking(f, pose, leaf):
    """Down to the row with one hand, the basket on the other arm."""
    low = pose == WORK_B
    x, y = (50, 53) if low else (45, 40)

    def basket():
        f.lump("basket", 29, 49, 7.4, 5.4, "leather", bias=.02)
        for k in range(-6, 7, 3):
            f.stroke([(29 + k, 45), (29 + k * .8, 54)], -.24, .4, "basket")
        for v in (47, 50, 53):
            f.stroke([(22, v), (36, v)], .16, .4, "basket")
        f.lump("leaves", 29, 45, 6.6, 3., leaf, bias=.12)
        for k in (-4, 0, 4):
            f.lump("leaf%d" % k, 29 + k, 43.6 - abs(k) * .2, 2.4, 2, leaf, .4 * k, bias=.18)
        if not low:
            f.lump("held", x + 2, y - 2, 3, 2.2, leaf, .5, bias=.2)
    return (27, 43), (x, y), basket


class Tam(Who):
    """A long man, looking at the ground ahead of his feet."""
    seed, sleeve, skin, cloth, boot, size = 241, "leather", "skin", "leather", "black", .88
    hair, beard = "fur", True
    deg = {REST: 3, WORK_A: 8, WORK_B: 20, SEAT: 2}

    def lower(self, f):
        trousers(f, "stone", "leather", -.4, bias=-.02)
        hem(f, "fur", 45, .4, -.02)

    def upper(self, g):
        g.limb("body", [(30.6, 18.4, 5.6), (31, 24, 6.6), (31.2, 31, 5.4), (31, 37, 5.9)], "bone", (), bias=-.06, gain=.85)
        g.limb("vest", [(26, 19, 2.8), (26, 28, 3), (26.4, 37, 2.8)], "fur", (), bias=.0)
        g.limb("vestf", [(36.4, 19, 2.3), (36.6, 28, 2.4), (36, 37, 2.4)], "fur", (), bias=.12)
        g.limb("cord", [(25, 35.6, .9), (31, 37, .9), (37.4, 35.6, .9)], "bone", (), bias=.04, line=2)
        neck(g, "skin")

    def hold(self, f, pose):
        return sitting(f, pose) if pose == SEAT else hoeing(f, pose)

    def head(self, f, dx, dy):
        f.art(24 + dx, 0 + dy, """
......2334.....
....22334455...
...223344455...
...kkkkkkkkkk..
.1223334445556.
1122333444555566
""", {**keys("black"), "k": HEX["red"][2]}, "hat")
        f.art(28 + dx, 6 + dy, """
h2344556.
h2kk34kk5
h2kw34kw5
.22344556
.12234456
.1223k455
..122345.
..1hhhh4.
..11kk34.
...hhh3..
...1123..
....12...
""", {**keys("skin"), "h": HEX["fur"][2], "k": "1a0c10", "w": "ece0c4"}, "head")


class Nan(Who):
    """Eight, with a digger's glove to the elbow and two shingles."""
    seed, sleeve, skin, cloth, skirt, size, child = 251, "teal", "skin", "teal", "teal", .92, .72
    deg = {REST: 0, WORK_A: 8, WORK_B: 14, SEAT: 0}

    def lower(self, f):
        for p, x in (("farboot", 37), ("boot", 24.6)):
            f.limb(p, [(x, 48, 2.4), (x, 57, 2)], "skin", (), bias=.0)
            shoe(f, p + "s", x, 58, "leather", .0, 5.4)
        f.cloth("skirt", [(25.4, 34), (21, 42), (18, 51)], [(37, 34), (41, 42), (43.6, 50)], "teal", 5, .2, bias=.0, deep=.3)

    def upper(self, g):
        bust(g, "teal", None, .92, .0)
        g.limb("sash", [(25.4, 35.4, 1.3), (31, 37, 1.3), (37.4, 35.4, 1.3)], "bone", (), bias=.0)
        neck(g, "skin")

    def hold(self, f, pose):
        if pose == SEAT:
            self.glove = (40, 34)
            return (26, 38), (40, 34), lambda: f.lump("bun", 41, 32, 3.2, 2.4, "leather", bias=.2)
        near, far = {REST: ((22, 36), (42, 34)), WORK_A: ((20, 11), (42, 9)), WORK_B: ((37, 21), (46, 18))}[pose]

        self.glove = far

        def shingles():
            for part, (x, y) in (("s1", near), ("s2", far)):
                f.poly(part, [(x - 3, y - 11), (x + 3, y - 11), (x + 2.4, y - 1), (x - 2.4, y - 1)], "bone", lambda X, Y: .5 + .05 * (X - x))
        return near, far, shingles

    def over(self, f, deg):
        x, y = self.glove
        f.limb("glove", [(x - 4.6, y - 5.4, 3.7), (x - 1.6, y - 2, 3.1), (x, y, 3.3)], "leather", (), bias=.06)
        f.stroke([(x - 7, y - 3.4), (x - 2, y - 6.6)], .3, .5, "glove")
        f.dot(x - 3, y - 3, HEX["gold"][6])

    def head(self, f, dx, dy):
        f.art(24 + dx, 0 + dy, """
.....hHJJj....
...hHHJJJJjj..
..hHJJJjJJJjj.
.hHJJjJJJJJJj.
.hHJ23J45J5Jj.
.hJ2344556Jj..
hHJ2kk34kk5J..
hHJ2kw34kw5j..
hJ.22344556...
Jj.R1334RR6...
j...123RR5....
.....11234....
......112.....
""", {**keys("skin"), "h": HEX["gold"][2], "H": HEX["gold"][3], "J": HEX["gold"][5], "j": HEX["gold"][6], "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][5]}, "head")


class Wat(Who):
    """Stops when anybody comes. Round, and red in the nose."""
    seed, sleeve, skin, cloth, boot, size = 257, "bone", "skin", "leather", "leather", 1.
    hair, beard = "fur", True
    deg = {REST: 0, WORK_A: 5, WORK_B: 15, SEAT: 0}

    def lower(self, f):
        trousers(f, "leather", "black", .4)
        hem(f, "red", 43, 1.6, -.02)

    def upper(self, g):
        g.limb("body", [(30.4, 20.6, 6.8), (31.4, 27, 9), (31.8, 32, 9.2), (31, 37, 7.8)], "bone", (), bias=-.04, gain=.85)
        g.swell("body", 33, 31, 6.4, 5.6, 0, .06)
        g.limb("vest", [(24.6, 20.4, 2.8), (23.4, 28, 2.9), (24.6, 36.6, 2.7)], "red", (), bias=-.02)
        g.limb("vestf", [(37.6, 20.4, 2.3), (39.6, 28, 2.2), (38.6, 36, 2.3)], "red", (), bias=.1)
        belt(g, [(23.4, 36.6, 1.4), (31.4, 38.4, 1.5), (39.4, 36.6, 1.4)], studs=((32, 38),))
        neck(g, "skin", w=1.14)

    def hold(self, f, pose):
        return sitting(f, pose) if pose == SEAT else hoeing(f, pose)

    def head(self, f, dx, dy):
        f.art(25 + dx, 2 + dy, """
...3344......
..223344556..
.12233445566.
.1122334455566
.kkkkkkkkkkkk.
.hh23445566...
.hH2kk34kk5...
.hh2kw34kw5...
.h.334RR5566..
...233RS5566..
...1hhHHHh6...
...12hkkkh6...
....1223455...
.....11234....
""", {**keys("skin"), "h": HEX["fur"][2], "H": HEX["fur"][4], "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][5], "S": HEX["red"][6]}, "head")
        f.art(25 + dx, 2 + dy, """
...3344......
..223344556..
.12233445566.
.1122334455566
""", keys("red"), "cap")


class Bet(Who):
    """An apron full, and civil about it."""
    seed, sleeve, skin, cloth, skirt, size = 263, "bone", "skin", "moss", "moss", .9
    deg = {REST: 0, WORK_A: 32, WORK_B: 44, SEAT: 0}

    def lower(self, f): dress(f, "moss", "bone", stain=((32, 48),))

    def upper(self, g):
        bust(g, "bone", "red", 1.1, -.06)
        neck(g, "skin", w=1.1)

    def hold(self, f, pose):
        if pose == SEAT:
            return sitting(f, pose)
        if pose == REST:
            def full():
                f.lump("lapful", 34, 42, 8, 5, "bone", bias=.02)
                f.stroke([(27, 41), (34, 46), (41, 41)], -.24, .5, "lapful")
                for x, y in ((30, 38), (34, 37.4), (38, 38.4)):
                    f.lump("t%d" % x, x, y, 2.4, 2.2, "violet", bias=.18)
            return (26, 40), (43, 39), full
        return picking(f, pose, "gold")

    def head(self, f, dx, dy):
        f.art(24 + dx, 2 + dy, """
....345566....
..3344556667..
.334455566667.
.3344555666677
.33445hhhh677.
.3344h23445h7.
.334h2344556..
.334.2kk34kk5.
.334.2kw34kw5.
.23.223445566.
.23.R12234RR6.
.234..123RR5..
..23..112345..
...23..1234...
""", {**keys("bone"), "h": HEX["fur"][3], "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][5]}, "coif")
        f.art(29 + dx, 7 + dy, """
.23445
2344556
2kk34kk5
2kw34kw5
223445566
.12234..6
..123..5
..112345
...1234
""", {**keys("skin"), "k": "1a0c10", "w": "ece0c4"}, "head")


PEOPLE = {"farrier": Farrier, "alewife": Alewife, "hob": Hob, "jenet": Jenet, "corm": Corm, "sele": Sele, "tam": Tam, "nan": Nan, "wat": Wat, "bet": Bet}


def goose(beat):
    """Two at a walk, then head down in the grass."""
    f = Fig(301)
    y = 45
    for x, k in ((30, 1), (34, -1)):
        d = k * (2 if beat == 1 else -.6)
        f.limb("leg%d" % x, [(x, y + 5, 1), (x + d, y + 11, .8)], "gold", (), bias=-.02)
        f.limb("foot%d" % x, [(x + d - 1, y + 12, .8), (x + d + 3, y + 12.2, .7)], "gold", (), bias=.0)
    f.limb("tail", [(19, y - 4, .8), (24, y - 1, 3.4)], "corpse", (), bias=.1)
    f.lump("body", 31, y, 10.4, 6.4, "corpse", -.06, bias=.02)
    if beat < 2:
        f.limb("neck", [(38, y - 2, 3.2), (42, y - 9, 2.2), (42, y - 16, 2), (43.4, y - 19, 2.5)], "corpse", ("body",), bias=.12)
        hx, hy = 43, y - 19
    else:
        f.limb("neck", [(38, y - 1, 3.2), (45, y - 1, 2.2), (48, y + 5, 2), (48.6, y + 8, 2.4)], "corpse", ("body",), bias=.12)
        hx, hy = 48, y + 8
    f.lump("wing", 28, y - .6, 8.4, 4.6, "stone", .12, bias=.0)
    for k in range(3):
        f.stroke([(22 + k * 3, y + 1.4), (29 + k * 2, y + 2.8)], -.3, .4, "wing")
    f.dot(hx, hy - 1, "14090c")
    down = beat == 2
    f.art(hx + (1 if down else 3), hy + (2 if down else -1), "45.\n345\n23." if not down else "34\n45\n.5", keys("gold"), "bill")
    return f


def hen(beat):
    f = Fig(303)
    y = 49
    for x, k in ((30, 1), (33, -1)):
        d = k * (1.6 if beat == 1 else -.4)
        f.limb("leg%d" % x, [(x, y + 4, .7), (x + d, y + 8.6, .6)], "gold", (), bias=.0)
        f.limb("foot%d" % x, [(x + d - 1, y + 9, .6), (x + d + 2, y + 9, .5)], "gold", (), bias=.0)
    for k in range(4):
        f.limb("tail", [(26, y - 1, 1.8), (21.6 - k * .3, y - 4 - k * 1.6, .8)], "leather", (), bias=-.1 + .04 * k)
    f.lump("body", 31, y, 6.8, 5.2, "auburn", -.1, bias=.04)
    f.lump("wing", 29.4, y, 4.6, 3.2, "leather", .1, bias=.04)
    hx, hy = (37, y - 8) if beat < 2 else (40, y + 3)
    f.limb("neck", [(35, y - 1, 2.8), ((35 + hx) / 2 + .6, (y - 1 + hy) / 2, 2), (hx, hy, 1.9)], "auburn", ("body",), bias=.14)
    f.art(hx - 1, hy - 4 if beat < 2 else hy - 3, ".R.R\nRRRR", {"R": HEX["red"][5]}, "comb")
    f.dot(hx + 1, hy - 1, "14090c")
    f.art(hx + 2, hy, "56\n.5", keys("gold"), "bill")
    f.dot(hx + 1, hy + 2, HEX["red"][4])
    return f


def dog(beat):
    """Yellow, and belongs to the alehouse, or the other way about."""
    f = Fig(307)
    if beat == 2:                             # asleep by the step
        f.lump("body", 30, 50, 12, 6, "gold", .0, bias=-.10, gain=.8)
        f.limb("tail", [(18, 51, 1.8), (22, 56, 1.4), (30, 57, 1)], "gold", (), bias=-.06)
        f.limb("paw", [(36, 54, 2), (45, 56, 1.6)], "gold", (), bias=.0)
        f.lump("head", 42, 51, 5, 3.8, "gold", .2, bias=-.02)
        f.limb("muzzle", [(44, 52, 2.6), (48, 54, 1.9)], "gold", ("head",), bias=.08)
        f.limb("ear", [(40, 48.6, 1.9), (39, 53, 1.6)], "leather", (), bias=.0)
        f.stroke([(43, 51), (45, 51.4)], -.6, .4, "head")
        f.dot(50, 54, "14090c")
        return f
    s = 2.4 if beat == 1 else 0
    for x, d in ((24, -s), (38, s), (21, s), (36, -s)):
        far = x in (24, 38)
        f.limb("leg%d" % x, [(x, 46, 2.6), (x + d * .4 - .6, 52, 1.7), (x + d, 57.6, 1.3)], "gold", (), bias=-.16 if far else -.02)
        f.limb("paw%d" % x, [(x + d, 58, 1.3), (x + d + 2, 58.2, 1.1)], "gold", (), bias=-.1 if far else .04)
    f.limb("tail", [(20, 41, 1.8), (15, 37 + s, 1.5), (13, 31 + s, .8)], "gold", (), bias=.0)
    f.limb("body", [(22, 42.6, 5), (30, 43, 4.8), (38, 41.6, 5.8)], "gold", (), bias=-.04, gain=.85)
    f.limb("neck", [(39, 39, 4.2), (43, 34, 3.6)], "gold", ("body",), bias=.04)
    f.lump("head", 45, 32, 4.6, 4.2, "gold", .0, bias=.02)
    f.limb("muzzle", [(47, 33.4, 2.6), (52, 35, 1.9)], "gold", ("head",), bias=.1)
    f.limb("ear", [(42.6, 29.6, 1.8), (41, 35, 1.7)], "leather", (), bias=.02)
    f.dot(47, 31, "14090c"); f.dot(53, 34, "14090c"); f.dot(54, 34, "14090c")
    return f


def strip(frames):
    sheet = Image.new("RGBA", (64 * len(frames), 64))
    for n, frame in enumerate(frames):
        sheet.paste(frame, (64 * n, 0))
    return sheet


def one(name):
    p = PEOPLE[name]()
    strip(p.frames()).save(OUT / f"{name}.png")
    return p.asleep()


def beast(job):
    return {"goose": goose, "hen": hen, "dog": dog}[job[0]](job[1]).done()


def main(only):
    OUT.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor() as pool:
        names = [n for n in PEOPLE if not only or n in only]
        heads = list(pool.map(one, names))
        if not only:
            strip(heads).save(OUT / "asleep.png")
        if not only or "fowl" in only:
            strip(list(pool.map(beast, [(k, b) for k in ("goose", "hen", "dog") for b in range(3)]))).save(OUT / "fowl.png")


if __name__ == "__main__":
    main(sys.argv[1:])
