"""The Wyrm as it is spoken with: its face, bent down to a guest in a dark
hall, and the black slab that it talks through before that.

Both are 96 pixels. The face is drawn as a left half and folded over. There
is no lamp in its hall, so what light there is comes up out of its throat,
and the brow and the horns go off into the dark.
"""

import math

from PIL import Image, ImageDraw

INK = {
    # Bone, from the hollows out.
    "k": "#120e18", "K": "#231c2b", "w": "#3a303f", "W": "#574a55",
    "i": "#7b6b6c", "I": "#a59382", "F": "#cfbd9b", "4": "#efe2bf",
    # The fire in it.
    "a": "#0d3442", "A": "#17667a", "x": "#2fa5b6", "X": "#7fe0e0",
    "Y": "#d9fff6",
    # Somebody gave it a crown.
    "o": "#6d4318", "O": "#b27a22", "G": "#e3b43c", "g": "#fbe486",
    "r": "#7c2440", "R": "#c94f6b",
    # The slab.
    "1": "#0b0b11", "2": "#15151e", "3": "#20212d", "5": "#2f3140",
    "6": "#454a5b", "7": "#6a7183",
}


def _stamp(draw, x, y, rows):
    for j, row in enumerate(rows.strip("\n").splitlines(), y):
        for i, pixel in enumerate(row.strip(), x):
            if pixel != ".":
                draw.point((i, j), fill=INK[pixel])


def _mirror(half):
    whole = Image.new("RGBA", (96, 96))
    whole.alpha_composite(half, (0, 0))
    whole.alpha_composite(half.transpose(Image.FLIP_LEFT_RIGHT), (48, 0))
    return whole


def _face():
    panel = Image.new("RGBA", (48, 96))
    draw = ImageDraw.Draw(panel)

    def shape(ink, *corners):
        draw.polygon(corners, fill=INK[ink])

    def line(ink, *points, width=1):
        draw.line(points, fill=INK[ink], width=width)

    # The neck, going back into the dark, lit from inside.
    shape("k", (30, 95), (28, 74), (34, 62), (47, 62), (47, 95))
    for y, ink in ((74, "w"), (81, "W"), (88, "W")):
        shape("k", (25, y + 1), (31, y - 2), (47, y - 1), (47, y + 6), (31, y + 6))
        shape(ink, (26, y + 1), (32, y - 1), (40, y), (40, y + 4), (32, y + 5))
        line("i", (28, y + 1), (33, y), (39, y + 1))
    shape("a", (41, 66), (47, 66), (47, 95), (39, 95))
    shape("A", (43, 70), (47, 68), (47, 95), (42, 95))
    shape("x", (45, 74), (47, 72), (47, 95), (44, 95))

    # Horns, three to a side. The farthest are hardly there.
    shape("K", (24, 36), (12, 30), (4, 19), (3, 8), (9, 18), (17, 25), (28, 30))
    line("w", (22, 34), (12, 27), (6, 18))
    for y, reach, ink in ((41, 7, "K"), (48, 5, "w"), (54, 12, "K"), (61, 17, "K")):
        shape(ink, (reach, y - 8), (24, y - 2), (27, y + 4), (18, y + 1))
        line("W" if ink == "w" else "w", (reach + 1, y - 7), (20, y - 1))
    shape("k", (34, 31), (25, 22), (20, 10), (21, 0), (26, 11), (33, 20), (40, 26))
    shape("w", (33, 29), (26, 21), (22, 10), (22, 3), (27, 13), (33, 21), (38, 26))
    shape("W", (34, 27), (28, 20), (24, 11), (28, 16), (34, 22), (37, 25))
    for x, y in ((25, 13), (28, 18), (31, 22)):
        line("k", (x - 2, y + 2), (x + 2, y))

    # The skull: brow, cheek, and a long muzzle bent towards you.
    shape("k", (47, 21), (34, 24), (22, 33), (17, 43), (20, 52), (27, 57),
          (29, 65), (31, 75), (38, 81), (47, 82))
    shape("w", (47, 22), (35, 25), (24, 34), (19, 43), (21, 50), (28, 55),
          (31, 64), (33, 73), (39, 79), (47, 80))
    shape("W", (47, 23), (37, 26), (27, 34), (22, 42), (23, 48), (30, 53),
          (33, 63), (35, 72), (40, 77), (47, 78))
    # The brow ridge, a heavy one, and the long bone down the middle.
    shape("i", (47, 26), (38, 29), (28, 36), (21, 42), (24, 43), (33, 39),
          (41, 42), (43, 50), (41, 62), (42, 74), (47, 76))
    shape("I", (47, 31), (41, 32), (32, 37), (25, 41), (33, 38), (42, 40),
          (45, 50), (43, 62), (44, 73), (47, 74))
    shape("F", (47, 42), (45, 45), (46, 52), (45, 62), (45, 71), (47, 72))
    line("4", (47, 50), (47, 69))
    line("I", (24, 42), (32, 38), (39, 38))
    line("F", (27, 40), (33, 37), (37, 37))
    # Cracks and a seam, so that it is old.
    line("w", (47, 23), (46, 28), (47, 33), (46, 38))
    line("w", (38, 30), (36, 33), (37, 35))
    line("W", (44, 53), (42, 56), (43, 59))

    # The eye. It is looking at you, and it is interested.
    shape("k", (25, 45), (30, 42), (37, 42), (41, 46), (40, 52), (34, 54), (28, 51))
    shape("a", (28, 47), (32, 44), (37, 45), (39, 48), (37, 51), (33, 52), (30, 50))
    _stamp(draw, 30, 45, """
        ..AAAA..
        .AxXXxA.
        AxXYYXxA
        AxXYYXxA
        .AxXXxA.
        ..AxxA..
    """)
    # A little of it runs down the cheek and catches the edge of the bone.
    line("A", (29, 53), (31, 56), (31, 60))
    line("x", (30, 55), (31, 57))
    line("I", (22, 45), (24, 49), (29, 53))
    line("i", (30, 56), (33, 63), (34, 70))
    line("I", (32, 58), (34, 64), (35, 69))

    # The nostril, with the cold coming out of it.
    shape("k", (38, 68), (41, 65), (43, 67), (42, 72), (39, 72))
    line("A", (40, 70), (41, 71))
    line("x", (41, 70), (41, 70))

    # The upper teeth. People look at them and then they don't listen.
    shape("k", (30, 73), (35, 76), (47, 79), (47, 91), (41, 91), (34, 86), (30, 79))
    shape("a", (36, 81), (47, 83), (47, 90), (42, 90), (37, 86))
    shape("A", (42, 84), (47, 84), (47, 89), (43, 88))
    shape("x", (45, 85), (47, 85), (47, 88), (45, 87))
    for x, y, n in ((32, 75, 5), (34, 76, 5), (37, 77, 9), (41, 78, 5), (44, 79, 6), (47, 79, 4)):
        for j in range(n):
            half = max(0, (n - j) // 4)
            for i in range(-half, half + 1):
                ink = "4" if i <= 0 and j < n - 2 else "F"
                if 0 <= x + i < 48:
                    draw.point((x + i, y + j), fill=INK[ink if j else "I"])
    # The lower jaw, dropped a little: it is about to say something.
    shape("k", (27, 78), (31, 80), (34, 88), (41, 93), (47, 94), (47, 95), (33, 95), (28, 88))
    shape("W", (28, 80), (31, 83), (33, 90), (40, 94), (47, 95), (34, 95), (30, 89))
    line("i", (29, 82), (32, 90), (38, 94))
    line("I", (33, 90), (37, 93))
    for x, y, n in ((35, 89, 4), (39, 91, 6), (43, 93, 4)):
        for j in range(n):
            draw.point((x, y - j), fill=INK["F" if j else "I"])
            if j < 2:
                draw.point((x + 1, y - j), fill=INK["I"])
    return panel


CROWN = """
...........................g...........................
..g........................G........................g..
..G............g..........gGo..........g............G..
..Go..........gGo.........GGo.........gGo..........GOo.
..GOo.........GOo........gGROo........GOo.........gOo..
..gGOo.......gGOOo.......GrRrOo......gGOOo.......gGOo..
...GGOo.....gGGOOo......gGGrOOo.....gGGOOo......gGOo...
...gGGOOoogGGOrOOOo...ogGGGGOOOoo..gGGOrOOOooogGGOOo...
....gGGGGGGGOrRrOOOGGGGGGgGGGOOOGGGGGOrRrOOOOGGGGOo....
.....oGGgGGGGOrOOGGGGgGGGGGGGGGOOGGGGGOrOOGGGOOOo......
......oooOOGGGGGGGGGGOOOOOOOOOOGGGGGGGGOOOOOooo........
..........ooooOOOOOOoooooooooooOOOOOOOoooo.............
"""


def wyrm():
    image = _mirror(_face())
    draw = ImageDraw.Draw(image)
    # It has slipped to one side. Nobody has liked to say so.
    crown = Image.new("RGBA", (60, 14))
    _stamp(ImageDraw.Draw(crown), 0, 0, CROWN)
    for column in range(60):
        strip = crown.crop((column, 0, column + 1, 14))
        image.alpha_composite(strip, (column + 20, 17 + (column - 30) // 11))
    # What it is thinking of saying next.
    for x, y, ink in ((47, 87, "Y"), (48, 87, "Y"), (47, 86, "X"), (48, 86, "X")):
        draw.point((x, y), fill=INK[ink])
    return image


def slab():
    """The slab over the stair, with somebody on the other side of it."""
    image = Image.new("RGBA", (96, 96))
    draw = ImageDraw.Draw(image)
    outline = [(9, 95), (7, 40), (13, 18), (28, 6), (50, 2), (71, 7), (84, 20), (89, 44), (87, 95)]
    draw.polygon(outline, fill=INK["1"])
    # Cold light round the edge of it, which is where the voice comes out.
    draw.line(outline, fill=INK["a"], width=3)
    draw.line(outline, fill=INK["A"], width=1)
    # Most of it comes out at the bottom.
    draw.line([(7, 60), (9, 95)], fill=INK["x"])
    draw.line([(88, 66), (87, 95)], fill=INK["x"])
    draw.line([(8, 80), (9, 95)], fill=INK["X"])
    draw.line([(88, 84), (87, 95)], fill=INK["X"])
    inner = [(12, 95), (10, 41), (16, 20), (30, 9), (50, 5), (69, 10), (81, 22), (86, 45), (84, 95)]
    draw.polygon(inner, fill=INK["2"])
    draw.polygon([(14, 95), (13, 42), (18, 23), (31, 12), (50, 8), (62, 11), (40, 30), (24, 60), (22, 95)],
                 fill=INK["3"])
    draw.line([(13, 60), (13, 42), (18, 23), (31, 12), (49, 8), (60, 10)], fill=INK["6"])
    draw.line([(16, 24), (30, 11), (46, 8)], fill=INK["7"])
    # Chips and one long crack that did not go through.
    draw.line([(70, 12), (66, 22), (70, 31), (64, 39)], fill=INK["1"])
    draw.line([(71, 13), (67, 22), (71, 31)], fill=INK["5"])
    for x, y in ((22, 80), (75, 60), (30, 24), (78, 84), (20, 52)):
        draw.line([(x, y), (x + 3, y + 1)], fill=INK["1"])
        draw.point((x + 1, y + 2), fill=INK["6"])
    # The ring and the coil, cut deep and rubbed with red.
    draw.ellipse((21, 24, 75, 78), outline=INK["1"], width=4)
    draw.ellipse((22, 25, 74, 77), outline=INK["r"], width=2)
    draw.arc((22, 25, 74, 77), 170, 280, fill=INK["R"], width=1)
    coil = []
    for step in range(0, 125):
        turn = step / 10.0
        reach = 1.5 + turn * 1.45
        coil.append((48 + reach * math.cos(turn), 51 + reach * math.sin(turn)))
    draw.line([(x, y + 1) for x, y in coil], fill=INK["1"], width=3)
    draw.line(coil, fill=INK["7"], width=1)
    # It breathes out, down by your knees, where the stone is warm.
    for x, y, ink in ((4, 90, "A"), (3, 86, "a"), (5, 82, "A"), (2, 79, "a"),
                      (91, 90, "A"), (93, 85, "a"), (90, 80, "A"), (93, 74, "a")):
        draw.point((x, y), fill=INK[ink])
        draw.point((x, y + 1), fill=INK[ink])
    return image


def build():
    return {"portraits/wyrm.png": wyrm(), "portraits/black_slab.png": slab()}
