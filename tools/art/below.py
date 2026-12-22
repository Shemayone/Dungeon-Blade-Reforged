"""The people below, and what stands in their two rooms.

The hollow folk come up to a looter's belt: big pale heads, bigger eyes,
and coats that are mostly pockets. The king of the Carrion Court is a ghoul
who stands up straight, in a carver's apron, with a circlet made for a
larger man. His guests are the ghoul of `creatures_dead.py` on its best
behaviour. Portraits are lit from the right, as the others are.
"""

from PIL import Image, ImageDraw

from bestiary import Creature, strip_poses, tint
from creatures_dead import GHOUL, GREY_CLAW
from pixel import Sprite, fit, ground_frames, strip
from structures_tomb import G, pairs

# ---- the hollow folk -----------------------------------------------------

ELDER_HEAD = """
...34JJJ43
..3JJ4JJJJ43
.34J3344JJJ43
.4J3344444JJ4
34J34JJJJJ4J4
3J33JJJJJJJJ4
3J3iJkkJJkkJJ
333iJkYJJkYJJ
.33iIkkJJkkJi
..3iIIJJJIJIi
...iIIJiiJJi
....iiIIIIi
"""
BUN = """
.344
34JJ4
3JJJ4
.334
"""
BOY_HEAD = """
...llLLLLl
..lLLoLLLLLl
.lLLoLLLLLOLl
wllLLLLLLLLLLll
.WwwllllllllllLl
..3iJJJJJJJJi
..iJJkkJJkkJJ
..iJJkYJJkYJJ
..iIJkkJJkkJi
..iIIJJJIJJIi
...iIIJkkJJi
....iiIIIIi
"""
CHILD_HEAD = """
...ooOOOo
..oOOGOOOOo
.oOGOOoOOOOo
.oOOoJJJJOOo
.oOiJJJJJJJo
.oiJkkJJkkJJ
.oiJkYJJkYJJ
..iIkkJJkkJi
..iIIJJIJJIi
...iIIJJJJi
....iiIIIi
"""
COAT = """
......1222222
.....122a22221
....12a2222a221
....1222222222221
...12222a222222a1
...1221222222122221
...122a11111112a221
...12221ooooo12222a1
..122221o1OO1122222a1
..1222a21ooo122222221
..122222222222111122a1
..12a2222222221OO1222a1
.12222111112221oo12222a
.1222a1OoO12222112222221
.12222a1ooo1222222222a221
.1222222111222222122222a1
122a222222222a222122222221
1222222212222222221222a221
12222a22122222a22212222221
122222221222222222122222a1
.1111111111111111111111111
...wWWW.......wWWW
...wWLLL......wWLLL
"""


def _small(head, y0, dye, held, pose):
    """One of them: planted feet, a coat, and something in the near hand."""
    f = Creature()
    bob = (0, 1, 0, 2)[pose]
    x = 20
    coat = tint(COAT, "12aoO", dye)
    f.stamp(x, 37, coat)
    f.stamp(x + 5, y0 + bob, head)
    held(f, x, bob, pose)
    return f.down() if pose == 3 else f


def elder(pose):
    def held(f, x, bob, pose):
        f.stamp(x + 1, 24 + bob, BUN)
        # A clay lamp held up to be looked at, and the trimmer in the other.
        lift = -3 if pose == 2 else 0
        f.stroke("1aa1", (x + 17, 42 + bob), (x + 23, 40 + bob + lift))
        f.stamp(x + 23, 38 + bob + lift, "iJ4\niIJ")
        f.stamp(x + 24, 34 + bob + lift, "oOOOo\n.oOGO\n..oo")
        f.stamp(x + 28, 29 + bob + lift, (".J\n.GJ\nGJG\n.P", "..J\n.GJ\nGJP\n.P")[pose % 2])
        f.stroke("131", (x + 6, 44 + bob), (x + 9, 52 + bob))
        f.stamp(x + 8, 51 + bob, "iJ\n4.4\n3.3\n3")
    return _small(ELDER_HEAD, 26, "vBa1i", held, pose)


def boy(pose):
    def held(f, x, bob, pose):
        # Three rungs of ladder on the far shoulder, and a can with a spout.
        for side in (-12, -5):
            f.stroke("wLo", (x + 9 + side, 24), (x + 4 + side, 60))
        for n in range(3):
            f.stroke("wLo", (x - 2 - n, 31 + n * 10), (x + 4 - n, 31 + n * 10))
        f.stroke("1aa1", (x + 16, 43 + bob), (x + 21, 49 + bob))
        f.stamp(x + 21, 47 + bob, "iJ\niI")
        f.stamp(x + 18, 50 + bob, """
            ..oooo
            .oG..Go......G
            oOOOOGGo...oGo
            oOOOOOGOooOGo
            oOOOOOGOOo
            .oOOOOOo
        """)
        # The rope he has tied himself on with.
        f.stamp(x + 3, 46 + bob, "iIIFIIFIIFIIi\n.iFi\n..Ii\n..iI")
    return _small(BOY_HEAD, 26, "WlLoO", held, pose)


def child(pose):
    f = Creature()
    bob = (0, 1, 0, 2)[pose]
    small = "\n".join(row.strip()[3:21] for row in COAT.strip().splitlines()[4:])
    f.stamp(24, 43, tint(small, "12aoO", "wfdoO"))
    f.stamp(26, 33 + bob, CHILD_HEAD)
    f.stamp(38, 46 + bob, "....l\niJ.l\niIl")
    f.stamp(34, 49 + bob, "oOOOOOo\n.oOOGo\n..ooo")
    return f.down() if pose == 3 else f


# ---- the court -------------------------------------------------------------

APRON = """
....JJ...JJ
....4J...J4
...44JJJJJ44
...4JJJJJJJ4
...4JJJFJJJ4
..34JJJJJJJJ4
..34JJFJJJJJ4
.334JJJJJFJJJ4
.334JJJJJJJJJ4
333oOoOoOoOoOo4
.34JJJJJJJJJJJ4
.34JJJFJJJJFJJ4
.34JJJJJJJJJJJJ4
.34JJJJJJJJJJJJ4
334JFJJJJJJJFJJJ4
334JJJJJJJJJJJJJ4
334JJJJJJJrJJJJJJ4
334JJJFJJrRrJJJJJ4
3344JJJJJJrJJJFJJ4
.3344J44JJ44JJ44J4
"""
CIRCLET = """
G...G....G...G
OG.OGO..OGO.GO
oOGOOOGGOOOGOo
.ooOOOooOOOOo
"""


def king(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (4, 0), (0, 2))[pose]
    for foot, knee in (((19, 58), (22, 48)), ((36, 58), (33, 48))):
        f.stroke("k23321k", (27, 40), knee, foot)
        f.stamp(foot[0] - 3, 56, "..2332\n.233321\n2332k21k\n1..1..1")
    # Shoulders of a man who has carried whole deer.
    f.stamp(15 + x, 17 + y, """
        .....12233333221
        ..122334444333332211
        .12334443333333333221
        1233443333333333332221
        1233433322333332233321
        1233332211233211223321
        .123321..12221..123321
    """)
    f.stamp(19 + x, 20 + y, APRON)
    f.stamp(25 + x, 4 + y, GHOUL)
    f.stamp(26 + x, 2 + y, CIRCLET)
    f.stroke("k23321k", (17 + x, 23 + y), (13 + x, 33 + y), (18 + x, 42 + y))
    f.stamp(14 + x, 40 + y, tint(GREY_CLAW, "", ""))
    if pose == 2:
        f.stroke("k23321k", (35 + x, 23), (43 + x, 27), (47, 24))
        f.stroke("1343", (48, 23), (61, 15))
        f.stamp(45, 21, "wWW\nwWLw\n.wWL")
    else:
        f.stroke("k23321k", (35 + x, 23 + y), (41, 32 + y), (45, 29 + y))
        f.stroke("1341", (47, 27 + y), (53, 11 + y))
        f.stamp(44, 27 + y, "wWW\nwWLw\n.ww")
    return f.down() if pose == 3 else f


def guest(pose):
    """Upright on a stool, napkin tucked in, hands where they can be seen."""
    f = Creature()
    y = (0, 1, 0, 2)[pose]
    f.stamp(16, 46, "wWWWWWWWWWWWWw\n.wLLLLLLLLLLw\n..wW......wW\n..wW......wW\n..wW......wW\n.wW........wW\n.wW........wW")
    f.stroke("k23321k", (23, 45), (36, 46), (38, 58))
    f.stamp(35, 56, "..2332\n.2333321\n23321k21\n1..1..1")
    f.stamp(14, 23 + y, """
        ....1223333221
        ..12334443333221
        .1233443333333221
        1233433333333332
        1234333322333221
        1233332221122221
        1233322211111221
        123332211122221
        123332222333221
        .12333223333221
        .1233322333321
        .1233332333321
        ..12333333321
        ..12333333321
        ..1223333321
        ...122333221
        ...12233321
        ....1222221
    """)
    f.stamp(23, 11 + y, GHOUL)
    # The napkin.
    f.stamp(25, 26 + y, "J4JJJJ4J\n.JJJFJJ4\n.4JJJJJ4\n..JJFJJ\n..4JJJ4\n...JJ4\n....4")
    f.stroke("k2321k", (18, 28 + y), (22, 38 + y), (34, 40 + y))
    # A fork, held correctly.
    f.stroke("13", (36, 40 + y), (43, 33 + y))
    f.stamp(42, 29 + y, "3.4.4\n34344\n.334")
    f.stamp(33, 38 + y, "2332\n12321\n.121")
    return f.down() if pose == 3 else f


# ---- what stands in the rooms ----------------------------------------------

def _board(cloth: bool) -> G:
    g = G()
    g.rect(0, 8, 31, 19, "k")
    if cloth:
        g.rect(0, 9, 31, 17, "F")
        g.hline(0, 31, 9, "Z")
        g.rect(0, 18, 31, 22, "E")
        for x in range(1, 32, 4):               # the folds of the hem
            g.vline(x, 18, 22, "e")
            g.px(x + 1, 22, "k")
        for x, y in ((6, 15), (19, 11), (27, 16)):
            g.part("e.e\n.e", x, y)              # a darn
        g.rect(4, 23, 5, 27, "w")
        g.rect(26, 23, 27, 27, "w")
    else:
        g.rect(0, 9, 31, 17, "L")
        g.hline(0, 31, 9, "n")
        for y in (12, 15):
            g.hline(0, 31, y, "W")
        for x, y in ((9, 10), (22, 13), (4, 16)):
            g.hline(x, x + 3, y, "W")
        g.rect(0, 18, 31, 20, "W")
        g.hline(0, 31, 20, "w")
        for x in (3, 27):
            g.rect(x, 21, x + 2, 27, "W")
            g.vline(x, 21, 27, "w")
    return g


def table() -> list[G]:
    g = _board(False)
    for x in (2, 12, 22):                        # a bowl, a spoon, a cloth
        g.part("""
        .tTTTt.
        tTmnmTt
        tsTTTst
        .tsssT.
        ..ttt..
        """, x, 9)
        g.part("L\nn\nn", x + 7, 11)
        g.part("FFFE\nEEEe", x + 1, 15)
    return [g.shadow()]


def board() -> list[G]:
    g = _board(True)
    g.part("""
    ..H...H...H..
    .HAH.HAH.HAH.
    ..F...F...F..
    ..F...F...F..
    ..E.G.F.G.E..
    ..OGOOGOOGO..
    .....oGo.....
    .....oGo.....
    ....oOOGo....
    """, 9, 1)
    for x in (2, 23):                            # silver plate, two forks
        g.part("""
        .3444.
        342243
        342243
        .3333.
        """, x, 12)
    g.vline(0, 12, 16, "2")
    g.vline(1, 11, 16, "3")
    g.vline(30, 11, 16, "3")
    g.vline(21, 12, 16, "2")
    return [g.shadow()]


def pallet() -> list[G]:
    g = G()
    g.rect(3, 8, 28, 25, "k")
    g.rect(4, 9, 27, 24, "M")
    for x, y in ((5, 10), (9, 23), (15, 24), (21, 23), (26, 11), (4, 17), (27, 19)):
        g.part("P.\n.P", x, y)                   # straw that has got out
    g.rect(5, 11, 26, 23, "Q")                   # a blanket, tucked in
    g.hline(5, 26, 11, "h")
    for x in range(6, 26, 5):
        g.vline(x, 13, 22, "q")
    for y in (15, 20):
        g.hline(6, 25, y, "q")
    g.rect(6, 9, 13, 14, "F")                    # the pillow, and the corner
    g.hline(6, 13, 14, "e")
    g.vline(13, 10, 14, "E")
    g.part("FFFFFF\nEEEEEE", 20, 11)
    return [g.ink().shadow()]


def lamp() -> list[G]:
    g = G()
    g.part("""
    .......%&&
    ......&*..&
    ......&...*
    ..........&
    ..........%
    """, 8, 3)
    g.vline(18, 7, 11, "&")
    g.part("""
    .......H...
    ......HZH..
    ......AHA..
    .......A...
    .tTTTTTt...
    tTsTTTTTTt.
    tTTTTTTTt..
    .tTTTTTt...
    ..ttttt....
    """, 11, 9)
    return [g.ink()]


def skulls() -> list[G]:
    g = G()
    skull = """
    ..iIIIi..
    .iIJJJIi.
    iIJJJJJIi
    iIJJJJJIi
    iIkkIkkIi
    .Ikk.kkI.
    .iIIkIIi.
    ..IiIiI..
    ..i.i.i..
    """
    g.rect(2, 26, 29, 28, "8")                   # the scrubbed stone
    g.hline(2, 29, 26, "4")
    g.part(skull, 1, 17)
    g.part(skull, 22, 17)
    g.part(skull, 11, 18)
    return [g.ink().shadow()]


WRAPPED = """
................................
.........eEe....................
........EwwwE...................
.......eEEEEEe..................
......eEFFFEEEe.................
.....eEFFFFFEEEe................
.....eEFFFFEEEEe................
.....eEFFFEEEEee................
......eEEEEEEee.................
.....wwwwwwwwwww................
....eEEFFFFEEEEEe...............
...eEFFFFFFFEEEEEe..............
...eEFFFFFFEEEEEEe..............
...eEFFFFFFEEEEEEe..............
...eEFFFFFEEEEEEee..............
...eEFFFFFEEeEEEee..............
...eEFFFFEEEeEEEee..............
...eEEFFFEEeEEEEe...............
...eEEFFEEEeEEEEe...............
....eEFFEEeEEEEee...............
....wwwwwwwwwwwww...............
....eEFFEEeEEEEe................
....eEFFEEeEEEee................
....eEFFEeEEEEe.................
....eEFEEeEEEEe.................
.....eEFEeEEEe..................
.....eEFEeEEEe..................
.....eEEeEEEee..................
.....eEEeEEEe...................
......eEeEEe....................
......eEeEEe....................
......wwwwww....................
......eEEEEe....................
......eEFEEe....................
.......eEEe.....................
.......EwwE.....................
.......e..e.....................
"""


# ---- portraits ---------------------------------------------------------------

PALETTE = {
    "k": "14101c", "K": "231b30", "n": "2f2944", "m": "463e60", "M": "675d80",
    # The skin of people who have only ever been seen by lamplight.
    "a": "5d5468", "b": "857a86", "c": "b1a5a2", "d": "d6c9b8", "D": "efe2c8", "e": "fff5dc",
    # Dead grey.
    "1": "2c2b38", "2": "46465a", "3": "68697b", "4": "8f909c", "5": "b8b7b8", "6": "dad5c9",
    "w": "f6f0e0", "W": "d3c8b4", "x": "a0947f",
    "o": "6b3d22", "O": "a9692c", "g": "d9a040", "G": "f8d274", "H": "fff3b8",
    "r": "4d1622", "R": "8b2430", "p": "c4503f",
    "l": "3a2118", "L": "6b4027", "t": "99643a", "T": "c8935a",
    "q": "24403f", "Q": "3f7068", "y": "8fd0bd",
}
INK = {name: "#" + value for name, value in PALETTE.items()}


class Canvas:
    """96 pixels square, in flat shapes with hand-set points on top."""

    def __init__(self):
        self.image = Image.new("RGBA", (96, 96))
        self.draw = ImageDraw.Draw(self.image)

    def shape(self, ink, *corners):
        self.draw.polygon(corners, fill=INK[ink])

    def line(self, ink, *points):
        self.draw.line(points, fill=INK[ink])

    def oval(self, ink, x0, y0, x1, y1):
        self.draw.ellipse((x0, y0, x1, y1), fill=INK[ink])

    def stamp(self, x, y, rows):
        for j, row in enumerate(rows.strip().splitlines(), y):
            for i, pixel in enumerate(row.strip(), x):
                if pixel != ".":
                    self.draw.point((i, j), fill=INK[pixel])


def _eye(c, x, y, w=15, h=17):
    """An eye with room in it for a whole lamp."""
    c.oval("a", x - 1, y - 1, x + w + 1, y + h + 1)
    c.oval("k", x, y, x + w, y + h)
    c.oval("q", x + 2, y + 5, x + w - 2, y + h - 1)
    c.oval("Q", x + 4, y + 9, x + w - 3, y + h - 2)
    c.oval("k", x + 5, y + 4, x + w - 4, y + h - 5)
    c.stamp(x + w - 6, y + 3, ".H\nGHH\nGHH\n.G")
    c.stamp(x + 4, y + h - 4, "y.\n.y")
    c.line("k", (x, y + 4), (x + 3, y), (x + w - 3, y), (x + w, y + 4))


def _pale_head(c):
    c.shape("k", (24, 42), (27, 27), (36, 18), (50, 14), (65, 17), (74, 27),
            (77, 43), (73, 58), (62, 70), (52, 74), (42, 71), (30, 60))
    c.shape("b", (26, 43), (29, 28), (37, 20), (50, 16), (64, 19), (72, 28),
            (75, 43), (71, 57), (61, 68), (52, 72), (43, 69), (32, 58))
    c.shape("c", (32, 44), (34, 30), (41, 21), (52, 17), (64, 20), (71, 29),
            (74, 43), (70, 56), (60, 67), (52, 70), (45, 66), (36, 56))
    c.shape("d", (41, 44), (42, 30), (48, 21), (60, 19), (69, 28), (72, 43),
            (69, 54), (59, 65), (52, 67), (47, 60))
    c.shape("D", (52, 40), (52, 26), (59, 21), (67, 28), (70, 42), (67, 52), (59, 60), (54, 54))
    c.shape("e", (57, 30), (62, 25), (67, 31), (67, 37), (59, 37))


def elder_portrait():
    c = Canvas()
    # A coat that is all pockets.
    c.shape("k", (6, 95), (12, 80), (28, 71), (68, 71), (84, 79), (91, 95))
    c.shape("n", (8, 95), (14, 82), (29, 73), (67, 73), (82, 81), (89, 95))
    c.shape("m", (40, 95), (46, 75), (67, 74), (81, 82), (87, 95))
    c.shape("M", (66, 95), (68, 77), (79, 83), (84, 95))
    for x, y, dark, lit in ((15, 85, "K", "m"), (30, 88, "K", "m"), (62, 86, "n", "M"), (74, 88, "n", "M")):
        c.shape(dark, (x, y), (x + 11, y), (x + 11, 95), (x, 95))
        c.line(lit, (x, y), (x + 11, y))
        c.stamp(x + 5, y + 2, "g\nO")
    # A trimmer sticks out of each, and one long wick.
    c.stamp(18, 78, "4.4\n4.4\n.4.\n3.3\n3.3\n3.3\n3.3")
    c.stamp(66, 79, "5.5\n5.5\n.5.\n4.4\n4.4\n4.4\n4.4")
    c.line("W", (36, 88), (37, 83), (40, 81), (41, 85))
    # The collar is lamp wick, plaited.
    for i in range(12):
        c.stamp(32 + i * 3, 71 + abs(6 - i) // 3 + (i % 2), "wW\nWx")
    # The bun, and hair as fine as smoke.
    c.oval("k", 17, 8, 43, 32)
    c.oval("b", 19, 10, 41, 30)
    c.oval("c", 22, 11, 40, 27)
    c.oval("d", 28, 12, 39, 22)
    for y in (14, 18, 23):
        c.line("b", (21, y + 3), (30, y), (39, y + 2))
    c.line("t", (14, 22), (45, 9))
    c.line("T", (30, 15), (45, 8))
    _pale_head(c)
    c.shape("k", (23, 44), (25, 26), (36, 15), (52, 11), (67, 15), (77, 28),
            (76, 38), (70, 26), (60, 21), (46, 22), (34, 29), (28, 45))
    c.shape("c", (25, 42), (27, 27), (37, 17), (52, 13), (66, 17), (74, 28),
            (74, 33), (69, 25), (60, 20), (46, 21), (34, 28), (28, 42))
    c.shape("b", (29, 44), (34, 29), (46, 22), (60, 21), (69, 26), (74, 35),
            (69, 28), (60, 23), (47, 24), (36, 32))
    c.shape("D", (44, 20), (50, 14), (65, 18), (72, 27), (66, 22), (58, 19))
    c.shape("e", (55, 15), (64, 18), (69, 23), (60, 18))
    for a, b, d in (((29, 38), (33, 26), (43, 18)), ((38, 25), (46, 18), (54, 15)),
                    ((58, 19), (66, 21), (72, 29))):
        c.line("b", a, b, d)
    c.line("D", (26, 45), (24, 52), (26, 57))
    c.line("d", (75, 38), (78, 46), (76, 52))
    # Brows up: she has just asked if you would care to sit.
    c.line("b", (34, 34), (38, 31), (45, 32))
    c.line("c", (57, 31), (63, 29), (69, 32))
    _eye(c, 32, 36)
    _eye(c, 55, 35)
    # The lines of somebody who says forgive me all day.
    c.line("b", (31, 55), (36, 57), (43, 56))
    c.line("c", (57, 56), (64, 56), (69, 53))
    c.stamp(48, 49, "..De\n.cDe\n.cDee\nbcdDe\nbacdab\n.bb.b")
    c.stamp(43, 60, """
        b............d
        .baaabbaaaabd.
        ..ccdddDDDdd..
        ...bccddddc...
    """)
    c.line("b", (41, 57), (40, 61))
    c.line("c", (60, 56), (61, 61))
    return c.image


def lighter_portrait():
    c = Canvas()
    # The ladder over his shoulder.
    for x in (6, 23):
        c.shape("k", (x - 1, 0), (x + 5, 0), (x + 5, 95), (x - 1, 95))
        c.shape("L", (x, 0), (x + 4, 0), (x + 4, 95), (x, 95))
        c.line("t", (x + 3, 0), (x + 3, 95))
    for y in (12, 40, 68):
        c.shape("k", (9, y - 1), (24, y - 1), (24, y + 5), (9, y + 5))
        c.shape("t", (11, y), (22, y), (22, y + 4), (11, y + 4))
        c.line("T", (11, y), (22, y))
    c.shape("k", (12, 95), (18, 82), (32, 73), (66, 73), (80, 81), (86, 95))
    c.shape("l", (14, 95), (20, 83), (33, 75), (65, 75), (78, 82), (84, 95))
    c.shape("L", (42, 95), (47, 77), (65, 76), (77, 83), (82, 95))
    c.shape("t", (66, 95), (67, 79), (75, 84), (79, 95))
    # Rope, three times round.
    for n, y in enumerate((81, 85, 89)):
        for x in range(21 - n, 80 + n):
            v = y + abs(50 - x) // 14
            c.stamp(x, v, ("w\nW\nx\nk", "W\nw\nW\nk", "W\nW\nx\nk", "x\nW\nx\nk")[(x + n) % 4])
    c.stamp(47, 82, ".WwW.\nWx.xW\nwx.xW\n.WwW.\n..Wx.\n..xW.\n.xW..")
    _pale_head(c)
    # Ears that hold the hat up.
    c.shape("k", (22, 40), (28, 38), (31, 54), (25, 52))
    c.shape("c", (24, 42), (28, 41), (30, 51), (26, 50))
    c.shape("k", (73, 38), (80, 39), (78, 52), (72, 54))
    c.shape("D", (74, 41), (78, 41), (76, 50), (73, 51))
    # A hat pulled down against the sky.
    c.shape("k", (15, 35), (22, 27), (26, 12), (39, 4), (57, 3), (70, 9),
            (77, 26), (86, 34), (70, 32), (50, 30), (30, 33))
    c.shape("l", (18, 33), (24, 28), (28, 14), (40, 6), (56, 5), (68, 11),
            (75, 27), (82, 32), (70, 30), (50, 28), (30, 31))
    c.shape("L", (38, 27), (39, 12), (47, 7), (57, 6), (67, 12), (73, 27), (55, 25))
    c.shape("t", (56, 24), (56, 9), (65, 13), (71, 26))
    c.shape("k", (26, 27), (50, 22), (74, 25), (75, 28), (50, 26), (26, 31))
    c.line("O", (27, 28), (50, 23), (74, 26))
    # Candle ends in the band, for if the oil runs out.
    for x, y in ((34, 17), (41, 16), (61, 16)):
        c.stamp(x, y, ".k.\nwwW\nwwW\nwwW\nwwW\nwWW\nwWW")
    c.shape("b", (30, 35), (50, 32), (72, 34), (73, 38), (50, 36), (30, 40))
    _eye(c, 32, 38)
    _eye(c, 55, 37)
    c.line("b", (33, 34), (38, 35), (45, 38))
    c.line("c", (57, 37), (63, 34), (69, 34))
    c.stamp(48, 50, "..De\n.cDe\n.cdDe\nbbcdab\n.b..b")
    # The mouth of somebody about to ask who lights that.
    c.stamp(47, 60, "..aaaa..\n.akkkka.\nbkkrrkkc\nbkrRRrkc\n.bkRRkd.\n..dDDd..")
    c.stamp(35, 57, "R.R\n.R.")
    c.stamp(66, 55, "p.p\n.p.")
    return c.image


def king_portrait():
    c = Canvas()
    # Good shoulders in a clean apron.
    c.shape("k", (0, 95), (1, 78), (14, 69), (34, 65), (64, 65), (84, 69), (95, 78), (95, 95))
    c.shape("1", (0, 95), (2, 80), (15, 71), (34, 67), (64, 67), (83, 71), (94, 80), (95, 95))
    c.shape("2", (6, 95), (9, 82), (18, 74), (32, 70), (30, 95))
    c.shape("3", (64, 95), (66, 70), (82, 73), (92, 81), (94, 95))
    c.shape("4", (74, 95), (76, 75), (83, 76), (89, 83), (90, 95))
    c.line("5", (80, 74), (88, 80), (91, 88))
    c.line("1", (76, 84), (79, 95))
    c.shape("k", (24, 95), (28, 75), (33, 66), (38, 66), (42, 78), (57, 78),
            (61, 66), (66, 66), (72, 76), (77, 95))
    c.shape("x", (26, 95), (30, 76), (34, 68), (37, 68), (41, 80), (58, 80),
            (62, 68), (65, 68), (70, 77), (75, 95))
    c.shape("W", (34, 95), (36, 78), (42, 82), (58, 82), (64, 74), (69, 78), (74, 95))
    c.shape("w", (52, 95), (54, 83), (59, 82), (65, 76), (68, 80), (72, 95))
    c.line("W", (62, 84), (64, 95))
    c.line("x", (45, 84), (44, 95))
    # A napkin at the throat, folded to a point.
    c.shape("k", (37, 70), (62, 69), (50, 90))
    c.shape("W", (39, 72), (60, 71), (50, 88))
    c.shape("w", (49, 72), (60, 71), (50, 87))
    c.line("p", (42, 74), (50, 85), (58, 73))
    # Neck, ears, the long head.
    c.shape("1", (36, 58), (62, 58), (62, 71), (50, 75), (38, 71))
    c.shape("3", (50, 62), (61, 60), (61, 70), (52, 73))
    for side in (-1, 1):
        ear = [(50 + side * dx, y) for dx, y in ((21, 36), (31, 30), (30, 42), (23, 52))]
        c.shape("k", *ear)
        inner = [(50 + side * dx, y) for dx, y in ((23, 38), (29, 33), (28, 42), (23, 49))]
        c.shape("4" if side > 0 else "2", *inner)
    c.shape("k", (27, 40), (30, 23), (40, 16), (58, 16), (69, 23), (73, 40),
            (69, 53), (60, 66), (51, 69), (41, 66), (32, 53))
    c.shape("2", (29, 40), (32, 25), (41, 18), (57, 18), (67, 24), (71, 40),
            (67, 52), (59, 64), (51, 67), (43, 64), (34, 52))
    c.shape("3", (37, 40), (39, 25), (46, 19), (57, 19), (66, 25), (70, 40),
            (66, 51), (58, 62), (51, 65), (45, 58))
    c.shape("4", (49, 40), (49, 25), (57, 20), (65, 26), (68, 40), (64, 50), (57, 59), (52, 53))
    c.shape("5", (57, 40), (57, 28), (63, 27), (67, 38), (66, 44), (60, 46))
    # Cheeks that have gone in.
    c.shape("1", (33, 47), (39, 49), (43, 60), (37, 55))
    c.shape("3", (62, 50), (67, 47), (63, 56), (58, 60))
    # Eyes a long way back, and still minding what you think of him.
    c.shape("k", (34, 38), (40, 35), (47, 38), (46, 45), (38, 46))
    c.shape("k", (54, 38), (60, 35), (67, 38), (65, 45), (56, 45))
    c.stamp(38, 39, ".gGG.\ngGkHG\n.gkG.")
    c.stamp(57, 39, ".gGG.\ngGkHG\n.gkG.")
    c.line("5", (55, 46), (60, 47), (66, 45))
    c.line("4", (36, 47), (40, 48), (46, 46))
    # Brows tilted up in the middle.
    c.line("1", (33, 37), (39, 33), (47, 35))
    c.line("2", (54, 34), (61, 32), (68, 36))
    # The nose has mostly gone.
    c.shape("1", (49, 41), (52, 41), (54, 51), (47, 51))
    c.shape("5", (52, 41), (54, 43), (56, 51), (54, 50))
    c.stamp(47, 49, "kk.kk\nk...k")
    # A polite smile, with more in it than there ought to be.
    c.stamp(38, 54, """
        1.....................2
        .1kkk.............kkk2.
        ..k6kkkkkkkkkkkkkkk6k..
        ..k66k6k66k66k66k6k6k..
        ...k6k6k66k66k66k6kk...
        ....kkkkkkkkkkkkkkk....
        .....33344444444433....
        ......2333344433.......
    """)
    # Three hairs, combed.
    c.line("6", (44, 16), (52, 12), (60, 14))
    c.line("5", (42, 18), (50, 14), (58, 16))
    # The circlet has come down over one brow.
    c.shape("k", (24, 27), (26, 19), (31, 22), (35, 14), (41, 20), (49, 12), (56, 20),
            (64, 15), (67, 24), (74, 23), (74, 33), (60, 28), (44, 27), (26, 35))
    c.shape("O", (26, 28), (27, 22), (32, 25), (36, 17), (42, 23), (49, 15), (56, 23),
            (63, 18), (66, 27), (72, 26), (72, 31), (60, 26), (44, 25), (27, 33))
    c.shape("g", (43, 24), (49, 16), (56, 24), (63, 19), (66, 28), (72, 27), (72, 30), (60, 25))
    c.line("G", (50, 17), (56, 24), (63, 20), (66, 28), (71, 28))
    c.line("H", (57, 24), (62, 21))
    c.line("o", (28, 32), (44, 25), (60, 26), (71, 31))
    c.stamp(47, 20, ".R.\nRpR\nRRr\n.r.")
    c.stamp(33, 23, ".q\nqQ\n.q")
    c.stamp(63, 23, ".Q\nQy\n.Q")
    return c.image


def build():
    out = {
        "portraits/hollow_elder.png": elder_portrait(),
        "portraits/hollow_boy.png": lighter_portrait(),
        "portraits/ghoul_king.png": king_portrait(),
    }
    for name, draw in (("hollow_elder", elder), ("hollow_boy", boy), ("hollow_child", child),
                       ("ghoul_king", king), ("ghoul_guest", guest)):
        poses = strip_poses(draw)
        out[f"creatures/{name}.png"] = strip(
            [poses[k] for k in ("idle", "idle2", "attack", "dead")])
    for name, draw in (("hollow_table", table), ("king_table", board), ("pallet", pallet),
                       ("kept_lamp", lamp), ("three_skulls", skulls)):
        out[f"structures/{name}.png"] = strip(pairs(draw(), True))
    inv = fit(Sprite.parse(WRAPPED), 32, 48)
    out["items/wrapped_body_inv.png"] = inv.image
    lying = Sprite(inv.image.crop(inv.image.getbbox())).rot90()
    out["items/wrapped_body.png"] = strip(
        ground_frames(fit(Sprite(lying.image.resize((30, 12), Image.NEAREST)), 32, 32)))
    return out
