"""Who opened the gate: the king's chamberlain and his riders, the two who
died over it, the letter and the key.

The chamberlain is all one dark grey, with the chain of office for the only
light on him. His riders are the man-at-arms without the feathers. Both of
the dead are drawn as they were found, plain and lit under the pointer.
"""

from PIL import Image, ImageDraw

from bestiary import Creature, strip_poses, tint
from creatures_folk import BOOTS, GIRDLE
from creatures_hired import BLADE, HELM
from king_portrait import INK, _stamp
from pixel import PALETTE, Sprite, fit, ground_frames, strip
from players import CLOAK, FACE, FAR, FIST, JERKIN, KILT, LEGS, NEAR, ROBE, THRUST

SKIRT = """
......bBBBaBBBBBb
......bBBBaBBbBBBb
.....bBBBaBBBbBBBb
.....bBBBaBBBbBBBBb
.....bBBaBBBBbBBBBb
....bBBBaBBBBbBBBBBb
....bBBBaBBBbBBBBBBb
....bBBaBBBBbBBBaBBb
...bBBBaBBBBbBBBaBBBb
...bBBBaBBBbBBBBaBBBb
...bBBaBBBBbBBBBBaBBb
..bBBBaBBBBbBBBBBaBBBb
..bBBBaBBBbBBBBBBaBBBb
..bBBaBBBBbBBBBBBBaBBb
..bbbbbbbbbbbbbbbbbbbb
"""


def chamberlain(pose):
    """He stands very straight and keeps a list."""
    f = Creature()
    y = (0, 1, 0, 0)[pose]
    f.stamp(14, 37, BOOTS)
    f.stamp(15, 34, tint(SKIRT, "bBa", "056"))
    f.stamp(20, 17 + y, tint(ROBE, "bBafdD", "056665"))
    # The chain of office, shoulder to shoulder, and what hangs on it.
    f.stamp(23, 20 + y, """
        O.........O
        .G.......G
        ..OG...GO
        ....OGO
        ....GJG
        .....O
    """)
    f.stamp(20, 32, tint(GIRDLE, "oOG", "123"))
    # Two keys, where there is room on the ring for three.
    f.stamp(21, 36, ".3.\n3.3\n.3.\n.2\n.23\n.2")
    f.stamp(25, 36, ".3.\n3.3\n.3.\n.2\n.23\n.2")
    f.stamp(26, 8 + y, FACE)
    f.stamp(24, 5 + y, """
        ....7888887
        ..67888888887
        .6788878878877
        .678866666k667
        .67866
        .6786
        .6666
        ..66
    """)
    f.stamp(12, 18 + y, tint(NEAR, "fdDHbBa", "0566056"))
    if pose == 3:
        return f.down()
    if pose == 2:
        # He puts a stroke on it.
        f.stroke("05650", (36, 22), (42, 27), (47, 24))
        f.stamp(44, 14, "FFFFFFF\nFkkkkFE\nFFFFFFE\nFkkkFFE\nFFFFFFE\nFkkkkFE\nFFFFFFE\nEEEEEEE")
        f.stamp(45, 22, "dDd\nfdd")
        f.stamp(40, 17, "...8\n..8\n.k")
    else:
        f.stroke("05650", (36, 22 + y), (40, 29 + y), (45, 29 + y))
        f.stamp(44, 21 + y, "FFFFFFF\nFkkkkFE\nFFFFFFE\nFkkkFFE\nFFFFFFE\nFkkkkFE\nFFFFFFE\nEEEEEEE")
        f.stamp(44, 28 + y, "dDd\nfdd")
    return f


def rider(pose):
    f = Creature()
    thrust = pose == 2
    x, y = ((0, 0), (0, 1), (3, 1), (0, 0))[pose]
    f.stamp(6 + x, 15 + y, tint(CLOAK, "bBaA", "0567"))
    f.stamp(14, 37, tint(LEGS, "fdDH", "k056"))
    if not thrust:
        f.stamp(36, 18 + y, tint(FAR, "fdDH", "k123"))
    f.stamp(19 + x, 16 + y, tint(JERKIN, "bBaA", "0567"))
    for j in range(5):
        f.stamp(24 + x, 21 + y + 2 * j, "1213121312131\n2121212121212")
    f.stamp(20, 31, tint(KILT, "rRpvK", "056K0"))
    f.stamp(27 + x, 8 + y, FACE)
    f.stamp(23 + x, 4 + y, tint(HELM, "oOG", "123"))
    f.stamp(30 + x, 12 + y, "fDkkkD\nfdf4kD\ndddDdDH\nfdDDDd\n.fdddf\n..ffd")
    if thrust:
        f.stamp(21 + x, 20 + y, tint(THRUST, "fdDH", "k123"))
        f.stamp(41, 18 + y, """
            .......2
            .......2
            ........2
            ........3444.444433
            .121wwwww3333333333333
            ........322222222222
            ........311111111
            ........2
            .......2
            .......2
        """)
        f.stamp(42, 20 + y, FIST)
    elif pose != 3:
        f.stamp(44, 4 + y, BLADE)
        f.stamp(41, 25 + y, "2.........2\n.2233333322\n....121\n.....w\n.....w\n.....w\n.....w\n....121")
        f.stamp(43, 27 + y, FIST)
    f.stamp(11 + x, 17 + y, tint(NEAR, "fdDH", "k123"))
    # The king's heron, in white, on the shoulder.
    f.stamp(14 + x, 20 + y, "4\n.44\n.4\n4.4")
    if pose == 3:
        return f.down()
    return f


def fallen_rider():
    """On his back in the heather, one boot missing, lying on his satchel."""
    f = Creature()
    body = rider(3)
    for y, row in enumerate(body.rows):
        f.stamp(0, y, "".join(row))
    # The foot the horse took the boot from, and the satchel strap.
    f.stamp(55, 42, "ddDk\nddDDk\ndDdDk\nfddfk\n.fffk\n.kkk")
    f.stroke("wLw", (22, 45), (30, 54))
    f.stamp(26, 53, """
        .llllllll
        lmnnnnnnml
        lmnnnnnnml
        lmmmOmmmml
        lmnnonnnml
        .llllllll
    """)
    for x, y in ((5, 44), (13, 42), (38, 41), (46, 59), (19, 59), (8, 59)):
        f.stamp(x, y, "U.V\n.U\nQ.q")
    return f


SITTING = """
.........7777
.......7788887
......678888887
......6dDDDd887
......fdkkDkd87
......fdddDdd6
......f7787776
.......777777
........7777
....llmmnnmmll
...lmmnnnnnnmml
..lmmnnnnnnnnmml
..lmnmnnOnnnmnml
.lmmlnnnnnnnlmml
.lmmlnnnOnnnlmmml
.lmmlnnnnnnnllmml
.lmmlnnnOnnnl.lmml
.lmmlmnnnnnml..lmm
..lmmlnnOnnml...dDd
..ddfllllllllllllDDkkkk
..fdkK5555555555555555kk
....K556666665555555555FFe
....K5555555555666655555FFe
.....KKKKKKKKKKKKKKKKKKeFe
"""
A_BOOT = """
wllll
wlLLl
wlmLl
wlmLl
wlmLll
wlmLLLl
wllllll
"""


def sergeant():
    """Against the wall with his boots off and the socks folded in them."""
    f = Creature()
    f.stamp(14, 26, SITTING)
    for x in (42, 50):
        f.stamp(x, 37, A_BOOT)
        f.stamp(x + 1, 35, "FFe\nEFE")
    # What he had hold of.
    f.stamp(33, 42, "R\n.R.R\n..R")
    return f


def lit(figure):
    """The figure plain, and with a pale edge for the pointer."""
    plain = figure.sprite().image
    edge = plain.copy()
    seen, put = plain.load(), edge.load()
    for y in range(64):
        for x in range(64):
            if seen[x, y][3]:
                continue
            near = ((x + a, y + b) for a, b in ((0, 1), (1, 0), (0, -1), (-1, 0)))
            if any(0 <= u < 64 and 0 <= v < 64 and seen[u, v][3] for u, v in near):
                put[x, y] = PALETTE["H"]
    return strip([Sprite(plain), Sprite(edge)])


LETTER = """
................
.MMMMMMMMMMMMM..
.MPPPPPPPPPPPM..
.MPFFFFFFFFPPM..
.MPFkkkFkkFPPM..
.MPFFFFFFFFFPM..
.MMPkkFkkkkFPM..
..MPFFFFFFFFPM..
..MPFkkkkFkFPM..
..MPPFFFFFFFPM..
..MMPPPeEEePPM..
...MPPPEJJEPPM..
...MPPPeEEePPM..
...MMMMMMMMMMM..
................
................
"""
KEY = """
................
................
...222..........
..23332.........
.23.4.32........
.23443.2........
.2.43332222222..
.23.4333333333..
.2343.322222222.
..2.2.3..2.23...
...222....2.3...
.........22.2...
................
................
................
................
"""


def portrait():
    """A long shaven face with the light on its right side, and a collar."""
    image = Image.new("RGBA", (96, 96))
    draw = ImageDraw.Draw(image)

    def shape(ink, *corners):
        draw.polygon(corners, fill=INK[ink])

    def line(ink, *points):
        draw.line(points, fill=INK[ink])

    # A coat nobody could object to.
    shape("k", (0, 95), (3, 83), (14, 75), (32, 69), (64, 69), (82, 75), (93, 83), (95, 95))
    shape("K", (3, 95), (6, 85), (16, 77), (34, 71), (62, 71), (80, 77), (90, 85), (93, 95))
    shape("1", (58, 95), (62, 73), (79, 78), (88, 86), (91, 95))
    shape("2", (73, 95), (72, 80), (80, 80), (87, 87), (89, 95))
    line("3", (75, 79), (82, 82), (88, 88))
    line("k", (82, 84), (83, 95))
    line("1", (11, 84), (17, 80), (24, 78))
    line("k", (15, 86), (17, 95))
    # The collar, closed to the top.
    shape("k", (32, 74), (33, 62), (63, 62), (65, 74), (57, 84), (41, 84))
    shape("K", (34, 74), (35, 64), (61, 64), (63, 73), (56, 82), (42, 82))
    shape("1", (50, 81), (51, 66), (61, 65), (62, 73), (56, 80))
    line("3", (60, 66), (61, 73), (56, 79))
    line("5", (37, 65), (48, 70), (60, 65))
    line("k", (49, 71), (49, 95))
    for y in (76, 84, 91):
        _stamp(draw, 48, y, "oO\nLo")

    # Iron hair, cut to the length of a thumbnail.
    shape("k", (27, 47), (27, 26), (34, 14), (44, 10), (56, 10), (65, 15), (70, 27), (70, 47))
    shape("1", (29, 46), (29, 27), (36, 16), (45, 12), (56, 12), (64, 17), (68, 28), (68, 45))
    shape("2", (34, 28), (38, 18), (46, 14), (56, 14), (63, 19), (66, 28))
    shape("3", (49, 24), (50, 15), (57, 15), (63, 20), (66, 30))
    shape("4", (56, 21), (57, 17), (62, 21), (64, 27))
    for a, b in (((40, 17), (37, 26)), ((46, 15), (44, 25)), ((52, 15), (52, 24))):
        line("1", a, b)
    for a, b in (((55, 16), (57, 24)), ((60, 19), (62, 27))):
        line("5", a, b)

    # The face, longer than it needs to be.
    shape("b", (30, 27), (66, 27), (67, 50), (63, 63), (56, 72), (41, 72), (34, 63), (29, 50))
    shape("w", (31, 28), (65, 28), (66, 50), (62, 62), (55, 71), (43, 71), (36, 62), (31, 50))
    shape("s", (36, 27), (65, 27), (65, 50), (61, 61), (55, 69), (45, 69), (39, 60), (36, 48))
    shape("d", (43, 26), (65, 27), (65, 49), (60, 60), (55, 67), (48, 67), (44, 53))
    shape("D", (48, 26), (64, 27), (64, 47), (61, 57), (55, 64), (50, 60), (50, 50))
    shape("f", (50, 26), (62, 27), (63, 38), (56, 39), (50, 38))
    shape("F", (54, 27), (61, 28), (61, 34), (55, 34))
    line("s", (39, 32), (47, 33), (55, 32), (61, 33))
    line("w", (38, 36), (44, 37), (48, 36))
    line("w", (46, 37), (47, 42))
    line("s", (50, 37), (49, 42))
    # Cheekbones, and nothing much under them.
    shape("f", (54, 48), (62, 46), (63, 49), (58, 53), (54, 52))
    shape("F", (57, 48), (61, 47), (60, 50))
    shape("w", (35, 52), (41, 54), (43, 63), (38, 61))
    shape("s", (62, 51), (59, 54), (57, 62), (60, 60))
    # Straight brows over eyes that have been open since the spring.
    _stamp(draw, 33, 40, """
        .11112222...
        1122222222211
        .wwbbbbwwwsw
        .wbkkkkkbww.
        .bkk5iIi5kws
        .wskkikikksd
        .wsswwwwssdd
        ..bbwwwsssd.
        ..wsssssss..
    """)
    _stamp(draw, 51, 40, """
        ...22223333.
        2223333334443
        ds.wwbbbwwdD
        .dwbkkkkkbsf
        dwk6iIi6kksF
        dDskkikikdfF
        DDdsswwssdfF
        .wwssssdffF.
        ..DssssdfF..
    """)
    draw.point((41, 44), fill=INK["6"])
    draw.point((57, 44), fill=INK["6"])
    # A long straight nose.
    _stamp(draw, 44, 41, """
        .sdFFd
        .sdFFd
        .sdFFd
        .sdFFd
        .sdFFd
        .sdFFd
        .sdFFD
        .sfFFD
        .sfFFD
        wsfFFD
        wdfFFfd
        wdFFFFfd
        bsfFFFfdw
        bwsDFfsww
        .bbwswbb.
    """)
    # The mouth, which is shut.
    _stamp(draw, 40, 59, """
        ...wsssddddDDd...
        .bbbbbbkkkkkbbbb.
        b.wssdddDDDDDs..w
        ....wwwsssssd....
        ......ssdDDf.....
    """)
    line("w", (40, 52), (38, 58))
    line("s", (57, 53), (59, 59))
    line("f", (51, 66), (56, 65))
    line("w", (44, 69), (54, 69))
    # A day's beard on a man who has never had one.
    for x, y in ((40, 64), (43, 66), (46, 67), (50, 68), (54, 67), (57, 64), (42, 68), (48, 65)):
        draw.point((x, y), fill=INK["2"])
    # Ears, close to the head.
    shape("b", (28, 40), (31, 40), (32, 52), (29, 51))
    shape("d", (66, 40), (69, 41), (68, 52), (65, 53))
    line("f", (68, 42), (67, 50))

    # The chain of office: flat links, and the king's heron.
    for x, y in ((20, 78), (24, 82), (28, 86), (33, 89), (39, 91),
                 (59, 91), (65, 89), (70, 86), (74, 82), (77, 78)):
        _stamp(draw, x, y, "oOO\nOGo\nLoo")
    shape("l", (43, 86), (55, 86), (57, 95), (41, 95))
    shape("o", (44, 87), (54, 87), (56, 95), (42, 95))
    shape("O", (49, 87), (54, 87), (55, 95), (49, 95))
    _stamp(draw, 46, 88, """
        ..gg...
        ...g.g.
        ..gggg.
        ...gg..
        ...l...
        ...l...
        ..ll...
    """)
    return image


def build():
    out = {"portraits/chamberlain.png": portrait()}
    for name, draw in (("chamberlain", chamberlain), ("king's_rider", rider)):
        poses = strip_poses(draw)
        out[f"creatures/{name}.png"] = strip(
            [poses[k] for k in ("idle", "idle2", "attack", "dead")])
    out["structures/dead_rider.png"] = lit(fallen_rider())
    out["structures/dead_sergeant.png"] = lit(sergeant())
    for name, art in (("gate_letter", LETTER), ("castle_key", KEY)):
        small = Sprite.parse(art)
        inv = Sprite(small.image.resize((32, 32), Image.NEAREST))
        out[f"items/{name}_inv.png"] = inv.image
        out[f"items/{name}.png"] = strip(ground_frames(fit(small, 32, 32)))
    return out
