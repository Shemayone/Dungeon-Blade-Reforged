"""The first two of the unquiet dead. The walker folds into loose
bones. The shambler brings both hands together for its grab.
"""

from bestiary import CLAW, RIBS, SKULL, Creature, bones, mirror, strip_poses, tint

FOOT = """
iIIi
.Iiiw
.iIIiii
wIIFIFIIii
wiiIiiIiIii
"""


def walker(pose):
    if pose == 3:
        return bones()
    f = Creature()
    reach = pose == 2
    x = 5 if reach else 0
    y = (0, 1, 3)[pose]
    f.bone((32, 35), (41, 44), (40, 56), far=True)
    f.stamp(39, 56, FOOT)
    f.bone((23, 35), (17, 44), (13, 56))
    f.stroke("Ii", (20, 46), (15, 55))
    f.stamp(12, 56, FOOT)
    f.stamp(20, 31, """
        .IIi.iiIiii.iIIi
        iFFIiiiiIIiIFIIIi
        iIIiIIIIIIIiiiIIi
        .iIikkwIIiwkwiIi
        ..iIIiwiIiwiiIi
        ...wiIIiIiiIiw
    """)
    f.stamp(16, 33, """
        ....wWlllllWWwwOGGow
        ..wWwwWwwWwwWwwoOOoww
        .rrRppRRrRrRRRrrrRrr
        rRRrrrRrrRrpRrr..rRr
        rr..rrRr.RpRrrr...rr
        r...rRr..RpRrrr
        ....rr...RRRr.r
        ....r....rRr
        .........rR
        .........r
    """)
    if reach:
        f.bone((39, 21), (44, 27), (49, 25), far=True)
        f.stamp(47, 24, tint(CLAW, "FI", "Ii"))
    else:
        f.bone((34, 20+y), (42, 30), (44, 27+y), far=True)
        f.stamp(43, 26+y, CLAW)
    f.stamp(18+x, 15+y, RIBS)
    f.stamp(25+x, 4+y, SKULL)
    f.stamp(30+x, 16+y, "iIFIIi\n.iiii")
    f.stamp(18+x, 15+y, "rRRrrr\nrppRRRRrrr\nrRRrrRRRRRr\n.rrr..rrrrRrr\n...r.....rrrRRr")
    if reach:
        f.bone((23, 18+y), (36, 20), (48, 16))
        f.stamp(47, 14, CLAW)
    else:
        f.bone((19, 18+y), (13, 30+y), (19, 38+y))
        f.stamp(17, 37+y, CLAW)
        f.stamp(12, 29+y, "wOOOow\nwoGGow\n.wwww")
    return f


BELLY = """
...........qqqQQQQqq
.......qqQQhhhhhQQQQqqqq
.....qQhjjhhhQQQQQQQhhQQQq
...qqQhhQQQhhhhhhhhhQQQhhQQq
..qQhjjhhQQQhhhjhhhhhQQQQQQQq
.qQhjjhhQqQQQQQQQQQQQQQhhhhhQq
qQhhhhhQqqqQQQQqqqqQQqqQhjjhhQ
QhhhhQQqqQhhhhhQQQQqqqQhhhhhQQ
QhQQQqqqQhhhjhhhhhhhQQqqqQQQqq
QQqqqqqQhhhjjjjhhhhhQQQQQQQhQq
qqqqqqqQhhhjjjjjhhhhhQQhjjhhQQq
.qqqqqQhhjjjjjjjjhhhhhhhhhQQQqq
..qqqqQhhjjjjjhhhhrRhhhhhQQQqqq
...qqqQhhhhhhhhhrRrhhhQhhhhhQQq
....qqQQhhhhhhhRrrhhhhhQQQQQQqq
....qqQQQhhhhhrRrhhhhhQQhQQQqqq
....qqqQQQhhhrrhhhhhhQQQQQQqqq
.....qqqqQQQQrhhhhhhQQQQQQqqq
......qqqqqqrQQQQQQQQQqqqqqq
.......qqqqqqqqqqqqqqqqqqqq
"""

SUNKEN = """
.....qqQQQQq
...qQhhhhhhhQq
..qQhhjjjhhhhQQ
.qQhhhhhhhhQQQQ
qQhhhQQQhhQqqqQq
qQhhQqqqQhQkkkQQ
qqQhkkYkQhQQpkQq
.qQQqqqqhQqQqqQq
..qQhQhhQqqqhhQq
..qqQhhhrkkkrrhq
...qQhqrFkkFkkr
...qQQhrkrRrkkq
....qqQhQqqqqq
.....qqqQQQQQq
"""


def shambler(pose):
    f = Creature()
    grab = pose == 2
    x, y = ((0, 0), (0, 1), (6, 3), (0, 4))[pose]
    hand = tint(CLAW, "iIF", "Qhj")
    f.stroke("kQhhQQqqk", (32, 36), (39, 46), (39, 57))
    f.stroke("kQhhhQQqqk", (19, 36), (14, 45), (11, 57))
    for a in (9, 36):
        f.stamp(a, 55, "qQhQq\nqQQQQq\nqQQhhQQq\nqQhhhQhhhQQq\nqqQhQhQhQQQqq\n.qqqqqqqqqqq")
    f.stamp(11, 34, """
        .....wWWwwwwwWWWwwwww
        ....WllLLllWwwWlLLlWwwww
        ...wwwwwWWWWwwwWWwwwwwww
        ..WllWlww1BaaBbwwWllWwww
        .WllWWw11BBaBBbb1wWWWwww
        wWWww.1BaaBBaaBBbbbwWwwww
        wWw..1BaBBbaaBbBbbbbbww.ww
        ww...1aBBb.bbBbb..bBbw...w
        w....bBb...bBbb...bbbw
        .....bb....bb......b
    """)
    if grab:
        f.stroke("kQhhQQqqk", (36, 23), (46, 26), (50, 23))
        f.stamp(47, 21, hand)
    else:
        f.stroke("kQhhQQqqk", (35, 22+y), (44, 33+y), (43, 40+y))
        f.stamp(41, 39+y, hand)
    f.stamp(9+x, 16+y, BELLY)
    f.stamp(23+x, 7+y, SUNKEN)
    f.stamp(11+x, 17+y, "wWlLWw\nlWWwwwWw\nWww..wwWWwww\n.....wwwwwwwww\n...........WlWWWW\n...............wwWWWW")
    if grab:
        f.stroke("kQjhhhQQqqk", (19, 24), (32, 31), (46, 31))
        f.stamp(44, 29, hand)
    else:
        f.stroke("kQjhhhQQqqk", (14, 22+y), (9, 33+y), (12, 43+y))
        f.stamp(6, 35+y, "wWlWWwwww\nwlLWWWwww\nwwwwwwwWw")
        f.stamp(6, 42+y, mirror(hand))
    return f.down() if pose == 3 else f


CREATURES = {
    "bone_walker": strip_poses(walker),
    "shambler": strip_poses(shambler),
}
