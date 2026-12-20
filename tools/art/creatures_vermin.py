"""The vermin of the barrows and the copper-green grave mold.

The swarm, fungus and pack remain low or porous so their tile is legible.
"""

from bestiary import Creature, strip_poses, tint

RAT = """
..............wWWw
.....wwwwww..wfDDw
...wWlllllWWwwfdw
..wWllLLllllWWWWww
.wWlllWWWWllWWWlWw
wWlWwwwwwwwWWkwkppw
wWWwWlllWWwwwwWwwwwww
WWwwWWWllllWWwwwlLlllf
wwwwwwwwwwwwwwIiiIIIw
.wfff.........wff.F
...dddf.........ddf
"""
FUR = ("WlL", "123", "wWi", "V23", "WlL", "K12", "WlL")


def rats(pose):
    f = Creature()
    for i, (x, y) in enumerate(((15, 23), (29, 28), (7, 33), (20, 38),
                                (35, 41), (14, 48), (32, 50))):
        if pose == 3:
            if i < 4:
                continue
            y += 1
        elif pose == 2:
            x += (0, 9, 3, 5, 4, 1, 2)[i]
            y -= (1, 13, 0, 6, 9, 0, 3)[i]
        elif pose == 1:
            y += -1 if i % 2 else 1
        f.stroke("wf", (x+3, y+7), (x-3, y+9), (max(2, x-10), y+5), (max(3, x-8), y+3))
        rat = tint(RAT, "WlL", FUR[i])
        if pose == 3:
            rat = tint("\n".join(reversed(rat.strip().splitlines())), "pD", "kf")
        f.stamp(x, y, rat)
        if pose == 2 and i in (1, 4):
            f.stamp(x+16, y+7, "lllwww\nFkkkF\nkrrr\n.wwww")
    return f


CARAPACE = """
...........qqqqqqqq
........qqqQQhhhjhhQQq
.......qQhjjjhhhhhhhhQQq
.....qqhjjhQQQQQQQhhhhhQQq
....qQjhhQqqqQQQQQQQhhhhhQq
...qhhQQqQQQhhhhhhhhQQhhhhhQ
..qQhQqqQhhjjjjjhhhhhQQQhhhhQ
.qQhQqQhjjjJJjhhhhhhhQqQhhhhhq
.qhQqQhjjJJjihhhQQQQQqqqQhhhhh
qQQqQhhjjjhhQQQQqqqqqqqqQhhhhQ
qQqQhhhjjhQQqqqqqQQQQQQqQhhhQq
qQqQhhhhQQqqqqQQQhhhhhQQqhQQq
qqqQQhhQqqqQQQhhhhhhQQqqQhQqq
qqqQhhQqqQQhhhhhQQQQqqqQQQqq
qqqqQQqqQhhhhQQQqqqqqqQQqqq
.qqqQqqQhhhQqqqqqqQQQQqqqq
.qqqqqQhhQQqqqqQQQQqqqqq
..qqqqQQqqqqQQQqqqqqqq
....qqqqqqqqqqqqqqq
"""
JAW = """
......qQQQQQQqq
....qQhhhhhhQQQq
..qQhhhQQQQQhhQQq
.qQhhQqqqqqQQhhQQq
.QhQQqqwOOwqQhhQqq
qQhQqqOGGpOoQhQQq
qQQqqwOrrowqQQqq
qQqqqqwwwwqqqqq
qqQQQQqqqqqqq
.qqqqqqqqqq
"""


def beetle(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (3, -3), (0, 10))[pose]
    if pose == 3:
        for i in (13, 23, 33, 42):
            f.stroke("qQq", (i, 51), (i-4, 37), (i+2, 33))
        f.stamp(9, 42, "\n".join(reversed(CARAPACE.strip().splitlines())))
        f.stamp(35, 48, tint(JAW, "OGp", "kwq"))
        return f
    for a in (15, 26, 34):
        f.stroke("1Q1", (a, 44), (a+6, 41), (a+12, 55))
    f.stamp(6+x, 28+y, tint(CARAPACE, "QhjJ", "qBX4"))
    f.stamp(29+x, 32+y, JAW)
    f.stroke("q2q", (42+x, 37+y), (49, 26+y), (56, 23+y))
    f.stroke("q2q", (39+x, 36+y), (45, 22+y), (50, 20+y))
    for a, b in ((54, 22), (48, 19)):
        f.stamp(a, b+y, ".OOO\nOGOo\n.oo")
    for a, b, u in ((15, 10, 4), (23, 20, 14), (31, 36, 38)):
        f.stroke("kQhQqk", (a+x, 46+y), (b, 42+y), (u, 57), (u+3, 56))
        f.stamp(b-1, 41+y, "GOo\nOoo")
    high = 8 if pose == 2 else 0
    f.stroke("kOGlwk", (43+x, 40+y), (52, 45+y), (58, 41+y+high), (59, 37+y+high))
    f.stroke("kOGlwk", (42+x, 38+y), (49, 34+y), (57, 34+y-high), (59, 38+y-high))
    return f


ABDOMEN = """
........iIIIIIIi
.....iIIFFFFFFFFIIi
....iIFFF4444444FFIIi
...iIFF4444444444FFIIi
..iIFF444FFFF44444FFIIi
.iIFF44FIiiiiIF444FFIIIi
iIFFF4IikkkkkiIF44FFIIIi
iIFF4FIkkIIkkkIF4FFFIIIi
iIFF4FIkkIIikkIF4FFIIIii
iIFFFFFiikkkiIF4FFIIIii
iIFFFFFIikkkiIF4FFIIiii
.iIFFFFFIFiFIF4FFIIiiii
.iiIFFFFF444FFFFIIiiiww
..iiIIFFFFFFFFFIIiiiww
...iiiIIIIIIIIIiiiww
.....wiiiiiiiiiww
.......wwwwww
"""
SPIDER = """
.....iIIIIIIIi
...iIFF44FFFFIIi
..iIF4FFIIIIIFFIi
.iIFFFIIiiiiiiIIIi
iIIIiiiikkkkkkiIIi
IIiiiikkrpkrpkkIIi
IIiikkpkrPkrPkpkIi
iiiwkkPkrrkrrkPkii
iwwiwkkkkkkkkkkwi
wwiFIIiwiIIiwiIIi
.iFFFiirrrrriiIIi
.iFIiiwwrrrwwiIIi
..IIIiwwwwwwiIIi
..iiiw......wii
"""


def spider(pose):
    f = Creature()
    if pose == 3:
        for i in (12, 22, 32, 42):
            f.stroke("kiIik", (i, 55), (i+7, 34), (i+11, 42))
        f.stamp(9, 43, ABDOMEN)
        f.stamp(31, 46, tint(SPIDER, "rpP", "kw1"))
        return f
    x, y = ((0, 0), (1, 1), (4, -6))[pose]
    for a, b, c in ((10, 26, 6), (19, 20, 13), (42, 19, 49), (49, 23, 58)):
        f.stroke("kIiww", (30+x, 39+y), (a, b+y), (c, 53))
    f.stamp(10+x, 26+y, ABDOMEN)
    f.stamp(30+x, 34+y, SPIDER)
    for i, (a, b, c) in enumerate(((7, 32, 4), (17, 36, 13), (25, 29, 23), (51, 29, 56))):
        foot = 37 if i == 3 and pose == 2 else 58
        f.stroke("kFIik", (31+x, 43+y), (a, b+y), (c, foot-6))
        f.stroke("Ii", (c, foot-6), (c+(-2 if i < 3 else 3), foot))
        f.stamp(a-2, b+y-2, ".IFII\nIFFIi\niiiri\n.rrr")
    f.stamp(37+x, 42+y, "iFi...IFi\n.Ii...Ii\n..i...I")
    if pose == 2:
        f.stamp(41, 38, "j.....j\n.h...j\n..j\n..h\n..j")
    return f


def mold(pose):
    f = Creature()
    for x, y in ((6, 38), (19, 27), (34, 36), (46, 34), (24, 46), (11, 49), (41, 47)):
        f.stamp(x, y, "....QhQ..Q\n..QhjjhQQhQ\n.QhjhhhhhQQQ\nQhhhQQhQhhQhQ\n.QQQqQQQQQqQ\n..qqq.qqqqq")
    if pose != 3:
        for x, y in ((15, 33), (22, 24), (28, 32), (33, 19), (39, 39), (46, 29)):
            f.stroke("QhQ", (x-2, y+12), (x+pose, y))
            f.stamp(x-3+pose, y-2, "..OOo\n.OGGOo\nOGDDDOo\nooooooo\n.ihihi")
            if pose == 2:
                f.stamp(x-5, y-9, "..h....h\nO...G..j\n..j...h\n.....O")
    return f


JAR = """
......oOOOGGGOOO
.....oOGGGOOOOoo
......oOOooooww
...oOGw.owo.wooOo
..oODOw....woooOOoo
.oODDDOo...owooOOOoo
oOODDOOw..wOooOOOOoo
oOOOOOOOowoOOOOOOooo
oOOooooooooooooooooo
oGGGGGGGGGGOOOOOOooo
oOOOoGOOOOOOOooGoooo
oOOoGGGoGGGoGGGOoooo
.oOOOOOOOOOooOOoooo
.oOOoooOooooOoooooo
..oooOoooooOoooooo
...oooooooooooooo
.....wwwwwwwwww
"""
MOTH = """
A.....A
34A.A43
.a4k4a
.3akA3
.a.k.a
"""


def urn(pose):
    f = Creature()
    f.stamp(18, 43, JAR)
    f.stamp(41, 56, "..OOo\n.OOOoo\n.oo..wooo")
    if pose != 3:
        for i, (x, y) in enumerate(((13, 13), (28, 6), (35, 15), (9, 26),
                                    (24, 20), (43, 29), (20, 34), (32, 38), (25, 42))):
            a = x + (10 if pose == 2 else 0) + (i % 3 - 1)*pose
            b = y + (pose if i % 2 else -pose)
            f.stamp(a, b, MOTH if (i+pose) % 2 else ".3..3\n.AkA\n.3k3\n..k")
            f.stamp(a-4, b+4, "3..a\n.A\n....a")
        face = ".3AA3\nA4444A\n4kk4kk\nA33k3A\n.3A4A\n..A3"
        f.stamp(33+pose*6, 24-pose, face)
        f.stamp(14+pose*6, 31-pose*2, face)
    return f


CREATURES = {
    "rat_pack": strip_poses(rats),
    "grave_beetle": strip_poses(beetle),
    "crypt_spider": strip_poses(spider),
    "grave_mold": strip_poses(mold),
    "urn_swarm": strip_poses(urn),
}
