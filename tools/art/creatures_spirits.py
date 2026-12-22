"""The apparitions. The whisperer's opacity is set by the game."""

from whisperers import creatures
from bestiary import CLAW, Creature, mirror, strip_poses, tint

COWL = """
...........A33
........aA34443A
......aA34433A334
....aAA333ABbbBA34
..aAA33AABbkkkkbA34
.aA3AABBBbkkkkkkbA3
aAABBBbBbkkaakkkaB3
.ABBBbBbbkkkYYkkYkA
.BBbbBBbkkkkkkkkkkB
..BbaABbkkbkkbkkkb
..baAABbbkkBBkkkB
.baAA33ABbkkkkkbA
.aA3AA333AbkkkbA3A
.A3ABBBAA33AAA33ABA
aAABbbbBBBA333ABbBA
"""
FINGERS = tint(CLAW, "iIF", "a3Y")


def smoke(f, x, y, beat, ramp):
    """A coiling train of vapour, with a second thread breaking away."""
    bend = 3 if beat else 0
    f.stroke(ramp, (x, y), (x+3, y+5), (x+1, y+10), (x-7, y+14),
             (x-15, y+15+bend), (x-20, y+12+bend))
    f.stroke(ramp[1:4], (x-20, y+12+bend), (x-23, y+8+bend), (x-23, y+6+bend))
    f.stroke(ramp[3:7], (x-4, y+14), (x-12, y+19), (x-21, y+20-bend))
    f.stamp(x-24, y+17-bend, ramp[2]+"\n."+ramp[3])


def vanish(bright):
    f = Creature()
    for x, y in ((10, 48), (22, 38), (31, 51), (44, 44)):
        f.stamp(x, y, tint("...a\n..Ab\n..a\n\n.....a\n..b.B\n.bBa\nBAAabbb", "A", bright))
    return f


VEIL = """
..............VauuuV
...........VaaAAAAaaaV
.........VaAAAA34AAaaaV
........VaAAA3AAaaaVVaAV
.......VaAAAaVvvvVVVVvaAV
......VaAAVVVvkkkkkkkvvaA
.....VaAAVVvkvv2aAAA3akkV
....VaAaVVvkvaAAA333AAVk
...VaAaVVvkka3A333333a3V
..VaAVVavvkkV3Aaaa33aA3V
..aAVVaVvvkvVAakkkA3kk3
.aAVVaAVvkkaaAVa3aA34aA
.aVVaAaVvkvvaAaXYA334XA
aVVaAaVvvkvvaAaX3333AY
VVVAaVVvkvVVaV3AXaVVaA
vVAaVVvkvVVaVVA3Aa33A
vAaVVvkvVaaVVvVA333A
AaVVvvvVaAVvvuVVVaa
aVVvvvVaAVvvvUaVuV
VVvvvVaAVvVvUuVVu
"""
SLEEVE = """
.....aAV
....aAAaV
...aAaVaVV
..VaavvVaVv
..VaVvkvVVv
.VaVvvkvvVv
.VaVvkkvvVvv
VaVvvkvkvVv
VaVvkkvkvVv
aVvvkvvkvvV
aVvkvVv.vvV
Vvv.vV..vv
Vv..Vv...v
v...v
"""


def shade(pose):
    if pose == 3:
        return vanish("U")
    f = Creature()
    x, y = ((15, 8), (14, 10), (20, 6))[pose]
    smoke(f, 29, 34, pose == 1, "vVaAaaVVv")
    f.stroke("kvVVaaVVvvvaVvv", (x+11, y+12), (x+9, y+21), (29, 36))
    for a, b in ((x-3, y+15), (x+1, y+21), (x+6, y+26), (x+13, y+26)):
        f.stamp(a, b, SLEEVE)
    f.stamp(x, y, VEIL)
    if pose == 2:
        f.stroke("kVa33AV", (39, 26), (47, 21), (50, 14))
        f.stamp(47, 11, FINGERS)
        f.stroke("kVa33AV", (27, 24), (37, 32), (49, 28))
        f.stamp(47, 25, FINGERS)
        f.stamp(28, 29, SLEEVE)
    else:
        # Fingers clasped beneath the eyes.
        f.stroke("kVA3AV", (x+22, y+18), (x+27, y+26), (x+26, y+17))
        f.stroke("kVa33AV", (x+9, y+18), (x+12, y+27), (x+22, y+18))
        f.stamp(x+18, y+13, "A.A....3.A\n3.3.A..A.A\nA.3.A..3A3\na3A3A.33a\n.a3AAa3a\n..a3AaA")
        f.stamp(x+4, y+23, SLEEVE)
    return f


def wraith(pose):
    if pose == 3:
        return vanish("Y")
    f = Creature()
    x, y = ((0, 0), (1, 1), (5, -2))[pose]
    # The stone shows between the shreds at the foot of the cloak.
    for i, (a, b) in enumerate(((5, 50), (12, 57), (22, 53), (28, 59), (40, 54))):
        f.stroke("BXqkkkkbB", (24+x+i*2, 24), (a+5, 41), (a+3, b-5))
        f.stroke("BXY", (a+1, b-6), (a-1+pose, b))
    f.stroke("XYqkkkkkkkkkkkkkkkkkkqX", (28+x, 15+y), (27+x, 30), (25, 39))
    f.stamp(17+x, 5+y, """
        ...........XYYX
        .........XYYXqqYX
        .......XYYXqkkkqYX
        ......XYXqkkkkkkqY
        .....XYXqkkkkkkkkX
        ....XYXqkkkkkkkkkqX
        ...XYXqkkkkkkkkkkqX
        ..XYXqqkkkkkkkkkkqX
        .XYXqqkkkkkkkkkkkqX
        XYXqqkkkkkkkkkkkkqX
        XYqqqkkkkkkkkkkkkX
        XXqqkkkkkkkkkkkkqX
        XqqqkkkkkkkkkkkkqX
        XqqkkkkkkkkkkkkqX
        qkkkkkkkkkkkkkkqX
    """)
    f.stamp(8+x, 13+y, """
        Y.................................Y
        XY.....X.....................X..YX
        .XYX...XY...................YX.YXq
        ..qYYXXqYYX..............XYYXYXqq
        ...qXYXXqXYYYX........XYYXqXqqkk
        ...XXqXXqqqqXYX......XXqqqqkkkqXX
        .XYqqkkqXqqkqqXX....XqkkkqkqXXYYXX
        XqkkkkkkkXqkkkkXX..XkkkqqXXqkkkqqqX
        ....kkkqkkXqqkkkXXYkkkqXkkkkkk
        ....qkkXqkkXXqkkkXkkkqqkkqkkq
        ....qkqXXqkkkXqkkkkkqXkkqXkkq
        ....qkX..XkkkkXkkkqXkkkX.Xqq
        ...X..X...qkkkqXkkXkkkk...X
    """)
    f.stroke("BXqkkqX", (16+x, 21+y), (9+x, 32+y), (12+x, 40+y))
    f.stamp(2+x, 38+y, mirror(tint(CLAW, "iIF", "BXY")))
    if pose == 2:
        f.stroke("kYXqkkX", (43, 19), (50, 26), (53, 20))
        f.stamp(48, 16, tint(CLAW, "iIF", "BXY"))
        for a in range(3):
            f.stroke("XY", (58-a*3, 21+a), (61-a*2, 28+a*3))
    else:
        f.stroke("BXqkkqX", (38+x, 21+y), (43, 31+y), (47, 30+y))
        f.stamp(46, 28+y, tint(CLAW, "iIF", "BXY"))
    return f


# The face hangs free of the body. Wind tears the brows and open jaws
# backwards into the same stream that carries the stones.
HOWL = """
.....X.............XX
.....YX......XX..XXY
......YYX....XYYYYX
..X....XXYX.XXYYYYYXX
..XX....XXYYYXYYYYYYYXX
...XYXXXYYYYYYYYY4YYYYYX
.....XXYYYXXXYXYYYYYXYYYX
X...XXXYXXqqXXYYYYYXXXqXX
.YXXXYXXqkkkqXXYYYXqkkkqX
..XXYXXqkkOGGkqXYXkGGkqX
...XXXqqkkkJJGkXXkGJkkqX
.....XqXXqkkkkqXYXqkkqYX
..XXXqXXYYYXXXYYqYXXXYX
.XXqXXqqXXYYYYXkkqXYYXX
X..qqXqkkqXXYXYqqXXXYX
..XXqXqkkkqYYFIFIFIFIX
.X..XqXkkkqYIkIkIkIkiX
...XXqXqkkXqkkkkkkkkqX
..X...XXXqXqkkkkkkkkqX
......qXXqqXqkkIkIkIX
...XXqqXXqXXIIIIFIXX
..XX...qXXqXXXXYYX
"""
RUBBLE = "..333\n.34222\n3222121\n2211111\n.11111"


def poltergeist(pose):
    if pose == 3:
        f = vanish("Y")
        f.bone((17, 58), (29, 59))
        f.stamp(32, 54, RUBBLE)
        f.stamp(41, 58, "332\n2111")
        return f
    f = Creature()
    x, y = ((17, 6), (18, 8), (23, 4))[pose]
    # A spinning funnel of grit and grave goods beneath the face.
    smoke(f, x+12, y+28, pose == 1, "bBXqqBaqX")
    f.stroke("XqBBbkkbqXaX", (x+10, y+17), (x+7, y+26), (x+14, y+33))
    f.stroke("XYXqB", (x+14, y+19), (x+20, y+27), (x+14, y+31))
    f.stroke("qXYq", (47, 42), (35, 46), (22, 46), (12, 42-pose))
    f.bone((40-pose*3, 52+pose), (51-pose*3, 48+pose))
    f.stamp(12+4*pose, 44+pose, RUBBLE)
    f.stamp(8+pose, 33-pose, ".33\n3222\n2111\n.11")
    f.stamp(29, 57, "23....3\n11")
    f.stamp(x, y, HOWL)
    hand = tint(CLAW, "iIF", "qXY")
    if pose == 2:
        f.stroke("qXXBqX", (40, 30), (49, 26), (53, 18))
        f.stamp(47, 14, hand)
        f.stroke("XYXqBqX", (26, 24), (20, 33), (36, 36), (49, 30))
        f.stamp(47, 27, hand)
        f.stroke("XY", (50, 15), (59, 11))
    else:
        # A levitating stone hovers just above the extended claws.
        f.stroke("qXBqX", (36, 32+y), (46, 37+pose), (50, 29+pose))
        f.stamp(46, 23+pose, hand)
        f.stamp(51, 14+pose*2, RUBBLE)
        f.stamp(49, 12+pose*2, "X........X\n...........X\n\n\n\n\n.X.......X")
        f.stroke("XYXqBqX", (23, 26+y), (13, 30+pose), (9, 21+pose))
        f.stamp(2, 15+pose, mirror(hand))
    return f


CREATURES = {
    **creatures(),
    "mourning_shade": strip_poses(shade),
    "poltergeist": strip_poses(poltergeist),
    "wraith": strip_poses(wraith),
}
