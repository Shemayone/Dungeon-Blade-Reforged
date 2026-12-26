"""What goes on in the looters' camp: the carts that come in, what is
carried off them, the ring where fighters practise and the boards that
tell one trade from the next.

    python3 tools/art/camp_life.py

Everything is two pixels to one of a tile, as the figures are. `cart.png`
has frames of 192 by 96: a cart full, half full and empty and a covered
wagon, each with four turns of the wheel, headed right with the shafts out
in front. `life.png` has frames of 64: see `LIFE`. `tables.png` has
the tables before the alehouse, three tiles by one. `signs.png` has frames
of 64 by 96, one to a trade in the order of `SIGNS`. `ring.png` has the
rope by which of its neighbours it joins, then four pieces of sand.
The horse and the mule between the shafts come from `horses.py`.
"""
import math

import numpy as np
from PIL import Image, ImageDraw

from village_art import (BLUE, EARTH, GOLD, GREEN, INK, IRON, LINEN, RED, ROOT, STONE, THATCH, WOOD, Art, ink, smooth, strip)

OUT = ROOT / "godot/art/camp"
CART = (192, 96)
GROUND = 90
LIFE = ("sack", "crate", "cask", "dummy", "dummy_struck", "butt", "rack", "hay", "trough", "washing", "pot")
SIGNS = ("mug", "anvil", "cross", "pack", "coins", "moon", "sword", "eye", "figure", "ring", "cart", "shield")


def shadow(a, x, y, p, q, dark=110):
    a.pen.ellipse((x - p, y - q, x + p, y + q), (14, 10, 18, dark))


def wheel(a, x, y, r, turn):
    a.oval(x, y, r, r, None, INK)
    a.oval(x, y, r - 1, r - 1, None, IRON[5])
    a.oval(x, y, r - 2, r - 2, None, WOOD[7])
    a.oval(x, y, r - 3, r - 3, None, WOOD[5])
    a.oval(x, y, r - 4, r - 4, None, WOOD[4])
    a.oval(x, y, r - 5, r - 5, None, INK)
    for k in range(8):
        t = k * math.pi / 4 + turn
        i, j = x + (r - 5) * math.cos(t), y + (r - 5) * math.sin(t)
        a.line(x, y, i, j, c=INK, t=4)
        a.line(x, y, i, j, c=WOOD[6], t=2)
    a.oval(x, y, 4, 4, WOOD[5], INK)
    a.oval(x, y, 2, 2, IRON[6])


def sack(a, x, y, w=20, h=17, c=LINEN):
    a.poly([(x + 2, y + h), (x, y + h * .55), (x + 4, y + 4), (x + w * .4, y + 2), (x + w * .36, y - 3), (x + w * .64, y - 3), (x + w * .6, y + 2),
            (x + w - 4, y + 4), (x + w, y + h * .55), (x + w - 2, y + h)], c[4], INK)
    a.line(x + 4, y + 7, x + 3, y + h - 3, c=c[3], t=2)
    a.line(x + w * .5, y + 5, x + w - 5, y + 6, x + w - 3, y + 10, c=c[6], t=2)
    a.line(x + w * .55, y + 8, x + w * .6, y + h - 3, c=c[3])
    a.line(x + w * .36, y + 1, x + w * .64, y + 1, c=RED[4], t=2)


def crate(a, x, y, w=22, h=18):
    a.box(x, y, w, h, WOOD[4], INK)
    for j in range(1, h - 2, 5):
        a.box(x + 1, y + j, w - 2, 4, WOOD[5]); a.box(x + 1, y + j, w - 2, 1, WOOD[7])
    for i in (1, w - 5):
        a.box(x + i, y + 1, 4, h - 2, WOOD[6]); a.box(x + i, y + 1, 1, h - 2, WOOD[8]); a.dot(x + i + 2, y + 3, IRON[7]); a.dot(x + i + 2, y + h - 4, IRON[7])


def cask(a, x, y, w=20, h=22):
    a.poly([(x + 3, y), (x + w - 3, y), (x + w, y + h * .5), (x + w - 3, y + h), (x + 3, y + h), (x, y + h * .5)], WOOD[5], INK)
    for i, t in ((4, 7), (8, 7), (12, 6), (16, 4)):
        a.line(x + i, y + 2, x + i, y + h - 2, c=WOOD[t], t=2)
    for j in (4, h - 6):
        a.box(x + 1, y + j, w - 1, 3, IRON[4]); a.box(x + 5, y + j, 7, 1, IRON[7])
    a.line(x + 3, y, x + w - 3, y, c=WOOD[8])


def cart(load, turn):
    """`load` is 0 full, 1 half, 2 empty, 3 the covered wagon."""
    a = Art(*CART, 7)
    shadow(a, 62, GROUND + 1, 58, 5)
    x0, x1, bed = 14, 108, 62
    turn = turn * math.pi / 16
    far = Art(*CART)
    for x in ((40, 88) if load == 3 else (64,)):
        wheel(far, x + 5, GROUND - 19, 16, turn + .2)
    dark = np.array(far.image); dark[..., :3] = dark[..., :3] * .45
    a.paste(Image.fromarray(dark), 0, 0)
    # The far shaft, the axle and the bed.
    a.line(x1 - 6, bed + 1, 176, bed - 3, c=INK, t=4); a.line(x1 - 6, bed + 1, 175, bed - 3, c=WOOD[3], t=2)
    if load == 3:
        hoop = [(x0 + 1, bed - 12), (x0 - 1, bed - 34), (x0 + 6, bed - 48), (x0 + 24, bed - 54), (x1 - 24, bed - 54), (x1 - 5, bed - 49), (x1 + 3, bed - 34), (x1 - 1, bed - 12)]
        m = Image.new("L", CART); ImageDraw.Draw(m).polygon(hoop, 255)
        rng = np.random.default_rng(5)
        y, x = np.mgrid[0:CART[1], 0:CART[0]].astype(float)
        fold = np.abs(((x - x0) % 19) / 19 - .5) * 2
        tone = 6.6 - (y - bed + 54) / 42 * 3.2 - (1 - fold) ** 3 * 2.2 + fold * .5 + smooth(rng, CART[0], CART[1], 7, 9) * .7
        a.image.paste(Image.fromarray(ink(tone, LINEN), "RGBA"), (0, 0), m)
        a.pen = ImageDraw.Draw(a.image)
        a.pen.polygon(hoop, None, INK)
        a.poly([(x1 - 9, bed - 14), (x1 - 8, bed - 40), (x1 - 2, bed - 44), (x1 + 2, bed - 33), (x1 - 2, bed - 14)], "#1b1016", INK)
        a.line(x0 + 2, bed - 30, x1 - 10, bed - 31, c=LINEN[3]); a.box(x0 + 30, bed - 36, 12, 11, RED[4], RED[2]); a.line(x0 + 32, bed - 31, x0 + 39, bed - 31, c=RED[6])
    elif load < 2:
        if load == 0:
            cask(a, x0 + 7, bed - 30); crate(a, x0 + 28, bed - 34, 25, 22); crate(a, x0 + 33, bed - 48, 20, 15)
            sack(a, x0 + 55, bed - 36); sack(a, x0 + 64, bed - 27, c=EARTH); sack(a, x0 + 47, bed - 25)
        else:
            cask(a, x0 + 7, bed - 30); crate(a, x0 + 29, bed - 27, 23, 16)
    else:
        a.box(x0 + 3, bed - 14, x1 - x0 - 6, 5, WOOD[2])
    top = bed - 13
    a.box(x0, top, x1 - x0, 24, WOOD[2], INK)
    for k in range(3):
        a.plank(x0 + 1, top + 1 + k * 7, x1 - x0 - 2, 7, 5 if k == 0 else 4)
    for i in (0, 29, 60, x1 - x0 - 5):
        a.box(x0 + i, top - 5, 5, 31, WOOD[5], INK); a.box(x0 + i + 1, top - 4, 1, 29, WOOD[8]); a.dot(x0 + i + 2, top + 4, IRON[7]); a.dot(x0 + i + 2, top + 18, IRON[7])
    a.box(x0 - 2, top - 7, x1 - x0 + 4, 4, WOOD[6], INK); a.box(x0 - 1, top - 6, x1 - x0 + 2, 1, WOOD[8])
    a.box(x0 + 6, bed + 11, x1 - x0 - 12, 4, WOOD[3], INK)
    for x in ((34, 88) if load == 3 else (60,)):
        wheel(a, x, GROUND - 19, 19 if load != 3 else 17, turn)
    return a


def shaft():
    """The near shaft, which goes over the flank of whatever pulls."""
    a = Art(*CART)
    a.line(100, 66, 134, 62, 178, 60, c=INK, t=5); a.line(101, 66, 134, 62, 177, 60, c=WOOD[6], t=3); a.line(101, 65, 134, 61, 176, 59, c=WOOD[8])
    a.box(174, 57, 5, 6, IRON[5], INK)
    return a


def life(what):
    a = Art(64, 64, 3)
    if what == "sack":                        # over the shoulder of whoever has it
        sack(a, 9, 7, 27, 17); a.line(33, 21, 41, 27, c=INK, t=3); a.line(33, 21, 41, 27, c=LINEN[5])
    elif what == "crate":                     # before the chest
        crate(a, 33, 22, 24, 19)
    elif what == "cask":
        cask(a, 13, 6, 22, 21)
    elif what in ("dummy", "dummy_struck"):
        shadow(a, 32, 59, 16, 4)
        lean = 5 if what == "dummy_struck" else 0
        a.box(29, 30, 6, 30, WOOD[4], INK); a.box(30, 31, 1, 28, WOOD[7])
        a.line(20, 60, 32, 52, 44, 60, c=INK, t=5); a.line(20, 60, 32, 52, 44, 60, c=WOOD[5], t=3)
        a.line(11 + lean, 23 - lean, 53 + lean, 23 + lean, c=INK, t=7); a.line(12 + lean, 23 - lean, 52 + lean, 23 + lean, c=WOOD[5], t=4)
        c = THATCH["fresh"]
        a.poly([(21 + lean, 17), (43 + lean, 17), (45 + lean // 2, 33), (41, 46), (23, 46), (20 + lean // 2, 33)], c[4], INK)
        for i in range(24, 42, 3):
            a.line(i + lean, 19, i + lean // 2, 34, i, 45, c=c[3 + (i % 5)])
        a.line(21 + lean, 24, 43 + lean, 24, c=WOOD[2], t=2); a.line(22, 39, 42, 39, c=WOOD[2], t=2)
        a.poly([(26 + lean, 27), (37 + lean, 27), (32 + lean, 36)], RED[4], INK)
        a.oval(32 + lean * 1.5, 10, 8, 8, LINEN[4], INK); a.oval(34 + lean * 1.5, 8, 5, 5, LINEN[6]); a.line(28 + lean * 1.5, 10, 36 + lean * 1.5, 10, c=INK)
        a.box(23 + lean * 1.5, 2, 18, 5, IRON[4], INK); a.box(25 + lean * 1.5, 3, 8, 1, IRON[7])
        for i in (10, 53):
            for d in (-3, 0, 3):
                a.line(i + lean, 23 + (lean if i > 32 else -lean), i + lean + (-5 if i < 32 else 5), 23 + d + (lean if i > 32 else -lean), c=c[7])
    elif what == "butt":
        shadow(a, 32, 59, 20, 4)
        a.line(14, 60, 26, 14, c=INK, t=5); a.line(14, 60, 26, 14, c=WOOD[5], t=3); a.line(50, 60, 38, 14, c=INK, t=5); a.line(50, 60, 38, 14, c=WOOD[5], t=3)
        for r, c in ((20, THATCH["fresh"][5]), (15, LINEN[7]), (11, RED[4]), (7, LINEN[7]), (3, RED[5])):
            a.oval(32, 32, r, r, c, INK if r in (20,) else None)
        for i, j in ((29, 27), (37, 35), (31, 38)):
            a.line(i, j, i - 11, j - 5, c=INK, t=3); a.line(i, j, i - 11, j - 5, c=WOOD[7]); a.line(i - 9, j - 7, i - 13, j - 6, i - 11, j - 2, c=LINEN[8])
    elif what == "rack":
        shadow(a, 32, 59, 24, 4)
        for i, tip in ((14, 0), (23, 1), (32, 2), (41, 1), (50, 3)):
            a.line(i, 57, i, 14, c=INK, t=4); a.line(i, 57, i, 14, c=WOOD[6], t=2)
            if tip == 0:
                a.poly([(i - 3, 14), (i, 3), (i + 3, 14)], IRON[7], INK)
            elif tip == 1:
                a.line(i, 40, i, 8, c=INK, t=5); a.line(i, 40, i, 8, c=IRON[7], t=3); a.line(i - 5, 40, i + 5, 40, c=GOLD[4], t=3)
            elif tip == 2:
                a.poly([(i, 8), (i + 9, 5), (i + 10, 18), (i, 16)], IRON[6], INK)
            else:
                a.oval(i, 12, 5, 5, IRON[5], INK); a.dot(i + 1, 10, IRON[8])
        for j in (26, 47):
            a.box(6, j, 52, 5, WOOD[5], INK); a.box(7, j + 1, 50, 1, WOOD[8])
        for i in (6, 53):
            a.box(i, 20, 5, 40, WOOD[4], INK); a.box(i + 1, 21, 1, 38, WOOD[7])
    elif what == "hay":
        shadow(a, 32, 58, 26, 5)
        rng = np.random.default_rng(9)
        t = 5 + smooth(rng, 56, 36, 3, 4) * 1.4 + smooth(rng, 56, 36, 1, 2) * .8 + np.linspace(1.6, -2.2, 36)[:, None]
        m = Image.new("L", (56, 36)); d = ImageDraw.Draw(m); d.polygon([(0, 33), (6, 18), (18, 7), (30, 2), (42, 9), (51, 20), (55, 33), (44, 35), (10, 35)], 255)
        a.image.paste(Image.fromarray(ink(t, THATCH["fresh"]), "RGBA"), (4, 25), m); a.pen = ImageDraw.Draw(a.image)
        a.line(44, 40, 54, 12, c=INK, t=4); a.line(44, 40, 54, 12, c=WOOD[7], t=2)
    elif what == "trough":
        shadow(a, 32, 58, 28, 5)
        for i in (8, 48):
            a.box(i, 50, 7, 10, WOOD[3], INK)
        a.box(3, 36, 58, 17, WOOD[4], INK); a.box(4, 41, 56, 1, WOOD[7]); a.box(4, 47, 56, 1, WOOD[2])
        a.box(5, 35, 54, 5, BLUE[3], INK); a.box(10, 36, 15, 1, BLUE[7]); a.box(36, 38, 12, 1, BLUE[6])
    elif what == "washing":
        for i in (3, 57):
            a.box(i, 14, 4, 46, WOOD[4], INK); a.box(i + 1, 15, 1, 44, WOOD[7])
        a.line(5, 18, 32, 22, 59, 18, c=LINEN[6])
        for i, w, h, c in ((10, 13, 22, LINEN), (26, 10, 16, RED), (39, 14, 24, BLUE)):
            a.poly([(i, 20), (i + w, 20), (i + w - 1, 20 + h), (i + w * .5, 18 + h), (i + 1, 21 + h)], c[5], INK); a.line(i + 3, 23, i + 3, 17 + h, c=c[7]); a.line(i + w - 4, 23, i + w - 4, 17 + h, c=c[3])
    elif what == "pot":                       # goes over a fire
        for i in (12, 52):
            a.line(i, 56, 32, 10, c=INK, t=4); a.line(i, 56, 32, 10, c=WOOD[5], t=2)
        a.line(32, 10, 32, 27, c=IRON[6])
        a.oval(32, 35, 12, 9, IRON[3], INK); a.oval(32, 29, 11, 4, "#7a4a22", INK); a.line(23, 35, 26, 40, c=IRON[6], t=2); a.oval(29, 29, 2, 1, GOLD[5])
    return a


def table(n):
    """A trestle table out of doors, a tile and a half long, between two
    tiles for those who sit at it. What is on it differs."""
    a = Art(192, 64, 9)
    shadow(a, 96, 58, 48, 5)
    for i in (60, 132):
        a.line(i - 8, 60, i + 6, 34, c=INK, t=6); a.line(i - 8, 60, i + 6, 34, c=WOOD[4], t=4); a.line(i + 8, 60, i - 6, 34, c=INK, t=6); a.line(i + 8, 60, i - 6, 34, c=WOOD[5], t=4)
    a.box(46, 22, 100, 24, WOOD[5], INK)
    for k in range(3):
        a.plank(47, 23 + k * 6, 98, 6, 5 + (k == 0))
    a.box(46, 41, 100, 6, WOOD[3], INK); a.box(47, 42, 98, 1, WOOD[6])
    def mug(x, y):
        a.box(x, y, 9, 11, WOOD[6], INK); a.box(x + 2, y + 2, 2, 7, WOOD[8]); a.box(x - 1, y - 3, 11, 5, LINEN[8], INK); a.oval(x + 11, y + 5, 3, 3, None, INK)
    if n == 0:
        mug(56, 20); mug(120, 24); a.poly([(88, 34), (86, 20), (90, 12), (98, 12), (102, 20), (100, 34)], EARTH[6], INK); a.line(90, 21, 90, 31, c=EARTH[8], t=2)
    elif n == 1:
        mug(60, 24); mug(124, 18); a.oval(92, 32, 17, 7, WOOD[2], INK); a.oval(92, 31, 14, 5, WOOD[4])
        for i, j in ((84, 27), (94, 30), (100, 25)):
            a.box(i, j, 7, 7, LINEN[8], INK); a.dot(i + 3, j + 3, INK)
    elif n == 2:
        a.oval(84, 30, 16, 7, WOOD[7], INK); a.poly([(72, 29), (76, 20), (88, 18), (97, 23), (97, 30)], THATCH["fresh"][5], INK); a.line(80, 21, 84, 27, c=THATCH["fresh"][8], t=2); a.line(87, 20, 91, 26, c=THATCH["fresh"][8], t=2)
        mug(118, 20); a.line(104, 36, 114, 32, c=IRON[8], t=2)
    else:                                     # and one with a lantern
        mug(58, 22); a.box(91, 8, 12, 20, IRON[4], INK); a.box(94, 12, 6, 12, GOLD[6]); a.box(96, 14, 2, 8, GOLD[8]); a.box(93, 4, 8, 5, IRON[5], INK); mug(124, 24)
    return a


def sign(what):
    a = Art(64, 96, 4)
    shadow(a, 12, 91, 8, 3)
    a.box(9, 14, 6, 78, WOOD[4], INK); a.box(10, 15, 2, 76, WOOD[7]); a.oval(12, 13, 5, 3, WOOD[8], INK)
    a.box(9, 20, 48, 5, WOOD[5], INK); a.box(10, 21, 46, 1, WOOD[8]); a.line(14, 36, 24, 25, c=INK, t=4); a.line(14, 36, 24, 25, c=WOOD[5], t=2)
    for i in (26, 50):
        a.line(i, 25, i, 30, c=IRON[7], t=2)
    face = {"mug": RED, "anvil": IRON, "cross": LINEN, "pack": GREEN, "coins": WOOD, "moon": BLUE, "sword": RED, "eye": RED, "figure": EARTH, "ring": BLUE, "cart": WOOD, "shield": STONE}[what]
    a.box(18, 30, 40, 36, WOOD[6], INK); a.box(20, 32, 36, 32, face[3], INK); a.box(21, 33, 34, 1, face[5])
    x, y, g = 38, 48, GOLD
    if what == "mug":
        a.box(x - 9, y - 7, 15, 18, g[4], INK); a.box(x - 7, y - 4, 3, 12, g[6]); a.oval(x + 9, y + 2, 5, 5, None, INK); a.oval(x + 9, y + 2, 4, 4, None, g[5]); a.box(x - 10, y - 11, 17, 6, LINEN[8], INK)
    elif what == "anvil":
        a.poly([(x - 14, y - 8), (x + 12, y - 8), (x + 12, y - 2), (x + 5, y + 1), (x + 5, y + 6), (x + 10, y + 11), (x - 8, y + 11), (x - 3, y + 6), (x - 3, y), (x - 9, y - 2)], IRON[7], INK); a.line(x - 11, y - 7, x + 10, y - 7, c=IRON[8])
    elif what == "cross":
        a.box(x - 4, y - 12, 9, 25, RED[4], INK); a.box(x - 12, y - 4, 25, 9, RED[4], INK); a.box(x - 3, y - 11, 7, 23, RED[4]); a.box(x - 2, y - 10, 2, 20, RED[6])
    elif what == "pack":
        a.box(x - 10, y - 7, 21, 19, WOOD[6], INK); a.box(x - 10, y - 11, 21, 10, WOOD[7], INK); a.box(x - 6, y - 5, 3, 9, g[5], INK); a.box(x + 4, y - 5, 3, 9, g[5], INK); a.oval(x, y - 12, 9, 3, RED[4], INK)
    elif what == "coins":
        for i, j in ((-7, 6), (6, 7), (0, -4)):
            a.oval(x + i, y + j, 7, 6, LINEN[6], INK); a.oval(x + i, y + j, 4, 3, None, LINEN[3]); a.dot(x + i - 3, y + j - 3, LINEN[8])
    elif what == "moon":
        a.oval(x, y, 12, 12, g[6], INK); a.oval(x + 6, y - 2, 10, 10, face[3]); a.dot(x + 6, y - 3, g[8]); a.dot(x + 9, y + 4, g[8]); a.box(x + 5, y - 4, 3, 3, g[7])
    elif what in ("sword", "shield"):
        if what == "shield":
            a.poly([(x - 11, y - 11), (x + 11, y - 11), (x + 10, y + 2), (x, y + 13), (x - 10, y + 2)], LINEN[6], INK); a.box(x - 2, y - 10, 5, 21, "#3a3d4c")
        else:
            for s in (-1, 1):
                a.line(x - 11 * s, y + 11, x + 10 * s, y - 11, c=INK, t=5); a.line(x - 11 * s, y + 11, x + 10 * s, y - 11, c=IRON[8], t=2); a.line(x - 11 * s, y + 4, x - 4 * s, y + 11, c=g[5], t=3)
    elif what == "eye":
        a.poly([(x - 14, y), (x, y - 9), (x + 14, y), (x, y + 9)], LINEN[7], INK); a.oval(x, y, 6, 6, RED[4], INK); a.oval(x, y, 2, 3, INK); a.dot(x - 2, y - 3, LINEN[8])
    elif what == "figure":
        a.oval(x, y - 7, 5, 5, LINEN[6], INK); a.poly([(x - 7, y), (x + 7, y), (x + 5, y + 12), (x - 5, y + 12)], LINEN[6], INK); a.dot(x - 2, y - 8, INK); a.dot(x + 2, y - 8, INK); a.line(x - 4, y + 5, x + 4, y + 5, c=RED[4], t=2)
    elif what == "ring":
        a.oval(x, y + 3, 9, 9, None, INK); a.oval(x, y + 3, 8, 8, None, g[6]); a.oval(x, y + 3, 7, 7, None, g[5]); a.oval(x, y + 3, 6, 6, None, INK); a.poly([(x - 5, y - 8), (x, y - 12), (x + 5, y - 8), (x, y - 3)], RED[5], INK); a.dot(x - 1, y - 9, RED[8])
    elif what == "cart":
        wheel(a, x, y, 13, .2)
    return a


def rope(mask):
    """A post of the ring and the rope to its neighbours: up, right, down,
    left."""
    a = Art(64, 64, mask + 1)
    shadow(a, 32, 56, 8, 3)
    def slung(x0, y0, x1, y1, j):
        mid = ((x0 + x1) / 2, (y0 + y1) / 2 + j + 2)
        a.line(x0, y0 + j, *mid, x1, y1 + j, c=INK, t=4); a.line(x0, y0 + j, *mid, x1, y1 + j, c=LINEN[5], t=2)
    if mask & 1:
        for j in (0, 11):
            a.line(32, 0 + j - 0, 32, 26 + j, c=INK, t=4); a.line(32, j, 32, 26 + j, c=LINEN[4], t=2)
    for j in (26, 38):
        if mask & 8:
            a.line(0, j + 2, 32, j, c=INK, t=4); a.line(0, j + 2, 32, j, c=LINEN[5], t=2)
        if mask & 2:
            a.line(32, j, 63, j + 2, c=INK, t=4); a.line(32, j, 63, j + 2, c=LINEN[5], t=2)
    a.box(28, 18, 8, 40, WOOD[4], INK); a.box(29, 19, 2, 38, WOOD[7])
    if mask & 4:
        for j in (26, 38):
            a.line(32, j, 32, 63, c=INK, t=4); a.line(32, j, 32, 63, c=LINEN[4], t=2)
    a.box(27, 16, 10, 6, RED[4], INK); a.box(28, 17, 8, 1, RED[6])
    return a


def sand(n):
    rng = np.random.default_rng(40 + n)
    t = 5.2 + smooth(rng, 64, 64, 9, 7) * .5 + (rng.random((64, 64)) < .05) * -1.4 + (rng.random((64, 64)) < .04) * 1.2
    a = Art(64, 64, n)
    a.image = Image.fromarray(ink(t, EARTH), "RGBA"); a.pen = ImageDraw.Draw(a.image)
    for _ in range(3):
        i, j = a.r.randrange(6, 54), a.r.randrange(6, 58)
        a.line(i, j, i + 5, j + a.r.randrange(-2, 3), c=EARTH[4], t=2)
    return a


def main():
    strip([cart(k, n).image for k in range(4) for n in range(4)] + [shaft().image]).save(OUT / "cart.png")
    strip([life(w).image for w in LIFE]).save(OUT / "life.png")
    strip([table(n).image for n in range(4)]).save(OUT / "tables.png")
    strip([sign(w).image for w in SIGNS]).save(OUT / "signs.png")
    strip([rope(m).image for m in range(16)] + [sand(n).image for n in range(4)]).save(OUT / "ring.png")


if __name__ == "__main__":
    main()
