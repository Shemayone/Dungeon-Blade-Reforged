"""Maelis, as the looter finds her and as she wakes.

Both miniatures are drawn at 96 pixels. The two sides of the goldwork
share a pattern. The light on the stones and the skin falls from the left.
"""

from PIL import Image, ImageDraw


# Plum ink, copper and peach flesh, rose, gold hair, moon silver, turquoise.
PALETTE = {
    "k": "301932", "K": "52253c", "w": "753647", "W": "9e5254",
    "s": "b26955", "d": "d98e64", "D": "ebab76", "f": "f6c68b",
    "F": "ffda9d", "H": "ffeab1", "J": "fff5c8", "I": "fffdea",
    "r": "a03e50", "R": "c85b59", "p": "e3826b", "P": "ffb882",
    "b": "683342", "l": "a2593c", "L": "cb823d", "o": "dfa138",
    "O": "f5c549", "G": "ffe37a", "g": "fff7a4",
    "1": "3a294d", "2": "665074", "3": "8a81a0", "4": "bcb7cc",
    "5": "dcddec", "6": "eef3ed",
    "q": "21354e", "Q": "18536a", "a": "237882", "A": "2e9b9b",
    "x": "63d8c6", "X": "9bf5dc", "Y": "d0fff2",
}
INK = {name: "#" + value for name, value in PALETTE.items()}


def _stamp(draw, x, y, rows):
    for j, row in enumerate(rows.strip().splitlines(), y):
        for i, pixel in enumerate(row.strip(), x):
            if pixel != ".":
                draw.point((i, j), fill=INK[pixel])


def _half(awake):
    """From the left edge to the centre parting, inclusive."""
    panel = Image.new("RGBA", (48, 96))
    draw = ImageDraw.Draw(panel)

    def shape(ink, *corners):
        draw.polygon(corners, fill=INK[ink])

    def line(ink, *points):
        draw.line(points, fill=INK[ink])

    # The dark lining of the hair encloses a warm, narrow neck.
    shape("k", (3, 95), (3, 85), (6, 79), (10, 76), (11, 65),
          (14, 52), (15, 34), (20, 21), (47, 21), (47, 95))
    shape("K", (8, 94), (15, 55), (27, 38), (47, 46), (47, 88))
    shape("b", (22, 75), (27, 59), (36, 57), (34, 65), (31, 69))
    shape("w", (27, 76), (37, 68), (38, 56), (47, 56), (47, 89))
    shape("s", (34, 73), (38, 66), (38, 60), (47, 65), (47, 81))
    shape("d", (10, 95), (11, 80), (26, 76), (35, 71), (38, 67),
          (43, 72), (47, 73), (47, 95))
    shape("D", (12, 88), (29, 75), (35, 71), (39, 72), (45, 80),
          (47, 81), (47, 95), (12, 95))
    shape("f", (17, 91), (31, 74), (41, 81), (46, 84), (47, 84),
          (47, 95), (17, 95))
    line("F", (34, 72), (38, 75), (40, 78))
    line("d", (27, 80), (35, 80), (41, 82), (44, 85))
    line("H", (29, 81), (35, 81), (40, 83), (42, 85))

    # Ivory court gown edged in violet-grey silk and a line of pearls.
    shape("1", (5, 95), (5, 82), (11, 76), (18, 74), (24, 75),
          (27, 79), (34, 90), (39, 95))
    shape("2", (6, 95), (6, 82), (16, 75), (24, 76), (30, 86), (37, 95))
    shape("4", (6, 95), (6, 80), (18, 75), (23, 76), (30, 88), (35, 95))
    shape("I", (7, 95), (7, 80), (20, 75), (23, 77), (26, 85), (34, 95))
    shape("J", (7, 95), (7, 81), (13, 77), (18, 78), (26, 88), (29, 95))
    shape("H", (7, 95), (12, 80), (22, 86), (25, 95))
    for x, y in ((27, 83), (30, 88), (34, 93)):
        _stamp(draw, x, y, "I5\n43")

    # The temples tuck behind the curls. Broad patches of lit skin
    # leave room for hand-set marks on the cheek, nose and eyelids.
    shape("K", (47, 17), (31, 23), (28, 35), (30, 52), (33, 59),
          (41, 67), (45, 70), (47, 70))
    shape("W", (47, 19), (32, 24), (29, 36), (31, 52), (34, 59),
          (41, 66), (45, 69), (47, 69))
    shape("s", (47, 20), (32, 24), (30, 37), (32, 52), (35, 59),
          (42, 66), (45, 68), (47, 68))
    shape("d", (47, 21), (33, 25), (30, 37), (32, 50), (36, 59),
          (43, 66), (45, 68), (47, 68))
    shape("D", (47, 23), (34, 25), (31, 38), (32, 49), (37, 59),
          (44, 67), (47, 68))
    shape("f", (47, 24), (34, 26), (31, 38), (33, 49), (37, 58),
          (43, 65), (45, 67), (47, 67))
    shape("F", (47, 25), (37, 26), (31, 36), (33, 45), (34, 52),
          (39, 59), (44, 65), (47, 66))
    shape("H", (47, 26), (39, 27), (34, 34), (45, 36), (47, 40))
    shape("f", (31, 41), (38, 38), (43, 39), (46, 42), (44, 45),
          (39, 50), (33, 52))
    shape("D", (31, 42), (39, 39), (45, 43), (42, 47), (35, 49), (32, 49))
    line("H", (33, 49), (36, 48), (38, 48))
    line("H", (35, 51), (37, 50), (41, 50))
    line("P", (34, 50), (38, 49), (41, 49))
    line("H", (45, 64), (47, 64))

    # Arched brows and a gold highlight over the dark lash line.
    _stamp(draw, 30, 33, """
        ......sssss
        ....sWWWwwwWs
        ...swwWWWWWwwWs
        ..wsdDDdddsWwwws
        .dDFfffffDDdssWW
        ddffDDdddddDDdss
        dDDssWWWWWWsddD
        DdsWssdddssWWsd
        sWsdDFffffDdssd
        wdDFHHHHHFffDds
    """)
    if awake:
        _stamp(draw, 29, 40, """
            ....dsWssssss
            .w..wkkkkkkkwW
            ..kkkkkqQQQQkws
            .wkkk46qQkkAY6kW
            ...wk56qAkkxY6Kw
            ....w46qxAAx65s
            .....swqQqaQws
            .....pDddssdD
        """)
    else:
        _stamp(draw, 29, 40, """
            ..w..dDffffDDd
            .kw.w.dFHHHFFDd
            ..kkkwWdHHHHHFFs
            ..wkkkkkkwwwwwww
            ...kwkkkkkkkkkws
            ....wkwkkwwkwdD
            .....w..w..wdD
            ......ddDsddD
        """)

    # The outer locks trail over the shoulders, behind the earrings.
    shape("g", (47, 5), (39, 5), (28, 10), (18, 21), (47, 21))
    shape("b", (47, 5), (36, 7), (27, 11), (20, 17), (17, 24),
          (14, 33), (13, 46), (10, 56), (9, 66), (8, 74),
          (4, 80), (4, 95), (21, 95), (22, 89), (20, 81),
          (20, 72), (24, 66), (30, 60), (32, 54),
          (31, 45), (29, 37), (38, 28), (47, 23))
    shape("L", (47, 6), (35, 8), (27, 12), (21, 18), (18, 24),
          (15, 33), (14, 47), (11, 57), (10, 66), (8, 75),
          (5, 80), (5, 95), (20, 95), (19, 84), (18, 75),
          (23, 65), (29, 59), (31, 54), (30, 45), (28, 37),
          (37, 27), (47, 20))
    shape("o", (47, 6), (34, 8), (27, 13), (21, 18), (18, 27),
          (16, 33), (15, 46), (12, 57), (11, 64), (14, 77),
          (15, 86), (12, 95), (6, 95), (8, 78), (15, 68),
          (19, 63), (24, 56), (27, 48), (27, 35), (36, 26),
          (42, 23), (47, 16))
    shape("G", (47, 6), (35, 8), (28, 11), (21, 18), (19, 27),
          (22, 25), (30, 23), (37, 22), (43, 16), (47, 12))
    shape("g", (47, 6), (37, 6), (32, 9), (30, 10), (24, 14), (21, 19),
          (28, 16), (34, 16), (40, 14), (46, 11))
    line("I", (47, 5), (40, 5), (34, 7), (27, 10), (22, 15),
         (19, 20), (17, 25))
    line("O", (31, 10), (28, 12), (26, 15))
    line("G", (30, 10), (28, 11), (23, 16))
    line("G", (38, 17), (35, 18), (30, 19))
    line("J", (44, 7), (38, 7), (32, 9), (27, 13))
    line("O", (47, 8), (47, 12), (45, 16))
    line("l", (47, 10), (47, 13), (44, 19), (39, 23), (34, 25))
    line("J", (46, 12), (43, 17), (37, 21), (33, 22))
    shape("O", (31, 25), (22, 29), (18, 35), (16, 46),
          (13, 57), (12, 65), (15, 71), (14, 63), (23, 51),
          (25, 45), (25, 34))
    shape("G", (26, 28), (19, 33), (17, 39), (16, 48),
          (13, 56), (12, 63), (15, 58), (19, 53), (23, 43), (23, 34))
    shape("g", (22, 32), (18, 37), (17, 45), (18, 43))
    line("g", (25, 34), (24, 44), (21, 50), (16, 57))
    line("J", (15, 38), (14, 46), (11, 56), (10, 64), (11, 69))
    shape("l", (18, 60), (16, 67), (17, 73), (22, 62),
          (28, 54), (25, 51), (23, 55))
    shape("G", (9, 72), (5, 81), (5, 95), (17, 95), (19, 91),
          (17, 82), (11, 77))
    shape("g", (10, 75), (5, 82), (6, 95), (12, 95), (15, 88), (14, 81))
    line("J", (10, 73), (7, 77), (5, 84), (5, 92))
    line("o", (10, 70), (13, 77), (16, 81), (17, 88), (15, 95))
    line("G", (12, 70), (15, 76), (19, 83), (20, 89))

    # Fine strands sparkle where the locks turn over.
    line("O", (30, 25), (25, 28), (21, 33), (17, 40))
    line("g", (27, 27), (24, 30), (21, 35))
    line("G", (18, 30), (17, 34), (17, 38))
    line("g", (11, 62), (11, 66), (13, 71))
    line("l", (20, 51), (16, 57), (15, 63))
    line("O", (25, 55), (20, 60), (18, 65))
    line("J", (12, 72), (16, 78), (17, 83))
    line("G", (8, 77), (12, 82), (13, 90), (12, 95))
    line("J", (7, 77), (10, 82), (11, 87))
    line("G", (9, 93), (8, 95))
    line("l", (15, 77), (18, 80), (20, 88), (18, 95))

    # An S-shaped forelock in front of each ear.
    shape("l", (32, 27), (27, 33), (26, 38), (27, 46), (28, 54),
          (26, 59), (21, 63), (18, 69), (19, 77), (22, 81),
          (21, 73), (23, 67), (30, 61), (32, 56), (31, 44),
          (30, 38), (32, 33), (37, 27))
    line("L", (34, 27), (30, 32), (28, 38), (30, 52),
         (28, 58), (23, 64), (21, 70), (22, 75))
    line("G", (33, 27), (28, 34), (27, 38), (29, 52), (28, 58),
         (21, 65), (19, 70), (19, 75))
    line("I", (29, 45), (30, 54), (29, 58), (23, 64),
         (21, 68), (21, 74), (23, 77))
    line("G", (24, 63), (21, 68), (21, 74), (23, 77))
    line("J", (19, 46), (17, 51), (14, 55), (12, 59))
    line("O", (16, 54), (14, 57), (13, 60))
    line("O", (29, 59), (24, 65), (23, 71), (26, 76))
    line("G", (28, 61), (25, 65), (24, 70), (25, 74))
    line("L", (24, 65), (23, 70), (23, 73), (25, 76))
    line("I", (29, 43), (30, 54))
    line("g", (27, 57), (25, 59), (20, 64), (18, 71))
    line("J", (20, 67), (19, 70), (20, 75), (22, 78))
    _stamp(draw, 22, 48, """
        ...blb
        ..lIglb
        ..oJglb
        ...bGb
        ..bIGGb
        .bGgJOob
        .lJIGOlb
        ..oGOLb
        ...bOb
        ..blGb
        .bJIGOb
        .bJgOlb
        ..boob
        ...bb
    """)

    # The silver circlet slopes gently down to the centre.
    line("l", (18, 24), (25, 26), (35, 27), (47, 27))
    line("1", (18, 23), (26, 24), (33, 25), (47, 26))
    line("4", (18, 22), (26, 23), (33, 24), (47, 25))
    line("6", (18, 21), (26, 22), (33, 23), (47, 24))
    line("2", (19, 20), (26, 21), (33, 22), (47, 23))
    for x, y in ((22, 16), (33, 17)):
        _stamp(draw, x, y, """
            ....1
            ...1I2
            ..2I653
            .3I65432
            2I6644531
            .3543341
            ..34551
            ...341
            ....1
        """)
    _stamp(draw, 40, 17, """
        .......2
        ......2I
        .....2I6
        ....3I6q
        ...2I6qX
        ..2I6qXA
        .3I6qXAa
        2I64qXAA
        .254qAAa
        ..234qAa
        ...234qa
        ....234q
        .....234
        ......12
        .......1
        .......l
    """)
    return panel


def _portrait(awake):
    left = _half(awake)
    portrait = Image.new("RGBA", (96, 96))
    portrait.paste(left, (0, 0))
    portrait.paste(left.transpose(Image.Transpose.FLIP_LEFT_RIGHT), (48, 0))
    draw = ImageDraw.Draw(portrait)

    # The bridge and tip of the nose turn slightly into the light.
    _stamp(draw, 44, 40, """
        ..HHFd
        ..HHFd
        ..HHFD
        ..HHFD
        ..HHFD
        ..HHFD
        ..HHFD
        .FHHFD
        .FHHFD
        .HJJFDD
        fFHHFDDf
        sDfffDDs
        .sWdsWs
        ..fDDd
        ...DfD
    """)
    _stamp(draw, 41, 55, """
        .......D
        .....p..p
        ..psRppppRsp
        sRrrrwwwwrrRRs
        ..sRpPHpppRs
        ....pppppp
        ....fDddDf
        ......HH
    """)
    _stamp(draw, 45, 20, """
        ...Q
        ..xAQ
        .XxAaQ
        XXxAaQ
        xXxAaQ
        xxAAaQ
        .xAaa
        ..aA
    """)
    _stamp(draw, 44, 21, "..I\n.III\n..I")
    if awake:
        _stamp(draw, 37, 42, "I\nY")
        _stamp(draw, 55, 42, "I\nY")
    return portrait


def build():
    return {
        "portraits/maelis_sleeping.png": _portrait(False),
        "portraits/maelis.png": _portrait(True),
    }
