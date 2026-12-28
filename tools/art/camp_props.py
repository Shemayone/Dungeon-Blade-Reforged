"""The diggers' kit and the builders' yard. Drawn by camp_ground.py."""

import math

from camp_life import shadow
from village_art import EARTH, GREEN, INK, IRON, LINEN, RED, STONE, WOOD


def staff(a, x, y, u, v, size=6, tone=5):
    """Sun on the worn side of a handle, pole or timber."""
    for width, colour in ((size, 1), (size - 2, tone - 2), (size - 3, tone)):
        a.line(x, y, u, v, c=WOOD[colour], t=width)
    dx, dy = (-1, 0) if abs(v - y) > abs(u - x) else (0, -1)
    a.line(x + dx, y + dy, u + dx, v + dy, c=WOOD[tone + 2])
    a.line(x + dx, y + dy, (x + u) // 2 + dx, (y + v) // 2 + dy, c=WOOD[8])


def pin(a, x, y):
    a.oval(x, y, 2, 2, IRON[3], IRON[0])
    a.box(x - 1, y - 1, 2, 2, IRON[5])
    a.dot(x - 1, y - 1, IRON[7])


def chips(a, points):
    for x, y in points:
        a.line(x - 1, y + 1, x + 3, y, c=WOOD[1], t=2)
        a.line(x - 2, y, x + 2, y - 2, c=WOOD[6], t=2)
        a.line(x - 2, y, x, y - 1, c=LINEN[6])


def clod(a, x, y, r, palette=EARTH, tone=4):
    """An uneven lump with a broken, sunlit lip."""
    h = max(2, r * 2 // 3)
    p = a.r.randint(0, r // 2)
    a.poly([(x-r, y), (x-p, y-h), (x+r-2, y-h+1), (x+r, y+1),
            (x+p, y+h), (x-r+1, y+h-1)], palette[tone-2], palette[1])
    a.poly([(x-r+1, y), (x-p, y-h+1), (x+r-2, y-h+2),
            (x+p, y+1), (x-r+2, y+1)], palette[tone])
    a.line(x-r+1, y-1, x-p, y-h+1, x+1, y-h+1, c=palette[tone+2])


def earth(a, x, y, w, h):
    """Tip soil in overlapping rows, leaving gaps and loose dirt at the foot."""
    a.poly([(x-w, y), (x-4, y-h), (x+5, y-h+1), (x+w, y),
            (x+9, y+3), (x-8, y+4)], EARTH[2])
    for j in range(h, -1, -4):
        reach = int((w - 4) * (1 - j / (h + 3)))
        for i in range(-reach, reach + 1, 6):
            tone = 4 + (j > h / 2) - (i > 3) + a.r.choice((-1, 0, 0, 1))
            clod(a, x+i, y-j+a.r.randint(-1, 1), a.r.randint(4, 6), tone=tone)
    for _ in range(w):
        i, j = a.r.randint(x-w, x+w), y + a.r.randint(-3, 5)
        a.box(i, j, 2, 2, EARTH[1])
        a.dot(i, j, EARTH[a.r.randint(4, 7)])


def spades(a):
    shadow(a, 33, 56, 29, 6)
    earth(a, 32, 54, 24, 12)
    # Pick, driven in by the haft. The tip curls down behind the shoulder.
    staff(a, 45, 17, 33, 48, 7)
    a.poly([(29, 17), (35, 14), (41, 13), (43, 10), (51, 13), (51, 16),
            (56, 20), (60, 26), (60, 30), (52, 23), (46, 20), (40, 18),
            (30, 21)], IRON[2], IRON[0])
    a.poly([(30, 17), (40, 14), (48, 16), (55, 20), (59, 27), (51, 20),
            (41, 16), (30, 19)], IRON[5])
    a.line(30, 17, 38, 14, 43, 14, 51, 17, 56, 22, c=IRON[7])
    a.poly([(43, 11), (50, 13), (47, 21), (40, 19)], IRON[4], IRON[1])
    a.line(44, 12, 42, 18, c=IRON[6], t=2)
    a.line(42, 11, 48, 13, c=IRON[8])
    a.line(39, 26, 43, 28, c=WOOD[2], t=5)
    a.line(39, 24, 42, 25, c=WOOD[7])
    # D grip, two leather bindings and a forged socket over a ridged blade.
    staff(a, 15, 17, 25, 41)
    for width, colour in ((5, INK), (3, IRON[4])):
        a.line(6, 11, 10, 17, 15, 19, 19, 14, 18, 7, c=colour, t=width)
    a.line(7, 11, 10, 16, 13, 17, c=IRON[7])
    staff(a, 4, 11, 19, 6, 6)
    for y in (21, 24):
        x = 14 + (y-21)//2
        a.line(x, y+1, x+5, y-1, c=RED[2], t=3)
        a.line(x, y, x+3, y-1, c=RED[6])
    a.poly([(16, 41), (32, 35), (35, 44), (33, 50), (29, 54), (21, 51)],
           IRON[3], IRON[0])
    a.poly([(18, 42), (24, 40), (29, 52), (22, 49)], IRON[6])
    a.poly([(26, 40), (31, 37), (34, 44), (32, 49), (30, 51)], IRON[4])
    a.line(19, 43, 22, 49, 28, 52, c=IRON[7], t=2)
    a.line(16, 41, 31, 35, c=IRON[1], t=3)
    a.line(17, 40, 30, 35, c=IRON[7])
    a.line(22, 33, 27, 44, c=IRON[2], t=6)
    a.line(21, 33, 27, 46, c=IRON[5], t=3)
    a.line(20, 33, 24, 42, c=IRON[8])
    clod(a, 41, 47, 6, tone=5)
    clod(a, 33, 52, 5)
    clod(a, 21, 53, 5, tone=5)
    clod(a, 13, 56, 4, STONE)
    clod(a, 44, 55, 5, STONE, 5)


def heap(a):
    shadow(a, 33, 56, 29, 6)
    earth(a, 33, 54, 24, 21)
    # A broken red pot with a glazed band and a bone left in the spoil.
    a.poly([(38, 43), (45, 39), (52, 40), (49, 45), (54, 47), (51, 54),
            (42, 51)], RED[3], RED[1])
    a.poly([(39, 44), (48, 40), (47, 48), (42, 50)], RED[5])
    a.line(40, 45, 45, 43, 49, 43, c=LINEN[5])
    a.line(38, 43, 45, 40, 50, 40, c=RED[7], t=2)
    a.line(17, 47, 34, 39, c=EARTH[1], t=7)
    a.line(17, 46, 34, 38, c=LINEN[4], t=5)
    a.line(18, 45, 34, 37, c=LINEN[7], t=2)
    for x, y in ((18, 47), (16, 44), (34, 39), (32, 36)):
        a.oval(x, y, 2, 2, LINEN[5])
        a.line(x-1, y-1, x, y-2, c=LINEN[7])
    clod(a, 12, 50, 5)
    clod(a, 46, 54, 5, tone=3)
    clod(a, 27, 51, 6, STONE, 5)
    clod(a, 35, 55, 4, STONE)
    clod(a, 6, 58, 3, STONE)


def stump(a):
    shadow(a, 33, 56, 26, 5)
    a.poly([(17, 34), (46, 34), (47, 47), (54, 55), (44, 54), (37, 59),
            (29, 56), (19, 59), (19, 55), (8, 56), (15, 48)], WOOD[2], WOOD[0])
    for x, dx, y, t in ((17,-7,54,4), (20,-2,53,6), (24,-3,57,5), (28,1,55,4),
                        (32,4,57,5), (37,1,54,3), (41,5,53,4), (45,6,54,3)):
        a.poly([(x-1, 37), (x+2, 37), (x+3, 48), (x+dx+1, y),
                (x+dx-1, y-1), (x-1, 46)], WOOD[t])
        a.line(x-1, 40, x-1, 47, x+dx-1, y-2, c=WOOD[t+1])
        a.line(x+1, 44, x+1, 47, x+dx, y-3, c=WOOD[t-2])
    for r, h, t in ((16,7,1), (15,6,5), (13,5,8), (10,4,6), (9,3,7), (5,2,5)):
        a.oval(31, 34, r, h, WOOD[t])
    a.line(19, 32, 25, 34, 28, 33, c=WOOD[4])
    a.line(42, 38, 38, 35, 35, 35, c=WOOD[3])
    a.line(25, 39, 34, 39, c=LINEN[5])
    # Curved ash handle, iron poll and the bright bevel buried in the cut.
    a.poly([(7, 14), (11, 9), (15, 10), (19, 15), (33, 22), (31, 27),
            (14, 18), (10, 18)], WOOD[4], WOOD[1])
    a.line(10, 13, 13, 11, 18, 16, 31, 23, c=WOOD[7], t=2)
    a.line(11, 11, 14, 11, 18, 15, c=LINEN[6])
    a.poly([(30, 24), (35, 16), (42, 20), (39, 25), (39, 29), (43, 33),
            (37, 36), (30, 35), (25, 32)], IRON[2], IRON[0])
    a.poly([(31, 25), (37, 26), (41, 33), (34, 34), (27, 32)], IRON[5])
    a.poly([(32, 25), (35, 26), (33, 34), (27, 32)], IRON[6])
    a.line(26, 32, 32, 34, 38, 34, 41, 33, c=IRON[8])
    a.line(31, 24, 35, 17, 41, 20, c=IRON[6], t=2)
    a.line(30, 23, 38, 27, c=IRON[1], t=2)
    a.line(33, 21, 38, 24, c=IRON[5], t=2)
    pin(a, 35, 22)
    chips(a, ((10, 49), (15, 58), (44, 58), (55, 52), (50, 56)))


def logs(a):
    shadow(a, 33, 56, 29, 5)
    for x, y, r in ((10, 50, 7), (23, 50, 6), (35, 49, 7), (49, 50, 7),
                    (17, 39, 7), (30, 39, 7), (43, 38, 6), (24, 28, 7), (37, 27, 7)):
        # See a length of bark behind each foreshortened cut.
        d = min(a.r.randint(8, 13), 62 - x - r)
        a.line(x, y, x+d, y-8, c=WOOD[1], t=r*2+1)
        a.oval(x+d, y-8, r, r-1, WOOD[4], WOOD[1])
        for k, t in ((-4, 6), (-2, 5), (0, 3), (2, 4)):
            a.line(x+k, y-3, x+d+k, y-11, c=WOOD[t], t=2)
        a.oval(x, y, r, r, WOOD[4], WOOD[1])
        a.oval(x-1, y-1, r-2, r-2, WOOD[a.r.choice((7, 8))], WOOD[6])
        a.pen.arc((x-4, y-4, x+2, y+2), 25, 280, WOOD[5])
        a.line(x-1, y-1, x+a.r.randint(-4, 4), y+a.r.choice((-5, 5)), c=WOOD[3])
        a.line(x-4, y-4, x-2, y-5, c=LINEN[5])
    for x, dx in ((5, -1), (55, 3)):
        staff(a, x, 57, x+dx, 34)
        a.oval(x+dx, 34, 2, 1, WOOD[8], WOOD[2])
    chips(a, ((27, 58), (43, 56)))


def planks(a):
    shadow(a, 33, 54, 29, 6)
    for k, (x, y, w) in enumerate(((5, 48, 47), (3, 41, 47), (6, 34, 45), (9, 27, 44))):
        # Show the broad faces and the short sawn ends on the right.
        u = x+w
        a.poly([(x, y), (x+7, y-5), (u+7, y-5), (u+7, y+2), (u, y+7),
                (x, y+7)], WOOD[3], WOOD[1])
        a.poly([(x+2, y), (x+7, y-4), (u+5, y-4), (u, y)], WOOD[7])
        a.plank(x, y, w+1, 8, 4+k%2)
        a.line(u+1, y+1, u+5, y-2, c=WOOD[6])
        a.line(u+1, y+4, u+4, y+2, c=WOOD[2])
        a.line(x+3, y+2, x+12, y+2, x+15, y+4, x+28, y+4, c=WOOD[6])
        a.line(u-11, y+4, u-7, y+5, u, y+4, c=WOOD[2])
    # Wide toothed saw, with a pierced oxblood grip.
    a.poly([(11, 25), (39, 11), (45, 19), (14, 30)], IRON[4], IRON[0])
    a.poly([(13, 25), (37, 13), (40, 17), (14, 28)], IRON[6])
    a.line(20, 22, 38, 13, c=IRON[7])
    for i in range(9):
        x, y = 16+i*3, 29-i
        a.poly([(x-2, y-1), (x, y+1), (x+1, y-2)], IRON[2])
        a.dot(x-1, y-1, IRON[7])
    a.poly([(36, 11), (47, 7), (53, 14), (52, 18), (44, 21), (39, 20)],
           RED[4], RED[1])
    a.line(37, 12, 46, 9, 50, 13, c=RED[6], t=2)
    a.poly([(42, 13), (46, 11), (49, 16), (45, 17)], WOOD[1])
    a.dot(40, 16, LINEN[6])
    chips(a, ((9, 57), (16, 59), (51, 57), (57, 55)))


def boulder(a):
    shadow(a, 33, 55, 27, 6)
    a.poly([(6, 50), (11, 34), (19, 30), (23, 23), (36, 21), (45, 26),
            (47, 32), (55, 38), (58, 52), (49, 57), (20, 59), (9, 55)],
           STONE[2], STONE[1])
    a.poly([(8, 49), (12, 35), (22, 31), (24, 24), (36, 22), (44, 27),
            (39, 36), (34, 38), (31, 51), (20, 55)], STONE[5])
    a.poly([(11, 42), (13, 35), (20, 32), (26, 34), (20, 37), (17, 44)], STONE[7])
    a.poly([(21, 31), (24, 24), (35, 22), (40, 26), (31, 29), (29, 33)], STONE[6])
    a.poly([(25, 26), (31, 23), (38, 24), (28, 27)], STONE[8])
    a.poly([(17, 51), (24, 41), (28, 39), (35, 33), (28, 49), (23, 55)], STONE[4])
    a.poly([(31, 53), (36, 38), (45, 32), (42, 42), (38, 44), (38, 54)], STONE[3])
    a.poly([(42, 45), (46, 33), (54, 39), (47, 39)], STONE[5])
    a.line(27, 53, 29, 46, 32, 43, 32, 39, 37, 34, 39, 27, c=STONE[2])
    a.line(36, 32, 31, 37, 26, 38, c=STONE[7])
    # Moss follows the cracks and gathers at the foot.
    for x, y, n in ((18, 50, 18), (42, 52, 23), (24, 31, 12), (47, 38, 8)):
        for _ in range(n):
            u, v = x+a.r.randint(-6, 6), y+a.r.randint(-3, 3)
            a.box(u, v, 3, 3, GREEN[2])
            a.line(u-1, v, u+1, v-1, c=GREEN[a.r.randint(4, 6)], t=2)
    clod(a, 10, 55, 6, STONE, 5)
    clod(a, 52, 56, 4, STONE)
    clod(a, 19, 58, 3, STONE)


def ashes(a):
    shadow(a, 32, 48, 29, 14, 80)
    a.oval(31, 45, 24, 12, EARTH[1])
    a.oval(31, 45, 18, 9, STONE[3])
    for _ in range(70):
        x, y = a.r.randint(15, 47), a.r.randint(39, 51)
        a.line(x, y, x+2, y, c=STONE[a.r.choice((2, 4, 5, 6))])
    for x, y, u, v in ((19, 41, 39, 50), (24, 50, 43, 39), (21, 46, 35, 41)):
        a.line(x, y, u, v, c=STONE[0], t=6)
        a.line(x, y-1, u, v-1, c=EARTH[2], t=3)
        a.line(x+2, y-2, u-4, v-2, c=STONE[5])
        a.line(u-3, v-1, u, v-2, c=STONE[7])
    for i in range(14):
        t = i * math.tau / 14
        x, y = round(32+23*math.cos(t)), round(45+11*math.sin(t))
        clod(a, x, y+a.r.randint(-1, 1), a.r.randint(5, 7), STONE, a.r.randint(4, 6))


def barrow(a):
    shadow(a, 33, 56, 29, 6)
    staff(a, 22, 39, 19, 54)
    staff(a, 5, 27, 49, 41)
    # Far rail, heaped earth, then the narrow end and near side.
    a.poly([(11, 30), (18, 23), (55, 26), (47, 36)], WOOD[5], WOOD[1])
    earth(a, 33, 29, 16, 11)
    a.poly([(45, 32), (55, 26), (51, 40), (41, 46)], WOOD[3], WOOD[1])
    a.line(46, 32, 54, 27, c=WOOD[7], t=2)
    a.poly([(10, 29), (47, 32), (41, 47), (16, 43)], WOOD[5], WOOD[1])
    for x, y, u, v, tone in ((12,30,46,33,8), (14,35,44,38,2), (15,36,43,39,7),
                              (17,40,41,43,3), (25,33,32,34,6)):
        a.line(x, y, u, v, c=WOOD[tone])
    for x, d in ((17, 3), (41, -3)):
        a.line(x, 31, x+d, 44, c=IRON[2], t=5)
        a.line(x-1, 31, x+d-1, 44, c=IRON[5], t=2)
        a.dot(x, 33, IRON[7])
    staff(a, 16, 44, 11, 57, 7)
    staff(a, 3, 39, 50, 49)
    # Spoked wheel and its iron tyre.
    a.oval(47, 48, 11, 11, IRON[1])
    a.oval(49, 48, 11, 11, WOOD[5], IRON[0])
    a.oval(49, 48, 10, 10, WOOD[6], IRON[4])
    a.oval(49, 48, 7, 7, WOOD[1], WOOD[3])
    a.pen.arc((39, 38, 59, 58), 170, 300, IRON[7])
    for i in range(6):
        t = i * math.pi / 3 + .3
        a.line(49, 48, 49+round(8*math.cos(t)), 48+round(8*math.sin(t)), c=WOOD[7], t=2)
    a.oval(49, 48, 4, 4, WOOD[4], WOOD[1])
    pin(a, 49, 48)
    pin(a, 16, 42)


def grindstone(a):
    shadow(a, 33, 56, 28, 6)
    for x in (11, 44):
        staff(a, x+8, 32, x+12, 52, 8, 4)
    a.plank(13, 42, 43, 7)
    # A thick stone seen obliquely. The back edge catches the light.
    for x in range(34, 27, -1):
        a.oval(x, 29, 15, 19, STONE[3 if x < 34 else 1])
        a.pen.arc((x-15, 10, x+15, 48), 218, 350, STONE[5])
        a.pen.arc((x-15, 10, x+15, 48), 225, 304, STONE[6])
    a.oval(28, 29, 15, 19, STONE[6], STONE[2])
    a.oval(28, 29, 14, 18, STONE[5], STONE[7])
    for r, start, end, t in ((13, 175, 300, 6), (12, 14, 130, 4), (10, 110, 270, 6),
                             (9, 0, 100, 4), (6, 165, 310, 6)):
        a.pen.arc((28-r, 26-r, 28+r, 32+r), start, end, STONE[t])
    for _ in range(35):
        a.dot(a.r.randint(19, 37), a.r.randint(17, 41), STONE[a.r.choice((4, 6))])
    a.pen.arc((14, 11, 42, 47), 185, 272, STONE[8])
    for x, d in ((16, -8), (39, 9)):
        staff(a, x, 38, x+d, 57, 9)
    a.plank(7, 40, 42, 8, 5)
    a.plank(12, 49, 31, 4, 3)
    pin(a, 14, 44)
    pin(a, 41, 44)
    a.oval(28, 29, 6, 7, IRON[2], IRON[0])
    a.oval(27, 28, 4, 5, IRON[5], IRON[3])
    a.line(27, 28, 43, 34, 49, 31, c=IRON[0], t=6)
    a.line(27, 28, 43, 34, 49, 31, c=IRON[4], t=4)
    a.line(27, 27, 43, 33, 49, 30, c=IRON[7])
    pin(a, 27, 28)
    staff(a, 47, 32, 57, 26, 7)


def bundle(a):
    shadow(a, 33, 54, 29, 6)
    a.poly([(4, 44), (8, 36), (13, 34), (48, 29), (56, 32), (60, 42),
            (57, 51), (49, 53), (12, 57), (6, 54)], LINEN[2], LINEN[0])
    a.poly([(5, 44), (9, 37), (15, 35), (48, 30), (51, 35), (47, 48),
            (12, 53), (7, 51)], LINEN[4])
    a.poly([(6, 44), (10, 37), (14, 36), (46, 31), (43, 36), (28, 38),
            (24, 41), (15, 41), (11, 45)], LINEN[6])
    a.line(10, 39, 14, 37, 32, 34, c=LINEN[7], t=2)
    a.line(8, 50, 16, 46, 27, 46, 33, 43, 49, 42, c=LINEN[3], t=2)
    a.line(11, 51, 20, 49, 27, 49, 39, 45, c=LINEN[5])
    for r, t in ((9, 0), (8, 5), (6, 2), (5, 6), (3, 3), (2, 5)):
        a.oval(51, 41, r, r+2, LINEN[t])
    a.line(51, 43, 50, 41, 52, 39, c=LINEN[1])
    a.line(44, 37, 48, 32, 53, 32, c=LINEN[7])
    for x, y in ((15, 34), (34, 31)):
        a.line(x, y, x+3, y+7, x+4, y+20, c=RED[1], t=6)
        a.line(x, y, x+3, y+7, x+4, y+19, c=RED[4], t=4)
        a.line(x-1, y+1, x+1, y+7, c=RED[6], t=2)
        a.box(x, y+9, 7, 6, WOOD[2], WOOD[8])
        a.line(x+3, y+9, x+3, y+12, c=LINEN[7])


def poles(a):
    shadow(a, 33, 56, 28, 5)
    for x in (13, 48):
        staff(a, x-6, 9, x+10, 54)
        staff(a, x+4, 8, x-7, 58, 7)
    staff(a, 5, 15, 57, 15, 7)
    # The folded fly hangs short of the near poles.
    a.poly([(19, 13), (42, 13), (46, 40), (44, 49), (34, 52), (28, 48),
            (19, 52), (11, 48), (17, 26)], LINEN[3], LINEN[0])
    a.poly([(19, 14), (41, 14), (43, 32), (39, 46), (34, 50), (27, 46),
            (19, 50), (12, 47)], LINEN[5])
    a.poly([(20, 15), (26, 15), (21, 35), (17, 47), (13, 46)], LINEN[7])
    a.poly([(26, 19), (25, 39), (21, 48), (24, 28)], LINEN[4])
    a.poly([(32, 19), (32, 30), (35, 44), (33, 48), (28, 45)], LINEN[6])
    a.poly([(37, 15), (43, 33), (40, 45), (37, 47), (39, 36)], LINEN[4])
    a.line(19, 15, 40, 15, c=LINEN[7], t=2)
    a.line(13, 45, 19, 48, 28, 44, 34, 48, 43, 45, c=RED[4], t=2)
    a.line(21, 17, 15, 41, c=LINEN[8])
    for x in (12, 48):
        for y in (12, 15, 18):
            a.line(x-4, y+1, x+4, y-1, c=WOOD[2], t=3)
            a.line(x-4, y, x+4, y-2, c=LINEN[5], t=2)
            a.dot(x-3, y, LINEN[8])


def trestle(a):
    shadow(a, 33, 56, 29, 5)
    for x in (15, 43):
        staff(a, x-6, 27, x+9, 55, 8, 4)
    a.plank(10, 44, 39, 6, 4)
    # The palisade stake is part peeled, its facets freshly hewn.
    a.poly([(4, 27), (42, 27), (61, 34), (43, 42), (4, 41)], WOOD[3], WOOD[1])
    a.poly([(4, 29), (44, 28), (59, 34), (42, 37), (4, 36)], WOOD[5])
    a.line(5, 30, 43, 29, c=WOOD[7], t=2)
    a.line(11, 33, 24, 33, 28, 34, 33, 34, c=WOOD[4])
    a.line(25, 38, 38, 37, c=WOOD[2])
    a.oval(6, 34, 4, 7, WOOD[7], WOOD[1])
    a.oval(6, 34, 2, 4, WOOD[6], WOOD[4])
    a.poly([(46, 30), (59, 34), (43, 39), (41, 34)], WOOD[7])
    a.poly([(46, 29), (59, 34), (42, 33)], LINEN[6])
    for x in (15, 41):
        staff(a, x+5, 25, x-9, 57, 8)
        pin(a, x, 38)
        pin(a, x-5, 46)
    chips(a, ((42, 55), (48, 58), (54, 52), (58, 56), (21, 58), (27, 55)))
