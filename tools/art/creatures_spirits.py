"""The three apparitions. The whisperer's opacity is set by the game."""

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


def whisperer(pose):
    if pose == 3:
        return vanish("X")
    f = Creature()
    x, y = ((29, 15), (30, 13), (35, 18))[pose]
    smoke(f, x, y+17, pose == 1, "qBXYYXBBb")
    f.stroke("bBX33Xq", (x+4, y+12), (x+10, y+17), (x+14, y+13))
    f.stamp(x+11, y+9, tint(FINGERS, "a3", "BX"))
    f.stroke("qBX33XBAabBBb", (x+2, y+8), (x-1, y+14), (x, y+19))
    f.stamp(x-10, y-3, tint(COWL, "aA34Y", "BAXYY"))
    f.stamp(x-1, y+5, ".a..a\n.XX.X")
    if pose == 2:
        f.stroke("bBX3YXB", (26, 30), (37, 36), (49, 34))
        f.stamp(48, 31, FINGERS)
    else:
        f.stroke("bBX33Xq", (x-6, y+10), (x-11, y+21), (x-6, y+25))
        f.stamp(x-7, y+23, tint(FINGERS, "a3", "BX"))
    f.stamp(11, y, ".X\n\n...B\n.....X")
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


CREATURES = {
    "whisperer": strip_poses(whisperer),
    "mourning_shade": strip_poses(shade),
    "wraith": strip_poses(wraith),
}
