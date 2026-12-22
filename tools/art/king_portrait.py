"""King Taranor the Old, as the prologue film shows him.

Drawn at 96 pixels like his daughters. The torch stands at his left hand,
so the light comes from the right of the picture and the other cheek is
in shadow.
"""

from PIL import Image, ImageDraw


# Umber ink, weathered skin, ash-white hair, crown gold, oxblood wool.
PALETTE = {
    "k": "1d1420", "K": "33202a",
    "b": "4a2a2c", "w": "6b3d36", "s": "8f5442", "d": "b57653",
    "D": "d19768", "f": "e8b984", "F": "f7d3a0", "H": "ffe9c2",
    "1": "3f3a4c", "2": "67606f", "3": "958c92", "4": "c2b8b0",
    "5": "e2dacb", "6": "f8f2e2",
    "l": "5b3317", "L": "94591f", "o": "c98a2c", "O": "eab947",
    "G": "ffe07c", "g": "fff6bf",
    "r": "2f0f1c", "R": "56182a", "p": "7d2636", "P": "a63c42",
    "q": "1c1430", "Q": "4a2f78", "a": "8f6cc4", "A": "d9c2ff",
    "i": "30475c", "I": "86aec0",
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

    # Oxblood robe, its folds falling from the shoulders.
    shape("k", (0, 95), (2, 82), (12, 73), (28, 67), (68, 67),
          (84, 73), (94, 82), (95, 95))
    shape("r", (1, 95), (4, 83), (14, 74), (30, 69), (66, 69),
          (82, 74), (92, 83), (94, 95))
    shape("R", (6, 95), (9, 84), (19, 76), (28, 74), (26, 95))
    shape("R", (60, 95), (66, 71), (81, 75), (91, 84), (93, 95))
    shape("p", (70, 95), (70, 77), (79, 77), (88, 85), (90, 95))
    line("P", (74, 76), (82, 79), (89, 86), (91, 94))
    line("P", (73, 79), (77, 86), (78, 95))
    line("r", (83, 82), (84, 89), (83, 95))
    line("p", (12, 82), (16, 79), (22, 77))
    line("r", (15, 84), (17, 95))

    # The dark tunic between the two bands of ermine, and his chain.
    shape("k", (32, 95), (36, 70), (60, 70), (64, 95))
    shape("K", (40, 95), (42, 78), (58, 78), (60, 95))
    shape("2", (22, 95), (25, 79), (31, 69), (38, 72), (36, 80), (37, 95))
    shape("4", (24, 95), (27, 80), (32, 71), (37, 73), (34, 81), (35, 95))
    shape("5", (28, 95), (30, 82), (34, 74), (36, 75), (33, 83), (33, 95))
    shape("3", (59, 95), (60, 80), (58, 72), (65, 69), (71, 79), (74, 95))
    shape("5", (61, 95), (62, 80), (60, 73), (65, 71), (69, 80), (72, 95))
    shape("6", (65, 95), (65, 81), (63, 73), (66, 73), (69, 82), (70, 95))
    for x, y in ((29, 79), (32, 86), (28, 91), (65, 76), (68, 84), (64, 89), (69, 92)):
        _stamp(draw, x, y, "k.\nkk\n1k\n.1")
    for x, y in ((38, 81), (40, 84), (42, 87), (45, 89), (51, 89), (54, 87), (56, 84), (58, 81)):
        _stamp(draw, x, y, "OG\nLo")
    _stamp(draw, 45, 90, """
        .oGGo.
        oOggGO
        oOGGOL
        .LooL.
    """)

    # Long white hair behind the face, in shadow on the left.
    shape("k", (18, 60), (17, 46), (20, 34), (26, 26), (70, 26),
          (76, 34), (79, 46), (78, 60), (72, 68), (24, 68))
    shape("1", (20, 60), (19, 46), (22, 34), (28, 27), (44, 27), (44, 68), (26, 67))
    shape("2", (22, 58), (21, 46), (24, 35), (31, 28), (34, 52), (30, 66), (25, 64))
    shape("3", (24, 45), (26, 36), (31, 30), (30, 44), (27, 56), (24, 54))
    shape("3", (64, 27), (70, 29), (76, 38), (77, 50), (76, 60), (70, 66), (64, 64))
    shape("5", (65, 29), (70, 32), (74, 40), (75, 50), (73, 60), (69, 64), (66, 60))
    shape("6", (69, 34), (72, 41), (73, 50), (71, 57), (69, 54), (70, 44))
    line("2", (67, 34), (69, 46), (67, 58))
    line("1", (27, 42), (25, 52), (28, 62))
    line("4", (25, 40), (23, 48), (24, 56))

    # The face: long, hollow in the cheek, broken into planes of light.
    shape("b", (30, 33), (66, 33), (67, 50), (63, 62), (56, 70),
          (40, 70), (33, 62), (29, 50))
    shape("w", (31, 34), (65, 34), (66, 50), (62, 61), (55, 69),
          (42, 69), (35, 61), (31, 50))
    shape("s", (35, 34), (65, 34), (65, 50), (61, 60), (55, 67),
          (45, 67), (38, 58), (35, 48))
    shape("d", (43, 34), (65, 34), (65, 49), (60, 58), (55, 64),
          (48, 64), (44, 52))
    shape("D", (48, 34), (64, 34), (64, 47), (61, 55), (54, 58), (50, 50))
    shape("f", (50, 34), (62, 34), (63, 41), (56, 40), (50, 41))
    shape("F", (53, 34), (61, 34), (61, 37), (54, 37))
    # Forehead lines and the weight over the eyes.
    line("s", (38, 35), (45, 36), (52, 35), (60, 36))
    line("w", (37, 38), (43, 39), (47, 38))
    line("d", (50, 38), (56, 39), (62, 38))
    line("w", (46, 38), (47, 42))
    line("s", (50, 38), (49, 42))
    # Cheekbones and the hollows below them.
    shape("f", (54, 48), (62, 46), (63, 49), (58, 53), (54, 52))
    shape("F", (56, 48), (61, 47), (60, 50), (57, 51))
    shape("d", (35, 49), (42, 49), (42, 53), (37, 53))
    line("s", (62, 51), (60, 57), (57, 61))
    line("w", (36, 54), (39, 60))

    # White brows, drawn low, over pale eyes in deep sockets.
    _stamp(draw, 33, 39, """
        ..223332....
        .23344433322
        2334433443.2
        .wwbbbbwwwsw
        .wbkkkkkbww.
        .bkk5iIi5kws
        .wskkikikksd
        .wsswwwwssdd
        ..swsdddssd.
        ..wsssssss..
    """)
    _stamp(draw, 51, 39, """
        ....455654..
        4455566665.4
        4.5665556654
        ds.wwbbbwwdD
        .dwbkkkkkbsf
        dwk6iIi6kksF
        dDskkikikdfF
        DDdsswwssdfF
        .DddDDDddfF.
        ..DssssdfF..
    """)
    draw.point((41, 44), fill=INK["6"])
    draw.point((57, 44), fill=INK["6"])

    # A long nose with a bent bridge.
    _stamp(draw, 44, 41, """
        .sdFFd
        .sdFFd
        .wdFFd
        .wdFHd
        .sdFHD
        .sdHHD
        .sfHHD
        wsfHHD
        wsfHHf.
        wdfHHfd
        wdFHHFfd
        bsfHHFfdw
        bwsDFfsww
        .bbwswbb.
    """)

    # Beard: cut close at the cheek, pointed at the chin.
    shape("1", (33, 55), (38, 60), (44, 57), (52, 57), (55, 76),
          (49, 82), (43, 76), (36, 67))
    shape("3", (50, 57), (58, 59), (64, 54), (62, 65), (55, 75), (49, 81))
    shape("2", (34, 58), (39, 62), (45, 58), (50, 58), (50, 80), (44, 75), (37, 66))
    shape("3", (38, 63), (44, 61), (49, 61), (49, 79), (45, 74), (40, 67))
    shape("4", (48, 60), (57, 61), (63, 57), (61, 65), (55, 73), (49, 80))
    shape("5", (50, 65), (57, 63), (62, 60), (60, 66), (54, 73), (50, 78))
    shape("6", (53, 67), (59, 64), (57, 69), (52, 75))
    line("2", (43, 66), (46, 75), (49, 80))
    line("4", (40, 65), (44, 72), (47, 77))
    line("2", (51, 68), (50, 77))
    line("3", (56, 66), (53, 73))
    line("4", (59, 62), (57, 67))
    # Moustache and the line of the mouth.
    _stamp(draw, 38, 54, """
        ......33.55......
        ....23334555666..
        ..2333444555666 5
        .233443344566655.
        22331bbbbbbb45565
        2.1.wsddfDDsb..54
        2...1wsdDds1....4
        ....211111155....
    """.replace(" 5", ".5"))

    # The crown: a plain heavy band with three tall points.
    shape("l", (27, 34), (26, 22), (28, 17), (31, 23), (42, 24), (48, 10),
          (54, 24), (65, 23), (68, 17), (70, 22), (69, 34), (48, 37))
    shape("L", (28, 33), (27, 23), (28, 19), (31, 25), (42, 26), (48, 12),
          (54, 26), (65, 25), (68, 19), (69, 23), (68, 33), (48, 36))
    shape("o", (36, 34), (36, 27), (43, 26), (48, 14), (54, 26),
          (65, 26), (68, 21), (68, 33), (48, 35))
    shape("O", (47, 35), (48, 16), (53, 27), (65, 27), (68, 23), (67, 32))
    line("G", (55, 28), (65, 27), (68, 23))
    line("g", (56, 29), (66, 28))
    line("G", (49, 13), (54, 25))
    line("o", (30, 27), (42, 28))
    line("l", (28, 31), (48, 34), (67, 31))
    line("G", (49, 35), (67, 32))
    line("L", (29, 33), (47, 36))
    for x, y in ((27, 16), (67, 16)):
        _stamp(draw, x, y, ".O\nOG\nLo")
    _stamp(draw, 47, 7, "oG.\nOgG\nLOo")
    _stamp(draw, 44, 19, """
        ....q
        ...qQq
        ..qQaQq
        .qQaAaQq
        .qQQaaQq
        ..qQQaq
        ...qQq
        ....q
    """)
    for x, y, ink in ((33, 28, "RpR"), (38, 29, "iIi"), (57, 29, "iIi"), (62, 28, "pPp")):
        _stamp(draw, x, y, ink + "\n" + ink)
    return portrait


def build():
    return {"portraits/taranor.png": _portrait()}
