"""Vergevil: his 96px portrait and the 64px strip he stands in camp with.

A big slow man with straw hair and a broken nose, in moss wool over old
mail. The light comes from the right of the portrait, as on the king.
"""

from PIL import Image, ImageDraw

from pixel import strip
from players import FACE, fallen, frame

# Umber ink, wind-burnt skin, straw hair, moss wool, dull mail, leather.
PALETTE = {
    "k": "1a1320", "K": "2d1c28",
    "b": "54292a", "w": "7a3f34", "s": "a05c44", "d": "c67f56",
    "D": "e09d6b", "f": "f1b981", "F": "fbd49c", "H": "ffeabd",
    "1": "4b2f22", "2": "77502b", "3": "a97a38", "4": "d3a74c",
    "5": "efcd72", "6": "fdeba6",
    "q": "1b2823", "Q": "2d4334", "h": "47633f", "j": "6d874a", "J": "98a95d",
    "m": "2b2a3d", "M": "4c4e63", "n": "7b8094", "N": "b9c0c6",
    "l": "3c2019", "L": "6a3a24", "o": "9b6033", "O": "d79b45", "G": "ffd984",
    "i": "31506a", "I": "7fb0c4", "e": "f7efe0",
}
INK = {name: "#" + value for name, value in PALETTE.items()}


def _stamp(draw, x, y, rows):
    for j, row in enumerate(rows.strip().splitlines(), y):
        for i, pixel in enumerate(row.strip(), x):
            if pixel != ".":
                draw.point((i, j), fill=INK[pixel])


def _portrait():
    portrait = Image.new("RGBA", (96, 96))
    draw = ImageDraw.Draw(portrait)

    def shape(ink, *corners):
        draw.polygon(corners, fill=INK[ink])

    def line(ink, *points):
        draw.line(points, fill=INK[ink])

    # Shoulders that fill the frame, under a moss-green mantle.
    shape("k", (0, 95), (0, 80), (8, 71), (26, 65), (70, 65),
          (88, 71), (95, 79), (95, 95))
    shape("q", (0, 95), (1, 81), (9, 73), (27, 67), (69, 67), (87, 73), (94, 80), (95, 95))
    shape("Q", (3, 95), (5, 82), (12, 75), (28, 70), (30, 80), (24, 95))
    shape("h", (10, 95), (13, 82), (24, 74), (28, 76), (22, 85), (19, 95))
    shape("Q", (62, 95), (66, 70), (86, 74), (93, 81), (94, 95))
    shape("h", (68, 95), (69, 74), (84, 76), (91, 83), (92, 95))
    shape("j", (75, 95), (75, 80), (80, 77), (88, 83), (90, 95))
    line("J", (72, 75), (82, 77), (89, 83), (91, 90))
    line("J", (78, 82), (82, 88), (83, 95))
    line("q", (72, 80), (72, 95))
    line("q", (86, 84), (87, 95))
    line("j", (8, 82), (13, 78), (23, 73))
    line("q", (15, 84), (14, 95))

    # Mail at the breast, and the leather strap of a shield across it.
    shape("k", (30, 95), (34, 71), (62, 71), (66, 95))
    shape("m", (32, 95), (36, 74), (60, 74), (64, 95))
    for y in range(78, 96, 3):
        for x in range(33 + (y // 3) % 2 * 2, 64, 4):
            ink = "N" if x > 54 else "n" if x > 44 else "M"
            _stamp(draw, x, y, ink * 2 + "\n" + "M.")
    shape("k", (30, 78), (36, 74), (66, 92), (66, 95), (58, 95))
    shape("L", (32, 79), (36, 76), (65, 93), (65, 95), (60, 95))
    line("o", (36, 76), (65, 93))
    for x, y in ((40, 81), (48, 86), (56, 91)):
        _stamp(draw, x, y, "G\nO")
    # The wooden pin that holds the mantle.
    _stamp(draw, 63, 73, """
        ....GG
        ..OOO.
        .oOL..
        ooL...
        LL....
    """)

    # A neck as wide as the jaw.
    shape("b", (32, 60), (64, 60), (66, 74), (56, 80), (42, 80), (31, 74))
    shape("w", (38, 62), (64, 62), (65, 73), (56, 78), (45, 77))
    shape("s", (50, 66), (64, 63), (64, 72), (57, 76))
    line("d", (62, 66), (63, 72))

    # Straw hair, cut with a knife, seen behind the ears.
    shape("k", (22, 46), (21, 30), (27, 17), (38, 10), (56, 9),
          (69, 15), (76, 28), (75, 46), (70, 52), (27, 52))
    shape("1", (24, 45), (23, 31), (29, 19), (39, 12), (55, 11),
          (67, 17), (74, 29), (73, 45), (69, 50), (28, 50))

    # Ears that stand out a little.
    shape("k", (24, 41), (28, 40), (31, 53), (27, 53), (24, 48))
    shape("w", (25, 42), (28, 42), (30, 51), (27, 51), (25, 47))
    shape("k", (68, 53), (69, 40), (74, 40), (75, 46), (72, 53))
    shape("d", (69, 51), (70, 42), (73, 41), (74, 46), (71, 51))
    line("F", (72, 42), (73, 46), (71, 50))
    line("w", (71, 44), (70, 49))

    # The face: broad, flat in the cheek, heavy in the jaw.
    shape("b", (29, 27), (68, 27), (70, 48), (67, 60), (58, 70),
          (40, 70), (31, 60), (28, 47))
    shape("w", (30, 28), (68, 28), (69, 48), (66, 59), (58, 69),
          (42, 69), (33, 59), (30, 47))
    shape("s", (34, 28), (68, 28), (68, 48), (65, 58), (57, 67),
          (45, 67), (37, 58), (34, 46))
    shape("d", (41, 28), (67, 28), (67, 48), (63, 57), (56, 62), (46, 60), (42, 50))
    shape("D", (47, 28), (66, 28), (66, 45), (62, 55), (54, 57), (49, 49))
    shape("f", (51, 28), (65, 28), (65, 38), (57, 39), (51, 37))
    shape("F", (54, 29), (63, 29), (64, 35), (56, 36))
    # One line in the forehead, from thinking about something once.
    line("s", (40, 32), (47, 33), (52, 32))
    line("D", (54, 33), (60, 32))
    # Red cheeks.
    shape("f", (55, 47), (66, 45), (66, 50), (60, 54), (54, 52))
    shape("F", (58, 47), (65, 46), (64, 49), (59, 50))
    _stamp(draw, 57, 51, "dDDdDd\n.dDdd.")
    shape("d", (32, 48), (42, 48), (42, 53), (36, 54))
    line("s", (33, 50), (40, 50))

    # Thick fair brows, a little raised in the middle, over mild eyes.
    _stamp(draw, 32, 37, """
        ........2333
        ..223333333.
        .23333322...
        .22...wwwww.
        .wbkkkkkkbws
        .wkeeIikekws
        .wbeeikkebws
        .swwbbbbwwss
        ..sswwwwsss.
        ...sddddss..
    """)
    _stamp(draw, 53, 37, """
        4444........
        .45555544...
        ..4445555544
        .dwwww...455
        dwbkkkkkkbwD
        dwkeeIikekwD
        dwbeeikkebwf
        DdwbbbbbwwdF
        fDddwwwwddFF
        .fFDddddDFF.
    """)
    draw.point((37, 42), fill=INK["H"])
    draw.point((58, 42), fill=INK["H"])

    # A nose broken once and set by a friend.
    _stamp(draw, 44, 39, """
        .sdDf.
        .sdDF.
        .wsDFf
        ..wdFF
        ..wsDFf
        ..wdDFF
        .wsdFFF
        .wsDFHF
        wssDFHFD
        wsdDFFFDd
        bwsdDFDds
        kbwssdwkw
        .kbwwbbk.
    """)

    # A short beard, and a mouth that is about to say sorry.
    shape("1", (31, 50), (34, 58), (40, 60), (45, 54), (56, 54), (62, 58),
          (68, 50), (68, 60), (60, 72), (52, 76), (44, 75), (35, 66))
    shape("2", (33, 56), (39, 62), (46, 56), (56, 56), (62, 60), (67, 54),
          (66, 61), (59, 71), (51, 74), (44, 73), (37, 66))
    shape("3", (43, 65), (50, 67), (59, 62), (66, 57), (65, 61), (58, 70), (51, 73), (46, 71))
    shape("4", (54, 68), (61, 62), (65, 60), (59, 69), (53, 72))
    _stamp(draw, 41, 55, """
        ....233344445...
        ..2333344445554.
        .22332....445544
        22.1kkkkkkkkk.44
        2..wbssdDDDdb..4
        ....wssdDDdw....
        ......wwww......
    """)
    for x, y, ink in ((36, 60, "3"), (39, 65, "3"), (43, 69, "4"), (48, 70, "5"),
                      (53, 70, "5"), (57, 66, "6"), (61, 63, "5"), (64, 59, "5"), (50, 65, "4")):
        line(ink, (x, y), (x + 1, y + 3))
    for x, y in ((38, 63), (45, 71), (51, 71), (56, 69), (62, 65)):
        line("1", (x, y), (x + 1, y + 2))

    # The hair falls over the forehead in uneven ends.
    shape("2", (24, 44), (24, 30), (30, 20), (40, 13), (55, 12), (66, 18),
          (73, 30), (72, 42), (68, 34), (64, 28), (59, 31), (55, 26),
          (50, 30), (45, 26), (40, 31), (36, 28), (31, 34), (28, 40))
    shape("3", (30, 30), (32, 21), (41, 15), (55, 13), (65, 19), (71, 29),
          (71, 37), (66, 28), (62, 26), (59, 29), (55, 23), (50, 28), (46, 22), (40, 28), (36, 25))
    shape("4", (44, 21), (47, 16), (56, 14), (65, 20), (70, 29), (65, 26), (60, 22), (57, 26), (54, 19), (49, 24))
    shape("5", (54, 16), (60, 16), (67, 23), (69, 29), (63, 22), (58, 20))
    line("6", (57, 16), (63, 19), (67, 25))
    line("6", (50, 16), (54, 15))
    line("5", (41, 19), (46, 16), (49, 15))
    line("5", (36, 24), (39, 20))
    for points in (((33, 31), (35, 24), (41, 17)), ((42, 27), (44, 21), (49, 17)),
                   ((52, 27), (52, 20), (54, 16)), ((60, 28), (60, 22), (57, 17)),
                   ((68, 32), (65, 24), (61, 19))):
        line("1", *points)
    line("2", (25, 43), (26, 34), (29, 26))
    return portrait


HAIR = """
......4GGGG
....GGJJGGJGO
...GJJGGJGGGOG
..GJGGOGGOGGOGG
..GGOGooGoGoGOo
.OGGOo.o.k.oo.o
.OGOoo
.oGOoo
..OGoo
...oo
"""
BEARD = """
o.........
Oo......o
oOOo.oOOO
.oOGOGGGO
..oOGGGo
...oOOo
"""


def _figure(n):
    """A looter's stance and kit, with his own head on it."""
    f = frame("knight", n)
    x, y = (3, 2) if n == 6 else (0, -int(n == 2))
    # Moss wool where the knight wears red.
    moss = str.maketrans("rRpP", "qQhj")
    for v, row in enumerate(f.rows):
        for u, pixel in enumerate(row):
            if 15 + x <= u <= 44 + x and v < 16 + y:
                row[u] = "."
            else:
                row[u] = pixel.translate(moss)
    f.dye = {}
    f.stamp(27 + x, 6 + y, FACE.translate(str.maketrans("vV", "oO")))
    f.stamp(24 + x, 2 + y, HAIR)
    f.stamp(28 + x, 12 + y, BEARD)
    return f


def build():
    poses = [_figure(n).sprite() for n in (0, 2, 6)]
    poses.append(fallen(_figure(7)))
    return {"portraits/vergevil.png": _portrait(), "creatures/vergevil.png": strip(poses)}


if __name__ == "__main__":
    for path, image in build().items():
        image.save("/tmp/look/" + path.replace("/", "_"))
