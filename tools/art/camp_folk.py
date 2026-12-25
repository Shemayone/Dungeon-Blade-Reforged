"""Those who live in the camp by their work and not by the barrows, in the
manner of `villagers.py`: the woman who builds the palisade, one of her
crew, a carter, the woman who washes and the man who cooks.

    python3 tools/art/camp_folk.py            # all of them
    python3 tools/art/camp_folk.py aldith     # one

`godot/art/camp/folk_<id>.png` has six frames of 64 pixels: two at
rest, two at work and two sitting down with something in the hand.
"""
import math
import sys
from concurrent.futures import ProcessPoolExecutor

from heroes import HEX, belt, keys, neck
from villagers import (REST, ROOT_ART, SEAT, WORK_A, WORK_B, Who, along, bust, digging, dress, hem, sitting, strip,
                       trousers, tunic)

OUT = ROOT_ART / "camp"


def maul(f, a, b, r=3.4):
    """A driving mallet of elm with two iron hoops, from its end at `a` to
    its head at `b`."""
    f.limb("haft", [(*a, .9), (*b, .9)], "leather", bias=.14)
    n = math.hypot(b[0] - a[0], b[1] - a[1])
    v = (-(b[1] - a[1]) / n, (b[0] - a[0]) / n)
    p = lambda s: (b[0] + v[0] * s, b[1] + v[1] * s)
    f.limb("head", [(*p(-5.4), r), (*p(5.4), r)], "fur", (), bias=.14)
    for s in (-4, 4):
        q = p(s)
        u = ((b[0] - a[0]) / n * r, (b[1] - a[1]) / n * r)
        f.limb("hoop%d" % s, [(q[0] - u[0], q[1] - u[1], .8), (q[0] + u[0], q[1] + u[1], .8)], "iron", (), bias=.16, line=1)


class Aldith(Who):
    """Has built three palisades and been thanked for none of them."""
    seed, sleeve, skin, cloth, boot, size = 401, "moss", "tan", "leather", "black", 1.02
    deg = {REST: 0, WORK_A: 2, WORK_B: 14, SEAT: 0}

    def lower(self, f):
        trousers(f, "fur", "leather", .6, rolled="bone")
        hem(f, "leather", 45, .8, -.02)

    def upper(self, g):
        bust(g, "moss", None, 1.12, -.02)
        g.limb("jerk", [(25.2, 20, 2.9), (24.4, 28, 3.1), (25, 37, 3)], "leather", (), bias=-.02)
        g.limb("jerkf", [(37.4, 20, 2.4), (38.2, 28, 2.6), (37.4, 37, 2.5)], "leather", (), bias=.1)
        belt(g, [(23.8, 36.4, 1.5), (31.2, 38.2, 1.6), (38.6, 36.4, 1.5)], studs=((31, 38), (27, 37)))
        neck(g, "tan", w=1.06)
        # A knotted cord to measure by, over the shoulder.
        g.limb("cord", [(25, 21, .9), (31, 28, .9), (37, 35, .9)], "bone", (), bias=.14, line=2)
        for x, y in ((27, 23), (30, 27), (33, 30), (36, 34)):
            g.dot(x, y, HEX["red"][5])

    def hold(self, f, pose):
        if pose == SEAT:
            return sitting(f, pose)
        if pose == WORK_A:
            a, b = (30, 24), (45, 2)
            return along(a, b, .1), along(a, b, .56), lambda: maul(f, a, b)
        if pose == WORK_B:
            a, b = (26, 38), (53, 39)
            return along(a, b, .1), along(a, b, .5), lambda: maul(f, a, b)
        a, b = (45, 29), (45, 54)             # stood on its head, a hand on the end
        return (22, 38), (45, 30), lambda: maul(f, a, b)

    def head(self, f, dx, dy):
        f.art(23 + dx, 2 + dy, """
.....gghhHH....
...gghhHHJJJ...
..ghhHHJJJJJJ..
.ghhHHJJJHHJJJ.
.ghH2344556HJJ.
.ghH23344556HJ.
.gh22kk34kk5H..
.gh22kw34kw55..
.gg.223445566..
hg...122345566.
Hhg..12kRR45...
.Hhg..122345...
..JHh..1234....
...JH...12.....
....J..........
""", {**keys("tan"), "g": HEX["iron"][2], "h": HEX["iron"][3], "H": HEX["iron"][5], "J": HEX["iron"][6], "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][2]}, "head")


class Navvy(Who):
    """One of hers. The mud goes up to the thigh."""
    seed, sleeve, skin, cloth, boot, size = 409, "bone", "tan", "stone", "leather", 1.06
    deg = {REST: 0, WORK_A: 14, WORK_B: 6, SEAT: 0}

    def lower(self, f):
        trousers(f, "stone", "leather", .4)
        for x, y in ((22, 52), (24, 47), (38, 53), (36, 48), (27, 44)):
            f.shade(x, y, 2.6, 2., -.3, .2, "leg" if x < 30 else "farleg")

    def upper(self, g):
        tunic(g, "bone", 1.08, -.06)
        for x, d in ((26, 0), (36, .1)):      # braces
            g.limb("brace%d" % x, [(x, 19, 1), (x + .6, 28, 1), (x + .4, 37, 1)], "red", (), bias=d, line=2)
        belt(g, [(24.2, 36.4, 1.3), (31, 38, 1.4), (37.8, 36.4, 1.3)], "fur")
        neck(g, "tan", w=1.1)

    def hold(self, f, pose):
        return sitting(f, pose) if pose == SEAT else digging(f, pose)

    def head(self, f, dx, dy):
        f.art(25 + dx, 2 + dy, """
...cccdde....
..bccccdde...
.bbcccccdde..
.bbbccccddde.
.hbbbccccddd.
.hh2344445h..
.hH2kk34kk5..
.hH2kw34kw5..
.h.2234455566
...hhhhHHH66.
...hh2RR3hH..
....hhhhHH...
.....hhhH....
""", {**keys("tan"), "b": HEX["teal"][2], "c": HEX["teal"][3], "d": HEX["teal"][4], "e": HEX["teal"][5], "h": HEX["auburn"][2], "H": HEX["auburn"][4],
             "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][3]}, "head")


class Carter(Who):
    """Up from the south road, in a coat that has met every weather on it."""
    seed, sleeve, skin, cloth, boot, size = 419, "fur", "skin", "leather", "black", 1.04
    deg = {REST: 0, WORK_A: 3, WORK_B: 7, SEAT: 0}

    def lower(self, f):
        trousers(f, "leather", "black", .2)
        hem(f, "fur", 52, 1.2, -.03)

    def upper(self, g):
        tunic(g, "red", 1.02, -.08)
        g.limb("coat", [(24.4, 20, 3.2), (23.6, 28, 3.3), (24.4, 37, 3.3)], "fur", (), bias=-.02)
        g.limb("coatf", [(37.8, 20, 2.7), (38.6, 28, 2.8), (37.8, 37, 2.8)], "fur", (), bias=.1)
        g.limb("cape", [(24, 20.6, 3), (30.4, 23, 2.2), (37.4, 20.6, 2.8)], "fur", (), bias=.08)
        neck(g, "skin", w=1.1)

    def hold(self, f, pose):
        if pose == SEAT:
            return sitting(f, pose)

        def whip(a, b, lash):
            f.limb("stock", [(*a, .9), (*b, .7)], "leather", (), bias=.16)
            f.limb("lash", [(x, y, .5) for x, y in (b, *lash)], "bone", (), bias=.1, line=1)
        if pose == WORK_A:
            return (22, 38), (45, 22), lambda: whip((43, 27), (52, 6), [(57, 3), (61, 8), (58, 14)])
        if pose == WORK_B:
            return (22, 38), (46, 27), lambda: whip((42, 30), (58, 20), [(62, 22), (62, 30), (58, 36)])
        return (22, 38), (45, 33), lambda: whip((44, 46), (47, 12), [(50, 10), (52, 16), (50, 24), (52, 30)])

    def head(self, f, dx, dy):
        f.art(22 + dx, 0 + dy, """
......bbbccd......
.....bbbccccd.....
.....bbbcccdd.....
.....rrrrrrrr.....
.bbbbbccccccddddd.
bbbbbbbbccccccdddd
...hh23344555h....
...hH2kk34kk5.....
...hH2kw34kw5.....
...h.2233RR566....
.....2233RS566....
.....hhHHHHHh.....
......1kkkk4......
......12334.......
.......112........
""", {**keys("skin"), "b": HEX["leather"][1], "c": HEX["leather"][3], "d": HEX["leather"][4], "r": HEX["gold"][3], "h": HEX["fur"][2], "H": HEX["fur"][4],
             "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][5], "S": HEX["red"][6]}, "head")


class Washer(Who):
    """Red to the elbow, and nobody's mother."""
    seed, sleeve, skin, cloth, skirt, size = 431, "bone", "skin", "violet", "violet", .92
    deg = {REST: 0, WORK_A: 0, WORK_B: 30, SEAT: 0}

    def lower(self, f): dress(f, "violet", "bone", stain=((32, 46), (29, 51), (36, 49)))

    def upper(self, g):
        bust(g, "bone", "leather", 1.06, -.04)
        neck(g, "skin")

    def hold(self, f, pose):
        if pose == SEAT:
            return sitting(f, pose)
        if pose == WORK_B:                    # down to the tub, wringing
            def wet():
                f.limb("wet", [(42, 50, 2), (47, 52, 2.4), (52, 49, 2)], "teal", (), bias=.14)
            return (42, 49), (52, 48), wet
        if pose == WORK_A:                    # up to the line
            def sheet():
                f.cloth("sheet", [(38, 13), (38, 24), (37, 33)], [(54, 12), (55, 24), (54, 34)], "bone", 3.4, .1, deep=.3, bias=.14)
            return (38, 13), (53, 12), sheet

        def basket():
            f.lump("basket", 33, 43, 9, 4.6, "leather", bias=.04)
            for k in range(-7, 8, 3):
                f.stroke([(33 + k, 40), (33 + k * .8, 47)], -.24, .4, "basket")
            f.lump("wash", 31, 39, 6.4, 3, "bone", bias=.16)
            f.lump("wash2", 38, 39.4, 4, 2.6, "red", bias=.1)
        return (24, 42), (43, 41), basket

    def head(self, f, dx, dy):
        f.art(25 + dx, 3 + dy, """
....rrssS....
..rrrssssSS..
.rrrsssssSSS.
.rrrssssSSSS.
.rrhhHHHhhSS.
.rhH23445HhS.
.rhH2k34k5h..
.rh22w34w56..
rr..2234RR6..
.r..122345...
.....12RR....
.....1234....
......12.....
""", {**keys("skin"), "r": HEX["red"][2], "s": HEX["red"][4], "S": HEX["red"][5], "h": HEX["auburn"][1], "H": HEX["auburn"][3], "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][5]}, "head")


class Cook(Who):
    """Tastes everything, and is thin all the same."""
    seed, sleeve, skin, cloth, boot, size = 439, "teal", "tan", "leather", "leather", .9
    deg = {REST: 2, WORK_A: 8, WORK_B: 12, SEAT: 0}

    def lower(self, f):
        trousers(f, "leather", "fur", -.3)
        f.cloth("apron", [(26, 36), (24.4, 44), (23.6, 52)], [(36.6, 36), (39, 44), (39, 51)], "bone", 3, .2, deep=.24, ragged=.04)
        for x, y in ((28, 44), (34, 47), (31, 50), (36, 42)):
            f.shade(x, y, 1.8, 1.4, -.3, .3, "apron")

    def upper(self, g):
        tunic(g, "teal", .94, -.02)
        g.cloth("bib", [(27, 24), (26, 30), (25.6, 38)], [(36, 24), (36.6, 30), (37, 38)], "bone", 2.2, .2, deep=.2)
        belt(g, [(24.8, 36, 1.1), (31, 37.6, 1.2), (37.2, 36, 1.1)], "fur")
        neck(g, "tan")

    def hold(self, f, pose):
        if pose == SEAT:
            return sitting(f, pose)

        def ladle(a, b):
            f.limb("ladle", [(*a, .8), (*b, .8)], "leather", (), bias=.16)
            f.lump("bowl", b[0], b[1] + 1, 2.6, 2, "iron", bias=.14)
        if pose == WORK_A:
            return (24, 38), (47, 29), lambda: ladle((45, 24), (53, 44))
        if pose == WORK_B:
            return (24, 38), (50, 31), lambda: ladle((50, 26), (56, 45))
        return (22, 38), (45, 32), lambda: ladle((44, 38), (48, 18))

    def head(self, f, dx, dy):
        f.art(25 + dx, 2 + dy, """
....ccddee...
..bccdddeee..
.bbbccccddde.
.b12334455d..
.1122334455..
.h12kk34kk5..
.h12kw34kw5..
.h.122344566.
....1223455..
...hh1RR4h...
....hhhhH....
.....hhH.....
""", {**keys("tan"), "b": HEX["bone"][3], "c": HEX["bone"][4], "d": HEX["bone"][6], "e": HEX["bone"][7], "h": HEX["black"][3], "H": HEX["black"][5],
             "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][3]}, "head")


PEOPLE = {"aldith": Aldith, "navvy": Navvy, "carter": Carter, "washer": Washer, "cook": Cook}


def one(name):
    strip(PEOPLE[name]().frames()).save(OUT / f"folk_{name}.png")


if __name__ == "__main__":
    with ProcessPoolExecutor() as pool:
        list(pool.map(one, sys.argv[1:] or PEOPLE))
