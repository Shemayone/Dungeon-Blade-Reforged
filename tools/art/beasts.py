"""What walks below, in the manner of `heroes.py`: bone, dead flesh and
black cloth in torchlight, with one cold or burning spot each."""
from heroes import Fig, GOLD, HEX, belt, closed, keys, sleeve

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
    # reaching
    bones(f, "far", ((39.4, 21.4), (46, 27), (51, 22)), .12)
    f.art(48, 12, """
..5....6.
.45..6.6.
.4..56.56
.45.5..6.
3.4556667
34.45566.
.344556..
...456...
""", keys("bone"), "claw")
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


ALL = dict(bone_walker=bone_walker, ghoul=ghoul, wight=wight, shambler=shambler, crypt_spider=crypt_spider, tomb_cultist=tomb_cultist)
