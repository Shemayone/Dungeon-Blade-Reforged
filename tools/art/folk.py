"""The people of the camp in the manner of `heroes.py`: grown heavy, scarred
and particular, each lit by the fire they work at."""
import heroes
from heroes import (Fig, GOLD, HAIR, HEX, arm, belt, bracer, chest, closed, fist_at, fore, hang, keys, leg, neck, shoe,
                    sleeve)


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


ALL = dict(smith=smith, alehouse_keeper=alehouse_keeper, goldsmith=goldsmith, hedge_witch=hedge_witch)
