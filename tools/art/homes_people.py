"""Who lives in the six households (rust homes.rs), modelled as the people of
the village are.

    python3 tools/art/homes_people.py [name...]

`homes/<name>.png` has four frames of 64: at rest twice, a breath apart, and
two at their work. `portraits/home_<name>.png` is the face, 96 pixels a side.
The faces need the modeller at another size, so they are drawn in a process
of their own.
"""
import math
import subprocess
import sys
from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "godot/art"
NAMES = ("farm", "trapper", "fisher", "shieling", "bees", "peat")


def figures(only):
    from heroes import HEX, belt, keys, neck
    from villagers import (REST, SEAT, WORK_A, WORK_B, Who, bust, dress, hem, strip, tool, trousers, tunic)
    EYE = {"k": "1a0c10", "w": "ece0c4"}

    class Farm(Who):
        """Broad, floury, and counting."""
        seed, sleeve, skin, bare, cloth, skirt, size = 501, "bone", "skin", True, "umber", "umber", .92
        deg = {REST: 0, WORK_A: 5, WORK_B: 12, SEAT: 0}

        def lower(self, f): dress(f, "umber", "ivory", stain=((30, 47), (35, 43)))

        def upper(self, g):
            bust(g, "teal", None, 1.16)
            g.limb("kerchief", [(24.6, 21.4, 2.6), (30.8, 25, 1.8), (37.4, 21.2, 2.4)], "ivory", (), bias=.0)
            belt(g, [(23.6, 36.4, 1.3), (31, 38, 1.4), (38.6, 36.4, 1.3)], "ivory", studs=())
            neck(g, "skin")

        def hold(self, f, pose):
            y = {REST: 34, WORK_A: 34, WORK_B: 38}.get(pose, 34)

            def bowl():
                f.lump("bowl", 40, y + 2, 7.4, 4.2, "leather", bias=.04)
                f.lump("dough", 40, y - 1, 6, 2.6 if pose != WORK_B else 1.8, "ivory", bias=.1)
            return ((33, y - 1) if pose == WORK_B else (31, y + 2)), (46.4, y), bowl

        def head(self, f, dx, dy):
            f.art(24 + dx, 2 + dy, """
.....gGGHH....
...ggGGHHHHI..
..gGGHHHHHHHI.
.gGGHHHHHHHHI.
.ggGGGHHHHHII.
.aab23444556b.
.aa2234445566.
.a22kk34kk556.
..12kw34kw55..
..1R2234455R..
..12234455665.
...1123RR555..
...112345555..
....1112344...
......1223....
""", {**keys("skin"), **EYE, "a": HEX["leather"][3], "b": HEX["leather"][4], "R": HEX["red"][5], **dict(zip("gGHI", (HEX["ivory"][3], HEX["ivory"][5], HEX["ivory"][6], HEX["ivory"][7])))}, "head")

    class Trapper(Who):
        """Long and stooped, in a coat of many animals."""
        seed, sleeve, skin, cloth, boot, size = 503, "fur", "tan", "leather", "fur", 1.0
        deg = {REST: 5, WORK_A: 16, WORK_B: 22, SEAT: 0}

        def lower(self, f):
            trousers(f, "leather", "fur", .2)
            hem(f, "fur", 50, 1.1)
            for k, (x, y) in enumerate(((23, 46), (27, 50), (31, 47), (35, 51), (39, 46))):
                f.lock("shag%d" % k, [(x, y - 4, 2), (x - .4, y, 1.8), (x + .6, y + 4, .4)], ("auburn", "fur", "stone", "fur", "auburn")[k], bias=.02 * k)

        def upper(self, g):
            tunic(g, "fur", 1.08, -.04)
            for k, (x, y, c) in enumerate(((26, 25, "auburn"), (34, 24, "stone"), (28, 31, "stone"), (36, 31, "auburn"), (31, 28, "fur"))):
                g.lump("patch%d" % k, x, y, 4, 3.4, c, .2 * (-1) ** k, bias=.0)
            belt(g, [(23.6, 36, 1.4), (31, 37.8, 1.5), (38.4, 36, 1.4)], "leather", studs=((31, 37),))
            for k in range(6):
                x = 24 + k * 2.8
                g.lock("ruff%d" % k, [(x, 19, 2.4), (x + .4, 23 + (k % 2), .6)], "auburn", bias=-.06 + .05 * k)

        def hold(self, f, pose):
            if pose == REST:
                return (22, 40), (47, 33), lambda: tool(f, "crook", (47, 58), (47, 16))

            def scrape():
                x = 40 if pose == WORK_A else 46
                f.limb("blade", [(x - 3, 37, 1), (x + 5, 38, 1)], "steel", (), bias=.16)
            return ((36, 38) if pose == WORK_A else (42, 41)), ((44, 35) if pose == WORK_A else (50, 38)), scrape

        def head(self, f, dx, dy):
            f.art(24 + dx, 2 + dy, """
....aAbBcC....
..aaAAbBBccC..
.aaAAbbBBBccC.
.aAAbbBBBBccC.
aAAAbbBBBBBccC
aaAA234455cC..
.aA22kk4kk5C..
.aA12kw4kw5...
.dD122344556..
.dDD1223455D..
.dDEDDEEEDEE..
..dDEDkkkEE...
..dDDEEDEEE...
...dDEEDEE....
....dDEEE.....
.....dDE......
""", {**keys("tan"), **EYE, **dict(zip("aAbBcC", (HEX["auburn"][2], HEX["auburn"][3], HEX["fur"][3], HEX["fur"][5], HEX["auburn"][4], HEX["auburn"][5]))), "d": HEX["iron"][2], "D": HEX["iron"][4], "E": HEX["iron"][5]}, "head")

    class Fisher(Who):
        """Small and brown, in a man's hat."""
        seed, sleeve, skin, cloth, skirt, size = 505, "moss", "tan", "blue", "blue", .8
        deg = {REST: 5, WORK_A: 9, WORK_B: 13, SEAT: 0}

        def lower(self, f): dress(f, "blue", "leather", stain=((33, 48), (27, 45)), long=55)

        def upper(self, g):
            bust(g, "moss", None, .98, -.04)
            g.limb("scarf", [(24.6, 20.8, 2.6), (31, 23.4, 2.2), (37, 20.6, 2.4)], "red", (), bias=.0)
            for y in (26, 30, 34):
                g.dot(31, y, HEX["gold"][6]); g.dot(32, y, HEX["gold"][4])
            neck(g, "tan")

        def hold(self, f, pose):
            s = {REST: 0, WORK_A: 2, WORK_B: -2}.get(pose, 0)

            def net():
                for k in range(5):
                    f.limb("n%d" % k, [(33 + k * 3, 37, .6), (31 + k * 3.4, 51 - abs(k - 2), .5)], "ivory", (), bias=-.04 + .04 * k, line=2)
                for y in (41, 45, 49):
                    f.limb("m%d" % y, [(32, y, .5), (39, y + 1.4, .5), (46, y, .5)], "ivory", (), bias=.04, line=2)
            return (32, 37 + s), (46, 36 - s), net

        def head(self, f, dx, dy):
            f.art(22 + dx, 2 + dy, """
......aAAb.......
....aaAAAAbb.....
....aAAAAAbb.....
....rrrrrrrr.....
.aaAAAAAAAAAbbb..
aaaaAAAAAAAAAbbbb
....H23445566....
...hH2kk34kk5....
...hH2kw34kw5....
...hH12334455....
....h112344566...
.....11kkkk55....
.....1123455.....
......11234......
""", {**keys("tan"), **EYE, "a": HEX["black"][2], "A": HEX["black"][4], "b": HEX["black"][5], "r": HEX["moss"][4], "h": HEX["corpse"][4], "H": HEX["corpse"][6]}, "head")

    class Shieling(Who):
        """Sixteen, burrs in her hair, a sling round her wrist."""
        seed, sleeve, skin, cloth, boot, size, bare = 507, "bone", "tan", "moss", "leather", .74, False
        skirt = "red"
        deg = {REST: 0, WORK_A: 3, WORK_B: 8, SEAT: 0}

        def lower(self, f):
            dress(f, "red", "leather", long=53, stain=((34, 47),))

        def upper(self, g):
            bust(g, "bone", "moss", .84, .0)
            belt(g, [(25, 36.2, 1.2), (31, 37.6, 1.3), (37.2, 36.2, 1.2)], studs=((28, 37),))
            g.lump("pouch", 26.6, 40, 2.6, 2.8, "leather", bias=.08)
            neck(g, "tan")

        def hold(self, f, pose):
            if pose == REST:
                return (22, 38), (45, 31), lambda: tool(f, "crook", (45, 58), (45, 13))
            up = pose == WORK_A
            a = (48, 15) if up else (52, 30)

            def sling():
                b = (57, 6) if up else (60, 44)
                f.limb("cord", [(*a, .7), ((a[0] + b[0]) / 2 + 2, (a[1] + b[1]) / 2, .6), (*b, .6)], "leather", (), bias=.12, line=2)
                f.lump("stone", *b, 2, 1.8, "stone", bias=.1)
            return (22, 36), a, sling

        def head(self, f, dx, dy):
            f.art(23 + dx, 2 + dy, """
......hHHJJ.....
....hhHJJJJJj...
...hHHJJJJJJjj..
..hHHJJHJJHJJjj.
..hHJJ234455JJj.
.hHJJ2344556.Jj.
.hHJ.2kk4kk5.J..
hhHJ.2kw4kw5....
hHJJ.22344556...
hHbJ.12234455...
hHJJ..1235R5....
.hHJ..123445....
.hHJJ...124.....
hhHbJ...........
.hHJJ...........
..hJ............
""", {**keys("tan"), **EYE, "h": HEX["blond"][2], "H": HEX["blond"][3], "J": HEX["blond"][4], "j": HEX["blond"][5], "b": HEX["moss"][2], "R": HEX["red"][4]}, "head")

    class Bees(Who):
        """Thin, inky, and listening."""
        seed, sleeve, skin, cloth, skirt, size = 509, "stone", "pale", "stone", "stone", .96
        deg = {REST: 2, WORK_A: 8, WORK_B: 12, SEAT: 0}

        def lower(self, f): dress(f, "stone", None, "black", long=57, bias=.02)

        def upper(self, g):
            tunic(g, "stone", .94, .02)
            g.limb("hood", [(24.4, 20.6, 3), (31, 23.6, 2.4), (37.2, 20.4, 2.8)], "stone", (), bias=.12)
            g.limb("cord", [(24.6, 36, 1.1), (31, 37.6, 1.2), (37.6, 36, 1.1)], "ivory", (), bias=.0)
            g.limb("end", [(33, 37.6, .9), (33.6, 44, .8)], "ivory", (), bias=.06)
            neck(g, "pale")

        def hold(self, f, pose):
            if pose == REST:
                return (28, 34), (36, 34), lambda: f.lump("comb", 33, 31.6, 4, 2.6, "gold", bias=.1)

            def smoker():
                x, y = (45, 33) if pose == WORK_A else (47, 37)
                f.lump("pot", x + 2, y - 2, 3.6, 4.2, "umber", bias=.04)
                f.dot(x + 2, y - 6, HEX["red"][5])
                for k in range(4):
                    px, py = round(x + 3 + k * 1.4 + (pose == WORK_B)), round(y - 9 - k * 5)
                    for i, j in ((0, 0), (1, 0), (0, 1), (-1, 1), (2, 1), (1, -1))[:3 + k]:
                        f.dot(px + i, py + j, HEX["corpse"][5 + (i + j) % 2], "puff")
            return (32, 38), ((45, 33) if pose == WORK_A else (47, 37)), smoker

        def head(self, f, dx, dy):
            f.art(25 + dx, 3 + dy, """
....3445566..
..334455666..
.33444556667.
.23445566667.
hH2344556667.
hH22kk45kk56.
hhH2kw45kw5..
.hH223445566.
..12233455566
...1223345...
...112kkk55..
....112345...
.....11234...
""", {**keys("pale"), **EYE, "h": HEX["iron"][3], "H": HEX["iron"][5]}, "head")

    class Peat(Who):
        """Square, black to the elbow, one hand shut."""
        seed, sleeve, skin, cloth, boot, size, bare = 511, "umber", "tan", "black", "black", 1.16, True
        deg = {REST: 2, WORK_A: 12, WORK_B: 28, SEAT: 0}

        def lower(self, f):
            trousers(f, "fur", "black", 1.4)
            hem(f, "umber", 45, 1.12)

        def upper(self, g):
            tunic(g, "umber", 1.18, .0)
            belt(g, [(22.6, 36, 1.5), (31, 38, 1.6), (39.4, 36, 1.5)], "black", studs=((31, 37),))
            for x in (27, 35):
                g.limb("brace%d" % x, [(x, 36, 1), (x + (31 - x) * .2, 20, 1)], "leather", (), bias=.1)
            neck(g, "tan", w=1.2)

        def hold(self, f, pose):
            if pose == REST:
                return (21, 40), (46, 31), lambda: tool(f, "spade", (46, 22), (46, 52))
            a, b = ((33, 22), (48, 52)) if pose == WORK_A else ((25, 35), (51, 47))
            on = lambda t: (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
            return on(.08), on(.55), lambda: tool(f, "spade", a, b)

        def over(self, f, deg):                 # peat up to the elbows
            pass

        def head(self, f, dx, dy):
            f.art(24 + dx, 3 + dy, """
...hhHHHJJ....
..hhHHJJJJJ...
.hhHHJJJJJJJ..
.hHHHHHJJHJJ..
.hH2334455HJ..
.hH2233445566.
.h22kk34kk556.
.2 2kw34kw556.
.1122334455665
.1hh1233455hH.
.hhHHHhHHHHHH.
.hhHHHkkkHHJ..
..hhHHHHHHJ...
...hhHHHHJ....
.....hhHH.....
""".replace("2 2", "222"), {**keys("tan"), **EYE, "h": HEX["fur"][1], "H": HEX["fur"][2], "J": HEX["fur"][4]}, "head")

    (OUT / "homes").mkdir(exist_ok=True)
    for name, who in zip(NAMES, (Farm, Trapper, Fisher, Shieling, Bees, Peat)):
        if not only or name in only:
            p = who()
            rest = p.draw(REST)
            strip([rest.done(0), rest.done(3), p.draw(WORK_A).done(), p.draw(WORK_B).done()]).save(OUT / f"homes/{name}.png")


def faces(only):
    import numpy as np
    from village_portraits import (HEX, beard, bust, collar, eyes, folds, furrows, mouth, nose, skull, tint)
    from sculpt import Fig

    def farm():
        f = Fig(521)
        bust(f, "teal", 1.08, bias=-.04, thick=1.14)
        f.lump("bosom", 36, 97, 14, 10, "teal", bias=-.04); f.lump("bosom", 60, 97, 14, 10, "teal", joins=("bosom",), bias=.04)
        f.limb("kerchief", [(22, 84, 5), (36, 78, 6), (48, 91, 4)], "ivory", (), bias=-.08); f.limb("kerchief2", [(76, 84, 5), (61, 78, 6), (49, 91, 4)], "ivory", (), bias=.02)
        f.lump("knot", 48, 91, 4, 3.6, "ivory", bias=.04)
        skull(f, "skin", 1.12, .96, 1.18, y=43)
        for s in (-1, 1):
            f.lock("hair", [(48 + s * 10, 25, 4), (48 + s * 20, 31, 3.4), (48 + s * 23, 42, .8)], "leather", bias=-.04 if s < 0 else .1)
        f.lump("cap", 48, 21, 25, 14.4, "ivory", bias=-.10, gain=.85)
        for k in range(9):
            t = k / 8 * 2 - 1
            f.lump("frill%d" % k, 48 + t * 24, 31 - 5 * (1 - t * t), 3.8, 3, "ivory", bias=-.06 + .06 * t)
        for k in range(5):
            f.stroke([(36 + k * 6, 10 + abs(k - 2) * 1.6), (33 + k * 7.6, 24)], -.14, .6, "cap")
        f.lock("stray", [(35, 28, 1.6), (30, 36, 1.4), (33, 44, .4)], "leather", bias=.08)
        eyes(f, 44, iris="brown", brow="leather", old=True, heavy=1.1, look=-1)
        nose(f, 54, long=9, wide=1.16)
        folds(f, 58, deep=.14)
        mouth(f, 62, wide=7, lips="skin", smile=.4, open_=True)
        tint(f, 33, 55, 5.6, 4, "red", .1); tint(f, 64, 55, 5.6, 4, "red", .2)
        f.lump("chin2", 48, 72, 13, 4.6, "skin", bias=-.06, joins=("head", "neck"))
        for x, y in ((60, 48), (61, 49), (63, 48), (62, 50), (61, 47), (30, 60), (31, 61), (55, 38)):   # flour
            f.dot(x, y, "fbf2e2", "flour")
        return f

    def trapper():
        f = Fig(523)
        bust(f, "fur", 1.0, bias=-.06)
        for k in range(13):                     # a collar of more than one fox
            t = k / 12 * 2 - 1
            ramp = ("auburn", "stone", "fur")[k % 3]
            f.lock("ruff%d" % k, [(48 + t * 24, 74 + 6 * (1 - abs(t)), 5), (48 + t * 32, 84 + 5 * (1 - abs(t)), 4), (48 + t * 36, 95, .8)], ramp, bias=-.08 + .08 * t)
        skull(f, "tan", .9, 1.1, .88, y=43)
        f.shade(36, 55, 5, 9, -.26, .2, "head"); f.shade(60, 56, 4.6, 8, -.16, -.2, "head")
        for s in (-1, 1):
            for k in range(3):
                f.lock("hair", [(48 + s * 16, 32 + k * 3, 3), (48 + s * 20, 44 + k * 4, 2.8), (48 + s * (20 - k), 60 + k * 4, .6)], "iron", bias=.04 if s > 0 else -.08)
        f.lump("hat", 48, 20, 24, 14, "fur", bias=-.06, gain=.85)
        for k in range(15):
            t = k / 14 * 2 - 1
            f.lock("brim%d" % k, [(48 + t * 22, 24 - 4 * (1 - t * t), 3.4), (48 + t * 25, 30 - 3 * (1 - t * t), 2.6), (48 + t * 26.4 + math.sin(k) * 1.4, 36 - 3 * (1 - t * t), .6)], "auburn", bias=-.06 + .1 * t + .04 * math.sin(k * 2))
        f.limb("tail", [(70, 26, 4), (77, 40, 4.6), (76, 56, 3.4), (72, 64, .8)], "stone", (), bias=.0)
        f.limb("tailtip", [(74.6, 58, 3), (72, 65, .8)], "corpse", (), bias=.1)
        furrows(f, 33, n=1)
        eyes(f, 45, iris="grey", lid="tan", brow="iron", old=True, narrow=True, heavy=1.4, look=1, wide=6)
        nose(f, 57, long=13, wide=1.02, crook=1.2)
        folds(f, 59, deep=.26)
        beard(f, "iron", 19, 14, 62, bias=.0, mouth_y=64)
        for x, y in ((44, 80), (45, 81), (51, 84)):
            f.dot(x, y, HEX["gold"][5], "crumb")
        return f

    def fisher():
        f = Fig(525)
        bust(f, "moss", .84, y=82, bias=-.02, neck="tan", thick=.84)
        f.limb("scarf", [(30, 79, 5), (47, 87, 5.6), (65, 79, 5)], "red", (), bias=-.02)
        f.lock("scarfend", [(56, 86, 4), (61, 95, 1.6)], "red", bias=.08)
        for x, y in ((38, 93),):                # a soldier's button, on the other side
            f.lump("button", x, y, 2.6, 2.6, "gold", bias=.1)
        skull(f, "tan", .92, .94, .88, y=46)
        f.shade(35, 58, 5, 7, -.22, .2, "head"); f.shade(61, 58, 4.6, 6, -.14, -.2, "head")
        for s in (-1, 1):
            for k in range(4):
                f.lock("hair", [(48 + s * 15, 34 + k * 3, 2.6), (48 + s * 20, 44 + k * 4, 2.4), (48 + s * (22 - k) + math.sin(k) * 2, 58 + k * 4, .5)], "corpse", bias=.12 if s > 0 else .0)
        f.lump("crown", 48, 18, 18, 15, "black", bias=.0)
        f.limb("band", [(30, 25.6, 2.4), (48, 28.6, 2.8), (66, 25.6, 2.4)], "moss", (), bias=.0)
        f.limb("brim", [(13, 32, 2), (30, 32, 3.8), (48, 33, 4.2), (66, 31, 3.8), (84, 27, 2)], "black", (), bias=.08, gain=.85)
        f.limb("float", [(66, 25, 1), (72, 16, 1)], "leather", (), bias=.1); f.lump("cork", 73, 14, 3, 3.6, "red", .3, bias=.06)
        f.stroke([(42, 6), (47, 17)], -.3, .9, "crown")
        f.shade(48, 39, 21, 5, -.26, 0, "head")
        eyes(f, 48, iris="green", lid="tan", brow="corpse", old=True, heavy=.9, wide=8, look=1)
        nose(f, 58, long=9, wide=1.02, crook=.6)
        folds(f, 61, deep=.28); furrows(f, 40, n=1)
        mouth(f, 65, wide=8, lips="tan", smile=1.8)
        for i in (45, 46, 51):                  # the teeth that are left
            f.dot(i, 65, "f0e2c4", "lip")
        for k in range(4):
            f.stroke([(33 + k * 2, 66 + k), (36 + k * 2, 70 + k)], -.18, .4, "head")
        return f

    def shieling():
        f = Fig(527)
        bust(f, "bone", .86, y=81, bias=-.02, neck="tan", thick=.86)
        f.cloth("bodice", [(33, 90), (32, 93), (32, 96)], [(63, 90), (64, 93), (64, 96)], "moss", 2.4, .2, bias=.0)
        collar(f, "bone", 9, .02)
        for k in range(8):
            f.lock("back", [(31 + k * .8, 24 + k * 3, 5.4), (23 - k * .3 + math.sin(k * 2) * 2, 42 + k * 4, 5), (24 + k * 1.2 + math.sin(k * 3) * 3, 66 + k * 3, 1)], "blond", bias=-.24)
            f.lock("back2", [(65 - k * .8, 24 + k * 3, 5.4), (73 + k * .3 + math.sin(k * 2) * 2, 40 + k * 4, 4.6), (71 - k * 1.2 + math.sin(k * 3) * 3, 62 + k * 3, 1)], "blond", bias=-.12)
        skull(f, "tan", .94, .97, .9, y=44)
        f.lump("cap", 48, 25, 21.4, 14, "blond", bias=-.2, gain=.8)
        for k in range(11):
            t = k / 10 * 2 - 1
            f.lock("lock", [(46 + t * 4, 11, 3), (48 + t * 17, 18 + abs(t) * 3, 3.6), (48 + t * 24 + math.sin(k * 2.3) * 2.4, 35 + abs(t) * 7, .8)], "blond", bias=-.12 + .09 * t + .05 * math.sin(k * 1.9))
        f.lock("stray", [(44, 14, 2.4), (39, 26, 2.4), (43, 40, .5)], "blond", bias=.06)
        for x, y in ((28, 38), (69, 30), (33, 62), (62, 17)):   # burrs
            f.lump("burr%d" % x, x, y, 2.6, 2.4, "moss", bias=-.04)
            for d in ((-3, 0), (3, 0), (0, -3), (0, 3)):
                f.dot(x + d[0], y + d[1], HEX["moss"][2], "burr")
        eyes(f, 46, iris="green", lid="tan", brow="blond", heavy=1.1, wide=8, look=-1, tilt=.4)
        nose(f, 56, long=8, wide=.92)
        mouth(f, 62, wide=6, lips="tan", smile=.0)
        tint(f, 35, 55, 4.8, 3, "red", .1); tint(f, 61, 55, 4.8, 3, "red", .18)
        for x, y in ((37, 53), (40, 55), (43, 53), (54, 53), (58, 55), (61, 53), (50, 51), (46, 52)):
            f.dot(x, y, HEX["tan"][4 if x > 48 else 3], "freckle")
        f.shade(59, 40, 5, 1.4, -.3, .4, "head")   # a graze
        return f

    def bees():
        f = Fig(529)
        bust(f, "stone", .84, bias=.02, neck="pale", thick=.8)
        f.limb("hood", [(20, 88, 8), (32, 78, 7), (47, 91, 5)], "stone", (), bias=.02); f.limb("hood2", [(77, 88, 8), (64, 78, 7), (49, 91, 5)], "stone", (), bias=.12)
        skull(f, "pale", .88, 1.08, .8, y=42)
        f.shade(37, 54, 5, 9, -.24, .2, "head"); f.shade(59, 55, 4.6, 8, -.14, -.2, "head")
        for s in (-1, 1):                       # a ring of grey is all he kept
            for k in range(5):
                f.lock("hair", [(48 + s * 17, 30 + k * 3, 3), (48 + s * 20.4, 36 + k * 3.4, 2.6), (48 + s * (20.6 - k * .4), 44 + k * 3, .6)], "iron", bias=.14 if s > 0 else .0)
        f.shade(56, 22, 9, 5, .16, .3, "head")
        furrows(f, 28, n=3, deep=.14)
        eyes(f, 44, iris="iris", lid="pale", brow="pale", old=True, heavy=.01, wide=8, apart=8, look=1)
        nose(f, 57, long=13, wide=.9, crook=.3)
        folds(f, 59, deep=.18)
        mouth(f, 64, wide=6, lips="pale", smile=.9)
        for x, y in ((62, 34), (30, 66)):       # two who have not finished
            f.lump("bee%d" % x, x, y, 3, 2, "gold", .2, bias=.0)
            f.dot(x - 1, y - 1, "1a0c10", "stripe"); f.dot(x - 1, y, "1a0c10", "stripe"); f.dot(x + 1, y - 1, "1a0c10", "stripe"); f.dot(x + 1, y, "1a0c10", "stripe")
            f.dot(x, y - 3, "e8f0f0", "wing"); f.dot(x + 1, y - 3, "e8f0f0", "wing"); f.dot(x + 2, y - 4, "cfdcdc", "wing")
        f.stroke([(55, 60), (58, 58)], -.4, .7, "head")      # ink
        return f

    def peat():
        f = Fig(531)
        bust(f, "umber", 1.16, bias=.0, neck="tan", thick=1.36)
        for x in (28, 68):
            f.limb("brace%d" % x, [(x, 79, 3), (x + (48 - x) * .1, 96, 3)], "leather", (), bias=.06)
        skull(f, "tan", 1.08, .96, 1.22, y=43)
        f.lump("cap", 48, 23, 23, 12, "fur", bias=-.3, gain=.8)
        for k in range(12):
            t = k / 11 * 2 - 1
            f.lock("lock", [(48 + t * 8, 13, 3.4), (48 + t * 20, 18 + abs(t) * 2, 3.6), (48 + t * 24, 29 + abs(t) * 6, 1)], "fur", bias=-.26 + .06 * t)
        furrows(f, 31, n=2, deep=.22)
        eyes(f, 44, iris="dark", lid="tan", brow="fur", old=True, narrow=True, heavy=1.8, look=0, wide=7)
        nose(f, 55, long=9, wide=1.34, crook=-.5)
        beard(f, "fur", 9, 19, 61, bias=-.2, mouth_y=63, n=17)
        rng = np.random.default_rng(7)
        for _ in range(26):                     # the day's work
            x, y = 48 + rng.normal(0, 13), 42 + rng.normal(0, 9)
            f.shade(x, y, 1.1, .9, -.34, 0, "head")
        f.shade(63, 53, 4, 2, -.4, -.4, "head"); f.shade(35, 38, 5, 1.8, -.34, .3, "head")
        return f

    for name, draw in zip(NAMES, (farm, trapper, fisher, shieling, bees, peat)):
        if not only or name in only:
            draw().done(small=3).save(OUT / f"portraits/home_{name}.png")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--faces"]:
        faces(sys.argv[2:])
    else:
        subprocess.run([sys.executable, __file__, "--faces", *sys.argv[1:]], check=True)
        figures(sys.argv[1:])
