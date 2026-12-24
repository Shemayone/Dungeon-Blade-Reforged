"""The people of the camp in the manner of `heroes.py`: grown heavy, scarred
and particular, each lit by the fire they work at."""
import math

import heroes
from heroes import (Fig, GOLD, HAIR, HEX, arm, belt, bracer, chest, closed, fist_at, fore, hang, held, keys, lantern, leg, neck,
                    shoe, sleeve)


def smith():
    """Arms like hams, a singed apron, and iron still hot in the tongs."""
    f = Fig(31)
    f.lock("mane", [(29, 9, 2.2), (25.6, 13, 2.2), (24.4, 19, 1.7), (22.6, 24, .4)], "auburn", bias=.02)
    leg(f, "farleg", (35.8, 40), (40.6, 48), (41.4, 56), "leather", 1., -.04)
    leg(f, "leg", (26.4, 40), (21.4, 48), (18.4, 56), "leather", 1.1, -.08)
    for p, x, y in (("farboot", 41.8, 57.6), ("boot", 18.4, 57.6)):
        shoe(f, p, x, y, "leather", -.06, 6.6)
        f.limb(p, [(x + .4, y - 7, 3.5), (x, y - 2, 2.8)], "leather", (p,), bias=-.08)
        for k in (6, 3.4):
            f.stroke([(x - 3, y - k), (x + 3.8, y - k + .6)], -.34, .45, p)
    chest(f, "skin", w=1.2)
    f.cloth("apron", [(26.6, 23.4), (24, 36), (22.6, 53)], [(36.8, 23.4), (40, 36), (39.6, 52)], "leather", 3.1, .2, deep=.22, bias=-.02, ragged=.05, slope=.34)
    f.stroke([(26.8, 24.4), (36.6, 24.4)], .30, .5, "apron")
    for x, y in ((28, 43), (35, 47), (31, 51), (36, 41)):        # burns
        f.shade(x, y, 1.6, 1.2, -.36, .3, "apron")
    f.limb("strap", [(27, 24.4, 1), (25.4, 18.6, 1)], "leather", (), bias=.10)
    f.limb("strap", [(36.6, 24.4, 1), (36.4, 18.6, 1)], "leather", (), bias=.18)
    belt(f, [(22.8, 36, 1.7), (31, 38, 1.9), (39.8, 36, 1.6)], bias=-.06, studs=((25, 37), (28, 38), (37, 37)))
    f.art(30, 36, "bccd\nckkd\nckke\nbcde", {**GOLD, "k": "1f0d0c"})
    neck(f, "skin", w=1.25)
    # The hammer stands on the shoulder of its own light.
    fore(f, (40.6, 22), (47.4, 27), (45.2, 31.4), "skin", 1.2, cuff="leather", r=2.7)
    x, y = fist_at()
    f.limb("haft", [(x, y + 8, .9), (x, y - 13, .9)], "leather", bias=.12)
    f.limb("head", [(x - 2.6, y - 15, 2.9), (x + 7.2, y - 15, 3.1)], "iron", bias=.08)
    for d in (-3.8, 8.2):
        f.limb("cap", [(x + d, y - 17.8, 1.1), (x + d, y - 12.2, 1.1)], "steel", (), bias=.06, line=1)
    f.limb("cap", [(x, y - 18.2, 1.2), (x, y - 11.8, 1.2)], "gold", (), bias=-.06, line=1)
    closed(f, "skin")
    arm(f, "arm", (19.6, 22.4), (13.4, 30.6), (16.4, 38.4), "skin", 1.42)
    bracer(f, "bracer", (14.2, 33.6), (15.9, 38), "leather", 3, ("arm",))
    f.dot(14, 35, HEX["gold"][5]); f.dot(17, 34, HEX["gold"][6])
    hang(f, 17.4, 41, "skin")
    f.limb("tongs", [(15.4, 38.4, .7), (18.4, 43, .8), (17.6, 48.6, .7)], "iron", (), bias=.16)
    f.limb("tongs", [(18.6, 38.2, .7), (18.4, 43, .8), (20.4, 48.4, .7)], "iron", ("tongs",), bias=.2)
    f.shade(20, 45, 5, 5, .22, 0, "leg"); f.shade(22, 47, 4, 5, .24, 0, "apron")
    f.art(17, 47, "rRr.\nRSYr\nSYWR\nRYWS\n.SYR\n.rRr\n..r.", heroes.FIRES, "hot", True)
    f.art(27, 3, """
.....hhHHJ.....
...hhHHJJJjJ...
..hhHJJHJJjjJ..
.hhHHJHJJJjJjJ.
.hhRRRRRRRSSSS.
.hh.1223445566.
.hh.12hhhh5hHJ.
.h12.1kkk34kk5.
.h1231kwk35kw5.
.hh12334455566.
.hhH1233445k66.
..hHHhhHHkkHJ..
..hHJHhkkkkHJj.
...hHJHHkkHJJj.
...hHHJHJHJJj..
....hHJHJHJj...
.....hHJHJj....
......hHJj.....
.......hJ......
""", {**keys("skin"), "h": HEX["auburn"][1], "H": HEX["auburn"][3], "J": HEX["auburn"][4], "j": HEX["auburn"][6],
      "R": HEX["leather"][3], "S": HEX["leather"][5], "k": "1a0c10", "w": "e8dcb8"}, "head")
    return f


def alehouse_keeper():
    """She has thrown out bigger ones. Grey knot, bare forearms, a full mug."""
    f = Fig(33)
    f.cloth("skirt", [(24, 34), (18.4, 46), (14.6, 60)], [(39, 34), (43.6, 46), (45.6, 60)], "red", 6.2, .2, bias=-.02, sway=.4)
    f.limb("body", [(30.6, 21, 6.8), (31, 26, 8.4), (31, 31, 6.8), (31, 36, 7.4)], "bone", (), bias=-.10, gain=.8)
    f.swell("body", 27.2, 26, 4.8, 4.2, .1, .0)
    f.swell("body", 35.6, 26, 4.4, 4.2, -.1, .06)
    f.limb("bodice", [(30.6, 31, 7), (31, 36, 7)], "leather", (), bias=-.02, gain=.85)
    f.stroke([(25, 29), (31, 30.4), (37.6, 29)], .3, .5, "bodice")
    f.stroke([(31.6, 29.6), (31.4, 37)], -.4, .4, "bodice")
    for y in (31, 33, 35):
        f.dot(30, y, HEX["bone"][5]); f.dot(33, y, HEX["bone"][6])
    f.cloth("apron", [(26, 37), (23.4, 46), (21.6, 57)], [(37.4, 37), (40.4, 46), (40.6, 56)], "bone", 4.2, .2, deep=.24, bias=.02, ragged=.05)
    f.shade(34, 47, 3, 2.4, -.18, .2, "apron"); f.shade(28, 51, 2.4, 1.8, -.16, .2, "apron")
    belt(f, [(24, 36.4, 1.3), (31, 38, 1.5), (38.6, 36.4, 1.3)], studs=((27, 37), (35, 37)))
    f.limb("ring", [(25, 39, .5), (23.4, 41.6, .5), (25.4, 43, .5), (26.8, 41, .5), (25, 39, .5)], "gold", (), bias=.1, line=1)
    for x in (24, 26):                                           # keys to the cellar
        f.dot(x, 43, HEX["steel"][5]); f.dot(x, 44, HEX["steel"][6]); f.dot(x, 45, HEX["steel"][5]); f.dot(x + 1, 45, HEX["steel"][4])
    f.limb("shawl", [(24, 21.6, 3), (30.6, 23.6, 2), (37.6, 21.4, 2.8)], "moss", (), bias=.02)
    f.shade(31.4, 22, 3, 2.2, .1, 0, "shawl")
    fore(f, (39.4, 23), (46.8, 27.4), (45, 31.6), "skin", 1.)
    f.limb("rolled", [(39.2, 22.8, 4.4), (43.8, 25.6, 3.4)], "bone", (), bias=-.04, gain=.8)
    f.art(41, 21, """
..eEEe.eE..
.eEFFEEFFe.
eEFFFFFFFEe
eFEFFFEFFFE
.cEddFeedc.
.bcddccdec.
.kkkkkkkkk.
.bcddcddec.
.bcddcddec.
.bcddcddec.
.kkkkkkkkk.
.bcddcddec.
..bbccddc..
""", {"b": HEX["leather"][2], "c": HEX["leather"][3], "d": HEX["leather"][5], "e": HEX["bone"][5], "E": HEX["bone"][6], "F": HEX["bone"][7], "k": HEX["iron"][4]}, "mug")
    f.limb("ear", [(51.6, 27, .8), (54, 28.6, .8), (54, 31.4, .8), (51.6, 32.6, .8)], "leather", (), bias=.16, line=1)
    f.art(44, 31, "4566.\n34567\n11111\n34566\n11111\n.345.", keys("skin"), "fist")
    arm(f, "arm", (20.4, 24), (14.4, 31.6), (20, 37), "skin", 1.14)
    f.limb("rolledn", [(20.6, 23.6, 4.9), (16.4, 28.6, 3.9)], "bone", (), bias=-.12, gain=.8)
    f.stroke([(13.4, 28.6), (18.8, 31.4)], .24, .6, "rolledn")
    f.lump("hand", 22, 37.4, 2.5, 2.2, "skin", .2, joins=("arm",))
    f.stroke([(22, 37), (24.4, 37.4)], -.3, .3, "hand")
    f.limb("shawl2", [(24.4, 21, 2.2), (30, 23.4, 1.6), (36.8, 21, 2)], "moss", (), bias=.08)
    f.art(26, 1, """
.....hhHHHJJ...
....hhHHHJJJJ..
.hH.hHHJJJHJJj.
hHJHhHJJJHJJjj.
hHJJhHJJHaaabj.
hhHJhHHaabccdd.
.hhhhHaakkckkk.
..hhHHabkwckwc.
...hHhabbccdde.
...hHhabbcckdd.
....hhaabcccdd.
....h.aabRRSS..
......aabbccc..
......aaabbc...
......aabb.....
......aabb.....
.....aabbc.....
""", {"h": HEX["corpse"][2], "H": HEX["corpse"][3], "J": HEX["corpse"][4], "j": HEX["corpse"][5], **dict(zip("abcde", HEX["skin"][2:7])), "k": "1a0c10", "w": "e6e2d0", "R": HEX["red"][2], "S": HEX["red"][3]}, "head")
    return f


def goldsmith():
    """Bald as an egg, beard to the belt, a glass for other people's gold."""
    f = Fig(35)
    leg(f, "farleg", (35.4, 41), (39, 49), (39.4, 56), "black", .96, .06)
    leg(f, "leg", (26.8, 41), (23, 49), (20.4, 56), "black", 1.02, .02)
    for p, x, y in (("farboot", 39.6, 57.8), ("boot", 20.4, 57.8)):
        shoe(f, p, x, y, "leather", .04, 6.4)
        f.limb(p, [(x + .4, y - 6, 3.1), (x, y - 2, 2.5)], "leather", (p,), bias=.02)
        f.limb(p + "t", [(x - 2.6, y - 7, 1), (x + 3.4, y - 7, 1)], "fur", (), bias=.14)
    f.limb("body", [(30, 22, 7.6), (30.6, 28, 9.8), (31.4, 34, 10.8), (31, 40, 9)], "leather", (), bias=-.04, gain=.8)
    f.swell("body", 33, 33, 7, 6, 0, .04)
    f.cloth("apron", [(24.6, 27), (21.4, 38), (21.6, 53)], [(38.4, 27), (42.6, 38), (40.6, 52)], "teal", 3.2, .2, deep=.24, bias=-.10, hem="gold", slope=.3)
    f.limb("strap", [(25.6, 27, 1), (24.6, 20, 1)], "teal", (), bias=.02)
    f.limb("strap", [(37.6, 27, 1), (37, 20, 1)], "teal", (), bias=.12)
    belt(f, [(21.6, 38, 1.5), (31, 40.2, 1.7), (40.6, 38, 1.4)], bias=.04, studs=((25, 39), (36, 40)))
    for k, (x, c) in enumerate(((23, "steel"), (26, "gold"), (35, "steel"), (38, "steel"))):    # small tools
        f.limb("tool", [(x, 39, .6), (x + .2, 44 + k % 2, .5)], c, (), bias=.1, line=1)
        f.dot(x, 37, HEX["leather"][5])
    f.lump("purse", 30.4, 44.6, 2.9, 3.2, "leather", bias=.1)
    f.stroke([(28, 42.6), (33, 42.6)], .4, .5, "purse"); f.dot(30, 45, HEX["gold"][5]); f.dot(31, 46, HEX["gold"][6])
    fore(f, (39.4, 24), (46.8, 28), (45.2, 31.6), "skin", 1.02, cuff="gold", r=2.3, cbias=-.06)
    f.limb("rolled", [(39.2, 23.6, 4.4), (43.6, 26, 3.5)], "bone", (), bias=-.06, gain=.78)
    # The glass, with a coin of light in it.
    f.limb("haft", [(43.6, 35.6, .9), (45.4, 25, .8)], "gold", (), bias=.02)
    f.lump("rim", 46.4, 19, 5.8, 5.8, "gold", bias=-.02)
    f.lump("glass", 46.4, 19, 4.3, 4.3, "teal", bias=.12)
    f.stroke([(43.8, 19), (45, 16.6), (47, 15.8)], .5, .6, "glass")
    f.dot(48, 21, HEX["gold"][7]); f.dot(47, 21, HEX["gold"][6]); f.dot(48, 20, HEX["gold"][6])
    closed(f, "skin")
    arm(f, "arm", (19.6, 24.6), (13.6, 32), (17.6, 38.4), "skin", 1.18)
    f.limb("rolledn", [(20, 24, 5), (15.6, 29.6, 4.1)], "bone", (), bias=-.14, gain=.78)
    f.stroke([(12.6, 29.6), (18.4, 32.4)], .24, .6, "rolledn")
    bracer(f, "ringn", (15.6, 35), (16.8, 37), "gold", 2.4, ("arm",), bias=-.04)
    hang(f, 18.6, 40.6, "skin")
    f.art(16, 42, ".cd.\nc..e\nb..e\n.de.", GOLD, "bangle")
    f.art(27, 2, """
.....34556....
...234455666..
..223344556667.
..223344556667.
..h22hhh45hhh..
.hh12kkk34kkk..
.hH12kwk35kwk..
.hHh1233445566.
.hHh1233445566.
.hHHhhJkkkJJJ..
hhHJJHJJJJJjJJ.
hHJJHJJHJJJjJj.
hHJHJJHJJHJjjJj
hHJHJHJJHJJjJjj
hHHJHJJHJJHJjJj
.hHJHJJHJJHJjj.
.hhHJHJJhJHJjJ.
..hHJHJh.hHJjj.
..hHJHJh.hHJJj.
...GGGg...GGGe.
...hHJJ...hHJj.
....hJj...hJJ..
....hJ.....Jj..
""", {**keys("skin"), "h": HEX["auburn"][2], "H": HEX["auburn"][3], "J": HEX["auburn"][4], "j": HEX["auburn"][6],
      "k": "1a0c10", "w": "e8dcb8", "g": HEX["gold"][3], "G": HEX["gold"][5], "e": HEX["gold"][6]}, "head")
    return f


def hedge_witch():
    """Older than the camp. Moss, feathers, teeth, and a ram's skull."""
    f = Fig(37)
    f.cloth("robe", [(24, 24), (19, 42), (12.6, 60)], [(39, 24), (42.4, 42), (46.4, 60)], "moss", 6.2, .1, deep=.30, bias=-.04, ragged=.16, sway=.5)
    f.cloth("front", [(29.4, 32), (28, 46), (26.4, 59)], [(35.6, 32), (36.6, 46), (37, 58)], "leather", 2.6, .1, bias=.0, ragged=.2)
    f.limb("body", [(30.6, 22, 6.4), (31, 28, 6.4), (31, 35, 5.8)], "moss", (), bias=-.06, gain=.8)
    belt(f, [(24.8, 36, 1.2), (31, 37.6, 1.4), (37.8, 36, 1.2)], "fur", bias=.14)
    for x, y0, r in ((26, 38, "bone"), (29, 39, "red"), (36, 38, "bone")):     # charms on strings
        for k in range(3):
            f.dot(x, y0 + 2 * k, HEX[r][5]); f.dot(x, y0 + 1 + 2 * k, HEX["leather"][2])
        f.dot(x, y0 + 6, HEX[r][6])
    f.lump("bag", 33, 42, 2.6, 3, "leather", bias=.10); f.stroke([(30.6, 40.4), (35.6, 40.4)], -.35, .4, "bag")
    f.limb("staff", [(44.4, 12, .9), (43.6, 24, .9), (44.8, 38, .9), (44, 61, .8)], "leather", bias=.10)
    sleeve(f, (38.6, 23.6), "moss", "skin", "leather", bias=.04)
    f.limb("wrist2", [(45, 29.6, 1.5), (44.6, 31, 1.5)], "skin", (), bias=-.08)
    closed(f, "skin", bias=-.10)
    for dx, dy, b in ((-2.6, 7, .0), (3, 7.6, .12), (1, 9, .06)):              # feathers
        f.limb("feather", [(44.4, 16, .5), (44.4 + dx * .8, 16 + dy * .6, 1.1), (44.4 + dx, 16 + dy, .3)], "black" if b < .1 else "red", (), bias=.1 + b, line=1)
    f.art(37, 1, """
...344....566...
..34..4..5..67..
.34...455....67.
.23..345566..56.
.123344556667.6.
..12344556667...
....kk345kk6....
....kk345kk6....
....2334556.....
.....23k5k......
.....234556.....
......2456......
......1k4k......
""", {**keys("bone"), "k": "0c070b"}, "ram")
    f.dot(42, 8, HEX["moss"][6], "eye"); f.dot(46, 8, HEX["moss"][7], "eye")
    f.cloth("cape", [(20, 20), (13.4, 33), (8, 47), (5, 57)], [(28, 21), (24.4, 34), (22, 47), (21, 58)], "moss", 3.8, .2, deep=.30, bias=-.08, ragged=.24, sway=.5)
    f.limb("arm", [(20.4, 25, 3.8), (17.4, 33, 3), (22, 38.6, 1.9)], "moss", (), bias=-.04)
    f.art(21, 37, "3455.\n234556\n3.k5.6\n.4.5.\n.3.4.", keys("skin"), "hand")
    f.fur("collar", [(19.4, 24.4, 3), (24, 21.4, 3.2), (31, 22, 2.6), (38, 22.6, 2.8)], "fur", ang=1.6, spread=.45, length=4.8, w=1, bias=.12)
    for x, y in ((25, 24), (27, 26), (30, 27), (33, 27), (36, 25)):            # teeth
        f.dot(x, y, HEX["bone"][5]); f.dot(x, y + 1, HEX["bone"][7])
    f.art(23, 2, """
.......2345.....
.....12334556...
....1223344566..
...112233445566.
..1122233445566.
..11223kkkkk566.
.11223kk23455k6.
.1123kkjkk4kk56.
.1123kJ2kg5gk5..
.112kjJ2334556..
.112kjJ22344566.
.112jjJJ1234k5..
.11kjJjJ1kk34...
.11jjJjJJ2345...
..1jJJjJJj234...
..1jJjjJ.j......
...jJj.J........
....J...........
""", {**keys("moss"), "k": "0c0a10", "g": "c8dc8a", "j": HEX["corpse"][4], "J": HEX["corpse"][6]}, "head")
    S = keys("skin")
    for j, row in enumerate(("..2345", "1..4..", "2..5..", "2334556", "22344566", ".1234.5", ".1..34", "..2345", "...234")):
        for i, ch in enumerate(row):
            if ch in S:
                f.dot(30 + i, 8 + j, S[ch], "head")
    return f


# Two faces for those whose hat or hood says the rest.
MAN = """
.23445566.
.233445566
.1kkk4kkk5
.2kw24kw35
.223345555
.122334566
.1123kk345
..11kkkk4.
..1123445.
...112344.
....1123..
"""
WOMAN = """
.2344556.
.23445566
.2kk34kk5
.2kw34kw5
.22344556
.12234566
..123RR5.
..112345.
...11234.
....112..
"""


def face(f, x, y, ramp, kind=MAN, **more):
    f.art(x, y, kind, {**keys(ramp), "k": "1a0c10", "w": "ece0c4", "R": HEX["red"][3], **more}, "head")


def legs(f, trews, boots, hip=0., cuff="fur", size=.92, bias=0.):
    """Planted wide, in trousers and turned-down boots."""
    leg(f, "farleg", (35.4, 38 + hip), (40.4, 47), (41, 56), trews, size, bias + .04)
    leg(f, "leg", (27, 38 + hip), (22, 47), (18.6, 56), trews, size * 1.07, bias)
    for p, x in (("farboot", 41.2), ("boot", 18.6)):
        shoe(f, p, x, 58, boots, .02, 6.4)
        f.limb(p, [(x + .4, 49, 3), (x, 56, 2.3)], boots, (p,), bias=.0)
        f.limb(p + "t", [(x - 2.4, 48.4, 1), (x + 3.2, 48.2, 1)], cuff, (), bias=.10)
        for y in (51.6, 54):
            f.stroke([(x - 2.4, y), (x + 3, y + .8)], -.3, .35, p)


def coat(f, ramp, w=1., bias=0., skirt=None, hem=None, long=47):
    """A coat to the thigh, open at the neck."""
    f.limb("body", [(30.6, 20.4, 6.6 * w), (31, 25, 7.6 * w), (31.2, 31, 6 * w), (31, 37, 6.4 * w)], ramp, (), bias=bias, gain=.85)
    f.cloth("skirt", [(25 - w, 36), (23.4 - w, 42), (22.6 - w, long)], [(37 + w, 36), (39.4 + w, 42), (39.8 + w, long - 1)], skirt or ramp, 4.4, .1, deep=.28, bias=bias, hem=hem, ragged=0 if hem else .12)


def sword_and_round(f, boss, rim="leather"):
    """A round shield on the near arm."""
    f.lump("rim", 17, 37, 10, 10.6, "gold", bias=-.10)
    f.lump("face", 17.2, 37, 8.4, 9, rim, bias=.0)
    f.lump("ringm", 17.4, 37, 5, 5.4, "gold", bias=-.12); f.lump("well", 17.4, 37, 4, 4.4, boss, bias=.0)
    f.lump("boss", 17.8, 36.6, 2.2, 2.4, "gold", bias=.08)
    for k in range(8):
        a = k * math.pi / 4 + .2
        f.dot(round(17 + 7 * math.cos(a)), round(37 + 7.4 * math.sin(a)), HEX["gold"][4 if k in (1, 2, 3) else 6])


def mail(f, x0=24, x1=39, y0=20, y1=48, part="body"):
    for y in range(y0, y1):
        for x in range(x0, x1):
            f.shade(x, y, .8, .8, -.32 if (x + 2 * (y % 2)) % 4 < 2 else .12, 0, part)


def cloak(f, ramp, bias=-.08, long=56, ragged=.12):
    f.cloth("cape", [(20, 20), (13, 32), (8.6, 45), (6.6, long)], [(30, 19.4), (26, 32), (23, 45), (21, long + 1)], ramp, 3.8, .2, deep=.3, bias=bias, ragged=ragged, sway=.5)


SUNBURST = """
....c...e...c....
.c...c..e..d...c.
..c..cc.e.dd..d..
...c..cdedd..d...
.cc.cbcdedddd.dd.
...cbbcRSRddde...
....bbccdddde....
"""


def her_face(f, x, y):
    """Ysveth: white, amused, black hair falling either side."""
    f.art(x, y, """
...hhHHJJh...
..hHJ4455JHh.
.hHJ234455Jh.
.hH23k445k5h.
.hH2kkk5kkkh.
.hH2kGk5kGkh.
.hH2334556Hh.
.hHH23455 5Hh.
.hHH23RSS5Hh.
hhHHh23455Hhh
hhHJh1234HJhh
hHHJhh123hJHh
""".replace(" ", ""), {**keys("pale"), **HAIR, "J": HEX["violet"][3], "k": "170a14", "G": "d8463a", "R": HEX["red"][3], "S": HEX["red"][5]}, "head")


def blood_sorceress():
    """The Red Princess without her veil, and a drop of somebody."""
    f = Fig(101)
    f.cloth("cape", [(20, 20), (10, 30), (4, 44), (1, 60)], [(34, 17), (30, 34), (27, 48), (24, 61)], "red", 5.6, .1, bias=-.14, hem="gold", sway=.6)
    for x0, dx, n in ((25, -3, 0), (28, -1, 1), (36, 2, 2)):
        f.lock("mane", [(x0, 9, 2.4), (x0 + dx, 19, 2.6), (x0 + dx * 1.7, 29, 2), (x0 + dx * 1.3, 36, .3)], "hair", bias=.02)
    f.cloth("gown", [(25.6, 35), (20.6, 46), (14, 60)], [(37, 35), (42.6, 46), (50, 60)], "red", 6.6, .1, bias=.0, hem="gold", sway=.4)
    f.cloth("panel", [(29, 37), (28, 48), (27, 59)], [(34, 37), (35, 48), (36, 59)], "black", 2, .1, bias=.0, hem="gold")
    f.limb("body", [(31, 19.4, 5.4), (31.2, 24, 6.4), (31.2, 30, 4.4), (31.2, 35.6, 5.8)], "red", (), bias=.02, gain=.9)
    f.limb("bare", [(27, 19, 2.4), (31.4, 20, 2.6), (36, 19, 2.2)], "pale", (), bias=-.02)
    f.swell("body", 28, 24.4, 3.8, 3.4, 0, .02); f.swell("body", 35, 24.4, 3.4, 3.4, 0, .08)
    f.stroke([(31.6, 22), (31.4, 34)], -.3, .4, "body")
    f.limb("girdle", [(25.6, 33.6, 1.3), (31.4, 36, 1.7), (37.2, 33.6, 1.3)], "gold", (), bias=.0)
    f.art(30, 34, ".cd.\nbRSe\ncRRe\n.de.", {**GOLD, "R": HEX["red"][4], "S": HEX["red"][7]})
    f.limb("neck", [(32, 14, 1.8), (31.6, 19.6, 2.2)], "pale", (), bias=-.12)
    for x, y in ((27, 19), (29, 21), (31, 22), (34, 21), (36, 19)):
        f.dot(x, y, HEX["gold"][5 if x > 28 else 4]); f.dot(x, y + 1, HEX["red"][5])
    up = heroes.KIT.strike
    el, wr = ((46, 20), (52, 15)) if up else ((45, 29), (49, 24))
    f.limb("far", [(38.6, 21, 2.5), (*el, 1.8), (*wr, 1.3)], "pale", (), bias=.02)
    f.limb("cuff", [((el[0] * .7 + wr[0] * .3), el[1] * .7 + wr[1] * .3, 1.9), ((el[0] * .3 + wr[0] * .7), el[1] * .3 + wr[1] * .7, 1.7)], "gold", ("far",), bias=.0)
    f.art(wr[0] - 3, wr[1] - 4, "5....6\n45..66\n.45566\n..456.", keys("pale"), "palm")
    drop = "...R...\n...R...\n..RSr..\n..RSr..\n.RSYSr.\n.RSSSr.\n.rRSRr.\n..rrr.."
    f.art(wr[0] - 3, wr[1] - 14, drop, {"r": HEX["red"][2], "R": HEX["red"][4], "S": HEX["red"][5], "Y": "fff0d8"}, "fire", True)
    if up:
        for k, (x, y) in enumerate(((44, 6), (47, 3), (57, 5), (59, 9), (58, 14), (45, 12))):
            f.dot(x, y, HEX["red"][4 + k % 3], "spray", True); f.dot(x + 1, y + 1, HEX["red"][3], "spray", True)
    f.limb("arm", [(23.4, 21.4, 2.8), (17, 29, 2), (22.6, 36, 1.5)], "pale", ("body",), bias=-.10)
    f.limb("cuffn", [(17.8, 31, 2), (21, 34.6, 1.8)], "gold", ("arm",), bias=-.06)
    f.lump("hand", 24, 36.6, 2, 1.8, "pale", .2, bias=-.04)
    her_face(f, 26, 4)
    f.art(24, 0, SUNBURST, {**GOLD, "R": HEX["red"][4], "S": HEX["red"][6]}, "crown")
    return f


def seated_in_red(veil):
    """The buyer in her tent, between her candles."""
    f = Fig(103)
    f.limb("chair", [(17, 18, 1.4), (17, 58, 1.5)], "leather", (), bias=-.02); f.limb("chair", [(47, 18, 1.4), (47, 58, 1.5)], "leather", (), bias=.08)
    f.limb("chair", [(16, 24, 1.5), (32, 21, 1.8), (48, 24, 1.5)], "leather", (), bias=.02)
    f.limb("back", [(20, 28, 3), (20, 50, 3)], "black", (), bias=-.1); f.limb("back", [(44, 28, 3), (44, 50, 3)], "black", (), bias=-.04)
    for x in (17, 47):
        f.lump("finial", x, 16, 2, 2.2, "gold", bias=.02 + .06 * (x > 30))
    for x, h in ((7, 34), (11.6, 42), (52.4, 40), (57, 32)):
        f.limb("wax%d" % x, [(x, h, 1.6), (x, 59, 1.8)], "bone", (), bias=.02 + .06 * (x > 30))
        f.stroke([(x - 1, h + 3), (x - 1, h + 9)], .2, .4, "wax%d" % x)
        f.art(round(x) - 1, round(h) - 7, ".r.\n.S.\nrYS\nSWY\n.W.\n.k.", {"r": "a8301e", "S": "ee7034", "Y": "fbcf5e", "W": "fffbe0", "k": "0e080d"}, "fire", True)
    for x0, dx in ((26, -2), (37, 2)):
        f.lock("mane", [(x0, 10, 2.2), (x0 + dx, 20, 2.4), (x0 + dx * 1.3, 30, 1.6), (x0 + dx, 35, .3)], "hair", bias=.0)
    f.cloth("gown", [(24, 38), (18, 48), (13, 60)], [(41, 38), (46, 48), (50, 60)], "red", 7, .1, bias=-.04, hem="gold", sway=.3)
    f.limb("body", [(31.6, 21, 6), (31.8, 27, 6.8), (31.8, 34, 5.8), (32, 40, 8)], "red", (), bias=-.12, gain=.8)
    f.limb("knee", [(27, 42, 5), (24.6, 47, 4.6)], "red", (), bias=-.20, gain=.7); f.limb("knee", [(37, 42, 5), (40.4, 47, 4.6)], "red", (), bias=-.14, gain=.7)
    for x0, x1, x2 in ((26, 22, 20), (29, 27, 26), (36, 38, 38), (40, 43, 45)):    # the silk drawn over her knees
        f.stroke([(x0, 40), (x1, 48), (x2, 58)], -.22, .5)
    f.stroke([(32, 41), (32, 58)], -.36, .7, "gown")
    f.limb("girdle", [(26, 35.4, 1.3), (32, 37.4, 1.6), (38, 35.4, 1.3)], "gold", (), bias=.0)
    f.limb("arm", [(24, 23, 3.2), (19.6, 32, 2.6), (25, 41, 1.7)], "red", ("body",), bias=-.08)
    f.limb("cuffn", [(23, 38, 2.1), (24.4, 40.4, 2)], "gold", (), bias=-.04)
    f.lump("hand", 26, 42.4, 2.4, 1.8, "pale", .3, bias=-.02)
    f.limb("far", [(39.4, 23, 3), (43.6, 30, 2.5), (38, 23.4 if not veil else 26, 1.8)], "red", ("body",), bias=-.06)
    if veil:
        f.cloth("veil", [(26, 4), (22, 14), (19, 26), (18, 37)], [(39, 4), (42, 14), (44, 25), (45, 35)], "red", 6, .3, deep=.26, bias=-.06, hem="gold")
        f.lump("hoodv", 32.4, 9, 7.6, 7.6, "red", bias=-.08)
        f.art(27, 7, """
..aacdee..
.a34455 6e.
.kkk45kkke
.kGk45kGke
.bbcccdddd
.abbccddde
.abbccddee
.aabbccdde
..aabbccd.
...aabcc..
""".replace(" ", ""), {**keys("pale"), **dict(zip("abcde", HEX["red"][1:6])), "k": "170a14", "G": "ffb04a"}, "head")
        f.art(26, 3, "..bcRSde..\n.bcddddee.\nb..c..d..e", {**GOLD, "R": HEX["red"][5], "S": HEX["red"][7]}, "crown")
        f.lump("handf", 38, 27.4, 2, 1.8, "pale", bias=.04)
    else:
        f.limb("bare", [(27.6, 20, 2.2), (32, 21, 2.4), (36.6, 20, 2)], "pale", (), bias=-.02)
        f.limb("neck", [(32, 15, 1.8), (32, 20, 2.1)], "pale", (), bias=-.12)
        her_face(f, 26, 4)
        f.art(24, 0, SUNBURST, {**GOLD, "R": HEX["red"][4], "S": HEX["red"][6]}, "crown")
        f.art(33, 14, "6....\n6....\n656..\n5566.\n45k66\n.4556", {**keys("pale"), "k": HEX["pale"][2]}, "handf")    # hush
    return f


def veiled_buyer():
    return seated_in_red(True)


def unveiled_buyer():
    return seated_in_red(False)


def bonesetter():
    """Quick with a saw, which is the kindest thing about them."""
    f = Fig(105)
    legs(f, "black", "leather", cuff="leather", bias=.08)
    f.limb("body", [(30.4, 20.6, 7), (31, 26, 8), (31.2, 32, 6.8), (31, 37, 6.8)], "steel", (), bias=-.18, gain=.72)
    f.cloth("apron", [(25.4, 24), (23.6, 38), (22.4, 53)], [(37, 24), (40, 38), (40, 52)], "bone", 3.4, .2, deep=.24, bias=.04, ragged=.06)
    for x, y, r in ((33, 34, 3), (36, 41, 2.6), (29, 43, 2), (32, 48, 2.2), (27, 36, 1.4)):
        d, *_ = f.egg(x, y, r, r * .8, .4)
        f.lay((d <= 1) & (f.part == f.pid("apron")), .30 - d * .08, "red", "stain")
    f.limb("strap", [(26.4, 24.6, .9), (25.6, 19.6, .9)], "bone", (), bias=.0); f.limb("strap", [(36.4, 24.6, .9), (36, 19.6, .9)], "bone", (), bias=.10)
    belt(f, [(23.4, 35.6, 1.3), (31, 37.6, 1.5), (39, 35.6, 1.3)], bias=.02)
    for x, c in ((26, "steel"), (28, "bone"), (35, "steel")):
        f.limb("tools", [(x, 37, .6), (x, 42, .6)], c, (), bias=.10, line=1)
    neck(f, "skin", w=1.05)
    fore(f, (39.4, 22), (46.4, 27), (45.2, 31.4), "skin", .96)
    f.limb("rolled", [(39, 21.8, 4.1), (43 if not heroes.KIT.strike else 41.6, 24.4 if not heroes.KIT.strike else 21.4, 3.4)], "steel", (), bias=-.14, gain=.75)
    x, y = fist_at()
    f.limb("haft", [(x - .6, y + 4, 1.2), (x, y - 3, 1.2)], "leather", bias=.1)
    f.poly("saw", [(x - 1.4, y - 3), (x - .6, y - 21), (x + 3.4, y - 21), (x + 5.4, y - 3)], "steel", lambda X, Y: .56 + .06 * (X - x))
    for k in range(9):
        f.dot(x + 4.6 - k * .22, y - 4 - 2 * k, HEX["steel"][2 if k % 3 else 1])
    for k in (7, 8, 12, 13, 17):
        f.dot(x + 2, y - k, HEX["red"][3 + k % 2])
    closed(f, "skin")
    arm(f, "arm", (20.2, 22.6), (14.6, 30), (17.8, 37.6), "skin", 1.06)
    f.limb("rolledn", [(20.6, 22.4, 4.4), (16.8, 27.6, 3.7)], "steel", (), bias=-.18, gain=.72)
    f.limb("rag", [(16, 32.4, 2.4), (17.6, 36.4, 2.1)], "bone", ("arm",), bias=.0); f.dot(17, 34, HEX["red"][4]); f.dot(18, 35, HEX["red"][3])
    hang(f, 18.6, 40, "skin")
    face(f, 29, 5, "skin")
    f.art(27, 1, """
...3456667..
..344556677.
.23445566677
.2334455666.
hh2.........
hh..........
hh..........
.h..........
""", {**keys("skin"), "h": HEX["corpse"][3]}, "scalp")
    f.art(29, 12, ".jhhJJhJ.\n.jhJJJJJ.\n..jhJJJ..\n...jhJ...", {"j": HEX["corpse"][2], "h": HEX["corpse"][3], "J": HEX["corpse"][5]}, "beard")
    f.limb("lens", [(35, 6.6, 1.4), (37, 6.4, 1.4)], "gold", (), bias=.0, line=1); f.dot(36, 6, HEX["ghost"][6])
    return f


def chamberlain():
    """The king's yes, and more often his no."""
    f = Fig(107)
    cloak(f, "black", -.02, 57, 0)
    legs(f, "black", "black", cuff="gold", bias=.10)
    coat(f, "black", 1.02, .02, hem="gold", long=46)
    f.stroke([(31.8, 20), (31.6, 36)], -.4, .5, "body")
    for y in (24, 27, 30, 33):
        f.dot(33, y, HEX["gold"][5])
    for x, y in ((25, 21), (26, 24), (28, 26), (31, 28), (34, 27), (36, 24), (37, 21)):
        f.dot(x, y, HEX["gold"][5]); f.dot(x + 1, y, HEX["gold"][3])
    f.art(30, 28, ".cd.\ncRSe\nbRRd\n.cd.", {**GOLD, "R": HEX["red"][3], "S": HEX["red"][6]})
    belt(f, [(24.4, 35.4, 1.2), (31, 37, 1.4), (38, 35.4, 1.2)], studs=((28, 36), (35, 36)))
    fore(f, (39, 21.6), (46, 27), (45, 31), "black", .84, cuff="gold", r=1.8, bias=.12, cbias=-.08)
    x, y = map(round, fist_at())
    f.art(x - 3, y - 14, "5666667\n5kkk667\n5666667\n5kkkk67\n5666667\n5kk6667\n4666667\n4kkkk67\n4555566\n4kkk566\n4555566\n.455R5.", {**keys("bone"), "k": HEX["leather"][3], "R": HEX["red"][4]}, "list")
    closed(f, "skin")
    arm(f, "arm", (21, 22.4), (15.4, 30), (20, 36.4), "black", .94, bias=.06)
    f.limb("cuffn", [(18.4, 34, 2.2), (20, 36, 2)], "bone", ("arm",), bias=.05)
    f.lump("hand", 22, 37.4, 2.2, 1.9, "skin", .2)
    f.fur("collar", [(21, 21, 2.6), (26, 19.6, 2.6), (31.4, 21, 2)], "fur", ang=1.6, spread=.4, length=3.8, w=.9, bias=.10); f.fur("collar", [(37, 20, 2.4), (40.6, 21.6, 2.4)], "fur", ang=1.5, spread=.4, length=3.8, w=.9, bias=.2)
    neck(f, "skin")
    face(f, 29, 6, "skin")
    f.art(27, 2, """
...3444555...
..344455566..
.33445556666.
.3344kkkkkk6.
.334.........
.334.........
.33..........
.33..........
.334.........
..33.........
""", {**keys("corpse"), "k": HEX["corpse"][2]}, "hair")
    f.art(31, 15, "3445\n.45.\n.4..", keys("corpse"), "beard")
    f.limb("chaincap", [(28, 6, .7), (34, 5, .7), (38, 5.6, .6)], "gold", (), bias=.05, line=1)
    return f


def digger():
    """Paid by the foot, and digs like it."""
    f = Fig(109)
    f.limb("shaft", [(10, 13, .8), (25, 44, .8)], "leather", (), bias=.0)
    f.poly("spade", [(6, 12), (4.4, 5), (8, 2.4), (13, 4.6), (13, 11)], "steel", lambda X, Y: .34 + .05 * (X - 4))
    legs(f, "leather", "black", cuff="fur", bias=-.08)
    chest(f, "skin", w=1.06)
    f.limb("vest", [(25, 21, 3.2), (25, 28, 3.2), (26, 35, 3)], "leather", (), bias=-.02); f.limb("vestf", [(37.4, 21, 2.6), (37.6, 28, 2.4), (36.6, 35, 2.4)], "leather", (), bias=.08)
    f.cloth("skirt", [(24, 36), (22, 42), (22, 47)], [(38, 36), (40, 42), (40, 46)], "leather", 4, .1, bias=-.02, ragged=.16)
    belt(f, [(24, 35.6, 1.5), (31, 37.4, 1.6), (38, 35.6, 1.5)], "fur", bias=.10, studs=((31, 37),))
    f.lump("pouch", 26, 40.6, 2.7, 2.9, "leather", bias=.08)
    f.limb("coil", [(36, 38, .9), (38.4, 42, .9), (36, 45, .9), (34, 42, .9), (36, 38, .9)], "bone", (), bias=.02, line=1)
    neck(f, "skin", w=1.1)
    fore(f, (39.8, 21.6), (46.8, 26.4), (45.2, 31.2), "skin", 1.02, cuff="leather")
    held(f, "pick")
    closed(f, "skin")
    arm(f, "arm", (20.2, 22), (14.4, 30), (17.4, 38), "skin", 1.16)
    f.limb("wrap", [(15.4, 33, 2.7), (17, 37.4, 2.3)], "bone", ("arm",), bias=-.04)
    hang(f, 18.4, 40.6, "skin")
    f.limb("scarf", [(25, 19.6, 2.2), (31, 21.4, 2.2), (37, 19.4, 2)], "moss", (), bias=.0)
    face(f, 29, 7, "skin")
    f.art(28, 13, "hhJh.hJJ..\nhhJJkkkJJ.\n.hhJJJJJj.\n..hJhJJJ..\n...hJJJ...\n....JJ....", {"h": HEX["auburn"][1], "J": HEX["auburn"][3], "j": HEX["auburn"][5], "k": "1a0c10"}, "beard")
    f.art(24, 2, """
.......3445......
.....23344556....
....2233445556...
....1122334445...
.11222333444555 5.
1112223334445556 6
.kkkkkkkkkkkkkkk.
""".replace(" ", ""), {**keys("red"), "k": "16060c"}, "hat")
    return f


def fence():
    """Never asks. Remembers everything."""
    f = Fig(111)
    cloak(f, "red", -.16, 58, 0)
    f.cloth("robe", [(24.4, 34), (20, 46), (16.6, 59)], [(38.4, 34), (42.4, 46), (44.4, 59)], "violet", 5.4, .1, bias=-.08, hem="gold", sway=.3)
    f.limb("body", [(30.6, 21, 6.8), (31, 27, 7.8), (31.4, 33, 7), (31.4, 37, 7)], "violet", (), bias=-.06, gain=.88)
    f.stroke([(32, 20), (32, 36)], -.36, .5, "body")
    for y in (23, 26, 29, 32):
        f.dot(31, y, HEX["gold"][5]); f.dot(34, y, HEX["gold"][6])
    f.limb("strap", [(24, 20.6, 1.1), (31, 29, 1.2), (38, 36.6, 1.1)], "leather", ("body",), bias=.10)
    f.limb("sash", [(24, 35.6, 1.7), (31.4, 37.8, 1.9), (39, 35.6, 1.7)], "gold", (), bias=-.12)
    f.lump("satchel", 26, 43, 4.4, 4.2, "leather", bias=.04); f.limb("flap", [(22, 41, 1.8), (30, 41, 1.8)], "leather", (), bias=.14); f.dot(26, 43, HEX["gold"][6])
    fore(f, (39, 22), (46.4, 27.4), (45.4, 31.6), "violet", .9, bias=.04)
    f.limb("cuff", [(45.6, 28.6, 2.6), (45.2, 30, 2.4)], "fur", (), bias=.14)
    x, y = map(round, fist_at())
    f.art(x - 3, y - 3, "..bcd...\n.cdRde..\n.bdde.6.\n344555 66\n.3445566\n..34455.".replace(" ", ""), {**keys("skin"), **GOLD, "R": HEX["red"][5]}, "fist")
    f.dot(x + 1, y - 5, "fffbe0"); f.dot(x + 4, y - 5, HEX["gold"][7])
    arm(f, "arm", (20.6, 22.6), (15, 31), (21.6, 37), "violet", .98, bias=-.10)
    f.limb("cuffn", [(18.8, 34.4, 2.8), (20.6, 36, 2.6)], "fur", (), bias=.06)
    f.lump("hand", 23, 38, 2.4, 2, "skin", .2); f.dot(24, 37, HEX["gold"][6]); f.dot(22, 38, HEX["red"][5])
    f.fur("collar", [(20, 23, 2.8), (25, 20.4, 3), (31, 21.6, 2.4), (38, 20.8, 2.8)], "fur", ang=1.6, spread=.4, length=4.2, w=1, bias=.10)
    face(f, 29, 7, "tan")
    f.art(28, 13, "h.JhkhJJ..\nh.2J345J..\nhh.hJJJ...\n.hhhJJ....\n...hJ.....\n....J.....", {**keys("tan"), "h": HEX["hair"][1], "J": HEX["hair"][3], "k": "1a0c10"}, "beard")
    f.art(28, 7, "hh\nhh\nhh\nhh\nhh\nhh\n.h", {"h": HEX["hair"][1]}, "beard")
    f.limb("plume", [(28, 4, 1.4), (22, 1.8, 1.7), (16, 3.6, 1.3), (12.6, 7, .4)], "bone", (), bias=.12)
    f.art(23, 1, """
........34455....
......2334455 5...
.....223344555...
.....bbccdddde...
.112223334445 5556
11122233344455566
..kkkkkkkkkkkkk..
""".replace(" ", ""), {**keys("red"), **GOLD, "k": "16060c"}, "hat")
    return f


def figurine_collector():
    """Every one of them has a name and a shelf."""
    f = Fig(113)
    f.cloth("robe", [(24, 26), (18, 43), (13, 60)], [(39, 26), (43, 43), (47, 60)], "violet", 6.4, .1, bias=-.06, hem="gold", sway=.3)
    f.limb("body", [(30, 22, 6.8), (31, 28, 7.2), (31.4, 35, 6.8)], "violet", (), bias=-.02, gain=.9)
    f.cloth("front", [(29, 32), (28, 46), (27.4, 59)], [(35, 32), (36, 46), (36.6, 59)], "black", 2, .1, bias=.06, hem="gold")
    f.limb("sash", [(24.4, 34.6, 1.4), (31.4, 36.4, 1.6), (38.4, 34.6, 1.4)], "gold", (), bias=-.04)
    f.limb("shawl", [(20.6, 25, 3.4), (25, 21.4, 3.6), (31.4, 24, 2.6), (38, 21.8, 3.2)], "black", (), bias=.10)
    f.stroke([(19, 28), (25, 25), (31.4, 27), (40, 25)], .3, .5, "shawl")
    fore(f, (39, 23), (46.4, 28.6), (46, 31), "violet", .86, bias=.06)
    x, y = map(round, fist_at())
    f.art(x - 3, y - 2, "4....6.\n3455566\n.345566\n..345..", keys("skin"), "palm")
    idol = ".456.\n4kk66\n.456.\n34566\n4.5.6\n3.5.5\n.456.\n.4.6.\n34.56"
    f.art(x - 2, y - 11, idol, {**keys("auburn"), "k": HEX["auburn"][0]}, "idol")
    f.limb("arm", [(21, 24, 3.6), (14.6, 32, 3), (18, 39.6, 2)], "violet", ("body",), bias=-.08)
    f.limb("tray", [(6, 41, 1.4), (17, 41.8, 1.6), (28, 41, 1.4)], "leather", (), bias=.10)
    for k, (tx, r) in enumerate(((6, "bone"), (12, "stone"), (17, "gold"), (23, "moss"))):
        f.art(tx, 31 + k % 2, idol, {**keys(r), "k": HEX[r][0]}, "idol%d" % k)
    f.limb("rail", [(5, 39, .6), (28, 39, .6)], "gold", (), bias=.0, line=1)
    f.lump("hand", 19, 43, 2.4, 1.8, "skin", bias=.0)
    f.art(24, 1, """
..345..34455....
.23456334455 6...
.2345233445566..
..23422334455 66.
.g.32233kkkk556.
..g2233abbccd5..
...2233abbccdd..
...223akkbckkd..
...223akGbkGkd..
....23aabbcdde..
....223aabccd...
.....22abkkkd...
......2aabcd....
.......aabc.....
.......aab......
""".replace(" ", ""), {**keys("corpse"), **dict(zip("abcde", HEX["skin"][2:7])), "k": "1a0c10", "G": HEX["ghost"][6], "g": HEX["gold"][6]}, "head")
    f.limb("pin", [(22, 7, .6), (32, 0, .6)], "gold", (), bias=.1, line=1)
    return f


def gang_leader():
    """Took the boar's head off the last one who wore it."""
    f = Fig(115)
    f.fur("cloak", [(22, 22, 4.8), (16, 31, 5), (12.6, 41, 4.6), (11, 49, 3)], "fur", ang=1.75, spread=.3, length=6.4, w=1.1, bias=.02)
    legs(f, "leather", "leather", cuff="fur", size=1., bias=-.06)
    coat(f, "iron", 1.12, .02, skirt="moss", long=48)
    mail(f, 23, 40, 20, 37)
    f.fur("pelt", [(24.6, 37.4, 2.2), (31, 39, 2.4), (38, 37.4, 2)], ang=1.57, spread=.35, length=4.6, w=.9, bias=.12)
    f.cloth("loin", [(29, 38), (28.4, 45), (29, 52)], [(35, 38), (36, 45), (33.4, 52)], "red", 2, .1, bias=.0, ragged=.2)
    belt(f, [(23.6, 35.6, 1.8), (31, 37.6, 2), (39, 35.6, 1.7)], studs=((26, 36), (36, 36)))
    f.art(29, 34, ".3456.\n345667\n3k4k66\n234565\n.1k1k.", {**keys("bone"), "k": "0c070b"})
    fore(f, (40.4, 21.8), (47.2, 26.6), (45.2, 31.2), "skin", 1.12, cuff="iron", r=2.7)
    held(f, "greataxe")
    closed(f, "skin")
    arm(f, "arm", (20, 22.4), (14, 30.4), (17, 38.4), "skin", 1.26)
    bracer(f, "bracer", (14.8, 33), (16.6, 37.6), "iron", 2.9, ("arm",))
    hang(f, 18, 41, "skin")
    f.fur("collar", [(18.6, 24, 3.4), (24, 20.4, 3.8), (31, 21, 3), (38.4, 21, 3.4), (42, 23.4, 2.6)], "fur", ang=1.6, spread=.45, length=5, w=1.05, bias=.18)
    for x, y in ((26, 25), (29, 27), (32, 28), (35, 27)):
        f.dot(x, y, HEX["bone"][5]); f.dot(x, y + 1, HEX["bone"][7])
    face(f, 29, 9, "skin")
    f.art(28, 15, "hhJ.kk.J..\nhhJJ33JJ..\n.hhJJJJJ..\n..hhJJJ...\n...hJJ....", {**keys("skin"), "h": HEX["hair"][0], "J": HEX["hair"][2], "k": "1a0c10"}, "beard")
    f.art(22, 0, """
..12....34..........
..123...345.........
..1233455566........
.112334455566.......
.1123344555667777...
1112234k555667k7k7..
11223344555666777k..
112233445566677777..
.11223344455566666..
.112233.6...6.k.6...
..1122..6...6...6...
..112...............
..112...............
...11...............
....1...............
""", {**keys("fur"), "k": "0c0709", "6": HEX["bone"][6], "7": HEX["fur"][7]}, "boar")
    f.limb("tusk", [(37, 8.6, 1.1), (40.4, 7.6, 1), (41.4, 3.6, .4)], "bone", (), bias=.14, line=2)
    return f


HOLLOW = """
...23445....
..2344556...
.234455666..
.2344556667.
.23kk45kk67.
.2kkkk4kkkk.
.2kGkk4kGkk.
.12kk44kk56.
.112345556..
..11kk3kk5..
...1123 4...
"""


def hollow(f, y, robe, hood=None, s=1.):
    """The people who were always down here: small, pale, all eyes."""
    f.cloth("robe", [(27, y + 9), (24.4 - s, 50), (22 - 2 * s, 60)], [(37, y + 9), (40.4 + s, 50), (42.4 + 2 * s, 60)], robe, 4.6, .1, bias=-.08, ragged=.14)
    f.limb("body", [(31.6, y + 11, 4.8), (32, y + 17, 5.6)], robe, (), bias=-.04, gain=.85)
    if hood:
        f.limb("hood", [(30.6, y + 4, 7.4), (31, y + 9, 6.4)], hood, (), bias=-.06)
    f.art(26, y - 1, HOLLOW.replace(" ", ""), {**keys("pale"), "k": "130c14", "G": "fff6e6"}, "head")


def hollow_boy():
    """He climbs up and lights the lamps. Nobody told him to stop."""
    f = Fig(117)
    for x, y0, y1 in ((12, 21, 60), (21, 20, 59)):
        f.limb("ladder", [(x, y0, 1.1), (x + .6, y1, 1.2)], "leather", (), bias=-.04)
    for y in (25, 31, 37, 43, 49, 55):
        f.limb("ladder", [(12, y, .9), (21.4, y - .6, .9)], "leather", (), bias=.04)
    hollow(f, 30, "leather")
    f.art(25, 26, "....3445....\n..23344556..\n.2233445566.\n112233445566\n.kkkkkkkkkk.", {**keys("leather"), "k": "120a0c"}, "cap")
    f.limb("arm", [(27, 43, 2.4), (23, 47.4, 1.9), (21, 43, 1.3)], "leather", (), bias=.0); f.lump("hand", 21, 42, 1.6, 1.5, "pale")
    f.limb("far", [(37, 43, 2.4), (43, 47, 1.9), (47, 43, 1.3)], "leather", (), bias=.08); f.lump("handf", 47.4, 42.4, 1.6, 1.5, "pale", bias=.08)
    f.limb("pole", [(47.6, 50, .7), (48.4, 32, .7)], "fur", (), bias=.10, line=1)
    f.art(46, 25, "..r..\n.rS..\n.SYr.\n.YWS.\n.SWY.\n..k..", {"r": "a8301e", "S": "ee7034", "Y": "fbcf5e", "W": "fffbe0", "k": "0e080d"}, "fire", True)
    return f


def hollow_child():
    """Holds on to a doll made of somebody."""
    f = Fig(119)
    hollow(f, 36, "auburn", None, .2)
    f.art(26, 32, "...hHJJ....\n..hHHJJJJ..\n.hHHJHJJJJ.\n.hHJ...JJJj\n.hH......Jj\n.hH.......J\n.hH........\n.hh........\n..h........", {"h": HEX["fur"][2], "H": HEX["fur"][4], "J": HEX["fur"][5], "j": HEX["fur"][6]}, "hair")
    f.limb("arm", [(27.4, 49, 2.2), (29, 53, 1.8), (34, 52, 1.2)], "auburn", ("body",), bias=.02); f.limb("arm2", [(37, 49, 2.1), (38, 53, 1.7), (35, 53, 1.2)], "auburn", ("body",), bias=.10)
    f.art(32, 47, ".56.\n5k6k\n.56.\n4566\n.55.\n.5.6", {**keys("bone"), "k": "0c070b"}, "doll")
    return f


def hollow_elder():
    """Remembers a sky, or says so."""
    f = Fig(121)
    hollow(f, 26, "hair", "hair", .8)
    f.art(25, 21, "....45566...\n..344556677.\n.33445566677\n.3344....667\n.334......67\n.33........6\n.33.........\n.334........\n.334........\n..33........", keys("corpse"), "hair2")
    f.art(28, 35, ".34.4556\n.3445566\n..34456.\n..3445..\n...345..\n...34...", keys("corpse"), "beard")
    f.limb("arm", [(26, 40, 2.8), (22.6, 46, 2.2), (26, 50, 1.4)], "hair", ("body",), bias=.06); f.lump("hand", 27, 50.6, 1.7, 1.5, "pale")
    f.limb("far", [(38, 40, 2.7), (43.6, 42, 2.1), (46, 36, 1.4)], "hair", ("body",), bias=.12); f.lump("handf", 46.4, 35, 1.7, 1.6, "pale", bias=.06)
    f.limb("candle", [(47, 34, 1.1), (47, 28, 1.1)], "bone", (), bias=.15)
    f.art(45, 21, "..r..\n.rS..\n.SYr.\n.YWS.\n.SWY.\n..k..", {"r": "a8301e", "S": "ee7034", "Y": "fbcf5e", "W": "fffbe0", "k": "0e080d"}, "fire", True)
    f.limb("cord", [(27, 45, .7), (32, 46.4, .8), (38, 45, .7)], "gold", (), bias=-.05, line=1)
    return f


def kings_rider():
    """Sent to fetch somebody, and in no mood to be asked whom."""
    f = Fig(123)
    cloak(f, "steel", -.22, 57, .06)
    legs(f, "iron", "leather", cuff="leather", bias=.04)
    coat(f, "iron", 1.06, .04, long=48)
    mail(f, 23, 40, 20, 37); mail(f, 22, 41, 37, 47, "skirt")
    f.cloth("tab", [(27.4, 21), (27, 34), (26.4, 49)], [(36, 21), (36.4, 34), (36.4, 48)], "hair", 2.2, .1, bias=.08, hem="steel")
    f.art(29, 25, "a.c.e\naccee\nabcde\n.bcd.", GOLD, "badge")
    belt(f, [(24, 35.6, 1.4), (31, 37.4, 1.5), (38.4, 35.6, 1.4)], studs=((31, 37),))
    fore(f, (39.4, 21.6), (46.4, 26.4), (45.2, 31), "iron", .96, cuff="steel", r=2.4, bias=.06, cbias=-.12)
    held(f, "sword")
    closed(f, "leather")
    arm(f, "arm", (20.8, 22), (15, 30), (17.6, 37.4), "iron", 1.06, bias=.0)
    f.limb("vam", [(15.6, 32, 2.7), (17.2, 36.6, 2.3)], "steel", ("arm",), bias=-.18)
    hang(f, 18.4, 40, "leather")
    f.limb("mantle", [(20, 23.6, 2.8), (25, 20.6, 3), (31.4, 21.6, 2.4), (38.4, 21, 2.8)], "steel", (), bias=-.14)
    f.dot(27, 22, HEX["gold"][5]); f.dot(28, 22, HEX["gold"][7])
    f.limb("coif", [(31, 14, 5.8), (31, 19, 6.4)], "iron", (), bias=.0, gain=.8)
    mail(f, 24, 40, 9, 24, "coif")
    face(f, 29, 7, "skin")
    f.art(26, 0, """
......46.....
.....3456....
....334566...
...33445566..
..2334455666.
.223344555666
.2233445556667
.1111222333444
.223....46....
.223....46....
.223....46....
.22...........
..22..........
""", keys("steel"), "helm")
    return f


def lore_reader():
    """Reads the doors before anybody opens them."""
    f = Fig(125)
    cloak(f, "gold", -.26, 57, .1)
    f.cloth("robe", [(24, 26), (19.4, 43), (15, 60)], [(38.6, 26), (42, 43), (45.4, 60)], "hair", 6, .1, bias=.02, hem="gold", sway=.3)
    f.limb("body", [(30.4, 22, 6.4), (31, 28, 6.6), (31.2, 35, 6.2)], "hair", (), bias=.02, gain=.9)
    belt(f, [(24.8, 35, 1.2), (31, 36.8, 1.4), (38, 35, 1.2)])
    f.art(28, 37, "45566\n4kk6 7\n45667\n4kkk7\n34556".replace(" ", ""), {**keys("bone"), "k": HEX["leather"][3]}, "scroll")
    f.limb("roll", [(35, 38, 1.2), (37.4, 44, 1.2)], "bone", (), bias=.1)
    sleeve(f, (39, 23), "gold", "skin", "leather", bias=-.20)
    x, y = fist_at()
    if heroes.KIT.strike:
        f.limb("staff", [(x - 14, y + 6, .8), (x, y, .85), (x + 9, y - 3, .9)], "leather", bias=.12)
        f.limb("fork", [(x + 9, y - 3, 1), (x + 12, y - 7, .8), (x + 15, y - 7, .4)], "gold", (), bias=.02); f.limb("fork", [(x + 9, y - 3, 1), (x + 14, y - 2, .8), (x + 15.4, y - 4, .4)], "gold", (), bias=.10)
        f.art(round(x) + 10, round(y) - 6, ".5.\n567\n.6.", keys("ghost"), "stone", True)
    else:
        f.limb("staff", [(44.4, 13, .9), (44, 61, .8)], "leather", bias=.10)
        f.limb("fork", [(44.4, 14, 1.1), (40, 10, 1), (39.6, 4, .4)], "gold", (), bias=.0); f.limb("fork", [(44.4, 14, 1.1), (48.8, 10, 1), (49.4, 4, .4)], "gold", (), bias=.12)
        f.art(43, 6, ".5.\n567\n466\n.5.", keys("ghost"), "stone", True)
    closed(f, "skin")
    f.limb("arm", [(20.6, 24, 3.8), (15, 32, 3.2), (16, 39, 2.2)], "gold", ("body",), bias=-.24)
    f.lump("hand", 16.4, 41, 2.2, 2, "skin")
    lantern(f, 16.4, 41.6)
    f.limb("mantle", [(19.4, 25, 3.4), (24.6, 21, 3.8), (31.4, 23, 2.8), (38.6, 21.6, 3.2)], "gold", (), bias=-.20)
    f.stroke([(18, 28), (25, 25), (32, 26), (41, 25)], -.3, .5, "mantle")
    f.art(24, 1, """
......2333......
....11233344....
...112233444 4...
..1112233444455..
..111223kkkkk45.
.1112kkkkkkkk4..
.112kkkkkkkkkk4.
.112kkkkkkkkkk..
.112kkkkkkkkkk..
.111kkkkkkkkk...
.1112kkkkkkkk...
..1112kkkkkk....
...1112kkkk.....
""".replace(" ", ""), {**keys("gold"), "k": "150a0c"}, "hood")
    face(f, 29, 6, "skin")
    f.art(28, 12, "..34.k44..\n.33445566.\n.33445566.\n..3445566.\n..334455..\n...34455..\n...3345...\n....345...\n.....4....", {**keys("corpse"), "k": "1a0c10"}, "beard")
    f.art(29, 9, ".gggg.ggg\n.g.w.g.wg", {"g": HEX["gold"][5], "w": HEX["ghost"][7]}, "specs")
    return f


def old_digger():
    """Has buried everyone he started with."""
    f = Fig(127)
    legs(f, "leather", "black", cuff="fur", bias=-.10)
    chest(f, "tan", w=1.04)
    f.limb("vest", [(25, 21, 3.4), (25, 28, 3.6), (25.6, 35, 3.2)], "fur", (), bias=-.04); f.limb("vestf", [(37.4, 21, 2.6), (37.8, 28, 2.6), (37, 35, 2.6)], "fur", (), bias=.10)
    f.cloth("skirt", [(24, 36), (22, 42), (22, 47)], [(38, 36), (40, 42), (40, 46)], "fur", 4, .1, bias=-.02, ragged=.16)
    belt(f, [(24, 35.6, 1.5), (31, 37.4, 1.6), (38, 35.6, 1.5)], studs=((28, 37), (35, 37)))
    f.limb("strap", [(24, 20, 1.1), (31, 28, 1.2), (38, 35, 1.1)], "leather", (), bias=.10)
    for k, (x, r) in enumerate(((26, "bone"), (29, "steel"), (36, "gold"))):    # what he kept
        f.dot(x, 39, HEX["leather"][5]); f.art(x - 1, 40, ".6.\n567\n.5.", keys(r), "keep%d" % k)
    neck(f, "tan", w=1.05)
    fore(f, (39.8, 21.6), (46.8, 26.4), (45.2, 31.2), "tan", .98, cuff="leather", bias=.06)
    held(f, "shovel")
    closed(f, "tan", bias=.04)
    arm(f, "arm", (20.2, 22), (14.4, 30), (17.4, 38), "tan", 1.12, bias=.02)
    f.limb("wrap", [(15.4, 33, 2.6), (17, 37.4, 2.2)], "bone", ("arm",), bias=-.06)
    hang(f, 18.4, 40.6, "tan", bias=.02)
    face(f, 29, 6, "tan")
    f.art(27, 12, "33.44k55...\n3344556667.\n334455666 7.\n.3344556667\n.334455666.\n..34455666.\n..3344556..\n...344556..\n....3455...\n.....45....\n.....4.....".replace(" ", ""), {**keys("corpse"), "k": "1a0c10"}, "beard")
    f.art(26, 1, "....33445....\n...2334455...\n..223344555..\n.22233444555.\n1122233444556\n11kkkkkkkkkk6\n.33..........\n.33..........\n.34..........\n.34..........\n.33..........", {**keys("leather"), "k": "120a0c", **{}}, "cap")
    return f


def outfitter():
    """Will sell you rope. Will sell you what is on the end of it."""
    f = Fig(129)
    f.lump("pack", 16.4, 28, 8, 11, "leather", .06, bias=-.04)
    f.limb("roll", [(9.6, 15.4, 3.2), (16, 14.4, 3.4), (23, 15, 3.2)], "red", (), bias=-.04); f.lump("rollend", 9.4, 15.6, 2, 3, "red", bias=.06)
    for y in (24, 31):
        f.stroke([(8.4, y), (24, y + 1)], -.34, .5, "pack")
    f.limb("rope", [(11, 27, 1), (15, 33, 1), (20, 29, 1), (15.6, 23.6, 1), (11, 27, 1)], "bone", (), bias=.0, line=1)
    f.limb("pan", [(9, 36, 2.6), (12, 38, 2.6)], "iron", (), bias=.10)
    legs(f, "leather", "leather", cuff="fur", bias=-.08)
    coat(f, "moss", 1.04, -.02, skirt="moss", long=46)
    f.cloth("apron", [(27, 25), (25.4, 36), (25, 48)], [(37, 25), (39, 36), (38.6, 47)], "leather", 2.4, .1, deep=.2, bias=.04)
    f.limb("strap", [(25.4, 19.6, 1.1), (26.4, 28, 1.1)], "fur", (), bias=.10); f.limb("strap", [(37, 19.6, 1.1), (37.4, 28, 1.1)], "fur", (), bias=.18)
    belt(f, [(24, 35.4, 1.5), (31, 37.2, 1.6), (38.4, 35.4, 1.5)], studs=((31, 37),))
    for x, r in ((26, "leather"), (30, "red"), (34, "teal")):
        f.lump("pch%d" % x, x + 1, 41, 1.8, 2.4, r, bias=.10)
    fore(f, (39.4, 21.8), (46.4, 27), (45.2, 31.2), "moss", .94, cuff="leather", bias=.06, cbias=.06)
    x, y = fist_at()
    lantern(f, x + .2, y + 2.6)
    closed(f, "skin")
    arm(f, "arm", (20.8, 22.4), (15.6, 30), (20.6, 36.4), "moss", 1., bias=-.02)
    f.lump("hand", 22.4, 37.4, 2.3, 2, "skin", .2)
    f.limb("scarf", [(25.4, 19.8, 2.2), (31, 21.4, 2.2), (37, 19.6, 2)], "red", (), bias=-.04)
    neck(f, "tan")
    face(f, 29, 6, "tan")
    f.art(29, 12, ".hhkkkhh..\n..h.....", {"h": HEX["hair"][1], "k": "1a0c10"}, "beard")
    f.art(26, 1, "....34455....\n..223445566..\n.2233445566..\n1122334455666\n112233445556677\n.kkkkkkkkkkkkk\n.hh.........\n.hh.........\n.hh.........\n..h.........", {**keys("moss"), "k": "0a0f0c", "h": HEX["hair"][1]}, "cap")
    return f


def hooded(f, ramp, skin="skin", kind=MAN):
    """A deep hood with half a face in it."""
    f.art(24, 1, """
......2344......
....12334455....
...1223344556...
..11223344555 6..
..112233kkkk56..
.112233kkkkkkk5.
.11223kkkkkkkk5.
.1122kkkkkkkkk5.
.1122kkkkkkkkk..
.1122kkkkkkkk...
.11122kkkkkkk...
..11122kkkkk....
...11122kkk.....
""".replace(" ", ""), {**keys(ramp), "k": "0c090c"}, "hood")
    for j, row in enumerate(kind.strip("\n").splitlines()):
        for i, ch in enumerate(row):
            if ch != "." and (i + j > 2):
                c = {**keys(skin), "k": "120a0c", "w": "e8dcb8", "R": HEX["red"][3]}[str(max(0, int(ch) - (1 if j < 3 or i < 3 else 0))) if ch.isdigit() else ch]
                f.dot(29 + i, 6 + j, c, "head")


def rival_looter():
    """Here first, and means to be here last."""
    f = Fig(131)
    cloak(f, "moss", -.10, 55, .2)
    legs(f, "black", "leather", cuff="fur", bias=.08)
    coat(f, "leather", 1., -.02, long=47)
    f.stroke([(31.6, 20), (31.4, 36)], -.34, .45, "body")
    for y in (23, 26, 29, 32):
        f.limb("lace", [(29.6, y, .4), (33.4, y + 1, .4)], "bone", (), bias=.05, line=0)
    f.limb("strap", [(24.6, 20, 1.1), (31, 28, 1.2), (37.6, 35.4, 1.1)], "fur", (), bias=.12)
    belt(f, [(24.6, 35.4, 1.5), (31, 37.2, 1.6), (38, 35.4, 1.5)], studs=((31, 37),))
    f.cloth("sash", [(33, 37), (33, 43), (32.4, 49)], [(37, 37), (38.4, 43), (36, 48)], "red", 1.4, .1, bias=.0, ragged=.2)
    f.limb("knife", [(27, 38, 1.2), (25.6, 45, .7)], "iron", (), bias=.12); f.dot(27, 37, HEX["gold"][6])
    fore(f, (39.4, 21.8), (46.4, 26.6), (45.2, 31.2), "leather", .92, cuff="iron", bias=.06)
    held(f, "pick")
    closed(f, "skin")
    arm(f, "arm", (20.8, 22.4), (15, 30.4), (16, 38.4), "leather", 1., bias=.0)
    bracer(f, "bracer", (15, 32.6), (16, 37), "iron", 2.5, ("arm",))
    hang(f, 16.4, 40.6, "skin")
    lantern(f, 16.4, 41.6)
    f.limb("mantle", [(19.6, 25, 3), (24.6, 21, 3.4), (31.4, 22.6, 2.6), (39, 21.8, 3)], "moss", (), bias=-.04)
    f.stroke([(18, 27.6), (25, 24.4), (31.4, 25.4), (41, 24.6)], -.3, .5, "mantle"); f.dot(31, 23, HEX["gold"][6]); f.dot(32, 23, HEX["gold"][5])
    hooded(f, "moss")
    f.art(28, 13, "..hhkkhh.\n...hJJJh.\n....hJJ..", {"h": HEX["hair"][1], "J": HEX["hair"][2], "k": "120a0c"}, "beard")
    return f


def scavenger():
    """Goes in after the others have come out."""
    f = Fig(133)
    f.lump("sack", 15, 30, 9, 10.6, "fur", .2, bias=-.02)
    f.stroke([(8, 26), (14, 24), (22, 27)], -.3, .5, "sack"); f.stroke([(12, 33), (18, 38)], -.26, .5, "sack"); f.stroke([(10, 30), (16, 29)], .2, .5, "sack")
    f.limb("tie", [(18.6, 21, 1.6), (22, 20, 1.8)], "bone", (), bias=.0)
    f.art(4, 21, "..5.\n.456\n4566\n.45.\n.4..", keys("gold"), "cup"); f.limb("cand", [(9, 20, .8), (12.6, 12, .8)], "gold", (), bias=.02)
    legs(f, "fur", "leather", cuff="bone", size=.86, bias=-.10)
    coat(f, "leather", .96, -.08, long=48)
    for x, y, r in ((28, 26, "moss"), (34, 31, "red"), (27, 41, "fur"), (36, 43, "steel"), (31, 45, "moss")):    # patches
        f.poly("patch%d" % x, [(x - 2, y - 2), (x + 2.6, y - 1.6), (x + 2.2, y + 2.4), (x - 2.2, y + 2)], r, .42)
        for dx, dy in ((-3, -2), (3, -2), (-3, 2), (3, 2)):
            f.dot(x + dx, y + dy, HEX["bone"][5])
    f.limb("rope", [(24.6, 35.4, 1.1), (31, 37, 1.2), (38, 35.4, 1.1)], "bone", (), bias=-.02)
    f.limb("rope", [(33, 37, .8), (34, 42, .7), (33, 45, .5)], "bone", (), bias=-.02)
    fore(f, (39, 22), (46, 27), (45.2, 31.4), "leather", .82, bias=.02)
    f.limb("wrap", [(46, 28, 1.9), (45.4, 30.4, 1.7)], "bone", (), bias=-.06)
    held(f, "dagger")
    closed(f, "skin", bias=-.04)
    arm(f, "arm", (21, 22.6), (17, 30), (22, 25), "leather", .92, bias=-.04)
    f.lump("hand", 22.4, 24, 2.3, 2.2, "skin", bias=-.02)
    f.limb("mantle", [(22, 23, 2.6), (26, 21, 3), (31.4, 22.6, 2.4), (38.4, 21.8, 2.8)], "fur", (), bias=-.06)
    hooded(f, "fur", "tan")
    f.art(29, 12, "..rRRSSr.\n.rrRRSSS.\n..rrRRS..\n...rrR...", {"r": HEX["red"][1], "R": HEX["red"][2], "S": HEX["red"][4]}, "scarf")
    return f


def sealkeeper():
    """Shuts what others open."""
    f = Fig(135)
    cloak(f, "stone", -.10, 58, 0)
    f.cloth("robe", [(24, 26), (19.4, 43), (15.6, 60)], [(38.6, 26), (42, 43), (45.4, 60)], "stone", 6, .1, bias=-.02, hem="steel", sway=.3)
    f.limb("body", [(30.4, 22, 6.6), (31, 28, 6.8), (31.2, 35, 6.4)], "stone", (), bias=.0, gain=.88)
    f.cloth("stole", [(27.4, 22), (28, 38), (27, 54)], [(30, 23), (31, 38), (30.6, 54)], "black", 1, .1, bias=.12, hem="gold"); f.cloth("stole", [(33.4, 23), (33, 38), (33.6, 54)], [(36, 22), (36, 38), (37.4, 53)], "black", 1, .1, bias=.2, hem="gold")
    f.limb("rope", [(24.8, 35, 1.2), (31, 36.8, 1.4), (38, 35, 1.2)], "bone", (), bias=.0)
    for k, x in enumerate((26, 29, 35)):                         # seals she has kept
        f.dot(x, 38, HEX["bone"][4]); f.art(x - 1, 39, ".5.\n5k6\n.6.", {**keys("red" if k == 1 else "gold"), "k": "1f0d0c"}, "seal%d" % k)
    sleeve(f, (39, 23), "stone", "skin", "steel", bias=.04)
    x, y = fist_at()
    f.lump("disc", x + 1.6, y - 7, 6.6, 6.8, "stone", bias=.14)
    f.lump("ring", x + 1.8, y - 7, 5, 5.2, "gold", bias=-.04); f.lump("well", x + 1.8, y - 7, 3.9, 4.1, "stone", bias=.0)
    f.art(round(x), round(y) - 10, "..G..\n.G.G.\nG.W.G\n.G.G.\n..G..", {"G": HEX["ghost"][4], "W": HEX["ghost"][7]}, "rune")
    f.art(round(x) - 2, round(y) - 2, "455566.\n3k5k5k6\n.45556.", {**keys("skin"), "k": HEX["skin"][2]}, "fist")
    f.cloth("sleeven", [(18, 22), (13, 32), (12, 44)], [(26, 23), (22, 32), (22, 42)], "stone", 3, .2, bias=-.06, hem="steel")
    f.lump("hand", 21, 40.6, 2.2, 1.9, "skin", .2, bias=-.04)
    f.limb("mantle", [(19.6, 25, 3.2), (24.6, 21, 3.6), (31.4, 23, 2.6), (39, 21.8, 3)], "stone", (), bias=.02)
    f.stroke([(18, 27.6), (25, 24.6), (31.4, 25.8), (41, 24.8)], -.3, .5, "mantle"); f.art(30, 22, ".cd.\nbkke\n.de.", {**GOLD, "k": "1f0d0c"})
    hooded(f, "stone", "skin", WOMAN)
    return f


def varashi():
    """Green, scarred, patient. Teaches by hitting."""
    f = Fig(137)
    cloak(f, "red", -.10, 55, .12)
    legs(f, "iron", "leather", cuff="fur", bias=.02)
    f.limb("body", [(31, 20, 6.2), (31.2, 24.6, 7.2), (31.2, 30, 5.2), (31, 36, 6)], "iron", (), bias=.04, gain=.9)
    mail(f, 23, 39, 20, 37)
    f.swell("body", 28, 24, 3.6, 3.2, 0, .02); f.swell("body", 35, 24, 3.2, 3.2, 0, .08)
    f.cloth("skirt", [(25, 36), (23, 42), (22.4, 47)], [(37, 36), (39.6, 42), (40, 46)], "leather", 5, .1, bias=.02, hem="gold")
    belt(f, [(24.6, 35, 1.5), (31, 37, 1.7), (37.8, 35, 1.5)], studs=((27, 36), (35, 36))); f.art(30, 35, ".cd.\nbkke\n.de.", {**GOLD, "k": "1f0d0c"})
    f.limb("gorget", [(26, 19.6, 1.8), (31.4, 21.4, 1.8), (37, 19.4, 1.7)], "gold", (), bias=-.08)
    fore(f, (39.4, 21.4), (46.4, 26.2), (45.2, 31), "moss", .98, cuff="leather", bias=.02)
    held(f, "sword")
    closed(f, "moss", bias=.06)
    arm(f, "arm", (21, 22), (15.4, 29.6), (18, 37), "moss", 1.08, bias=-.02)
    f.limb("pauld", [(17, 25, 2.4), (20, 21.4, 3.4), (24.4, 20, 2.6)], "leather", (), bias=.06); f.dot(20, 21, HEX["gold"][6]); f.dot(23, 20, HEX["gold"][6]); f.dot(18, 24, HEX["gold"][5])
    sword_and_round(f, "red", "red")
    neck(f, "moss", w=.95)
    f.art(26, 0, """
.....hHJ......
....hHHJJ.....
.....RSS......
...hhHJJh.....
..hhHHJJJJ....
.hhHJHJJJJJ...
.hhHJ234455J..
.hhH22344556..
.hh.2kkk4kkk5.
.h532kGk4kGk6.
..5422344 4556.
...412234556..
....112kkk45..
....11b3344b..
.....1123445..
......112344..
.......1123...
""".replace(" ", ""), {**keys("moss"), **HAIR, "J": HEX["hair"][4], "k": "0c0e0a", "G": "ffcf5e", "R": HEX["gold"][4], "S": HEX["gold"][6], "b": HEX["bone"][7]}, "head")
    for x, y in ((35, 5), (36, 7), (36, 10), (35, 11)):          # the scar
        f.dot(x, y, HEX["pale"][5])
    f.dot(28, 11, HEX["gold"][6])
    return f


def vergevil():
    """Fair, young and rusting. Nobody told him the war was over."""
    f = Fig(139)
    cloak(f, "moss", -.10, 55, .16)
    legs(f, "fur", "leather", cuff="fur", bias=-.04)
    coat(f, "moss", 1., .0, long=47)
    f.limb("mailneck", [(26.4, 20.4, 2.6), (31.4, 23, 3), (36.6, 20.4, 2.4)], "iron", (), bias=.06); mail(f, 23, 40, 18, 28, "mailneck")
    f.stroke([(31.6, 26), (31.4, 36)], -.34, .45, "body")
    belt(f, [(24.6, 35.4, 1.5), (31, 37.2, 1.6), (38, 35.4, 1.5)], studs=((31, 37), (27, 36)))
    fore(f, (39.4, 21.6), (46.4, 26.4), (45.2, 31), "moss", .92, cuff="iron", r=2.3, bias=.06)
    held(f, "sword")
    closed(f, "skin")
    arm(f, "arm", (21, 22.2), (15.4, 30), (18, 37), "moss", 1.02, bias=-.02)
    sword_and_round(f, "moss", "leather")
    neck(f, "skin")
    face(f, 29, 6, "skin", k="24140f")
    f.art(26, 1, """
....bccde....
..bbccdddee..
.abbcdcddeeee
.abbccddcdeef
.abbcc....de.
.abbc........
.abc.........
.abbc........
.abbc........
..abbc.......
..aabc.......
...abb.......
""", {"a": HEX["gold"][2], "b": HEX["gold"][3], "c": HEX["gold"][4], "d": HEX["gold"][5], "e": HEX["gold"][6], "f": HEX["gold"][7]}, "hair")
    f.art(30, 14, "b.bcd.c\n.bbccd.\n..bcd..", GOLD, "beard")
    return f


def odrun():
    """Seven fingers, fifty-eight years, and some of those dead."""
    f = Fig(149)
    legs(f, "leather", "leather", cuff="fur", bias=-.02)
    coat(f, "bone", .94, -.16, long=48)
    for a, b in (((26, 21), (24.6, 46)), ((28.6, 21), (28, 47)), ((31.4, 22), (31.6, 47)), ((34.2, 21), (35.4, 46)), ((36.8, 21), (39, 45))):
        f.stroke([a, b], -.26, .45, "body"); f.stroke([a, b], -.26, .45, "skirt")
    belt(f, [(25, 35.4, 1.4), (31, 37, 1.6), (37.6, 35.4, 1.4)], studs=((28, 36), (35, 36))); f.art(30, 35, ".cd.\nbkke\n.de.", {**GOLD, "k": "1f0d0c"})
    fore(f, (39, 21.4), (46, 26.4), (45.2, 31), "bone", .84, cuff="red", r=2, bias=-.10)
    held(f, "sword")
    closed(f, "skin")
    arm(f, "arm", (21.2, 22), (15.6, 29.8), (18.6, 36.8), "bone", .92, bias=-.18)
    bracer(f, "cuffn", (17.6, 34.6), (18.8, 37), "red", 2, ("arm",))
    f.art(17, 37, "3455.\n34556\n34.5.\n.3.45\n.3..4", keys("skin"), "hand")
    f.limb("collar", [(26.4, 19.8, 1.9), (31.4, 21.6, 1.8), (36.4, 19.6, 1.8)], "bone", (), bias=-.04); f.stroke([(26, 20), (31.4, 22), (37, 19.8)], -.4, .4, "collar")
    neck(f, "skin", w=.88)
    face(f, 29, 6, "skin")
    f.art(26, 1, """
....34455...
..334455666.
.23344556667
.2334455.566
.2334.....56
.233........
.23.........
.233........
..23........
""", {**keys("iron")}, "hair")
    f.art(38, 14, "56...7\n..5667\n....56", keys("bone"), "pipe"); f.dot(43, 13, "ee7034")
    return f


ALL = {f.__name__: f for f in (
    smith, alehouse_keeper, goldsmith, hedge_witch, blood_sorceress, veiled_buyer, unveiled_buyer, bonesetter, chamberlain, digger,
    fence, figurine_collector, gang_leader, hollow_boy, hollow_child, hollow_elder, lore_reader, old_digger, outfitter, rival_looter,
    scavenger, sealkeeper, varashi, vergevil, odrun)}
ALL["king's_rider"] = kings_rider
