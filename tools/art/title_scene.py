"""The title picture, drawn anew: a looter with a torch, seen from behind
on a hill of grave gold, and the crowned dead king who wakes over it."""
import math
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

from easel import Easel, RAMPS, BAYER, W, H, X, Y
from title_letters import CHOICES, CHOSEN, FRAMES, flare, title, turn
from title_skull import king_skull

TORCH = (173, 46)
ACROSS = 8


def ink(ramp, v):
    v = np.clip(v * 8 + np.tile(BAYER, (H // 4 + 1, W // 4 + 1))[:H, :W] * .9, 0, 7.99).astype(int)
    return RAMPS[ramp][v]


def hall(n=0):
    """The dark hall: a fire far back between its arches, and stone."""
    t = turn(n)
    y, x = np.mgrid[0:H, 0:W].astype(float)
    stone = .10 + .16 * np.exp(-(((x - TORCH[0]) / 52) ** 2 + ((y - TORCH[1]) / 46) ** 2))
    course = (y // 13).astype(int)
    bx = (x + (course % 2) * 15 + (course * 7) % 11)
    gap = ((y % 13) < 1) | ((bx % 30) < 1)
    lip = ((y % 13) == 1) | ((bx % 30) == 1)
    worn = np.random.default_rng(4).random((H // 13 + 2, W // 30 + 3))[course, (bx // 30).astype(int)]
    v = stone * (.8 + .5 * worn) + lip * stone * .35 - gap * .10
    pic = ink("stone", v)
    low = np.clip((y - 84) / 62, 0, 1)
    fire = .16 + .62 * low ** 1.3 + .05 * np.sin(x * .23 + 2 * np.sin(y * .11 + 2 * t)) * low
    hole = np.zeros((H, W), bool)
    for c, r in ((142, 17), (184, 17), (226, 17), (268, 17), (310, 17), (100, 17)):
        hole |= (abs(x - c) <= r) & ((y > 106) | (((x - c) / r) ** 2 + ((y - 106) / 24) ** 2 < 1))
    near = np.exp(-((x - 196) / 62) ** 2)
    pic = np.where(hole[..., None], ink("ember", fire * (.10 + .95 * near)), pic)
    halo = np.exp(-(((x - TORCH[0] - 2) / 40) ** 2 + ((y - TORCH[1] + 10) / 36) ** 2))
    warm = halo * (.30 + .16 * worn) + lip * halo * .10 - gap * halo * .16
    grain = np.tile(BAYER, (H // 4 + 1, W // 4 + 1))[:H, :W] + .47
    pic = np.where((((halo - .14) * 2.4 > grain) & ~hole)[..., None], ink("ember", .06 + warm * .95), pic)
    blaze = 118 + 6 * np.sin(x * .21) + 3 * np.sin(x * .21 + 2 * t) + 6 * np.sin(x * .53 + 2 + .9 * np.sin(y * .16 + 3 * t))
    blaze += 4 * np.sin(x * 1.1 + 1.2 * np.sin(y * .23 + 4 * t)) + abs(x - 178) * .22
    for up, k in ((0, 4), (9, 5), (19, 6)):
        for dim, lim in ((2, .22), (1, .36), (0, .56)):
            pic = np.where((hole & (y > blaze + up) & (near > lim + grain * .14))[..., None], RAMPS["ember"][k - dim], pic)
    ring = np.zeros((H, W), bool)
    for c in (100, 142, 184, 226, 268, 310):
        d = np.sqrt(((x - c) / 17) ** 2 + ((y - 106) / 24) ** 2)
        ring |= (y <= 106) & (d >= 1) & (d < 1.1)
        ring |= (y > 106) & (abs(x - c) > 17) & (abs(x - c) < 18.5)
    return np.where(ring[..., None], ink("ember", .10 + .32 * near * (.5 + low)), pic)


def king(e):
    e.lamp, e.reach, e.level = (166, 74, 34), 105, 1.0
    e.chill = .9
    # The shroud: shoulders like a hillside, and the hood behind the skull.
    e.lump("hood", 245, 56, 46, 58, "shroud", .05, gain=.35)
    e.cloth("mantle", [(224, 66), (192, 84), (172, 112), (164, 170)], [(262, 66), (300, 76), (330, 104), (344, 170)], "shroud",
            7.3, .15, .26, .24, sway=.5, fade=.06, across=-.16, rim=.35)
    e.cloth("mantle", [(210, 24), (202, 52), (208, 84), (226, 104)], [(222, 20), (212, 52), (218, 78), (242, 98)], "shroud", 1.9, .2, .3, .36, fade=.05, rim=.25)
    e.cloth("mantle", [(267, 6), (285, 44), (281, 80), (255, 108)], [(275, 2), (300, 44), (298, 92), (270, 116)], "shroud", 2.6, .5, .28, .24, rim=.22)
    e.shade(241, 60, 34, 42, -.5, 0, "hood")
    e.chill = 0
    # neck bones
    for k in range(5):
        e.lump("neck", 245 + k * .4, 92 + k * 5, 6.5, 3, "bone", bias=-.12, gain=.6)
    x, y = 242, 51
    king_skull(e, x, y)
    e.chill = .9
    # The crown: the blades of beaten kings, set in one gold band.
    for px, py, lean, ln, w in ((-22, -20, -.62, 20, 2.3), (23, -21, .66, 22, 2.3), (-15, -23, -.36, 27, 2.7), (16, -24, .40, 27, 2.7),
                                (-8, -25, -.15, 22, 2.5), (9, -25.5, .17, 17, 2.5), (.5, -25, .0, 33, 3.3)):
        broken = px == 9
        a, b = x + px, y + py
        e.blade("crown", a, b + 4, a + math.sin(lean) * ln * .78, b - math.cos(lean) * ln * .74, w, 1.5 if broken else 9, hi=.74 - .12 * (px > 0), lo=.24, rim=.42)
    band = [(x - 26, y - 14, 2.6), (x - 15, y - 19.4, 3.1), (x, y - 21, 3.4), (x + 15, y - 20, 3.1), (x + 26.4, y - 15.4, 2.6)]
    e.limb("band", band, "gold", bias=.05)
    e.stroke([(px, py - 1.8) for px, py, _ in band], .25, .5, "band")
    e.stroke([(px, py + 2) for px, py, _ in band], -.3, .5, "band")
    for px, py, r in ((-15, -19.2, 1.7), (15, -19.8, 1.7)):
        e.lump("gem", x + px, y + py, r, r, "ghost", bias=.1)
    e.lump("setting", x, y - 21, 4.6, 4.6, "gold", bias=.08)
    e.lump("gem", x, y - 21, 2.9, 3.1, "red", bias=.32)


def finger(e, part, pts, w, bias=0., joins=()):
    for (x0, y0), (x1, y1), k in list(zip(pts, pts[1:], range(9)))[::-1]:
        q = w * (1 - .13 * k)
        last = k == len(pts) - 2
        e.limb(part, [(x0, y0, q), ((x0 + x1) / 2, (y0 + y1) / 2, q * .6), (x1, y1, .25 if last else q * .85)], "bone", joins, bias=bias, line=2)
        e.lump(part, x0, y0, q * 1.12, q * 1.12, "bone", 0, (part,), bias=bias + .05, line=1)


def claw(e):
    """His hand, coming down over the blade."""
    e.lamp, e.reach, e.level, e.chill = (190, 96, 40), 130, 1.05, 1.
    e.cloth("sleeve", [(340, 2), (316, 14), (304, 32), (300, 56)], [(350, 104), (334, 100), (322, 88), (313, 72)], "shroud", 5.4, .2, .3, .30, ragged=.12, rim=.45)
    for p, w, b in (([(300, 58), (286, 60), (276, 69), (272, 81)], 2.5, .02),
                    ([(302, 61), (289, 67), (281, 78), (279, 91)], 2.7, .06),
                    ([(306, 64), (296, 73), (290, 85), (290, 97)], 2.6, .04),
                    ([(311, 65), (305, 76), (301, 87), (302, 97)], 2.3, 0)):
        finger(e, "claw", [p[0]] + p[1:], w, b)
    e.lump("claw", 306, 59, 8, 6.4, "bone", .3, ("claw",), bias=0)
    for a, b in (((301, 57), (311, 53)), ((302, 60), (312, 57)), ((306, 63), (314, 60))):
        e.stroke([a, b], -.3, .45, "claw")
    finger(e, "claw", [(302, 54), (290, 50), (280, 54), (274, 60)], 2.4, .06)
    e.lump("ring", 288.5, 67.5, 3, 2.4, "gold", .9, bias=-.12)


def heap(x):
    return 160 - 12 * np.exp(-((x - 211) / 34) ** 2) + 9 * np.clip((176 - x) / 60, 0, 1.6) + 15 * np.clip((134 - x) / 26, 0, 1.5) ** 1.5 + 4 * np.clip((x - 262) / 60, 0, 1) \
        + 1.6 * np.sin(x * .19) + 1.1 * np.sin(x * .47 + 1)


def skull(e, x, y, r, turn=0., side=-1, bias=0.):
    p = "sk%d_%d" % (x, y)
    e.lump(p, x + side * r * .35, y + r * .75, r * .62, r * .5, "bone", turn, bias=bias - .04)
    e.lump(p, x, y, r, r * .9, "bone", turn, (p,), bias=bias)
    for q in (-.18, .62):
        e.lump("hole", x + side * r * q + side * r * .1, y + r * .22, r * .25, r * .27, "shroud", 0, None, bias=-.6, gain=0)
    e.lump("hole", x + side * r * .38, y + r * .6, r * .1, r * .16, "shroud", 0, None, bias=-.6, gain=0)
    for k in range(4):
        e.stroke([(x + side * r * (.08 + .2 * k), y + r * .9), (x + side * r * (.08 + .2 * k), y + r * 1.2)], -.35, .3, p)


def shadow(x, y):
    """The looter's own shade on the gold, away from the torch."""
    return float(((x - 222) / 26) ** 2 + ((y - 163) / 7) ** 2 < 1)


def gold(e, front):
    """Coins from the back of the heap to the front."""
    e.lamp, e.reach, e.level, e.chill = (178, 96, 40), 92, 1.05, .0
    if not front:
        xs = np.linspace(100, 330, 120)
        e.poly("heap", [(100, 190)] + [(a, heap(a)) for a in xs] + [(330, 190)], "gold", lambda x, y: .10 + 0 * x)
    rows = np.arange(0, 32, 1.9) if not front else np.arange(17, 32, 1.4)
    for d in rows:
        for a in np.arange(104, 324, 4.4):
            px = a + e.rng.uniform(-1.8, 1.8)
            py = heap(px) + d + e.rng.uniform(-.7, .7)
            if py > 184 or (front and e.rng.random() < .25):
                continue
            tilt = e.rng.uniform(-.5, .5)
            face = e.rng.random()
            dim = -.17 * np.clip((abs(px - 196) - 26) / 70, 0, 1.3) - .10 * (d < 3)
            rx, ry = e.rng.uniform(2.7, 3.5), e.rng.uniform(1.2, 2.)
            e.lump("coin", px, py + 1., rx, ry, "gold", tilt, None, bias=-.42 + dim, gain=.5)
            s, q, *_ = e.egg(px, py, rx, ry, tilt)
            t = (.27 + .40 * face ** 2.6) * (1 + dim * 2.6) + np.where(q > .42, np.where(Y[s] < py, .15, -.12), 0) - .20 * shadow(px, py)
            proud = e.rng.random() < .24
            if proud:
                t = t * .7 + .20 * (1 + dim * 3)
            e.lay(s, q <= 1, t, 0, "gold", "coin", () if proud else None, 3)


def looter(e):
    e.lamp, e.reach, e.level, e.chill = (170, 50, 30), 78, 1.18, 1.05
    c = 207
    # legs
    def leg(p, hip, knee, ank, z, b):
        (hx, hy), (kx, ky), (ax, ay) = hip, knee, ank
        mx, my = (hx + kx) / 2, (hy + ky) / 2
        e.limb(p, [(hx, hy, 8.6 * z), (mx, my, 7.9 * z), (kx, ky, 5.2 * z), (kx + (ax - kx) * .36, ky + (ay - ky) * .36, 5.9 * z), (ax, ay, 3.4 * z)], "skin", bias=b + .10)
        t = math.atan2(ky - hy, kx - hx)
        e.swell(p, mx - 2.6 * z, my, 9 * z, 3.9 * z, t, b + .02)        # hamstrings
        e.swell(p, mx + 3 * z, my + .5, 9 * z, 3.5 * z, t, b)
        e.stroke([(hx, hy + 5), (mx + .3, my + 2), (kx, ky - 1)], -.22, .7, p)
        e.stroke([(kx - 3.6 * z, ky + .8), (kx, ky + 1.6), (kx + 3.6 * z, ky + .4)], -.26, .6, p)
        q = (kx + (ax - kx) * .36, ky + (ay - ky) * .36)
        u = math.atan2(ay - ky, ax - kx)
        e.swell(p, q[0] - 2.2 * z, q[1], 6 * z, 3.1 * z, u, b + .03)
        e.swell(p, q[0] + 2.6 * z, q[1] - .4, 5.6 * z, 2.8 * z, u, b)
        e.stroke([(q[0] + .3, q[1] - 4), (q[0] + .5, q[1] + 4)], -.2, .5, p)
    e.reach, e.level = 120, 1.15
    leg("rleg", (214, 119), (227, 135), (232, 153), 1., .05)
    leg("lleg", (201, 119), (191.5, 137), (186.5, 156), 1.08, .05)
    for p, x, y, s in (("rboot", 232, 153, 1), ("lboot", 186.5, 156, -1)):
        e.limb(p, [(x, y - 8, 4.6), (x, y, 3.8), (x + s, y + 4, 4)], "leather", bias=.02)
        e.limb(p, [(x - s, y + 4, 3.3), (x + s * 4.5, y + 5.4, 2.6), (x + s * 8, y + 6, 1.7)], "leather", (p,), bias=.02)
        for k in range(3):
            e.stroke([(x - 4.4, y - 5 + k * 3.2), (x, y - 3.6 + k * 3.2), (x + 4.4, y - 5.4 + k * 3.2)], -.35, .6, p)
            e.stroke([(x - 4.4, y - 4 + k * 3.2), (x, y - 2.6 + k * 3.2)], .16, .4, p)
        e.fur(p, [(x - 3.6, y - 9, 2.1), (x + 3.8, y - 9.4, 2.1)], ang=1.6, length=4.6, w=1., bias=.10, joins=(p,))
    e.reach, e.level = 84, 1.18
    # torso from behind
    b = "back"
    e.limb(b, [(c - .5, 83, 10), (c, 91, 15), (c + .3, 100, 12.4), (c + .6, 108, 9), (c + .8, 115, 9.6)], "skin", bias=.10)
    e.swell(b, c - 10.5, 97, 6.4, 11.5, .30, .04)                    # lats
    e.swell(b, c + 11, 97, 5.8, 11.5, -.30, .0)
    e.swell(b, c - 8, 88.5, 7, 5.6, .35, .05)                         # shoulder blades
    e.swell(b, c + 8.4, 88.8, 7, 5.6, -.35, .04)
    e.stroke([(c - 13, 92), (c - 7, 94.6), (c - 3, 90.6)], -.30, .8, b)
    e.stroke([(c + 13, 92), (c + 7.6, 94.8), (c + 3.2, 90.6)], -.30, .8, b)
    e.swell(b, c - 3.6, 107, 3.3, 9, .05, .06)                        # either side of the spine
    e.swell(b, c + 4.6, 107, 3.1, 9, -.05, .06)
    e.stroke([(c - .2, 83), (c, 95), (c + .5, 113)], -.30, .75, b)
    for y in (98, 101.6, 105):
        e.stroke([(c - 12.4 + (y - 98) * .4, y), (c - 7.6, y + 2)], -.16, .5, b)
        e.stroke([(c + 13 - (y - 98) * .4, y), (c + 8.4, y + 2)], -.16, .5, b)
    # sword arm, low and ready
    a = "rarm"
    e.limb(a, [(221.5, 87.5, 7), (228, 95, 6.1), (234.4, 103.4, 4.4), (238.6, 108.6, 4.7), (245.4, 116, 3)], "skin", (b,), bias=.09)
    e.swell(a, 221.6, 87, 6.8, 6.3, .8, .06)
    e.swell(a, 229, 95.6, 6, 3.6, .9, .06)
    e.stroke([(217.4, 94), (223.6, 93), (228, 88.6)], -.30, .7, a)
    e.stroke([(230.6, 104.6), (237.4, 99.6)], -.22, .7, a)
    e.swell(a, 238.6, 107.8, 5.4, 3.2, .8, .08)
    e.limb("rcuff", [(240, 110.4, 4.6), (244.4, 115, 3.9)], "leather", (a,), bias=-.02)
    e.stroke([(237.6, 113), (242.6, 107.6)], .4, .5, "rcuff")
    e.stroke([(241.6, 117), (246.6, 111.8)], .4, .5, "rcuff")
    # the sword
    hx, hy = 248.4, 118.4
    ux, uy = math.cos(-.52), math.sin(-.52)
    at = lambda s, v=0.: (hx + ux * s - uy * v, hy + uy * s + ux * v)
    e.limb("hilt", [(*at(-8), 1.4), (*at(6), 1.4)], "leather", bias=.12)
    e.lump("pommel", *at(-9.4), 2.7, 2.7, "gold", bias=.16)
    e.blade("sword", *at(6), *at(66), 4., 11, hi=.90, lo=.40, rim=.0)
    e.limb("guard", [(*at(7.6, -9.4), 1.7), (*at(5.6, -4), 1.5), (*at(6), 1.9), (*at(5.6, 4), 1.5), (*at(7.6, 9.4), 1.7)], "gold", bias=.20)
    e.lump("fist", hx, hy, 4.5, 4.1, "skin", .6, bias=.10)
    for k in (-2.2, .1, 2.3):
        e.stroke([at(k, -1.), at(k + .2, 4.4)], -.34, .45, "fist")
    # torch arm, raised
    a = "larm"
    e.limb(a, [(193, 87, 7.2), (185.6, 82.4, 6.3), (178.4, 77.6, 4.7), (176.4, 72.4, 4.9), (174.6, 63.6, 3.1)], "skin", (b,), bias=.09)
    e.swell(a, 192.6, 86, 7, 6.2, .5, .06)
    e.swell(a, 184.6, 84.4, 6.2, 3.6, .5, .0)
    e.swell(a, 184, 79.6, 5.6, 2.7, .5, .06)
    e.stroke([(195.6, 93.4), (189, 90.4), (187.6, 81)], -.28, .7, a)
    e.stroke([(175, 79.6), (181.4, 74.4)], -.2, .7, a)
    e.swell(a, 176, 71.4, 5, 3.4, -1.4, .05)
    e.limb("lcuff", [(176, 70.4, 4.6), (174.8, 65, 3.9)], "leather", (a,), bias=-.24, gain=.7)
    e.stroke([(171.4, 70.6), (180.4, 70)], .3, .5, "lcuff")
    e.stroke([(171, 65.6), (178.6, 65)], .3, .5, "lcuff")
    e.limb("torch", [(176, 73, 1.2), (174, 60, 1.3), (173.4, 49, 1.7)], "leather", bias=-.12)
    e.limb("basket", [(173.6, 50.6, 1.9), (173.1, 47.6, 3.2), (172.8, 45, 4)], "steel", bias=-.12, gain=.6)
    e.stroke([(169.6, 46.8), (176.8, 47.2)], -.4, .5, "basket")
    e.lump("lfist", 174.4, 60.6, 4.5, 4.1, "skin", bias=-.04)
    for k in (-1.8, .3, 2.3):
        e.stroke([(173, 61.2 + k), (178.6, 61.6 + k)], -.34, .45, "lfist")
    # strap across the back, and the empty scabbard on it
    e.limb("strap", [(195, 80.6, 1.9), (206, 93, 1.9), (219, 108, 1.9)], "leather", ("larm",), bias=.10)
    e.stroke([(196, 80), (207, 92.4), (219.6, 107)], .2, .4, "strap")
    e.lump("stud", 206.6, 93.8, 2.5, 2.5, "gold", bias=.16)
    # belt, kilt of fur and red
    e.fur("kilt", [(c - 9.4, 116.6, 4.4), (c + .6, 118.6, 5), (c + 10.8, 116.6, 4.2)], ang=1.57, spread=.28, length=10, w=1.6, bias=.20, n=3)
    e.cloth("tail", [(c - 4, 114), (c - 6, 124), (c - 8, 138)], [(c + 5.6, 114), (c + 5, 126), (c + 1.6, 139)], "red", 2.6, .2, .3, .46, ragged=.15, fade=.08, across=-.14)
    e.limb("belt", [(c - 10, 111.4, 2), (c + .6, 113.4, 2.4), (c + 11.6, 111.2, 2)], "leather", bias=.12)
    for q in (-7.6, -3.6, .6, 4.8, 8.8):
        e.lump("stud", c + q, 113 - abs(q - .6) * .16, 1.2, 1.2, "gold", 0, None, bias=.2)
    e.lump("purse", c + 13, 118, 4, 4.8, "leather", -.2, bias=.16)
    e.stroke([(c + 10, 115), (c + 16, 114.6)], -.35, .6, "purse")
    e.limb("knife", [(c - 12, 113, 1.7), (c - 16.4, 125, 1.2), (c - 17.6, 129, .5)], "leather", bias=.1)
    e.limb("knife", [(c - 11.4, 111, 1.3), (c - 9.8, 106.6, 1.3)], "gold", bias=.1)
    # neck, head turned a little to the light
    e.limb("neck", [(c - .6, 76, 4.7), (c - .6, 83, 7.4)], "skin", (b,), bias=-.06)
    e.lump("face", c - 3.6, 71.6, 5.4, 6.6, "skin", .1, ("neck",), bias=.06)
    e.lump("face", c - 7.8, 72.4, 1.5, 1.3, "skin", .3, ("face",), bias=.1)
    # hair, a black mane down to the shoulder blades and into the wind
    h = "hair"
    e.lump(h, c + .3, 69, 7.6, 8.2, "hair", .1, bias=-.04, gain=.42)
    for px, py, qx, qy, rx, ry, w in ((4, 66, 8, 80, 6, 95, 3), (1, 66, 4, 82, 1, 98, 3.2), (-1, 67, 0, 82, -5, 96, 3), (-2, 66, -4, 80, -12, 91, 2.8),
                                      (5, 70, 9, 84, 10, 93, 2.2), (-1, 64, -7, 76, -19, 83, 2.2), (0, 62, 5, 74, 4, 90, 2.6), (0, 63, -2, 76, -8, 88, 2.4)):
        e.limb(h, [(c + px, py, w), (c + qx, qy, w * .95), (c + (qx + rx) / 2, (qy + ry) / 2, w * .7), (c + rx, ry, .3)], "hair", (h,), bias=-.02, gain=.40, line=1)
        e.stroke([(c + px - .5, py + 4), (c + qx - .8, qy - 2)], .20, .5, h)
    e.limb("circlet", [(c - 7, 67.6, .95), (c, 69, 1.05), (c + 7.6, 67.2, .95)], "gold", None, bias=.18)


def dress(e):
    """What lies on the gold."""
    e.lamp, e.reach, e.level, e.chill = (184, 110, 36), 84, 1.1, .8
    skull(e, 158, 166, 8, -.2, 1)
    skull(e, 266, 163, 8.4, .1, -1)
    skull(e, 238, 172, 6.6, .2, -1, -.02)
    skull(e, 300, 170, 7, -.1, -1, -.04)
    skull(e, 124, 175, 6.6, .2, 1, -.06)
    # hands of the lesser dead, coming up through it
    for x, y, s in ((282, 150, -1), (140, 158, 1)):
        e.limb("dead", [(x, y + 14, 2), (x + s, y + 4, 1.4), (x + s * 2, y - 4, 2)], "bone", bias=.02)
        for k, (dx, dy) in enumerate(((-6, -7), (-2.6, -11), (1.4, -11.6), (5, -9))):
            finger(e, "dead", [(x + s * 2 + dx * .3, y - 5), (x + s * 2 + dx * .8, y - 5 + dy * .55), (x + s * 2 + dx + s * 2.6, y - 4 + dy)], 1.35, .04, ("dead",))


def flame(pic, n, x, y, h, w):
    """Fire in flat tongues, drawn at the size it is shown. Its waves run
    up the flame, the small ones faster, and it leans as they pass."""
    j, i = np.mgrid[0:H, 0:W].astype(float)
    u = (y - j) / h
    up, t = np.maximum(u, 0), turn(n)
    mid = x + 3.2 * up ** 1.4 * h / 14 + np.clip(u, 0, 1) * (1.5 * np.sin(u * 5 - 3 * t) + .9 * np.sin(u * 8.3 - 5 * t + 1))
    body = np.clip(1 - u, 0, 1) ** .75 * np.clip((u + .22) / .3, 0, 1) ** .6
    side = i - mid
    lick = 1 + np.clip(up * 1.6 + .25, 0, 1) * (.15 * np.sin(j * .55 + 5 * t + np.tanh(side) * 1.2) + .09 * np.sin(j * .93 + 7 * t - np.tanh(side) * 1.7))
    tip = 1 + .09 * flare(n) + .06 * np.sin(side * .8 + 4 * t)
    for ramp, k, s, top in (("ember", 3, 1.25, 1.0), ("ember", 5, 1., .86), ("ember", 6, .72, .68), ("ember", 7, .5, .5), ("gold", 7, .27, .34)):
        m = (abs(side) < w * body * lick * s) & (u < top * tip)
        pic[m] = RAMPS[ramp][k]


def finish(pic, n):
    x, y = 242, 51
    # his eyes
    # coals, small and far back in the sockets, and the light they shed
    j, i = np.mgrid[0:H, 0:W].astype(float)
    beat = .09 - .09 * math.cos(turn(n))
    for ex, ey, k, lean in ((x - 13.2, y + 5, .84, .20), (x + 7.2, y + 5, 1., -.20)):
        d = np.hypot((i - ex) / (2.7 * k), (j - ey - lean * (i - ex)) / 1.35)
        for lim, c in ((1.7 + beat, 0), (1.25 + beat, 2), (.95 + beat, 4), (.72 + beat, 5), (.36 + beat, 7)):
            dark = pic.sum(2) < 190
            pic[(d < lim) & (dark | (c > 1))] = RAMPS["ghost"][c]
    flame(pic, n, TORCH[0], TORCH[1] - 1, 32, 8.4)
    # glint on the sword
    gx, gy = 298, 89
    r = 4 - abs(n - 24) // 2
    for k in range(-r, r + 1):
        pic[gy, gx + k] = pic[gy + k, gx] = RAMPS["steel"][7]
    return pic


def paint():
    e = Easel(5)
    king(e)
    claw(e)
    gold(e, False)
    looter(e)
    gold(e, True)
    dress(e)
    still = e.down(hall())
    return still, (still == hall()).all(2) & (e.down(np.zeros_like(still)) == 0).all(2)


def frame(job):
    """One beat of the loop: the picture, and the title over it."""
    still, seen, n = job
    pic = np.where(seen[..., None], hall(n), still)
    return Image.fromarray(finish(pic, n)), title(frame=n, **CHOICES[CHOSEN])


def sheet(frames):
    """Eight to a row: a single strip would be too wide for a texture."""
    w, h = frames[0].size
    out = Image.new(frames[0].mode, (w * ACROSS, h * -(-len(frames) // ACROSS)))
    for n, f in enumerate(frames):
        out.paste(f, (w * (n % ACROSS), h * (n // ACROSS)))
    return out


if __name__ == "__main__":
    # The scene and the title over it, frame for frame, for the menu.
    front = Path(__file__).resolve().parents[2] / "godot" / "front"
    still, seen = paint()
    with ProcessPoolExecutor() as pool:
        scene, words = zip(*pool.map(frame, [(still, seen, n) for n in range(FRAMES)]))
    sheet(scene).save(front / "title_scene.webp", lossless=True, method=6)
    sheet(words).save(front / "title_words.webp", lossless=True, method=6)
