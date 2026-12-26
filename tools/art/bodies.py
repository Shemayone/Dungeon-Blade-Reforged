"""The looter's own body: a woman or a man in one of three builds, with the
face, hair and beard picked when they are made. `garments.py` dresses them.

Nothing here knows of a trade. A figure is laid together from sheets in
planes, the furthest first: what hangs behind (`back`), the trunk and legs
(`trunk`), the arms (`arms`), what lies over the shoulders (`front`) and
the head (`head`). Every plane of every sheet is one model of
`sculpt.py`, so that a sleeve lies over a coat and under a bracer whoever
wears them.
"""
import math
from dataclasses import dataclass, field

import heroes
from heroes import HEX, arm, bracer, closed, fist_at, hang, keys, leg, shoe
from sculpt import LEAN

PLANES = ("back", "trunk", "arms", "front", "head")


@dataclass(frozen=True)
class Body:
    """The measures of a build. `torso` runs from the neck to the hips as
    (x, y, half the width)."""
    name: str
    woman: bool
    torso: tuple
    hip: float          # how far the legs stand apart at the top
    leg: float
    arm: float
    near: tuple         # the near arm: shoulder, elbow
    far: tuple          # the far shoulder
    neck: float
    cut: float = 1.     # how hard the muscles are drawn
    belly: float = 0.
    bust: float = 0.


BODIES = (
    Body("man_lean", False, ((29.9, 19.6, 5.4), (30.7, 23.5, 6.6), (31.2, 28.5, 5.0), (31.2, 33, 4.4), (31, 37, 4.8)),
         .92, .78, .76, ((22, 21.8), (16.4, 29.4)), (38.6, 21.4), .88, .75),
    Body("man_strong", False, ((29.8, 19.5, 6.9), (30.7, 23.5, 8.8), (31.3, 28.5, 6.9), (31.2, 33, 5.5), (31, 37, 6.0)),
         1., .99, 1.07, ((20.4, 21.4), (14.6, 29)), (40, 21), 1.06, 1.),
    Body("man_heavy", False, ((29.8, 19.8, 7.2), (30.6, 24, 8.9), (31.4, 29.4, 8.9), (31.6, 34, 8.7), (31.2, 38, 7.7)),
         1.1, 1.08, 1.04, ((19.8, 22), (13.8, 29.6)), (40.4, 21.6), 1.14, .35, belly=1.),
    Body("woman_lean", True, ((30.3, 19.7, 4.5), (30.9, 23.4, 5.5), (31.3, 28.6, 4.0), (31.3, 32.4, 4.1), (31.3, 37, 5.3)),
         .94, .76, .64, ((23.6, 21.4), (17.6, 29)), (37.2, 21.2), .72, .5, bust=.85),
    Body("woman_strong", True, ((30.1, 19.6, 5.4), (30.8, 23.4, 6.8), (31.3, 28.6, 5.1), (31.3, 32.6, 4.8), (31.2, 37, 6.1)),
         1., .90, .84, ((22.2, 21.4), (16.2, 29)), (38.6, 21.2), .84, .85, bust=.95),
    Body("woman_heavy", True, ((30.1, 19.8, 5.9), (30.8, 23.8, 7.7), (31.4, 28.8, 7.1), (31.5, 33.2, 7.5), (31.2, 38, 8.4)),
         1.14, 1.10, .92, ((21.4, 21.8), (15.2, 29.6)), (39.2, 21.6), .88, .3, belly=.7, bust=1.2),
)
BY_NAME = {b.name: b for b in BODIES}
HAND = (18.4, 39.8)                           # the near fist, where a shield or a lamp hangs


def feet(b):
    return (41.4 + b.hip, 58), (18.8 - b.hip, 58)


def legs(b):
    """(part, hip, knee, ankle) of the far leg and the near one."""
    (fx, _), (nx, _) = feet(b)
    s = b.hip
    y = b.torso[-1][1] + 1
    return (("farleg", (31 + 4.4 * s, y), (fx - 1.2, 47), (fx - .2, 56)), ("leg", (31 - 4.2 * s, y), (nx + 3.8, 47), (nx, 56)))


def wide(path, more):
    return tuple((x, y, r + more) for x, y, r in path)


def across(b, y):
    """The middle and half width of the torso at height `y`."""
    t = b.torso
    for (x0, y0, r0), (x1, y1, r1) in zip(t, t[1:]):
        if y <= y1:
            g = max(0, (y - y0) / (y1 - y0))
            return x0 + (x1 - x0) * g, r0 + (r1 - r0) * g
    return t[-1][0], t[-1][2]


# ---------------------------------------------------------------- the body

def torso(f, b, ramp="skin"):
    p, k = "body", b.cut
    f.limb(p, b.torso, ramp, gain=.72 if not b.woman else .8, bias=.02)
    x, w = across(b, 23.5)
    if b.belly:
        bx, bw = across(b, 32)
        f.swell(p, bx + 1.4, 32.4, bw * .82, 5.6, 0, .05, .75 * b.belly)
        f.stroke([(bx - bw * .7, 36.4), (bx + 1, 38.2), (bx + bw * .8, 36.2)], -.26 * b.belly, .5, p)
        f.shade(bx + 2, 34, .9, .9, -.4, 0, p)
    f.swell(p, x - w * .84, 26, w * .33, 5, .25, -.12)
    f.swell(p, x + w * .86, 26, w * .26, 4.6, -.25, .02)
    if b.woman:
        f.stroke([(x + .6, 19.6), (x + .7, 22.6)], -.16, .4, p)
        f.stroke([(x - w * .8, 20.4), (x - 1, 21)], .12, .45, p)
        f.stroke([(x + 1.6, 21), (x + w * .8, 20.2)], .14, .45, p)
        for y in (29.6, 32) if k > .7 else ():
            f.stroke([(x - 2.6, y), (x + 3.4, y)], -.13, .35, p)
        f.stroke([(x + .6, 27), (x + .5, 34.4)], -.20 * k, .4, p)
        f.stroke([(x - w * .5, 28), (x - w * .42, 34)], -.16, .5, p)
    else:
        n = w / 8.6
        f.swell(p, x - 4.6 * n, 22.2, 5 * n, 3.7, .12, .06, .6 + .4 * k)
        f.swell(p, x + 4.8 * n, 22.2, 4.2 * n, 3.7, -.14, .10, .6 + .4 * k)
        f.stroke([(x + .6, 19.5), (x + .7, 25)], -.28 * k, .45, p)
        f.stroke([(x - 9 * n, 23.8), (x - 6 * n, 26), (x - 2 * n, 26), (x + .6, 24.9)], -.20 - .22 * k, .5, p)
        f.stroke([(x + .8, 24.9), (x + 4 * n, 26), (x + 7.4 * n, 25)], -.16 - .18 * k, .45, p)
        if not b.belly:
            for i, y in enumerate((27.9, 30.4, 32.9)):
                f.swell(p, x - (1.6 + .1 * i) * n, y, 2.1 * n, 1.35, 0, .02)
                f.swell(p, x + (2.7 - .2 * i) * n, y, 1.8 * n, 1.35, 0, .16)
                f.stroke([(x - 3.6 * n, y + 1.25), (x + 4.2 * n, y + 1.25)], -.16 * k, .35, p)
            f.stroke([(x + .6, 26.4), (x + .5, 35)], -.26 * k, .4, p)
            f.stroke([(x - 4.2 * n, 27), (x - 3.9 * n, 34)], -.26 * k, .5, p)
        f.stroke([(x - 7 * n, 18.8), (x - 2, 19.4)], .10, .5, p)
        f.stroke([(x + 2, 19.4), (x + 7 * n, 18.6)], .14, .5, p)
    f.shade(x + 1, 18.6, 4.6, 3, -.34, 0, p)


def bosom(f, b, ramp, part, bias=0., out=0.):
    """The shape of the chest under cloth or metal."""
    if not b.bust:
        return
    x, w = across(b, 23.8)
    r = (2.2 + 1.1 * b.bust + out)
    f.swell(part, x - w * .40, 24, r + .5, r * .95, 0, bias + .02)
    f.swell(part, x + w * .48, 24, r, r * .95, 0, bias + .12)
    f.stroke([(x - w * .84, 25.8), (x - w * .4, 27.1), (x + .4, 26)], -.24, .4, part)
    f.stroke([(x + .8, 26), (x + w * .5, 27), (x + w * .86, 25.6)], -.20, .4, part)


def smallclothes(f, b):
    """Linen: what is left when everything else is off."""
    x, w = across(b, 37)
    if b.woman:
        cx, cw = across(b, 23.8)
        f.limb("band", [(cx - cw + 1.6, 23.6, 2.7), (cx, 24.4, 3.), (cx + cw - 1.6, 23.4, 2.6)], "ivory", (), bias=-.12, gain=.8)
        bosom(f, b, "ivory", "band", -.06)
    f.limb("cloth", [(x - w + 1.2, 37.6, 2.1), (x, 39.6, 2.8), (x + w - 1.2, 37.6, 2)], "ivory", (), bias=-.14, gain=.75)
    f.cloth("flap", [(x - 2.6, 38), (x - 3, 42), (x - 2.2, 46)], [(x + 3.2, 38), (x + 3.8, 42), (x + 2.6, 46)], "ivory", 1.8, .1, bias=-.06, deep=.24)


def trunk(f, b, ramp="skin"):
    for (part, hip, knee, ankle), size, bias in zip(legs(b), (b.leg * .93, b.leg), (.02, 0.)):
        leg(f, part, hip, knee, ankle, ramp, size, bias)
        foot(f, part + "f", ankle, ramp, b, bias)
    torso(f, b, ramp)
    n = b.neck
    f.limb("neck", [(33, 13.5, 2.5 * n), (31.6, 18.8, 3.2 * n)], ramp, ("body",), bias=-.08, gain=.8)
    f.stroke([(32.6, 14.5), (33.2, 19)], -.18, .4, "neck")
    f.shade(33.4, 14.4, 3.2, 2, -.25, 0, "neck")
    smallclothes(f, b)


def foot(f, part, ankle, ramp, b, bias=0.):
    x, y = ankle[0], 58
    n = .88 if b.woman else 1.
    f.limb(part, [(x - .4, y - 3.4, 1.7 * n), (x - .4, y - .2, 1.9 * n), (x + 2.4, y + .7, 1.5 * n), (x + 5.6 * n, y + 1.3, .95)], ramp, bias=bias)
    f.stroke([(x - 2.2, y + 1.9), (x + 6 * n, y + 2.1)], -.3, .4, part)
    f.stroke([(x + 4.4 * n, y + .8), (x + 4.8 * n, y + 1.8)], -.2, .3, part)


def far_arm(b):
    """Shoulder, elbow and wrist of the arm that holds the weapon."""
    sx, sy = b.far
    if heroes.KIT.strike:
        x, y = fist_at()
        return (sx, sy), ((sx + x) / 2 + .4, (sy + y) / 2 + 1.6), (x - 1.4, y + .3)
    return (sx, sy), (46.4 if b.arm > .9 else 45.4, 25.8), (45.2, 31)


def near_arm(b):
    (sx, sy), (ex, ey) = b.near
    return (sx, sy), (ex, ey), (17.2, 37)


def both(b):
    """What a sleeve goes round: the part, the arm and how thick it is."""
    return (("far", far_arm(b), b.arm * .92, .04), ("arm", near_arm(b), b.arm, 0.))


def arms(f, b, ramp="skin"):
    for part, (sh, el, wr), size, bias in both(b):
        arm(f, part, sh, el, wr, ramp, size, bias=bias)
        if part == "far":
            closed(f, ramp)
        else:
            hang(f, *HAND, ramp)


# ---------------------------------------------------------------- the head

# Faces look to the right, three quarters on, bald. 1 to 7 are the inks of
# the skin, k the line of brow and mouth, w and i the eye, r and R the lips,
# d a scar or a deep line. Every face has its eyes in the same two rows, so
# that all hair and all helms fit all of them.
EYES = "3f8fb0"                               # swapped for the colour that was picked
FACE = {**keys("skin"), "k": "1a0c10", "w": "efe6d0", "i": EYES, "r": HEX["red"][3], "R": HEX["red"][5], "d": HEX["skin"][1]}
AT = (28, 3)
FACES = {
    "square": """
...344555...
..23455666..
.1234556677.
.1234455667.
112234455667
112223445566
112221122312
11242kk34kk.
11422wi45wi6
.12323345566
.1122234455.
..1121dd12..
..1122345 5..
...112344...
""",
    "gaunt": """
...344555...
..23455666..
.1234556677.
.1234455667.
112234455667
112223445566
112221123312
11241kk24kk.
11421wi35wi6
.12224334566
.1112313425.
...121dd1...
....123 4 5..
.....2344...
""",
    "hawk": """
...344555...
..23455666..
.1234556677.
.1234455667.
112234455667
112223445566
11222112 2 1.
11242kk34kk6
11422wi45wi67
.123233455677
.112223445 6.
..1122 1kk2..
...112345...
....12344...
""",
    "broad": """
...344555...
..23455666..
.1234556677.
.1234455667.
112234455667
112223445566
112222334456
112421k34k1.
11422wi45wi6
.12344455656
.12234455665
..12221dd25.
..122345565.
...1223455..
""",
    "old": """
...344555...
..23455666..
.1234556677.
.1232323367.
112234455667
112232323 266
112221122312
11242kk34kk.
11421wi35wi6
.12322145266
.1122134415.
..1121dd12..
..112232 4 4..
...112344...
""",
    "soft": """
...344555...
..23455666..
.1234556677.
.1234455667.
112234455667
112234455667
112223445566
11242kk35kk.
11422wi45wi.
.12323445566
.1122334556.
..11224rR5..
...1123455..
.....2345...
""",
    "sharp": """
...344555...
..23455666..
.1234556677.
.1234455667.
112234455667
112234455667
112223445 5kk
11242kk3kk5.
11422wi45wi.
.12323345566
.1122233456.
...1213rR5..
....112345..
.....1234...
""",
    "round": """
...344555...
..23455666..
.1234556677.
.1234455667.
112234455667
112234455667
112233445566
11242kk35kk.
11422wi45wi6
.12334455566
.12234455566
..12234rR56.
..122344556.
....234455..
""",
    "stern": """
...344555...
..23455666..
.1234556677.
.1234455667.
112234455667
112223445566
112222112 312
11242kk34kk.
11422wi45wi6
.12324345566
.1122234455.
..1122 1rr2..
..112234 55..
....12344...
""",
    "crone": """
...344555...
..23455666..
.1234556677.
.1232323367.
112234455667
112232323266
112223445566
11242kk34kk.
11421wi35wi6
.123221452667
.1122134425.
...1213rr2..
...1123244..
.....2344...
""",
}
MEN = ("square", "gaunt", "hawk", "broad", "old")
WOMEN = ("soft", "sharp", "round", "stern", "crone")


def head(f, face, ramp="skin", eyes=EYES):
    f.art(*AT, FACES[face].replace(" ", ""), {**FACE, **keys(ramp), "i": eyes, "d": HEX[ramp][1]}, "head")


# ---------------------------------------------------------------- the hair

# Over the skull, from (26, 1): 0 to 7 are the inks of the colour picked.
CROP = """
.....23344......
...1223445543...
..122334455544..
..1123344445543.
..1122333344444.
..11223.2.3.3.4.
..11223.........
..1122..........
...112..........
...11...........
"""
SHAGGY = """
....2334455.....
..1223445565543.
.112334455656554
.112233445545545
.1122334444545 45
.11223343345.45.
.1122323.34...4.
..112233........
.1112232........
.1.11223........
..1.1122........
...1.12.........
"""
BOB = """
....2334455.....
..122344556544..
.11233445566554.
.112233445566554
.112233344555544
.1122333344444 44
.11223344444444.
.1122332........
.1122332........
.1122332........
.11223322.......
.112233.........
..11222.........
..1122..........
"""
CURLS = """
...2.3445.5.....
..12344556556 4..
.123355445566455
1123445335445564
1223344554455455
1122345344534.45
11233443.........
.122344.........
1123433.........
.112343.........
.12233..........
..112...........
"""
FALL = """
....2334455.....
..122344556544..
.11233445566554.
.11223344556655.
.112233344555554
.112233334..4444
.1122333......4.
.1122332........
.1122332........
.112233.........
.112233.........
.11223..........
"""
CREST = """
....2345566.....
...1234455665...
...12334455665..
....1223445665..
.....11223344...
................
"""
RING = """
................
................
................
................
..1.............
..12............
..122...........
..1223..........
..1122..........
...112..........
...112..........
...11...........
"""
DRAWN = """
.....23344......
...1223445543...
..122334455544..
..1122334455543.
..11223344..344.
..11223344....4.
..112233........
..11223.........
...112..........
...11...........
"""


def strands(text):
    """Breaks the smooth shine of a head of hair into strands."""
    out = []
    for y, line in enumerate(text.replace(" ", "").strip("\n").splitlines()):
        row = ""
        for x, c in enumerate(line):
            r = math.hypot(x - 7.5, (y - 10) * .95)          # combed round the skull, about the ear
            k = int(r * 1.05 + .6 * math.sin(x * 1.7 + y)) % 3
            row += c if c == "." else str(max(0, int(c) - (1 if k == 0 else 0)))
        out.append(row)
    return "\n".join(out)


def hair_back(f, style, ramp="hair"):
    """What hangs behind the body."""
    if style == "long":
        for k in range(6):
            x, L = 29.6 - k * .5, 10 + k * 1.3
            f.lock("mane", [(x, 6 + k * 1.2, 2.2), (x - 3.4 - k * .4, 12 + k * 1.6, 2.4), (x - 4.8 - k * .5, 19 + k * 1.5, 2.1), (x - 5.4 - k * .9, 20 + L, .3)],
                   ramp, bias=.05 - .008 * k, shine=.35)
    elif style == "mane":
        for k, (y, L, w) in enumerate(((23, 14, 1.8), (20.5, 17, 2), (17.5, 20, 2.1), (14.5, 20, 2.1), (12, 18, 2), (9.6, 15, 1.9))):
            x = 31 - k * .2
            f.lock("mane", [(x, y - 5.5 + k * .4, w), (x - L * .33, y - 5 + k * .3, w * 1.1), (x - L * .68, y - 2.2, w * .8), (x - L, y + .6 - (k % 2), .25)],
                   ramp, bias=.02 + .015 * k, shine=.4)
    elif style == "tail":
        for k in range(3):
            f.lock("mane", [(29, 4 + k, 1.7), (22.4 - k, 3.4 + k * 1.6, 2), (18.6 - k * .8, 9 + k * 2, 1.9), (17.4 + k, 16 + k * 3, .3)], ramp, bias=.06 - .02 * k, shine=.35)


def hair(f, style, ramp="hair"):
    """What lies on the head and before the shoulders."""
    over = {"cropped": CROP, "shaggy": SHAGGY, "bob": BOB, "curls": CURLS, "long": FALL, "mane": FALL, "braid": DRAWN, "braids": FALL,
            "tail": DRAWN, "crest": CREST, "ring": RING}.get(style)
    if style == "braid":
        f.lock("lock", [(28.4, 11, 1.7), (25.4, 18, 1.9), (25.6, 25, 1.7), (24.8, 32, .5)], ramp, bias=.10)
        for y in (15, 18, 21, 24, 27):
            f.stroke([(23.4, y), (28, y + 1.2)], -.36, .4, "lock")
        f.limb("tie", [(24.4, 29.4, 1.3), (26, 29.6, 1.3)], "gold", (), bias=.0, line=1)
    elif style == "braids":
        for x, d, b in ((28, -2.6, .06), (37.6, 1., .16)):
            p = "lock%d" % x
            f.lock(p, [(x, 12, 1.3), (x + d, 17, 1.4), (x + d * .9, 22, 1.3), (x + d * 1.1, 26.6, .4)], ramp, bias=b)
            for y in (15, 17.4, 19.8, 22.2):
                f.stroke([(x + d - 2, y), (x + d + 2, y + 1)], -.36, .35, p)
            f.limb("tie", [(x + d - .5, 23.6, .9), (x + d + .7, 23.8, .9)], "red", (), bias=.1, line=1)
    if over:
        f.art(26, 1, strands(over) if style != "curls" else over.replace(" ", ""), keys(ramp), "hair")
    if style == "tail":
        f.limb("tie", [(28.4, 3.4, 1.2), (28.8, 5.6, 1.2)], "red", (), bias=.05, line=1)


HAIRS = ("shaven", "cropped", "shaggy", "bob", "long", "mane", "braid", "braids", "tail", "crest", "curls", "ring")
COLOURS = ("hair", "umber", "auburn", "copper", "blond", "ash", "white")

# On the face, from (28, 11).
BEARDS = {
    "stubble": """
............
..1.........
...1.2.2.2..
...1212k.1..
...1121212..
....12121...
""",
    "moustache": """
............
............
......23344.
.....23..34.
............
............
""",
    "short": """
..1.........
..12........
..122.23344.
..11233kk34.
...12334454.
....123344..
""",
    "full": """
..1.........
..12........
..122.23445.
..11233kk445
..1122334454
...112334454
....1223344.
.....122334.
.......234..
""",
    "forked": """
..1.........
..12........
..122.23445.
..11233kk445
..1122334454
...112334454
....12233444
....1223.344
.....123.34.
......12..4.
......1...3.
""",
}


def beard(f, style, ramp="hair"):
    if style in BEARDS:
        f.art(28, 11, BEARDS[style], {**keys(ramp), "k": "1a0c10"}, "beard")


MARKS = {
    "scar": ".........7..\n.........1..\n............\n........71..\n........1...\n........1...",
    "paint": "............\n....bbbbbbbb\n............\n............\n....b.b.b.b.\n............",
    "patch": ".......kk...\n..kkkkk..k..\n....kkkk....\n....kkkk....\n.....kk.....",
    "ink": "............\n....t.......\n...tt.......\n...t........\n....t.......\n...ttt......\n....t.......",
}


def mark(f, kind):
    if kind in MARKS:
        f.art(28, 8, MARKS[kind], {**keys("skin"), "k": "120c10", "b": HEX["blue"][3], "t": HEX["teal"][3]}, "mark")
