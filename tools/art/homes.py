"""The six households out in the country (rust homes.rs): their houses, what
stands about their yards, and their marks on the map.

    python3 tools/art/homes.py

`surface/homes.png` has a column of 176 by 176 for each house in the order of
`Home::ALL`, by day and under it with a light behind the shutters. The house
stands on the foot of its frame, 8 pixels in from the left, 32 pixels a tile.
`surface/home_things.png` has a frame of 64 by 72 for each thing in the order
of the letters in data/homes.ron, on the tile at the middle of its foot;
`surface/goat.png` the goat, four steps. `country/homes.png` has a mark of
96 by 90 for each. The people are drawn by `homes_people.py`.
"""
import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

import village_art as v
from village_art import (BLUE, DAUB, EARTH, GOLD, GREEN, INK, IRON, LINEN, PH, PW, RED, STONE, T, WOOD, Art, chimney,
                         ink, prop, ramp, smooth, strip, thatch, wall, window)

OUT = Path(__file__).resolve().parents[2] / "godot/art"
FW, FH, X0 = 176, 176, 8
v.THATCH["turf"] = ramp("10160d 1c2814 2a3b1a 3b5122 4f692c 668339 819c4a 9fb562 bccb80")
v.THATCH["reed"] = ramp("1a140e 30261a 4b3d29 69583b 87744f a49065 bfac7d d6c699 eaddb8")
v.THATCH["heath"] = ramp("140e0f 251a18 3a2a22 52402c 6c5937 867446 a18e58 bba970 d3c48f")
SHUTTER = {"fresh": BLUE, "turf": WOOD, "reed": GREEN, "heath": WOOD, "moss": RED}
TAR = ramp("08080a 100f12 1a181b 262326 343032 443f3f 58524f 716a63 908779")


def logs(w, h, seed):
    """Whole trunks laid on one another, crossed at the corners."""
    a = Art(w, h, seed)
    for j in range(0, h, 7):
        t = a.r.choice((4, 4, 5))
        a.box(0, j, w, 7, WOOD[t], WOOD[1])
        a.box(1, j + 1, w - 2, 1, WOOD[t + 2]); a.box(1, j + 2, w - 2, 1, WOOD[t + 1]); a.box(1, j + 5, w - 2, 1, WOOD[t - 2])
        for _ in range(w // 22):
            x = a.r.randrange(4, w - 12)
            a.box(x, j + 3, a.r.randrange(4, 11), 1, WOOD[t - 1])
        for x in (4, w - 5):
            a.oval(x, j + 3, 4, 3, WOOD[7], WOOD[1]); a.oval(x, j + 3, 2, 1, WOOD[5])
    for k in range(6):
        a.shade(0, k, w, 1, 170 - 26 * k)
    return a


def door(a, x, y, h, tone=4, ramp_=WOOD):
    a.box(x + 3, y, 26, h, WOOD[1], INK)
    for i in range(x + 6, x + 26, 5):
        a.plank(i, y + 3, 5, h - 3, tone, True, ramp_)
    for j in (y + 7, y + h - 7):
        a.box(x + 6, j, 17, 2, IRON[3]); a.box(x + 6, j, 17, 1, IRON[5])
    a.box(x + 22, y + h // 2 + 1, 2, 3, IRON[7])
    a.box(x + 1, y + h - 2, 30, 3, STONE[6], STONE[2])


def house(kind, look, front, w, h, door_at, panes, seed, lit, low=30):
    """The roof with the front wall under its eave, on its frame."""
    W, H = w * T, h * T
    a = Art(FW, FH, seed)
    foot = FH - 1
    top = FH - H
    a.pen.ellipse((X0 - 6, FH - 14, X0 + W + 8, FH + 8), (12, 10, 18, 110))
    if front == "logs":
        a.paste(logs(W - 8, low, seed), X0 + 4, FH - low)
    elif front == "tar":
        b = Art(W - 8, low, seed)
        x = 0
        while x < W - 8:
            n = 7 + b.r.randrange(4)
            b.plank(x, 0, min(n, W - 8 - x), low, b.r.choice((3, 4, 4)), True, TAR)
            x += n
        for k in range(6):
            b.shade(0, k, W - 8, 1, 170 - 26 * k)
        a.paste(b, X0 + 4, FH - low)
    elif front == "sods":
        b = Art(W - 8, low, seed)
        c = v.THATCH["heath"]
        for j in range(0, low, 6):
            x = -(j // 6 % 2) * 6
            while x < W - 8:
                n = 11 + b.r.randrange(5)
                t = b.r.choice((2, 3, 3, 4))
                b.box(x, j, n, 6, c[t], c[0]); b.box(x + 1, j + 1, n - 2, 1, c[t + 1])
                if b.r.random() < .3:
                    b.box(x + 2, j, 5, 1, GREEN[4])
                x += n
        for k in range(6):
            b.shade(0, k, W - 8, 1, 170 - 26 * k)
        a.paste(b, X0 + 4, FH - low)
    else:
        a.paste(wall(W - 8, low, seed, 40, 1, front), X0 + 4, FH - low)
    for x in panes:
        window(a, X0 + x, FH - low + 9, SHUTTER[look], lit)
    door(a, X0 + door_at * T, FH - low + 3, low - 4, 4 if front != "tar" else 5, RED if kind == "farm" else WOOD)
    if lit:
        a.box(X0 + door_at * T + 4, FH - 3, 24, 1, GOLD[5])
    roof = thatch(W, H - low + 7, look, seed)
    a.paste(roof, X0, top)
    ridge = top + int((H - low + 7) * .36)
    return a, ridge, foot


def ivy(a, x, y, n, colours=GREEN, spread=(3.4, 7)):
    for _ in range(n):
        i, j = x + a.r.gauss(0, spread[0]), y + a.r.gauss(0, spread[1])
        a.dot(i, j, a.r.choice(colours[2:7])); a.dot(i + 1, j, a.r.choice(colours[3:8]))


def grass(a, x, y, h, colours=GREEN):
    a.line(x, y, x + a.r.choice((-1, 0, 1)), y - h, c=a.r.choice(colours[4:8]))


def farm(lit):
    a, ridge, _ = house("farm", "fresh", "daub", 5, 4, 2, (14, 128), 31, lit)
    chimney(a, X0 + 118, ridge - 26, 22, 30)
    ivy(a, X0 + 2, FH - 24, 120, GREEN, (2, 9))
    for x in (X0 + 44, X0 + 106):               # pots of something red by the door
        a.box(x, FH - 9, 9, 8, RED[4], INK); a.box(x + 1, FH - 8, 7, 1, RED[6]); ivy(a, x + 4, FH - 13, 16, GREEN, (2.6, 2))
        for d in (0, 3, 6):
            a.oval(x + 1 + d, FH - 15 - d % 2 * 2, 1, 1, RED[6])
    return a


def trapper(lit):
    a, ridge, _ = house("trapper", "turf", "logs", 4, 3, 1, (92,), 37, lit, 31)
    chimney(a, X0 + 88, ridge - 20, 19, 25)
    for _ in range(46):                         # grass on the roof
        grass(a, X0 + 12 + a.r.randrange(104), ridge + 4 + a.r.randrange(36), a.r.randrange(2, 6))
    for k, x in enumerate((X0 + 8, X0 + 19)): # antlers and a pelt by the window
        a.poly([(x, FH - 21), (x + 7, FH - 22), (x + 8, FH - 11), (x + 5, FH - 7), (x + 3, FH - 11), (x + 1, FH - 8)], EARTH[5 + k], INK)
        a.line(x + 3, FH - 20, x + 3, FH - 12, c=EARTH[7 + k])
    for s in (-1, 1):
        x, y = X0 + 48, FH - 31
        a.line(x, y, x + s * 6, y - 5, x + s * 9, y - 12, c=INK, t=3); a.line(x, y, x + s * 6, y - 5, x + s * 9, y - 12, c=LINEN[6])
        a.line(x + s * 6, y - 5, x + s * 12, y - 6, c=LINEN[5])
    return a


def fisher(lit):
    a, ridge, _ = house("fisher", "reed", "tar", 4, 3, 2, (12,), 41, lit, 31)
    chimney(a, X0 + 20, ridge - 18, 17, 23)
    for x in range(X0 + 6, X0 + 124, 19):       # it stands on legs, and the marsh goes under
        a.box(x, FH - 5, 5, 5, TAR[3], INK)
    a.plank(X0 + 1, FH - 7, 126, 3, 5)
    c = LINEN
    for i in range(28, 56, 4):                  # a net along the wall
        y0, y1 = FH - 25 + abs(i - 42) // 6, FH - 10 - abs(i - 42) // 5
        a.line(X0 + 6 + i, y0, X0 + 9 + i, y1, c=c[4]); a.line(X0 + 10 + i, y0, X0 + 5 + i, y1, c=c[5])
    for i in range(4):
        a.oval(X0 + 36 + i * 8, FH - 24, 2, 2, RED[5], INK)
    a.line(X0 + 103, FH - 30, X0 + 103, FH - 41, c=INK, t=3); a.line(X0 + 103, FH - 30, X0 + 103, FH - 40, c=WOOD[6])
    a.poly([(X0 + 97, FH - 44), (X0 + 109, FH - 46), (X0 + 113, FH - 43), (X0 + 109, FH - 41), (X0 + 97, FH - 42), (X0 + 93, FH - 39), (X0 + 93, FH - 47)], IRON[6], INK)  # an eel for a weathercock
    return a


def shieling(lit):
    a, ridge, _ = house("shieling", "turf", "stone", 4, 3, 1, (84,), 43, lit, 29)
    chimney(a, X0 + 92, ridge - 14, 17, 20)
    for _ in range(90):
        grass(a, X0 + 10 + a.r.randrange(108), ridge - 14 + a.r.randrange(52), a.r.randrange(2, 7))
    for _ in range(16):
        x, y = X0 + 14 + a.r.randrange(98), ridge + a.r.randrange(36)
        a.dot(x, y, LINEN[8] if a.r.random() < .6 else GOLD[6]); a.dot(x + 1, y, LINEN[7])
    g = goat(0).resize((32, 32), Image.LANCZOS)  # standing on it
    p = np.array(g); p[..., 3] = np.where(p[..., 3] > 120, 255, 0); g = Image.fromarray(p)
    a.image.alpha_composite(g.transpose(Image.FLIP_LEFT_RIGHT), (X0 + 26, ridge - 24))
    for x, y in ((X0 + 13, FH - 19), (X0 + 22, FH - 14)):
        a.oval(x, y, 4, 4, IRON[4], INK); a.oval(x, y, 2, 2, IRON[6])
    return a


def bees(lit):
    a, ridge, _ = house("bees", "moss", "daub", 4, 3, 2, (40,), 47, lit, 30)
    chimney(a, X0 + 22, ridge - 20, 18, 25)
    ivy(a, X0 + 120, FH - 22, 190, GREEN, (4, 9))
    for _ in range(26):
        x, y = X0 + 120 + a.r.gauss(0, 5), FH - 22 + a.r.gauss(0, 9)
        a.oval(x, y, 1, 1, RED[a.r.choice((6, 7, 8))])
    for i in range(6):                          # hollyhocks
        x = X0 + 4 + i * 5
        a.line(x, FH - 2, x + a.r.choice((-1, 0, 1)), FH - 20 - a.r.randrange(8), c=GREEN[4])
        for j in range(5):
            a.oval(x, FH - 6 - j * 4, 1, 1, (RED, GOLD, LINEN)[i % 3][6 + j % 2])
    return a


def peat(lit):
    a, ridge, _ = house("peat", "heath", "sods", 4, 3, 1, (82,), 53, lit, 27)
    chimney(a, X0 + 56, ridge - 13, 16, 18)
    for _ in range(80):
        x, y = X0 + 8 + a.r.randrange(112), ridge - 12 + a.r.randrange(56)
        grass(a, x, y, a.r.randrange(2, 5), v.THATCH["heath"])
        if a.r.random() < .5:
            a.dot(x, y - 3, "#8d5a86"); a.dot(x + 1, y - 4, "#b07aa6")
    for k, x in enumerate((X0 + 9, X0 + 17, X0 + 114)):   # spades against the wall
        a.line(x, FH - 3, x + 4, FH - 32 + 2 * k, c=INK, t=3); a.line(x, FH - 3, x + 4, FH - 32 + 2 * k, c=WOOD[6])
        a.box(x - 3, FH - 10, 6, 9, IRON[3], INK); a.box(x - 2, FH - 9, 1, 7, IRON[6])
    return a


# ---- about the yard -----------------------------------------------------------

def chopping_block(a):
    """Split wood on the far side of the block. The axe bites into the near lip."""
    a.oval(34, 62, 25, 6, (16, 11, 19, 85))
    a.oval(32, 63, 17, 5, (16, 11, 19, 158))
    for x, y, rise in ((8, 57, -6), (11, 61, -6), (51, 60, -8), (47, 64, -7)):
        a.line(x, y, x + 7, y + rise, c=WOOD[0], t=7)
        a.line(x, y, x + 7, y + rise, c=WOOD[3], t=5)
        a.line(x - 1, y - 1, x + 6, y + rise - 1, c=WOOD[6], t=2)
        a.line(x - 1, y - 2, x + 4, y + rise - 2, c=DAUB[5])
        a.poly([(x - 3, y - 1), (x + 1, y - 3), (x + 3, y + 2), (x - 1, y + 3)], WOOD[8], WOOD[1])
        a.line(x - 1, y - 1, x + 1, y, c=DAUB[7])

    # Flares at the foot of the block, raised ridges of bark and a cut branch.
    a.poly([(16, 48), (42, 48), (43, 58), (47, 63), (37, 66), (24, 66),
            (18, 64), (12, 64), (15, 58)], WOOD[2], INK)
    for x, splay, tone in ((17, -3, 5), (20, -2, 6), (24, -2, 5), (28, 0, 4),
                           (31, 0, 5), (35, 2, 3), (38, 2, 4), (41, 3, 3)):
        y = 65 - abs(splay)
        a.line(x, 50, x, 56, x + splay, y, c=WOOD[tone], t=3)
        a.line(x - 1, 53, x - 1, 56, x + splay - 1, y - 2, c=WOOD[tone + 1])
        a.line(x + 1, a.r.randrange(53, 59), x + splay + 1, y, c=WOOD[1])
    a.oval(25, 60, 2, 3, WOOD[6], WOOD[2])
    a.line(25, 59, 25, 61, c=WOOD[3])
    a.oval(29, 48, 14, 7, WOOD[4], WOOD[1])
    a.oval(29, 47, 13, 6, WOOD[8], WOOD[6])
    a.oval(29, 47, 10, 4, DAUB[5], WOOD[7])
    a.oval(30, 47, 6, 3, WOOD[8], WOOD[6])
    a.line(18, 49, 22, 51, 32, 52, c=DAUB[7])
    a.line(38, 51, 34, 49, 36, 49, 31, 47, c=WOOD[4])
    a.line(16, 45, 21, 46, 23, 45, c=WOOD[4])
    a.line(23, 51, 26, 48, 35, 46, c=WOOD[2], t=2)
    a.poly([(28, 47), (37, 44), (42, 46), (34, 48)], WOOD[5])

    # Curved ash haft with a bound swell, dark poll and a bright honed edge.
    a.line(26, 37, 39, 29, 46, 23, 53, 19, c=WOOD[0], t=6)
    a.line(26, 37, 39, 29, 46, 23, 53, 19, c=WOOD[5], t=4)
    a.line(27, 35, 38, 28, 45, 22, 52, 18, c=WOOD[8], t=2)
    for x, y in ((45, 24), (47, 22), (49, 21), (51, 20)):
        a.line(x - 1, y - 2, x + 1, y + 1, c=RED[2], t=2)
        a.dot(x - 1, y - 2, RED[6])
    a.poly([(19, 32), (26, 29), (30, 35), (32, 37), (38, 38), (36, 43),
            (31, 47), (23, 49), (24, 42), (23, 37)], IRON[3], IRON[0])
    a.poly([(20, 32), (26, 30), (27, 32), (22, 35)], IRON[6])
    a.line(20, 32, 25, 30, c=IRON[8])
    a.poly([(24, 37), (29, 34), (31, 38), (36, 39), (31, 43), (25, 45)], IRON[5])
    a.line(24, 37, 25, 43, c=IRON[7])
    a.line(26, 41, 29, 39, c=IRON[6])
    a.line(24, 47, 30, 45, 36, 40, c=IRON[7], t=2)
    a.line(24, 47, 29, 45, c=IRON[8])
    a.line(24, 48, 28, 47, 32, 45, c=WOOD[3])
    a.line(26, 48, 29, 47, c=DAUB[6])
    a.line(31, 32, 33, 35, c=WOOD[2], t=2)
    a.line(31, 32, 32, 33, c=DAUB[6])
    for x, y in ((9, 65), (17, 67), (22, 64), (26, 68), (33, 67), (40, 65), (48, 69), (52, 63), (55, 62)):
        a.line(x, y + 1, x + 3, y + 1, c=WOOD[2])
        a.line(x, y, x + 3, y + a.r.choice((-1, 0, 1)), c=WOOD[8])
        a.dot(x + 1, y, DAUB[7])


def drying_skin(a):
    """Rawhide ties loop around green branches and through holes in the pelt."""
    a.oval(33, 66, 27, 4, (17, 12, 21, 95))
    for x, y, d in ((10, 66, 4), (54, 68, -4)):
        a.oval(x, y, 5, 2, (17, 12, 21, 155))
        a.line(x, y, x + d, 9, c=WOOD[0], t=6)
        a.line(x, y - 1, x + d, 9, c=WOOD[4], t=4)
        a.line(x - 1, y - 2, x + d - 1, 10, c=WOOD[7])
        a.line(x + 2, 60, x + d + 2, 26, c=WOOD[2])
        a.oval(x + d, 9, 3, 2, WOOD[8], WOOD[1])
        a.dot(x + d, 9, WOOD[5])
        a.line(x + d, 19, x - d, 11, c=WOOD[1], t=3)
        a.line(x + d, 18, x - d, 11, c=WOOD[7])
        a.oval(x - d, 13, 2, 1, GREEN[4])
        a.dot(x - d - 1, 12, GREEN[7])
    for y, start in ((14, 14), (58, 11)):
        a.line(6, y, 29, y + 1, 57, y + 2, c=INK, t=6)
        a.line(7, y, 29, y + 1, 56, y + 2, c=WOOD[4], t=4)
        a.line(7, y - 1, 29, y, 55, y + 1, c=WOOD[7])
        for x, j in ((start, y), (64 - start, y + 2)):
            for dx in (-2, 0, 2):
                a.line(x + dx - 2, j - 3, x + dx + 1, j + 3, c=WOOD[1], t=3)
                a.line(x + dx - 2, j - 3, x + dx + 1, j + 3, c=DAUB[5])
                a.dot(x + dx - 1, j - 2, LINEN[6])
            a.line(x - 2, j + 3, x + 3, j - 3, c=DAUB[6])

    skin = [(19, 20), (26, 24), (29, 22), (30, 19), (35, 19), (36, 23), (39, 25),
            (46, 21), (45, 28), (43, 33), (45, 39), (43, 43), (47, 54),
            (40, 51), (37, 50), (33, 56), (29, 51), (25, 51), (18, 54),
            (21, 44), (18, 39), (21, 34), (19, 29)]
    a.poly(skin, WOOD[5], WOOD[1])
    a.poly([(21, 23), (27, 27), (32, 21), (38, 27), (44, 24), (41, 32),
            (43, 40), (41, 43), (44, 51), (37, 47), (32, 52), (28, 48),
            (21, 51), (24, 43), (20, 39), (23, 33)], WOOD[7])
    a.poly([(22, 26), (27, 28), (32, 23), (37, 29), (43, 26), (38, 34),
            (41, 40), (38, 39), (40, 47), (35, 44), (32, 50), (27, 46),
            (23, 48), (26, 40), (21, 38), (25, 34)], DAUB[5])
    # High shoulder blades and the darker stripe down the spine.
    for d in (-1, 1):
        x = 32 + 5 * d
        a.line(x + d * 2, 28, x, 32, x + d * 2, 37, c=DAUB[6], t=3)
        a.line(x, 39, x - d, 43, x + 2 * d, 46, c=DAUB[6], t=2)
        a.line(x + d, 30, x - d, 33, c=LINEN[6])
        a.line(x, 42, x + d, 44, c=LINEN[6])
        a.line(x + d, 37, x + d * 3, 39, c=WOOD[7])
    a.line(32, 23, 31, 31, 33, 42, 32, 48, c=WOOD[7], t=3)
    a.line(32, 24, 31, 31, 33, 41, c=WOOD[6])
    for x, y in ((24, 26), (23, 33), (28, 45), (29, 48), (35, 29), (34, 41), (40, 35)):
        a.line(x, y, x + 1, y + 2, c=DAUB[6])
        a.dot(x, y, LINEN[6])
    a.line(43, 31, 41, 36, 43, 42, 41, 45, c=WOOD[5])
    a.line(29, 50, 33, 53, 38, 48, c=WOOD[5])
    a.line(22, 23, 25, 25, 26, 25, c=DAUB[7])
    a.line(20, 38, 23, 34, c=DAUB[7])
    for x, y, i, j in ((20, 22, 18, 14), (32, 21, 32, 15), (44, 23, 45, 15),
                       (21, 30, 12, 26), (20, 39, 12, 39), (22, 46, 11, 48),
                       (43, 30, 51, 26), (43, 39, 52, 39), (43, 46, 53, 49),
                       (20, 52, 18, 59), (33, 53, 33, 59), (45, 52, 47, 60)):
        a.oval(x, y, 1, 1, WOOD[2])
        a.line(x, y + 1, i, j + 1, c=WOOD[2])
        a.line(x, y, i, j, c=DAUB[6])
        a.dot(i, j - 1, LINEN[6])


def tarred_post(a):
    """The traps hang by short chains from separate nails in the tarred oak."""
    a.oval(34, 65, 17, 4, (17, 12, 21, 100))
    a.oval(32, 66, 8, 3, (17, 12, 21, 175))
    for d in (-1, 1):
        a.line(32, 53, 32 + d * 11, 65, c=TAR[0], t=6)
        a.line(32, 53, 32 + d * 11, 65, c=TAR[4], t=4)
        a.line(32, 51, 32 + d * 11, 63, c=TAR[7])
    a.plank(27, 11, 10, 56, 4, up=True, ramp=TAR)
    a.line(29, 34, 29, 46, 28, 57, c=TAR[7])
    a.box(34, 12, 2, 54, TAR[2])
    a.poly([(27, 11), (30, 9), (36, 10), (34, 13), (28, 13)], EARTH[6], TAR[1])
    a.plank(5, 17, 54, 9, 4, ramp=TAR)
    a.line(6, 18, 19, 18, 22, 19, 38, 19, c=TAR[8])
    a.line(6, 24, 41, 24, 43, 23, 57, 23, c=TAR[2])
    for x in (8, 54):
        a.box(x, 16, 4, 11, IRON[3], IRON[1])
        a.line(x + 1, 17, x + 1, 22, c=IRON[5])
        a.dot(x + 1, 18, IRON[7])
        a.dot(x + 1, 23, IRON[6])
    for x, y, r in ((15, 40, 7), (32, 46, 8), (49, 38, 7)):
        a.line(x, 22, x, y - r, c=IRON[0], t=3)
        for j in range(25, y - r + 1, 4):
            a.oval(x, j, 2, 3, IRON[4], IRON[0])
            a.line(x, j - 1, x, j + 1, c=IRON[1])
            a.dot(x - 1, j - 1, IRON[7])
        a.oval(x, 21, 2, 2, IRON[4], IRON[0])
        a.line(x - 1, 20, x, 20, c=IRON[7])
        # Saw-tooth jaws with a steel spring and a worn bronze trigger plate.
        for dr, tone in ((0, 0), (1, 5), (2, 4), (3, 0)):
            a.oval(x, y, r - dr, r - dr, None, IRON[tone])
        a.pen.arc((x - r + 1, y - r + 1, x + r - 1, y + r - 1), 175, 282, IRON[7])
        for d in (-1, 1):
            for i in (-4, -1, 2, 5):
                j = y + d * (r - 2 - abs(i) // 3)
                a.line(x + i, j, x + i, j - d * 2, c=IRON[3], t=2)
                a.line(x + i - 1, j, x + i - 1, j - d * 2, c=IRON[7 if d < 0 else 6])
            a.oval(x + d * r, y, 1, 2, IRON[5], IRON[1])
            a.dot(x + d * r, y - 1, IRON[7])
        a.line(x, y, x + r - 1, y, c=IRON[3])
        a.oval(x, y, 2, 2, WOOD[7], IRON[1])
        a.dot(x - 1, y - 1, DAUB[7])


def thing(ch, seed):
    a = Art(PW, PH, seed)
    x, y = 16, 40
    r = a.r

    def ground(i, j, p, q):
        a.pen.ellipse((x + i - p, y + j - q, x + i + p, y + j + q), (14, 10, 18, 110))

    if ch == "a":                               # the block, the axe and the chips
        chopping_block(a)
    elif ch == "b":
        return prop("W", seed)
    elif ch == "c":                             # beans up their poles
        ground(16, 26, 24, 5)
        a.oval(x + 16, y + 26, 23, 5, EARTH[3], EARTH[1])
        for k in range(4):
            i = -4 + k * 12
            for d in (-5, 5):
                a.line(x + i + d, y + 27, x + i + 2, y - 20, c=INK, t=3); a.line(x + i + d, y + 27, x + i + 2, y - 20, c=WOOD[6])
        a.line(x - 3, y - 16, x + 35, y - 16, c=INK, t=3); a.line(x - 3, y - 16, x + 35, y - 16, c=WOOD[7])
        for k in range(4):
            i = -4 + k * 12
            for _ in range(70):
                t = r.random()
                px = x + i + 1 + r.gauss(0, 5.4 - 3 * t); py = y + 26 - 44 * t
                a.oval(px, py, 1, 1, GREEN[r.choice((3, 4, 5, 6))]); a.dot(px, py - 1, GREEN[7])
            for _ in range(7):
                px, py = x + i + 1 + r.gauss(0, 4), y + 20 - r.randrange(34)
                a.box(px, py, 1, 5, GREEN[8]) if r.random() < .6 else a.oval(px, py, 1, 1, RED[6])
    elif ch == "d":                             # drawn from village/fowl.png in the game
        a.oval(x + 16, y + 20, 6, 5, RED[4], INK)
    elif ch == "e":                             # washing
        for i in (-10, 42):
            ground(i, 28, 5, 2)
            a.box(x + i - 2, y - 16, 4, 44, WOOD[4], INK); a.box(x + i - 1, y - 15, 1, 42, WOOD[7])
        pts = [(x - 10 + k * 6.5, y - 14 + 5 * math.sin(k / 8 * math.pi)) for k in range(9)]
        a.line(*[c for p in pts for c in p], c=LINEN[2])
        for i, w, h, c in ((-7, 13, 20, LINEN), (8, 20, 27, LINEN), (30, 11, 18, BLUE)):
            top = y - 13 + 4 * math.sin((i + w / 2 + 10) / 52 * math.pi)
            a.poly([(x + i, top), (x + i + w, top + 1), (x + i + w - 1, top + h), (x + i + w * .6, top + h - 2), (x + i + 1, top + h + 1)], c[6], INK)
            for k in range(2, w - 1, 4):
                a.line(x + i + k, top + 3, x + i + k + r.choice((-1, 0, 1)), top + h - 3, c=c[r.choice((4, 5, 8))])
            if w != 20:                         # it has arms
                a.poly([(x + i, top + 1), (x + i - 5, top + 11), (x + i - 1, top + 13), (x + i + 2, top + 6)], c[5], INK)
                a.poly([(x + i + w, top + 1), (x + i + w + 5, top + 11), (x + i + w + 1, top + 13), (x + i + w - 2, top + 6)], c[5], INK)
            else:
                a.line(x + i + 10, top + 2, x + i + 10, top + h - 2, c=c[3])
            for k in (2, w - 3):
                a.box(x + i + k, top - 2, 2, 4, WOOD[7], INK)
    elif ch == "f":                             # a skin laced in its frame
        drying_skin(a)
    elif ch == "g":                             # meat over smoke
        ground(16, 27, 20, 5)
        a.oval(x + 16, y + 26, 13, 4, TAR[2], INK)
        for i in range(8, 26, 4):
            a.line(x + i, y + 27, x + i + r.choice((-3, 3)), y + 22, c=WOOD[2], t=2); a.dot(x + i, y + 25, RED[6]); a.dot(x + i + 1, y + 24, GOLD[5])
        for i in (-3, 35):
            a.line(x + i, y + 29, x + 16 + (i - 16) * .7, y - 21, c=INK, t=4); a.line(x + i, y + 29, x + 16 + (i - 16) * .7, y - 21, c=WOOD[6], t=2)
        for j, w in ((-16, 15), (-3, 17)):
            a.line(x + 16 - w, y + j, x + 16 + w, y + j, c=INK, t=3); a.line(x + 16 - w, y + j, x + 16 + w, y + j, c=WOOD[7])
            for i in range(-w + 4, w - 2, 5):
                h = 8 + r.randrange(3)
                a.box(x + 16 + i, y + j + 1, 4, h, RED[2], INK); a.box(x + 17 + i, y + j + 2, 1, h - 3, RED[5]); a.dot(x + 18 + i, y + j + 5, LINEN[5])
        for k in range(5):
            a.pen.ellipse((x + 8 + k * 3, y + 9 - k * 9, x + 20 + k * 4, y + 17 - k * 9), (196, 194, 198, 46))
    elif ch == "h":                             # traps on their nails
        tarred_post(a)
    elif ch == "i":                             # nets on their poles
        for i in (-10, 16, 42):
            ground(i, 28, 5, 2)
            a.box(x + i - 2, y - 18, 4, 46, WOOD[4], INK); a.box(x + i - 1, y - 17, 1, 44, WOOD[7])
        for s in (0, 1):
            left = x - 9 + 26 * s
            for i in range(0, 25, 3):
                sag = 4 * math.sin(i / 25 * math.pi)
                a.line(left + i, y - 13 + sag, left + i + 5 - (i > 18) * 4, y + 14 + sag, c=LINEN[4]); a.line(left + i, y + 14 + sag, left + min(24, i + 5), y - 13 + sag, c=LINEN[5])
            pts = [c for i in range(0, 26, 5) for c in (left + i, y - 14 + 4 * math.sin(i / 25 * math.pi))]
            a.line(*pts, c=INK, t=3); a.line(*pts, c=LINEN[6])
            for i in range(2, 25, 7):
                a.oval(left + i, y - 13 + 4 * math.sin(i / 25 * math.pi), 2, 2, RED[4], INK)
                a.oval(left + i, y + 15 + 4 * math.sin(i / 25 * math.pi), 1, 1, STONE[5], INK)
    elif ch == "j":                             # an eel basket
        ground(15, 26, 24, 5)
        for k in range(24):
            t = k / 23
            half = 10 - 4.5 * t - (3 if k == 0 else 0)
            cx = x - 6 + k * 1.9
            a.line(cx, y + 17 - half, cx, y + 17 + half, c=INK, t=4)
        for k in range(24):
            t = k / 23
            half = 9 - 4.5 * t
            cx = x - 6 + k * 1.9
            for j in range(int(-half), int(half) + 1, 1):
                q = 7 - abs(j + 3) * .5 + (1 if (k + j // 2) % 3 == 0 else -1)
                a.box(cx, y + 17 + j, 2, 1, EARTH[max(2, min(8, round(q)))])
        a.oval(x - 6, y + 17, 5, 10, EARTH[2], INK); a.oval(x - 6, y + 17, 3, 7, INK); a.oval(x - 6, y + 17, 5, 10, None, EARTH[7])
        a.line(x + 38, y + 13, x + 44, y + 21, c=LINEN[5], t=2)
    elif ch == "k":                             # the punt, turned over
        ground(16, 25, 31, 7)
        a.poly([(x - 14, y + 20), (x - 6, y + 8), (x + 38, y + 5), (x + 47, y + 16), (x + 40, y + 26), (x - 6, y + 29)], TAR[3], INK)
        a.poly([(x - 14, y + 20), (x - 6, y + 8), (x + 38, y + 5), (x + 47, y + 16), (x + 4, y + 20)], TAR[5], INK)
        for k in range(1, 4):
            a.line(x - 11 + k * 2, y + 20 - k * 3, x + 45 - k * 2, y + 16 - k * 3, c=TAR[4]); a.line(x - 10 + k * 2, y + 19 - k * 3, x + 44 - k * 2, y + 15 - k * 3, c=TAR[7])
        a.line(x - 2, y + 9, x + 40, y + 27, c=INK, t=4); a.line(x - 2, y + 9, x + 40, y + 27, c=WOOD[7], t=2)
        a.poly([(x + 38, y + 24), (x + 44, y + 27), (x + 47, y + 32), (x + 40, y + 30)], WOOD[6], INK)
    elif ch == "l":
        g = goat(0)
        a.image.alpha_composite(g, (0, PH - 64 + 0))
    elif ch == "m":                             # cheeses in their little house
        ground(16, 27, 20, 5)
        for i in (-2, 30):
            a.box(x + i, y - 9, 4, 37, WOOD[4], INK); a.box(x + i + 1, y - 8, 1, 35, WOOD[7])
        for j in (4, 18):
            a.box(x - 3, y + j, 38, 4, WOOD[6], INK); a.box(x - 2, y + j + 1, 36, 1, WOOD[8])
            for i in (3, 14, 25):
                if (i, j) == (14, 18):
                    continue
                a.box(x + i - 3, y + j - 7, 11, 7, LINEN[6], INK); a.oval(x + i + 2, y + j - 7, 5, 2, LINEN[8], INK); a.box(x + i - 2, y + j - 4, 9, 1, GOLD[7]); a.dot(x + i + 3, y + j - 2, LINEN[4])
        a.poly([(x - 9, y - 7), (x + 1, y - 21), (x + 31, y - 21), (x + 41, y - 7)], v.THATCH["turf"][4], INK)
        for _ in range(60):
            t = r.random()
            a.line(px := x + 16 + (r.random() - .5) * (32 + 16 * t), py := y - 20 + 12 * t, px, py - r.randrange(1, 4), c=v.THATCH["turf"][r.choice((3, 5, 6, 7))])
        a.line(x - 8, y - 7, x + 40, y - 7, c=v.THATCH["turf"][1], t=2)
    elif ch == "n":                             # a skep under a hat of bark
        ground(16, 27, 15, 5)
        a.box(x + 3, y + 20, 27, 8, STONE[4], INK); a.oval(x + 16, y + 20, 14, 4, STONE[6], INK)
        c = v.THATCH["fresh"]
        for k, w in enumerate((11, 12, 12, 12, 11, 10, 8)):
            a.oval(x + 16, y + 17 - k * 3, w, 3, c[5], c[1]); a.line(x + 16 - w + 3, y + 16 - k * 3, x + 15, y + 15 - k * 3, c=c[8]); a.line(x + 18, y + 17 - k * 3, x + 14 + w, y + 16 - k * 3, c=c[3])
        a.oval(x + 16, y + 17, 3, 2, INK)
        a.poly([(x + 1, y - 1), (x + 16, y - 15), (x + 31, y - 1), (x + 24, y + 3), (x + 8, y + 3)], WOOD[4], INK)
        for i in range(-10, 12, 4):
            a.line(x + 16, y - 13, x + 16 + i * 1.2, y + 1, c=WOOD[r.choice((3, 5, 6))])
        a.line(x + 14, y - 13, x + 5, y - 2, c=WOOD[7])
        for i, j in ((32, 6), (-2, 10), (29, -10), (20, 21), (7, 14), (37, 15)):
            a.dot(x + i, y + j, GOLD[7]); a.dot(x + i + 1, y + j, INK)
    elif ch == "o":                             # rows of simples
        a.box(x - 12, y + 6, 56, 24, EARTH[2], EARTH[0]); a.box(x - 11, y + 7, 54, 22, EARTH[3])
        for j in range(3):
            a.box(x - 11, y + 13 + j * 7, 54, 2, EARTH[2])
            for i in range(-9, 42, 5):
                h = r.randrange(5, 10)
                for d in (-2, 0, 2):
                    a.line(x + i, y + 12 + j * 7, x + i + d, y + 12 + j * 7 - h + abs(d), c=GREEN[r.choice((4, 5, 6, 7))])
                a.oval(x + i, y + 12 + j * 7 - h, 1, 1, ((RED[7], LINEN[8], "#8f79b8")[j]))
        for i in (-12, 43):
            a.box(x + i - 1, y + 1, 3, 9, WOOD[6], INK)
        a.line(x - 12, y + 3, x + 43, y + 4, c=LINEN[7])
    elif ch == "p":                             # peat, stacked to dry
        ground(16, 27, 22, 6)
        c = ramp("0c0808 180f0c 261812 36231a 483124 5c4130 72533e 8a694f a58466")
        for j in range(7):
            w = 5 - (j > 3) - (j > 5) * 2
            for i in range(w):
                px = x + 16 - w * 4.5 + i * 9 + (j % 2) * 3 - 1
                py = y + 21 - j * 6
                t = r.choice((3, 4, 4, 5)) + (j > 4)
                a.box(px, py, 8, 6, c[t], INK); a.box(px + 1, py + 1, 6, 1, c[t + 2]); a.dot(px + 3, py + 3, c[t - 1])
    elif ch == "q":                             # black oak out of the bog
        ground(16, 24, 31, 7)
        c = TAR
        for k in range(58):
            t = k / 57
            cx, cy = x - 13 + k, y + 19 - 5 * t + 2 * math.sin(k * .3)
            half = 7 - 3 * t + math.sin(k * .7)
            a.line(cx, cy - half - 1, cx, cy + half + 1, c=INK)
        for k in range(58):
            t = k / 57
            cx, cy = x - 13 + k, y + 19 - 5 * t + 2 * math.sin(k * .3)
            half = 7 - 3 * t + math.sin(k * .7)
            for j in range(int(-half), int(half) + 1):
                q = 5.6 - (j + half) / half * 1.7 + (1.3 if (j * 3 + k // 9) % 5 == 0 else 0) - (1.6 if (j * 5 + k // 7) % 7 == 0 else 0)
                a.dot(cx, cy + j, c[max(1, min(8, round(q)))])
        a.oval(x - 13, y + 19, 4, 7, c[6], INK); a.oval(x - 13, y + 19, 2, 4, None, c[4])
        for p, q, m, n in ((14, 12, 8, -6), (31, 9, 40, -9), (40, 12, 47, 4)):
            a.line(x + p, y + q, x + m, y + n, c=INK, t=5); a.line(x + p, y + q, x + m, y + n, c=c[5], t=3); a.line(x + p, y + q - 1, x + m, y + n, c=c[7])
    elif ch == "r":                             # a hut to sweat in, no higher than a man
        ground(16, 27, 29, 5)
        turf = v.THATCH["turf"]
        for j in range(4):
            a.box(x - 9, y + 4 + j * 6, 50, 6, WOOD[(4, 3, 4, 3)[j]], INK); a.box(x - 8, y + 5 + j * 6, 48, 1, WOOD[6]); a.box(x - 8, y + 9 + j * 6, 48, 1, WOOD[2])
            for i in (-10, 42):
                a.oval(x + i, y + 7 + j * 6, 3, 3, WOOD[7], INK); a.dot(x + i, y + 7 + j * 6, WOOD[4])
        # The roof goes up to a hole, and everything over the hole is black.
        a.poly([(x - 17, y + 6), (x - 3, y - 13), (x + 35, y - 13), (x + 49, y + 6)], turf[4], INK)
        for _ in range(150):
            t = r.random()
            px, py = x + 16 + (r.random() - .5) * (38 + 26 * t), y - 11 + 16 * t
            a.line(px, py, px + r.choice((-1, 0, 1)), py - r.randrange(2, 5), c=turf[r.choice((2, 3, 5, 6, 6, 7))])
        a.line(x - 16, y + 6, x + 48, y + 6, c=turf[1], t=2)
        a.box(x + 10, y - 15, 13, 5, TAR[3], INK); a.box(x + 12, y - 14, 9, 2, INK)
        # The door hangs a little open, and the stones glow behind it.
        a.box(x + 7, y + 9, 17, 19, INK); a.box(x + 9, y + 21, 13, 7, RED[3]); a.box(x + 11, y + 24, 9, 4, RED[6]); a.box(x + 13, y + 26, 5, 2, GOLD[7])
        a.poly([(x + 7, y + 8), (x - 1, y + 11), (x - 1, y + 31), (x + 7, y + 28)], WOOD[5], INK); a.line(x + 1, y + 13, x + 1, y + 29, c=WOOD[7]); a.line(x + 4, y + 12, x + 4, y + 28, c=WOOD[3])
        # A pail with a dipper, and twigs of birch on a nail.
        a.box(x + 28, y + 20, 11, 11, WOOD[6], INK); a.box(x + 28, y + 23, 11, 1, IRON[4]); a.box(x + 28, y + 28, 11, 1, IRON[4]); a.oval(x + 33, y + 20, 5, 2, BLUE[6], INK); a.line(x + 34, y + 20, x + 41, y + 11, c=WOOD[8], t=2)
        for i in range(-4, 5, 2):
            a.line(x + 31, y + 9, x + 31 + i, y + 17, c=GREEN[4 + abs(i) % 3])
        a.line(x + 31, y + 6, x + 31, y + 10, c=WOOD[8], t=2)
        for px, py, n in ((13, -20, 4), (18, -26, 5), (13, -33, 5)):
            a.oval(x + px, y + py, n, n - 1, (196, 194, 190, 120))
    return a


def goat(beat):
    """White, with an opinion: standing, a look back, chewing, and grazing."""
    import sculpt
    from sculpt import Fig
    f = Fig(401)
    down = beat == 3
    for x, d in ((23, -.6), (38, .6), (20.6, .4), (35.6, -.4)):
        far = x in (23, 38)
        f.limb("leg%d" % x, [(x, 46, 2.5), (x + d, 52, 1.5), (x + d * .6, 57.4, 1.2)], "bone", (), bias=-.2 if far else -.02)
        f.limb("hoof%d" % x, [(x + d * .6, 58.4, 1.3), (x + d * .6 + 1, 58.8, 1.2)], "black", (), bias=-.1 if far else .1)
    f.limb("tail", [(18.6, 39, 1.6), (16, 35 - (beat == 1), .9)], "bone", (), bias=.1)
    f.limb("body", [(22, 42, 5.8), (30, 43, 6), (38, 41.4, 5.6)], "bone", (), bias=.0, gain=.85)
    for k in range(7):                          # the long hair along the belly
        x = 20 + k * 3
        f.lock("shag", [(x, 45, 1.6), (x - .4, 49, 1.3), (x - 1, 52.4 - abs(k - 3) * .5, .4)], "bone", bias=-.06 + .03 * k)
    if down:
        f.limb("neck", [(39, 40, 4), (45, 45, 3), (48, 51, 2.6)], "bone", ("body",), bias=.04)
        hx, hy = 49, 53
    else:
        f.limb("neck", [(39, 39, 4.2), (43, 33, 3.2)], "bone", ("body",), bias=.06)
        hx, hy = 44.6, 29.6
    f.lump("head", hx, hy, 3.8, 3.4, "bone", .1, bias=.08)
    f.limb("muzzle", [(hx + 1.6, hy + 1, 2.7), (hx + 6.2, hy + 2.8 + (.7 if beat == 2 else 0), 1.8)], "bone", ("head",), bias=.12)
    f.limb("ear", [(hx - 2.4, hy - .6, 1.4), (hx - 6, hy + 1.6 - 2 * (beat == 1), .9)], "leather", (), bias=.04)
    f.limb("horn", [(hx - .4, hy - 3, 1.3), (hx - 3, hy - 8, 1.1), (hx - 7.4, hy - 10, .5)], "stone", (), bias=.1)
    f.lock("beard", [(hx + 4.6, hy + 4, 1.3), (hx + 4, hy + 8, 1), (hx + 2.8, hy + 10.4, .3)], "bone", bias=.06)
    f.dot(hx + 1.6, hy - .6, "d8a030"); f.dot(hx + 2.4, hy - .6, "1a0c10")
    f.dot(hx + 7.4, hy + 2.2, "6a4038")
    return f.done()


# ---- on the map -----------------------------------------------------------------

def mark(face):
    """The house as the map shows it, drawn small, with its smoke."""
    a = Image.new("RGBA", (96, 90))
    box = face.image.getbbox()
    small = face.image.crop(box)
    k = 50 / small.width
    small = small.resize((50, round(small.height * k)), Image.LANCZOS)
    p = np.array(small); p[..., 3] = np.where(p[..., 3] > 110, 255, 0)
    small = Image.fromarray(p)
    x, y = 23, 62 - small.height
    shadow = Image.new("RGBA", a.size); ImageDraw.Draw(shadow).ellipse((18, 54, 78, 67), (18, 16, 14, 90))
    a.alpha_composite(shadow)
    edge = Image.new("RGBA", small.size, (20, 14, 16, 255)); edge.putalpha(small.getchannel("A"))
    for d in ((-1, 0), (1, 0), (0, -1), (0, 1)):
        a.alpha_composite(edge, (x + d[0], y + d[1]))
    a.alpha_composite(small, (x, y))
    d = ImageDraw.Draw(a)
    for n in range(5):
        r = 1.6 + n * .9
        cx, cy = 60 + n * 3.4 + math.sin(n * 1.4) * 2, y - 2 - n * 5
        puff = Image.new("RGBA", a.size); ImageDraw.Draw(puff).ellipse((cx - r, cy - r, cx + r, cy + r), (222, 220, 214, 200 - n * 32))
        a.alpha_composite(puff)
    return a


HOUSES = (farm, trapper, fisher, shieling, bees, peat)
THINGS = "abcdefghijklmnopqr"


def main():
    days = [h(False) for h in HOUSES]
    sheet = Image.new("RGBA", (FW * len(HOUSES), FH * 2))
    for n, h in enumerate(HOUSES):
        sheet.paste(days[n].image, (n * FW, 0)); sheet.paste(h(True).image, (n * FW, FH))
    sheet.save(OUT / "surface/homes.png")
    strip([thing(ch, n + 1) for n, ch in enumerate(THINGS)]).save(OUT / "surface/home_things.png")
    strip([goat(n) for n in range(4)]).save(OUT / "surface/goat.png")
    strip([mark(d) for d in days]).save(OUT / "country/homes.png")


if __name__ == "__main__":
    main()
