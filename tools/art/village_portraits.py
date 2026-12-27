"""The faces of the village, modelled as `villagers.py` models the rest of
them and shown at 96 pixels to a side, into godot/art/portraits.

    python3 tools/art/village_portraits.py [name...]
"""
import math
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

import sculpt

# The modeller's canvas is made for figures: a face wants half as much again.
sculpt.N = 96
sculpt.M = sculpt.N * sculpt.K
sculpt.Y, sculpt.X = np.mgrid[0:sculpt.M, 0:sculpt.M].astype(float)
sculpt.X = (sculpt.X + .5) / sculpt.K - .5
sculpt.Y = (sculpt.Y + .5) / sculpt.K - .5

from sculpt import Fig, RAMPS  # noqa: E402

OUT = Path(__file__).resolve().parents[2] / "godot/art/portraits"
HEX = {k: ["%02x%02x%02x" % tuple(int(v) for v in c) for c in r] for k, r in RAMPS.items()}


def bust(f, cloth, wide=1., y=78, bias=0., neck="skin", thick=1.):
    f.limb("neck", [(48, 58, 9.4 * thick), (48, 76, 10.6 * thick)], neck, (), bias=-.10)
    f.shade(48, 66, 12, 7, -.34, 0, "neck")
    f.limb("body", [(48 - 34 * wide, y + 17, 12), (48 - 22 * wide, y + 6, 11), (48, y + 7, 12), (48 + 22 * wide, y + 6, 11), (48 + 34 * wide, y + 17, 12)], cloth, ("neck",), bias=bias, gain=.85)


def collar(f, ramp, deep=10, bias=.04, open_=6):
    for s, b in ((-1, -.06), (1, .10)):
        f.limb("collar%d" % s, [(48 + s * 14, 71, 4.4), (48 + s * open_, 80, 4), (48 + s * 1.5, 80 + deep, 2.6)], ramp, (), bias=bias + b)


def skull(f, skin, wide=1., long=1., jaw=1., x=48, y=42):
    """The head: brow, cheeks and chin melted into one another."""
    f.lump("ear", x - 20.6 * wide, y + 4, 3.4, 6, skin, .1, bias=-.10)
    f.lump("ear2", x + 20.6 * wide, y + 4, 3.2, 6, skin, -.1, bias=.02)
    f.shade(x - 20.4 * wide, y + 4.4, 1.7, 3.4, -.3, 0, "ear"); f.shade(x + 20.4 * wide, y + 4.4, 1.5, 3.4, -.3, 0, "ear2")
    f.lump("head", x, y - 3, 20 * wide, 20 * long, skin, bias=.0, gain=.92)
    f.lump("head", x, y + 9 * long, 16.6 * jaw * wide, 17 * long, skin, joins=("head", "ear", "ear2"), bias=.0, gain=.92)
    f.swell("head", x, y - 9, 19 * wide, 12, 0, .05, .8)
    f.swell("head", x - 10 * wide, y + 9, 7.5, 6.5, .2, -.02, .8)      # cheeks
    f.swell("head", x + 10.4 * wide, y + 9, 7.5, 6.5, -.2, .10, .8)
    f.swell("head", x + .6, y + 23 * long, 7.5 * jaw, 4.6, 0, .06, .8)   # chin
    f.shade(x - 17 * wide, y + 16, 7, 12, -.20, .3, "head")


def eyes(f, y=42, x=48, iris="iris", apart=8.4, lid="skin", brow="hair", old=False, narrow=False, tilt=0., heavy=1., look=0, wide=7):
    """Each in its hollow, under its own brow."""
    c = {"iris": "4b6a7a", "brown": "5b3720", "green": "5a7040", "grey": "7d868c", "dark": "2f2622"}[iris]
    for s in (-1, 1):
        ex = x + s * apart
        f.shade(ex, y - .5, 6.4, 4.6, -.30, -.1 * s, "head")
        f.shade(ex - s * 3.6, y + 1, 2.4, 3, -.14, 0, "head")
        if old:
            f.stroke([(ex - 4, y + 4.4), (ex, y + 5.8), (ex + 4, y + 4.2)], -.24, .5, "head")
            for k in (0, 2, 4):
                f.stroke([(ex + s * 5.6, y + .4 + k * .5), (ex + s * 9.6, y - 1.6 + k * 1.6)], -.20, .4, "head")
        x0, n = round(ex - wide / 2), wide
        h = 2 if narrow else 3
        for i in range(n):
            for j in range(h):
                if j != 1 and i in (0, n - 1) or (h == 2 and i in (0, n - 1) and j == 1):
                    continue
                f.dot(x0 + i, y - 1 + j, "cdbca8" if i in (0, n - 1) else ("e8dcc6" if s > 0 else "d2c2ac"), "eye")
        p = x0 + n // 2 - 1 + look
        for i in range(3):
            for j in range(h):
                f.dot(p + i, y - 1 + j, c, "eye")
        f.dot(p + 1, y - 1 + (h > 2), "0c080c", "eye"); f.dot(p + 1, y, "0c080c", "eye"); f.dot(p + 2, y - 1, "fff8ec", "eye")
        for i in range(-1, n + 1):             # the upper lid
            f.dot(x0 + i, y - 2 + (1 if i in (-1, n) else 0), "1a0c10", "eye")
        for i in range(1, n - 1):
            f.dot(x0 + i, y + h - 1, HEX[lid][3], "eye")
        f.stroke([(ex - 4.4, y - 4), (ex, y - 5), (ex + 4.4, y - 4)], -.22, .45, "head")
        if heavy:
            f.limb("brow%d" % s, [(ex - s * 5, y - 6.4 - tilt * 2, 1.2 * heavy), (ex, y - 8, 1.4 * heavy), (ex + s * 6.4, y - 6.2 + tilt, .7 * heavy)], brow, (), bias=.06, line=1)


def nose(f, y=52, x=48, long=11, wide=1., crook=0., red=0.):
    f.stroke([(x - 2.2, y - long), (x - 2.6 + crook, y - long / 2), (x - 3 * wide, y - 1.4)], -.24, .9, "head")
    f.swell("head", x + 1.4 + crook, y - long * .55, 2.4 * wide, long * .62, 0, .16, .9)
    f.swell("head", x + .6, y - .6, 4.2 * wide, 3.4, 0, .16)
    f.swell("head", x - 4 * wide, y + .2, 2, 1.9, 0, -.04); f.swell("head", x + 4.4 * wide, y + .2, 2, 1.9, 0, .10)
    f.stroke([(x - 3.6 * wide, y + 2), (x - 1.6, y + 2.6)], -.55, .6, "head"); f.stroke([(x + 1.8, y + 2.6), (x + 3.8 * wide, y + 2)], -.5, .6, "head")
    f.stroke([(x - 5.4 * wide, y - 1), (x - 5.8 * wide, y + 1.6)], -.2, .45, "head")
    if red:
        tint(f, x + .6, y - .6, 4.6 * wide, 3.6, "red", red)


def tint(f, x, y, rx, ry, ramp, bias=.16):
    """Another blood under the same skin, in the light it already has."""
    d, *_ = f.egg(x, y, rx, ry, 0)
    m = (d <= 1) & (f.part == f.pid("head")) & (f.mat != sculpt.RAW)
    f.mat[m] = sculpt.MATS.index(ramp)
    f.tone[m] += bias


def mouth(f, y=60, x=48, wide=7, lips=None, smile=0., open_=False, thin=False):
    f.stroke([(x - wide, y - smile), (x - wide * .4, y + .3), (x, y + .5), (x + wide * .4, y + .3), (x + wide, y - smile)], -.62, .6, "head")
    if lips:
        for i in range(-wide + 2, wide - 1):
            t = 1 - abs(i) / wide
            c = HEX[lips]
            f.dot(x + i, y - 1, c[3] if i < 0 else c[4], "lip"); f.dot(x + i, y, "2a0c12", "lip"); f.dot(x + i, y + 1, c[5 if i > 0 else 4], "lip")
            if t > .4:
                f.dot(x + i, y + 2, c[4 if i < 0 else 5], "lip")
    elif not thin:
        f.swell("head", x, y + 2.8, wide * .75, 1.9, 0, .14)
    f.stroke([(x - 4, y + 5), (x + 4, y + 5)], -.2, .6, "head")
    f.stroke([(x - wide - .4, y - 1 - smile), (x - wide - 1.4, y + 1.4)], -.22, .5, "head")
    f.stroke([(x + wide + .4, y - 1 - smile), (x + wide + 1.4, y + 1.4)], -.18, .5, "head")


def folds(f, y=56, x=48, deep=.24):
    """From the nose to the corners of the mouth, and across the brow."""
    f.stroke([(x - 6, y - 4), (x - 10, y + 1), (x - 10.4, y + 6)], -deep, .55, "head")
    f.stroke([(x + 6.2, y - 4), (x + 10.2, y + 1), (x + 10.6, y + 6)], -deep, .55, "head")


def furrows(f, y=26, x=48, n=3, deep=.2):
    for k in range(n):
        f.stroke([(x - 11, y + k * 3 + 1), (x - 3, y + k * 3), (x + 5, y + k * 3 + .4), (x + 12, y + k * 3 + 1)], -deep, .45, "head")


def beard(f, ramp, long=16, wide=15, y=58, x=48, bias=0., mouth_y=61, n=15, moustache=True, seed=4):
    f.lump("beard", x, y + 6, wide, 11, ramp, bias=bias - .16, joins=())
    for k in range(n):
        t = (k / (n - 1)) * 2 - 1
        side = abs(t)
        top = (x + t * wide * 1.02, y - 6 + 8 * (1 - side) ** .8 + 3)
        tip = (x + t * wide * .62 + math.sin(k * 2.1 + seed) * 1.6, y + 10 + long * (1 - .55 * side))
        f.lock("beard", [(*top, 2.6), ((top[0] * 1.2 + tip[0]) / 2.2 + t, (top[1] + tip[1]) / 2, 2.6), (*tip, .4)], ramp, bias=bias + .10 * t + .04 * math.sin(k * 1.7))
    if moustache:
        for s in (-1, 1):
            for k in range(3):
                f.lock("tache", [(x + s * 1, y - 1.4 + k, 1.5), (x + s * 6, y - .6 + k * 1.3, 1.9), (x + s * (11 - k), y + 5 + k, .4)], ramp, bias=bias + (.12 if s > 0 else .0))
    f.stroke([(x - 4.6, mouth_y + 1.6), (x, mouth_y + 1), (x + 4.6, mouth_y + 1.6)], -.7, .9)


def farrier():
    f = Fig(401)
    bust(f, "skin", 1.12, bias=-.02, thick=1.3)
    f.swell("body", 26, 84, 12, 9, .1, .02); f.swell("body", 72, 84, 12, 9, -.1, .12)
    f.cloth("bib", [(35, 82), (34, 90), (33, 96)], [(62, 82), (63, 90), (64, 96)], "leather", 3, .2, deep=.2)
    f.stroke([(35, 83), (62, 83)], .3, .7, "bib")
    for x in (34, 62):
        f.limb("strap", [(x, 84, 2.4), (x - 3 if x < 48 else x + 3, 70, 2.2)], "leather", (), bias=.08)
    skull(f, "skin", 1.04, 1., 1.06)
    furrows(f, 25, n=3, deep=.18)
    f.lump("ear", 26.4, 46, 3.6, 6.6, "skin", .1, bias=-.06)
    f.shade(26.8, 46, 2, 4, -.4, 0, "ear")
    f.lump("wax", 26.6, 46.4, 1.6, 2, "bone", bias=.0)        # wool in the bad ear
    eyes(f, 42, iris="brown", brow="iron", old=True, narrow=True, heavy=1.3, look=1)
    nose(f, 54, long=11, wide=1.24, crook=.6)
    beard(f, "iron", 11, 16.4, 60, bias=.02, mouth_y=61)
    for x, y in ((38, 30), (57, 34), (62, 52), (34, 53)):       # where sparks have landed
        f.shade(x, y, 1.5, 1.3, -.42, 0, "head")
    f.stroke([(56, 30), (63, 27)], .24, .6, "head")
    f.shade(35, 24, 8, 5, .1, .4, "head")
    return f


def alewife():
    f = Fig(403)
    bust(f, "bone", .94, bias=-.04)
    f.lump("bosom", 38, 96, 12, 9, "bone", bias=-.04); f.lump("bosom", 58, 96, 12, 9, "bone", joins=("bosom",), bias=.04)
    f.limb("shawl", [(18, 86, 5), (32, 78, 6), (46, 90, 4)], "red", (), bias=-.06); f.limb("shawl2", [(79, 86, 5), (64, 78, 6), (47, 90, 4)], "red", (), bias=.06)
    f.lump("knot", 47, 90, 3.6, 3.4, "red", bias=.12)
    skull(f, "skin", .97, .98, .96)
    for s in (-1, 1):
        f.lock("hair", [(48 + s * 15, 24, 4), (48 + s * 20, 34, 3.4), (48 + s * 20.6, 46, .8)], "auburn", bias=-.04 if s < 0 else .08)
        f.lock("hair", [(48 + s * 9, 24, 4), (48 + s * 17, 29, 3.2), (48 + s * 19, 38, .8)], "auburn", bias=.0 if s < 0 else .1)
    f.lump("cloth", 48, 23, 21.6, 13.6, "gold", bias=-.16, gain=.8)
    f.limb("band", [(27.6, 30, 2.8), (38, 25.4, 3.2), (48, 24.2, 3.2), (59, 25.4, 3.2), (68.6, 30, 2.8)], "gold", (), bias=-.06, gain=.8)
    for k in range(5):
        f.stroke([(33 + k * 7, 13 + abs(k - 2) * 1.6), (31 + k * 8, 22)], -.2, .6, "cloth")
    f.lock("tail", [(67, 28, 3), (74, 31, 3.4), (77, 39, .8)], "gold", bias=-.04)
    eyes(f, 43, iris="green", brow="auburn", old=True, look=1)
    nose(f, 54, long=10, wide=1.0)
    folds(f, 57, deep=.17)
    mouth(f, 61, wide=7, lips="skin", smile=.8)
    tint(f, 35, 53, 4.6, 3.2, "red", .06); tint(f, 61.6, 53, 4.6, 3.2, "red", .14)
    f.limb("chalk", [(69, 34, 1.5), (74.6, 46, 1.5)], "corpse", (), bias=.32, line=2)
    f.art(35, 55, "w.\n.w\nw.", {"w": "efe6d6"}, "smear")
    return f


def hob():
    f = Fig(405)
    bust(f, "bone", .92, bias=-.10)
    for k in range(-3, 4):
        f.stroke([(48 + k * 6, 84), (48 + k * 7, 96)], -.2, .7, "body"); f.stroke([(50 + k * 6, 84), (50 + k * 7, 96)], .12, .5, "body")
    f.limb("kerchief", [(31, 76, 4.4), (48, 82, 5), (65, 76, 4.2)], "moss", (), bias=.0)
    f.lump("knot", 48, 84, 4, 3.6, "moss", bias=.08); f.lock("end", [(48, 86, 2.6), (52, 95, .8)], "moss", bias=.08)
    skull(f, "tan", .92, 1.02, .9)
    f.shade(35, 54, 6, 8, -.2, .2, "head"); f.shade(61, 54, 5, 7, -.14, -.2, "head")
    furrows(f, 30, n=2, deep=.26)
    for s in (-1, 1):
        for k in range(4):
            f.lock("hair", [(48 + s * 17, 30 + k * 3, 2.6), (48 + s * 21, 38 + k * 4, 2.4), (48 + s * (22 - k), 50 + k * 3, .5)], "corpse", bias=.10 if s > 0 else -.02)
    f.lump("crown", 48, 18, 15.4, 12, "gold", bias=-.10, gain=.8)
    f.limb("brim", [(17, 27, 2), (32, 28.6, 3.4), (48, 29, 3.8), (64, 28.4, 3.4), (80, 25.4, 1.8)], "gold", (), bias=.0, gain=.85)
    f.limb("ribbon", [(33, 23, 1.6), (48, 25, 1.8), (63, 22.8, 1.6)], "leather", (), bias=.02)
    for k in range(16):
        x = 20 + k * 3.8
        f.stroke([(x, 26.4), (x + 1.4, 31)], -.16 if k % 2 else .14, .45, "brim")
    for y in (12, 16, 20):
        f.stroke([(35, y + 1), (48, y - 1), (61, y + 1)], -.16, .5, "crown")
    f.shade(48, 34, 22, 6, -.22, 0, "head")
    eyes(f, 43, iris="iris", lid="tan", brow="corpse", old=True, narrow=True, heavy=1.5, wide=6)
    nose(f, 55, long=11, wide=1.18, crook=-.6)
    folds(f, 57)
    beard(f, "corpse", 20, 14.4, 60, bias=.10, mouth_y=61.6)
    f.limb("withy", [(39, 63, .9), (30, 66, .9), (20, 64, .8), (13, 58, .6)], "moss", (), bias=.2, line=2)
    return f


def jenet():
    f = Fig(407)
    bust(f, "red", .98, bias=-.02, neck="tan")
    f.cloth("bodice", [(33, 88), (32, 92), (32, 96)], [(63, 88), (64, 92), (64, 96)], "leather", 2.4, .2, bias=.0)
    collar(f, "red", 9, .06)
    for k in range(6):
        f.lock("back", [(30 + k * .6, 26 + k * 3, 5), (25 - k * .4, 42 + k * 3, 4.6), (28 + k, 62 + k * 2, .8)], "auburn", bias=-.12)
        f.lock("back2", [(66 - k * .6, 26 + k * 3, 5), (71 + k * .4, 40 + k * 3, 4), (68 - k, 56 + k * 2, .8)], "auburn", bias=.0)
    skull(f, "tan", .97, 1., .98)
    f.lump("cap", 48, 25, 21.4, 14, "auburn", bias=-.12, gain=.8)
    for k in range(9):
        t = k / 8 * 2 - 1
        f.lock("lock", [(47 + t * 3, 12, 3), (48 + t * 17, 17 + abs(t) * 3, 3.6), (48 + t * 23, 33 + abs(t) * 5, .8)], "auburn", bias=.0 + .1 * t)
    f.lock("stray", [(52, 15, 2.4), (62, 25, 2.2), (60, 36, .5)], "auburn", bias=.16)
    eyes(f, 43, iris="brown", lid="tan", brow="auburn", heavy=1.2, tilt=-.5)
    nose(f, 54, long=11, wide=1.04, crook=.4)
    folds(f, 57, deep=.14)
    mouth(f, 61, wide=7, lips="tan", smile=-.6)
    for x, y in ((37, 51), (40, 53), (58, 51), (61, 53), (55, 54), (43, 51), (64, 50), (34, 53)):   # the sun
        f.dot(x, y, HEX["tan"][4 if x > 48 else 3], "freckle")
    f.stroke([(60, 64), (65, 60)], .2, .7, "head")
    f.shade(63, 63, 3.4, 1.8, -.36, -.5, "head")                # earth, from the back of a hand
    f.stroke([(29, 90), (22, 96)], -.3, .6, "body")
    return f


def corm():
    f = Fig(409)
    bust(f, "moss", .9, bias=.0)
    f.limb("shirt", [(38, 74, 3), (48, 83, 3.4), (58, 74, 3)], "bone", (), bias=.0)
    f.stroke([(48, 86), (48, 96)], -.34, .7, "body")
    f.art(55, 77, "r.r\n.r.\nr.r", {"r": HEX["red"][5]}, "name")        # his name, in red
    skull(f, "skin", .92, .98, .9)
    for k in range(5):
        f.lock("hair", [(31 + k, 33, 2.6), (28 + k * .8, 42, 2.6), (30 + k, 52 - k, .6)], "auburn", bias=-.06)
        f.lock("hair2", [(65 - k, 33, 2.6), (68 - k * .8, 42, 2.4), (66 - k, 50 - k, .6)], "auburn", bias=.10)
    f.lump("helm", 48, 27, 21.6, 15, "steel", bias=-.06)
    f.limb("rim", [(26.4, 33, 2.4), (37, 34.6, 2.8), (48, 35, 2.8), (59, 34.6, 2.8), (69.6, 33, 2.4)], "steel", (), bias=-.02)
    for x in (31, 39, 48, 57, 65):
        f.dot(x, 34 + (x in (39, 48, 57)), HEX["steel"][7], "rivet"); f.dot(x, 35 + (x in (39, 48, 57)), HEX["steel"][1], "rivet")
    f.lump("cap", 47, 19, 23, 12.6, "fur", bias=-.04, gain=.8)
    f.limb("peak", [(25, 27, 2.4), (40, 28, 3), (56, 27.4, 3), (71, 25, 2)], "fur", (), bias=.04)
    f.stroke([(47, 8), (47, 24)], -.24, .6, "cap"); f.stroke([(36, 11), (32, 24)], -.2, .6, "cap"); f.stroke([(58, 11), (63, 23)], -.18, .6, "cap")
    for i, j in ((65, 29), (66, 29), (65, 30), (66, 30), (67, 30), (66, 31)):   # not made by any cart
        f.dot(i, j, "08060a", "hole")
    f.shade(48, 39, 20, 4, -.26, 0, "head")
    eyes(f, 45, iris="iris", brow="auburn", heavy=.9, wide=8)
    nose(f, 55, long=9, wide=.98)
    mouth(f, 61, wide=7, lips="skin", smile=1.4)
    for x in (40, 43, 53, 56, 59):
        f.dot(x, 57, HEX["skin"][4 if x > 48 else 3], "down")
    for x, y in ((40, 58), (57, 60)):
        f.dot(x, y, HEX["red"][5], "spot")
    return f


def sele():
    f = Fig(411)
    bust(f, "bone", .9, bias=-.06, neck="tan", thick=.92)
    f.limb("shawl", [(14, 92, 8), (28, 80, 8), (44, 93, 6)], "stone", (), bias=.02); f.limb("shawl2", [(83, 92, 8), (68, 80, 8), (47, 94, 6)], "stone", (), bias=.10)
    for k in range(7):
        f.stroke([(16 + k * 4, 84 - k * .6), (22 + k * 4, 95)], -.16, .6, "shawl"); f.stroke([(80 - k * 4, 84 - k * .6), (74 - k * 4, 95)], -.16, .6, "shawl2")
    f.lump("pin", 46, 92, 3.4, 3.4, "gold", bias=.06); f.lump("pinhole", 46, 92, 1.5, 1.5, "stone", bias=-.2)
    skull(f, "tan", .92, 1., .92)
    f.lump("cap", 48, 25, 20, 13.6, "iron", bias=-.02, gain=.85)
    for k in range(7):
        t = k / 6 * 2 - 1
        f.lock("lock", [(48 + t * 2, 13, 2.8), (48 + t * 16, 19 + abs(t) * 3, 3.2), (48 + t * 21, 36 + abs(t) * 5, 1)], "iron", bias=.12 + .08 * t)
    for k in range(9):                                          # the plait, over her near shoulder
        x, y = 27 + 1.4 * math.sin(k * 1.5) + k * .6, 44 + k * 5.4
        f.lump("plait%d" % k, x + (1.4 if k % 2 else -1.4), y, 4.4 - k * .16, 4, "iron", .6 if k % 2 else -.6, bias=.10)
    f.limb("tie", [(28, 91, 2.2), (35, 91, 2.2)], "violet", (), bias=.14)
    furrows(f, 30, n=2, deep=.16)
    eyes(f, 43, iris="grey", lid="tan", brow="iron", old=True, heavy=.9)
    nose(f, 54, long=11, wide=.92)
    folds(f, 57, deep=.22)
    mouth(f, 61, wide=6, lips="tan", smile=.2)
    return f


def tam():
    f = Fig(413)
    bust(f, "fur", .88, bias=.0, thick=.9)
    f.cloth("shirt", [(40, 80), (40, 88), (40, 96)], [(57, 80), (57, 88), (57, 96)], "bone", 2.2, .2, bias=.0)
    collar(f, "fur", 12, .06, 9)
    skull(f, "skin", .86, 1.08, .86, y=43)
    f.shade(37, 56, 5, 9, -.22, .2, "head"); f.shade(59, 57, 4.6, 8, -.12, -.2, "head")
    for s in (-1, 1):
        for k in range(3):
            f.lock("hair", [(48 + s * 15, 31 + k * 2, 2.6), (48 + s * 18.6, 40 + k * 3, 2.4), (48 + s * (18 - k), 52 + k * 2, .6)], "fur", bias=.06 if s > 0 else -.06)
    f.lump("crown", 48, 17, 17, 13, "black", bias=.02)
    f.limb("ribbon", [(31.4, 23.6, 2.2), (48, 26, 2.4), (64.6, 23.6, 2.2)], "red", (), bias=-.06)
    f.limb("brim", [(20, 27.6, 1.8), (34, 29.6, 3), (48, 30, 3.2), (62, 29.6, 3), (77, 27, 1.8)], "black", (), bias=.06)
    f.stroke([(44, 6), (50, 15)], -.3, .9, "crown")
    f.limb("quill", [(63, 24, 1), (70, 14, 1.8), (76, 5, .5)], "black", (), bias=.22, line=2)     # one of Nan's crows left it
    f.shade(48, 35, 20, 5, -.24, 0, "head")
    eyes(f, 45, iris="iris", brow="fur", old=True, narrow=True, heavy=1.1, tilt=.8, apart=7.6, wide=6)
    nose(f, 58, long=13, wide=1.04)
    folds(f, 60, deep=.24)
    mouth(f, 65, wide=6, thin=True, smile=.3)
    rng = np.random.default_rng(3)
    for _ in range(70):                                         # two days of beard
        x, y = 48 + rng.normal(0, 8), 68 + rng.normal(0, 5)
        if ((x - 48) / 14) ** 2 + ((y - 62) / 13) ** 2 < 1 and not (abs(x - 48) < 7 and 62 < y < 67):
            f.shade(x, y, .9, .9, -.26, 0, "head")
    return f


def nan():
    f = Fig(415)
    bust(f, "teal", .74, y=84, bias=.0, thick=.76)
    f.limb("collar", [(35, 80, 3), (48, 86, 3.4), (61, 80, 3)], "bone", (), bias=.02)
    for k in range(7):
        f.lock("back", [(31 + k, 26 + k * 2, 5), (25 + k * .4, 42 + k * 2, 5), (26 + k * 1.6, 60 + k * 2, 1)], "gold", bias=-.22)
        f.lock("back2", [(65 - k, 26 + k * 2, 5), (71 - k * .4, 42 + k * 2, 4.6), (69 - k * 1.6, 58 + k * 2, 1)], "gold", bias=-.10)
    skull(f, "skin", .96, .92, .92, y=46)
    f.lump("cap", 48, 28, 21, 14, "gold", bias=-.18, gain=.8)
    for k in range(9):
        t = k / 8 * 2 - 1
        f.lock("lock", [(50 + t * 3, 14, 3), (48 + t * 17, 20 + abs(t) * 3, 3.6), (48 + t * 22 + math.sin(k * 2.3) * 1.6, 37 + abs(t) * 6, .8)], "gold", bias=-.10 + .08 * t + .04 * math.sin(k * 1.9))
    f.lock("tuft", [(50, 14, 2.4), (55, 7, 2), (61, 5, .4)], "gold", bias=.04); f.lock("tuft", [(46, 14, 2.4), (41, 7, 1.8), (36, 7, .4)], "gold", bias=-.06)
    eyes(f, 49, iris="green", brow="gold", heavy=.8, wide=8, apart=9, look=1)
    nose(f, 58, long=6, wide=.86)
    mouth(f, 64, wide=6, lips="skin", smile=1.4)
    for i in (48, 49):                                          # one has gone and the next has not come
        f.dot(i, 64, "f6ecd8" if i == 49 else "2a0c12", "lip")
    tint(f, 35, 58, 4.4, 3, "red", .16); tint(f, 61, 58, 4.4, 3, "red", .24)
    f.shade(60, 66, 3, 1.8, -.34, .4, "head")
    f.lump("glove", 74, 84, 9, 10, "leather", bias=.06)
    for k in range(4):
        f.limb("finger%d" % k, [(67 + k * 4.4, 80, 2.6), (66 + k * 4.8, 71 + abs(k - 1.4), 2.4)], "leather", ("glove",), bias=.08 + .03 * k)
    f.limb("cuff", [(65, 92, 3), (83, 92, 3)], "leather", (), bias=.14); f.lump("buckle", 74, 92, 3, 2.6, "gold", bias=.06); f.lump("bucklehole", 74, 92, 1.4, 1.2, "leather", bias=-.1)
    return f


ALL = {n.__name__: n for n in (farrier, alewife, hob, jenet, corm, sele, tam, nan)}


def one(name):
    ALL[name]().done(small=3).save(OUT / f"{name}.png")


if __name__ == "__main__":
    with ProcessPoolExecutor() as pool:
        list(pool.map(one, sys.argv[1:] or ALL))
