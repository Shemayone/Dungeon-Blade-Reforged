"""Odrun Half-Hand: her 96px portrait, the 64px strip she stands in camp
with, and the one she is met with under the hill.

A lean old soldier in a quilted coat gone the colour of tallow, grey hair
cut with a knife, a pipe held in the two fingers of her left hand. The
light comes from the right of the portrait, as on her pupil.
"""

from PIL import Image, ImageDraw

from bestiary import SKULL, Creature, tint
from pixel import strip
from players import COAT, FACE, FAR, JERKIN, LEGS, NEAR, THRUST, fallen, frame

# Umber ink, weathered skin that has been out of the sun, iron-grey hair,
# tallow linen, dull red binding, briar wood.
PALETTE = {
    "k": "1a1320", "K": "2d1c28",
    "b": "4a2a2c", "w": "6d4038", "s": "936050", "d": "b57f64",
    "D": "cf9a79", "f": "e3b792", "F": "f1d2ae", "H": "fbe8ca",
    "1": "2c2c39", "2": "4b4b5a", "3": "6f7079", "4": "989893",
    "5": "c0bdae", "6": "e4dfcb",
    "q": "33291f", "Q": "574634", "h": "7d694c", "j": "a48d67", "J": "c8b286", "T": "e4d3a8",
    "r": "4a1720", "R": "83252b", "p": "b8413a",
    "l": "3c2019", "L": "6a3a24", "o": "9b6033", "O": "d79b45", "G": "ffd984",
    "i": "3d5a56", "I": "8fb3a2", "e": "efe6d2",
    "z": "5c5a68", "Z": "8b8993",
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

    # Narrow shoulders in a quilted coat, stitched in upright channels.
    shape("k", (6, 95), (9, 84), (18, 75), (34, 69), (64, 69), (78, 74), (87, 83), (90, 95))
    shape("q", (8, 95), (11, 85), (19, 77), (35, 71), (63, 71), (77, 76), (85, 84), (88, 95))
    shape("Q", (13, 95), (16, 84), (24, 77), (37, 73), (62, 72), (76, 77), (84, 85), (87, 95))
    shape("h", (24, 95), (28, 80), (38, 75), (62, 73), (75, 78), (82, 86), (85, 95))
    shape("j", (42, 95), (44, 80), (62, 75), (74, 79), (81, 87), (83, 95))
    shape("J", (60, 95), (59, 80), (64, 77), (73, 80), (79, 87), (80, 95))
    for x, top, lit in ((17, 85, 0), (23, 80, 0), (30, 78, 0), (37, 77, 0), (45, 80, 1), (53, 80, 1), (61, 78, 1), (68, 79, 1), (75, 82, 1), (81, 88, 1)):
        line("q" if not lit else "Q", (x, top), (x - (48 - x) // 12, 95))
        line("j" if not lit else "T", (x + 2, top + 2), (x + 2 - (48 - x) // 12, 95))
    for x, y in ((27, 86), (34, 90), (57, 87), (65, 91), (72, 86), (78, 92)):
        _stamp(draw, x, y, "qq")

    # A long sinewy neck out of a stood-up collar.
    shape("b", (37, 58), (60, 58), (62, 76), (50, 80), (36, 76))
    shape("w", (41, 60), (60, 60), (61, 75), (51, 78), (41, 75))
    shape("s", (49, 62), (60, 61), (60, 74), (52, 77))
    line("d", (57, 63), (58, 74))
    line("b", (50, 66), (52, 77))
    line("D", (59, 64), (60, 71))
    shape("k", (30, 78), (33, 68), (38, 70), (50, 79), (61, 70), (66, 67), (70, 78), (60, 84), (50, 87), (39, 84))
    shape("Q", (32, 77), (34, 70), (38, 72), (49, 81), (49, 85), (39, 82))
    shape("J", (51, 81), (61, 72), (65, 69), (68, 77), (59, 82), (51, 85))
    shape("T", (59, 76), (65, 71), (67, 76), (61, 80))
    line("R", (33, 71), (38, 73), (49, 82))
    line("p", (51, 82), (61, 73), (65, 70))

    # Grey hair, cropped, behind the skull.
    shape("k", (25, 42), (25, 27), (31, 15), (42, 8), (56, 8), (67, 14), (73, 26), (72, 42), (68, 46), (29, 48))
    shape("1", (27, 42), (27, 28), (33, 17), (43, 10), (55, 10), (65, 16), (71, 27), (70, 41), (66, 44), (31, 46))

    # Ears. The left one stopped being much use long ago: a nick is gone
    # from it.
    shape("k", (26, 40), (30, 38), (33, 50), (30, 53), (27, 49))
    shape("w", (27, 41), (30, 40), (32, 50), (30, 51), (28, 48))
    line("k", (26, 42), (29, 43))
    shape("k", (66, 50), (67, 38), (72, 38), (73, 44), (70, 52))
    shape("d", (67, 49), (68, 40), (71, 39), (72, 44), (69, 50))
    line("F", (70, 40), (71, 44), (69, 48))
    line("w", (69, 42), (68, 47))

    # A long hard face, hollow under the cheekbone.
    shape("b", (31, 24), (66, 24), (68, 44), (65, 56), (58, 66), (51, 70), (44, 69), (36, 59), (31, 46))
    shape("w", (32, 25), (66, 25), (67, 44), (64, 55), (57, 65), (51, 68), (45, 67), (38, 58), (33, 45))
    shape("s", (36, 25), (66, 25), (66, 44), (63, 54), (56, 64), (50, 66), (42, 57), (38, 45))
    shape("d", (43, 25), (65, 25), (65, 44), (62, 50), (55, 52), (48, 50), (44, 44))
    shape("D", (49, 26), (64, 26), (64, 41), (59, 48), (52, 45))
    shape("f", (52, 26), (63, 26), (63, 35), (56, 36), (52, 33))
    shape("F", (55, 27), (62, 27), (62, 32), (57, 33))
    # Cheekbone, and the hollow below it.
    shape("f", (54, 45), (65, 41), (65, 46), (59, 50), (54, 49))
    shape("F", (58, 45), (64, 43), (63, 46), (59, 48))
    shape("s", (55, 51), (64, 48), (62, 55), (57, 60), (54, 56))
    shape("w", (57, 53), (62, 51), (60, 57), (57, 58))
    shape("s", (35, 47), (43, 47), (42, 52), (38, 52))
    shape("b", (37, 53), (42, 52), (44, 59), (41, 58))
    # A chin like the toe of a boot.
    shape("d", (45, 61), (56, 60), (56, 64), (51, 67), (47, 66))
    shape("D", (50, 61), (56, 60), (55, 64), (52, 65))
    line("F", (53, 62), (55, 61))
    # Forehead lines, and the old break in the bone, closed again.
    line("s", (40, 29), (47, 30), (53, 29))
    line("d", (54, 29), (62, 28))
    line("w", (42, 33), (48, 34))
    line("D", (55, 33), (61, 32))
    _stamp(draw, 45, 16, """
        ....H
        ...H.
        ...HF
        ..F..
        ..Hs.
        .F.s.
        .Fs..
        .H...
        F.s..
        fs...
    """)

    # Level brows; pale eyes that are looking at your feet.
    _stamp(draw, 34, 35, """
        .22333.....
        2333333322.
        .22..223332
        .wbbbbbw22w
        .bkkkkkkkbw
        wkeewiikewb
        .wbekIikebs
        ..wbbkkbbw.
        ..sswwwwss.
        .ss.dddss..
    """)
    _stamp(draw, 52, 34, """
        .....455566.
        .4455555555.
        4455544...45
        34DbbbbbbwDf
        wbkkkkkkkkbf
        bweewiikeebf
        .bbekIikebwf
        .DwbbkkbbwfF
        .fDwwwwwwDFF
        ..FfDDDDfFF.
    """)
    # Crow's feet from squinting along things.
    line("s", (63, 38), (66, 36))
    line("s", (64, 41), (67, 42))
    line("b", (33, 41), (31, 43))

    # A narrow nose, straight as a rule.
    _stamp(draw, 46, 37, """
        .sdDf
        .sdDF
        .wdDF
        .wdDF
        .wdDFf
        .wsDFf
        .wsDFf
        .wsDFF
        wwsDFHf
        wsdDFHF
        bsddDFfD
        kbwwdbkw
        .kbbwbb.
    """)
    # A shut mouth with the pipe stem in the corner of it.
    line("s", (43, 51), (41, 56))
    line("w", (56, 50), (58, 55))
    _stamp(draw, 43, 54, """
        ..wwsssddd.
        .wsswwwsddd.
        kkkkkkkkkkkb
        .wbssddDDdw.
        ..wwssddds..
        ....wwww....
    """)

    # The hair falls short and uneven, every way at once.
    shape("2", (27, 40), (27, 28), (33, 17), (43, 11), (55, 11), (65, 17), (70, 28), (70, 38),
          (67, 31), (65, 24), (61, 26), (58, 21), (53, 25), (50, 19), (45, 24), (41, 21), (37, 28), (34, 27), (32, 35), (30, 41))
    shape("3", (31, 28), (35, 19), (43, 13), (55, 12), (64, 18), (69, 28), (69, 34), (65, 22), (61, 23), (58, 18), (53, 22),
          (50, 16), (45, 21), (41, 18), (37, 25), (34, 24))
    shape("4", (46, 18), (48, 13), (56, 12), (64, 18), (68, 28), (64, 21), (60, 20), (57, 16), (53, 19), (50, 14))
    shape("5", (55, 13), (62, 17), (66, 23), (61, 18), (57, 15))
    for a, b, ink in (((52, 13), (56, 14), "6"), ((60, 16), (65, 21), "6"), ((38, 18), (43, 14), "4"), ((33, 25), (35, 21), "4"),
                      ((44, 16), (47, 14), "5"), ((67, 25), (69, 31), "6"), ((30, 33), (31, 28), "3")):
        line(ink, a, b)
    for points in (((34, 29), (36, 22), (41, 16)), ((43, 22), (45, 17), (48, 13)), ((52, 23), (52, 17), (54, 12)),
                   ((60, 24), (59, 18), (56, 13)), ((66, 28), (64, 21), (60, 15))):
        line("1", *points)
    for x, y in ((29, 22), (33, 14), (47, 8), (60, 9), (70, 20)):
        line("3", (x, y), (x + (1 if x < 48 else -1), y + 3))

    # The clay pipe, its bowl lit from within, and the hand that has it:
    # a thumb and two fingers' worth, and the healed ends of the rest.
    line("k", (52, 56), (66, 62), (72, 64))
    line("k", (52, 58), (66, 64), (72, 66))
    line("e", (53, 57), (66, 63), (72, 65))
    line("T", (53, 57), (58, 59))
    _stamp(draw, 69, 55, """
        ..kkkkkkk.
        .kGOpOGOGk
        .kLoRROoLk
        .kJTTeeeTk
        .kjJTeeeJk
        .kjJTTeeJk
        .khjJTTJjk
        ..khjJJjk.
        ..kkhjjkk.
        ....kkk...
    """)
    # Smoke, in no hurry.
    for x, y, ink in ((75, 52, "Z"), (76, 50, "Z"), (75, 48, "z"), (74, 46, "Z"), (75, 44, "z"), (77, 42, "z"), (78, 39, "z"), (77, 36, "z")):
        _stamp(draw, x, y, ink * 2 + "\n." + ink)
    _stamp(draw, 60, 64, """
        ..........kkkkk.....
        ........kkFFFfDk....
        ......kkFFFfDDsk....
        ...kkkkFFHFDDsk.....
        ..kFFFkFFFDDskkkk...
        .kFHFfkFFDdkkFFfDk..
        .kfFfDkFDdkFFHFfDsk.
        ..kDDskddkFFHFfDsk..
        ...kkkkskFFFffDsk...
        ...kDfDkkfFfDDskkk..
        ..kfFFfDkkkkkkkDfDk.
        ..kDfFfDskfFDkfFFDsk
        ..kdDDDDskDDskDfDdsk
        ...kdDDDDkkkkkkkkkk.
        ...ksdDDDDddDDdddsk.
        ....ksddDDDDDDddsk..
        ....kwssddddddsswk..
        ....kkwwssssswwkk...
        ....kRRkkkkkkkRpk...
        ....kRppRRRRppppk...
        ....kQhjjJJJTTJjk...
        ....kQhjjJJJTTJjk...
        ....kqQhjjJJJJjhk...
        ....kqQhjjJJJJjhk...
        ....kqQhhjjJJJjhk...
        ....kqQhhjjJJJjhk...
        ....kqQhhjjJJJjhk...
        ....kqQhhjjJJJjhk...
        ....kqQhhjjJJJjhk...
        ....kqQhhjjJJJjhk...
        ....kqQhhjjJJJjhk...
        ....kqQhhjjJJJjhk...
    """)
    return portrait


CROP = """
.....23233.
...2334344332
..233443444433
..234334334343
.22332......3
.2232
.222
.22
"""
PIPE = """
ooF...
..FFOO
...FFG
"""


def _figure(n):
    """A looter's stance, with her own coat and head on it."""
    f = frame("gravedigger", n, bare=n != 7)
    x, y = (3, 2) if n == 6 else (0, -int(n == 2))
    for v, row in enumerate(f.rows):
        for u, pixel in enumerate(row):
            if 15 + x <= u <= 44 + x and v < 16 + y:
                row[u] = "."
    # Quilted linen to the knee over the digger's boots.
    f.stamp(16 + x // 2, 34, COAT.translate(str.maketrans("bBaA", "wiIF")))
    linen = str.maketrans("fdDHbBaAwWlLOG", "wiIFwiIFwiIFiI")
    if n == 6:
        f.stamp(24, y + 18, "\n".join(row[:19] for row in THRUST.strip().splitlines()).translate(linen))
    else:
        f.stamp(36, y + 18, "\n".join(FAR.strip().splitlines()[:12]).translate(linen))
    f.stamp(19 + x, 16 + y, JERKIN.translate(linen))
    f.stamp(11 + x, 17 + y, "\n".join(NEAR.strip().splitlines()[:15]).translate(linen))
    f.stamp(15 + x, 31 + y, "rRRRR\n.rrrr")
    for u in (24, 28, 32):
        for v in range(20, 34, 1):
            if f.rows[v + y][u + x] in "iIF":
                f.rows[v + y][u + x] = "w" if v % 3 else "i"
    f.stamp(20 + x, 31 + y, "wwWWWWWWWWWWWWww\nWllllOGOllllllWw\n.wwwwOGOwwwwwww")
    f.stamp(27 + x, 6 + y, FACE)
    f.stamp(25 + x, 3 + y, CROP)
    f.stamp(37 + x, 12 + y, PIPE)
    # Her sword, point down when she stands and level when she does not.
    if n == 6:
        f.stamp(43, 21, """
            ..G
            ..O................
            LLO44444444444444443
            wwO33333333333333322
            ..O................
            ..G
        """)
    elif n != 7:
        f.stamp(41, 24 + y, """
            ...w
            ..wLw
            ..wLw
            ..wLw
            GOOGOOG
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..343
            ..342
            ..32
            ..2
        """)
        f.stamp(41, 25 + y, ".DDDd\ndHDDDd\ndDDddf\n.dddf")
    return f


def _dead(pose):
    """What is left of her under the hill, still on guard."""
    f = Creature()
    step = pose == 2
    x, y = (4 if step else 0), (0, 1, 2, 1)[pose]
    f.stamp(12, 37, tint(LEGS, "fdDHwWlL", "wiIFkwWl"))
    f.stamp(15 + x // 2, 32, tint(COAT, "bBaA", "wWii"))
    f.stroke("kwiIik", (34 + x, 21 + y), (41, 27 + y if not step else 26))
    f.bone((41, 27 + y) if not step else (41, 26), (45, 27))
    f.stamp(18 + x, 16 + y, tint(JERKIN, "bBaAwWlL", "KwWiKwWi"))
    for u in (24, 28, 32):
        for v in range(21, 33):
            f.stamp(u + x, v + y, "w" if v % 3 else "W")
    f.stamp(19 + x, 31 + y, "wwwwwwwwwwwwwwww\nWWWWWOGOWWWWWWWw\n.wwwwOGOwwwwwww")
    f.stamp(24 + x, 6 + y, SKULL)
    f.stamp(24 + x, 4 + y, """
        ....1212.
        ..12232321
        .1232.1.232
        .121.....12
        122
        12
        121
        .1
    """)
    # The break in it, from above.
    f.stamp(31 + x, 6 + y, "k\n.k\nkk\n.k")
    # The hand that is short of three.
    f.bone((19 + x, 21 + y), (12 + x, 31 + y), (18 + x, 38 + y))
    f.stamp(11 + x, 18 + y, "..wiIiw\n.wiIIiiw\nwiIIiwww\nwiiiwww\n.wwwww")
    f.stamp(17 + x, 38 + y, ".iIi\niIIIi\n.iIiFi\n...i.Fi\n....i")
    if pose == 3:
        return f.down()
    if step:
        f.stroke("k432k", (46, 27), (60, 27))
        f.stamp(44, 22, "..G\n..O\n..O\n..OG\n.iIO\niIFO\n.iiO\n..O\n..G")
    else:
        # Held low and a little behind the knee, where it is hard to measure.
        f.stroke("k432k", (45, 29 + y), (57, 53))
        f.stamp(41, 26 + y, ".....OG\n.iIiO\niIFIOG\n.iIOO\nGOO")
    return f


def build():
    poses = [_figure(n).sprite() for n in (0, 2, 6)]
    poses.append(fallen(_figure(7)))
    return {
        "portraits/odrun.png": _portrait(),
        "creatures/odrun.png": strip(poses),
        "creatures/half_hand.png": strip([_dead(n).sprite() for n in range(4)]),
    }


if __name__ == "__main__":
    for path, image in build().items():
        image.save("/tmp/look/" + path.replace("/", "_"))
