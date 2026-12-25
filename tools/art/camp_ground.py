"""The ground of the looters' camp and what is left lying about on it, and
the palisade while it is being put up.

    python3 tools/art/camp_ground.py

Two pixels to one of a tile, as the figures are. `clutter.png` has frames
of 64, see `CLUTTER`: things that stand in the way. `ground.png` has frames
of 64, see `GROUND`: what is trodden over. `banks.png` has frames of 256 by
128, swells of the ground with the light on the upper side. `works.png` has
frames of 64, see `WORKS`: the palisade's timber, its trench and a stake
half driven. `trodden.png` and `trodden_corners.png` are laid out like
`surface/ground.png` and `surface/ground_corners.png` with one kind of
ground: what the camp has walked bare.
"""
import math
from random import Random

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

import moor
from camp_life import shadow, wheel
from village_art import BLUE, EARTH, GREEN, INK, IRON, LINEN, RED, ROOT, STONE, THATCH, WOOD, Art, ink, ramp, smooth, strip

OUT = ROOT / "godot/art/camp"
CLUTTER = ("stump", "logs", "wheel", "bucket", "planks", "boulder", "barrow", "spades", "heap", "ashes", "thorn", "bundle", "poles", "grindstone")
GROUND = ("puddle", "pool", "ruts", "ruts_down", "prints", "tuft", "stones", "chips", "straw", "mud", "grass", "sticks")
WORKS = ("timber", "timber_low", "trestle", "trench", "trench_down", "set", "set_down", "pole")
BANKS = 4
MOSS = ramp("0c1110 171f1b 27302a 353b2d 484931 5c5936 777040 938a4c b0a765")


def log(a, x, y, w, r=5, tone=5):
    """A round pole lying across, its cut end to the right."""
    a.box(x, y - r, w, 2 * r, WOOD[tone - 1], INK)
    a.box(x + 1, y - r + 1, w - 2, 2, WOOD[tone + 2]); a.box(x + 1, y - r + 3, w - 2, max(1, r - 2), WOOD[tone])
    for k in range(x + 7, x + w - 6, 13):
        a.line(k, y + 1, k + 6, y + 1, c=WOOD[2])
    a.oval(x + w - 1, y, 3, r, WOOD[8], INK); a.dot(x + w - 1, y, WOOD[5])


def clutter(what):
    a = Art(64, 64, 5)
    if what == "stump":
        shadow(a, 32, 56, 19, 5)
        a.poly([(18, 38), (46, 38), (48, 52), (55, 57), (43, 56), (34, 59), (24, 56), (9, 57), (17, 51)], WOOD[4], INK)
        for i, t in ((21, 6), (26, 3), (31, 5), (37, 3), (42, 2)):
            a.line(i, 41, i - 1, 54, c=WOOD[t], t=2)
        a.oval(32, 37, 14, 6, WOOD[7], INK); a.oval(32, 37, 10, 4, None, WOOD[5]); a.oval(32, 37, 5, 2, None, WOOD[5]); a.line(33, 36, 44, 35, c=WOOD[4])
        a.line(24, 33, 13, 15, c=INK, t=5); a.line(24, 33, 13, 15, c=WOOD[7], t=3); a.poly([(24, 28), (33, 31), (28, 38), (21, 35)], IRON[6], INK); a.line(26, 30, 31, 32, c=IRON[8])
    elif what == "logs":
        shadow(a, 32, 56, 27, 5)
        for x, y in ((12, 50), (24, 50), (36, 50), (48, 50), (18, 40), (30, 40), (42, 40), (25, 30), (37, 30)):
            a.oval(x, y, 7, 6, WOOD[4], INK); a.oval(x, y, 5, 4, WOOD[7]); a.oval(x, y, 3, 2, None, WOOD[5]); a.line(x, y, x + 4, y - 2, c=WOOD[4])
        a.line(5, 57, 6, 30, c=INK, t=4); a.line(5, 57, 6, 30, c=WOOD[5], t=2); a.line(56, 57, 55, 30, c=INK, t=4); a.line(56, 57, 55, 30, c=WOOD[5], t=2)
    elif what == "wheel":
        shadow(a, 31, 57, 22, 4); wheel(a, 30, 38, 20, .35)
        a.line(46, 57, 40, 24, c=INK, t=5); a.line(46, 57, 40, 24, c=WOOD[6], t=3)
        a.poly([(8, 56), (25, 52), (27, 56), (10, 60)], WOOD[5], INK)
    elif what == "bucket":
        shadow(a, 31, 57, 19, 4)
        a.poly([(17, 34), (37, 34), (34, 56), (20, 56)], WOOD[5], INK)
        for i in (22, 27, 32):
            a.line(i, 37, i, 54, c=WOOD[3])
        a.line(18, 41, 36, 41, c=IRON[6], t=2); a.line(20, 51, 34, 51, c=IRON[6], t=2); a.oval(27, 34, 10, 4, BLUE[4], INK); a.line(22, 33, 29, 32, c=BLUE[7])
        a.pen.arc((16, 20, 38, 46), 180, 360, INK, 3); a.pen.arc((17, 21, 37, 45), 180, 360, IRON[7], 1)
        a.oval(47, 52, 8, 6, LINEN[4], INK); a.line(42, 51, 50, 49, c=LINEN[7])
    elif what == "planks":
        shadow(a, 32, 55, 29, 5)
        for k, (x, y, w) in enumerate(((4, 48, 54), (6, 42, 52), (3, 36, 50), (9, 30, 48))):
            a.box(x, y, w, 7, WOOD[4], INK); a.box(x + 1, y + 1, w - 2, 2, WOOD[7 - k % 2]); a.line(x + 9, y + 4, x + 24, y + 4, c=WOOD[3])
        a.poly([(20, 28), (38, 20), (41, 24), (24, 31)], IRON[6], INK); a.box(37, 18, 9, 6, RED[4], INK)
    elif what == "boulder":
        shadow(a, 32, 55, 25, 5)
        a.poly([(8, 53), (12, 37), (24, 27), (41, 29), (53, 41), (56, 54), (42, 58), (18, 58)], STONE[3], INK)
        a.poly([(13, 40), (24, 29), (40, 31), (35, 39), (22, 42)], STONE[6]); a.poly([(24, 29), (40, 31), (36, 34), (23, 33)], STONE[7]); a.line(35, 39, 39, 50, 36, 57, c=STONE[1], t=2)
        for i, j in ((45, 50), (17, 51), (28, 47)):
            a.oval(i, j, 4, 2, GREEN[4])
    elif what == "barrow":
        shadow(a, 31, 57, 26, 4); wheel(a, 48, 47, 10, .3)
        a.line(3, 36, 46, 46, c=INK, t=5); a.line(3, 36, 46, 46, c=WOOD[6], t=3); a.line(17, 44, 14, 58, c=INK, t=5); a.line(17, 44, 14, 58, c=WOOD[5], t=3)
        a.poly([(13, 24), (45, 28), (40, 43), (18, 41)], WOOD[5], INK); a.line(14, 26, 44, 30, c=WOOD[8]); a.line(17, 34, 42, 37, c=WOOD[3])
        a.poly([(16, 24), (24, 15), (33, 18), (42, 27)], EARTH[4], INK); a.line(22, 18, 30, 20, c=EARTH[7], t=2)
    elif what == "spades":
        a.poly([(6, 57), (18, 46), (34, 42), (50, 48), (58, 57), (44, 60), (18, 60)], EARTH[3], INK); a.line(18, 48, 34, 44, 47, 49, c=EARTH[6], t=2)
        for i, j, t in ((24, 6, -4), (40, 10, 5)):
            a.line(i, j, i - t, 47, c=INK, t=5); a.line(i, j, i - t, 47, c=WOOD[7], t=3)
        a.line(18, 6, 30, 6, c=INK, t=5); a.line(19, 6, 29, 6, c=WOOD[6], t=3); a.poly([(28, 12), (40, 7), (53, 15), (40, 12)], IRON[6], INK)
        a.poly([(22, 40), (33, 40), (31, 50), (24, 50)], IRON[6], INK)
    elif what == "heap":
        shadow(a, 32, 56, 27, 5)
        a.poly([(5, 57), (13, 44), (26, 35), (39, 36), (52, 46), (59, 57), (32, 60)], EARTH[2], INK)
        for i, j, c in ((17, 49, EARTH[5]), (40, 44, EARTH[5]), (30, 52, EARTH[1]), (48, 54, GREEN[4])):
            a.oval(i, j, 6, 3, c)
        a.line(20, 45, 33, 40, c=INK, t=5); a.line(20, 45, 33, 40, c=LINEN[7], t=3); a.oval(20, 46, 3, 3, LINEN[7], INK); a.oval(34, 40, 3, 3, LINEN[7], INK)
        a.poly([(40, 47), (51, 44), (50, 53), (42, 54)], RED[4], INK); a.line(42, 48, 49, 46, c=RED[6]); a.oval(28, 53, 5, 3, STONE[6], INK)
    elif what == "ashes":
        a.oval(32, 47, 23, 11, EARTH[1])
        for k in range(10):
            t = k * math.tau / 10
            a.oval(32 + 21 * math.cos(t), 47 + 10 * math.sin(t), 5, 4, STONE[3 + k % 3], INK)
        a.oval(32, 47, 14, 6, STONE[4]); a.oval(30, 46, 8, 3, STONE[6]); a.line(20, 50, 41, 43, c=INK, t=5); a.line(21, 50, 40, 43, c=WOOD[1], t=3)
    elif what == "thorn":
        shadow(a, 32, 56, 25, 5)
        for x, y, r in ((18, 46, 12), (45, 46, 13), (31, 38, 15), (24, 50, 10), (39, 51, 10)):
            a.oval(x, y, r, r * .75, MOSS[2], INK)
        rng = np.random.default_rng(8)
        for _ in range(95):
            t, r = rng.random() * math.tau, rng.random() ** .5
            i, j = 32 + 24 * r * math.cos(t), 45 + 14 * r * math.sin(t)
            a.line(i, j, i + 2, j - 2, c=MOSS[int(3 + (58 - j) / 6)], t=2)
        for i, j in ((21, 41), (36, 33), (48, 45), (30, 49)):
            a.dot(i, j, RED[6])
    elif what == "bundle":
        shadow(a, 32, 56, 27, 4)
        a.poly([(5, 47), (9, 40), (53, 36), (59, 43), (56, 54), (11, 57)], LINEN[4], INK); a.line(10, 43, 53, 39, c=LINEN[6], t=2); a.line(9, 52, 55, 49, c=LINEN[2], t=2)
        for i in (20, 41):
            a.line(i, 40, i + 3, 55, c=RED[3], t=3)
        a.oval(57, 47, 4, 7, LINEN[6], INK); a.oval(57, 47, 1, 3, LINEN[3])
    elif what == "poles":                    # a tent that is going up
        shadow(a, 32, 57, 28, 4)
        for i in (8, 52):
            a.line(i, 57, 32 + (i - 30) * .7, 13, c=INK, t=4); a.line(i, 57, 32 + (i - 30) * .7, 13, c=WOOD[6], t=2); a.line(i + 9 * (1 if i < 30 else -1), 57, 32 + (i - 30) * .7, 13, c=INK, t=4); a.line(i + 9 * (1 if i < 30 else -1), 57, 32 + (i - 30) * .7, 13, c=WOOD[5], t=2)
        a.line(12, 14, 53, 14, c=INK, t=5); a.line(12, 14, 53, 14, c=WOOD[7], t=3)
        a.poly([(18, 14), (38, 14), (41, 47), (33, 52), (25, 46), (13, 50)], LINEN[5], INK); a.line(22, 18, 19, 44, c=LINEN[7], t=2); a.line(33, 18, 35, 46, c=LINEN[3], t=2)
    elif what == "grindstone":
        shadow(a, 32, 57, 22, 4)
        for i in (12, 48):
            a.line(i, 58, 32 + (i - 30) * .5, 34, c=INK, t=5); a.line(i, 58, 32 + (i - 30) * .5, 34, c=WOOD[6], t=3)
        a.oval(32, 32, 16, 16, STONE[5], INK); a.oval(32, 32, 13, 13, None, STONE[7]); a.oval(32, 32, 3, 3, IRON[4], INK); a.line(32, 32, 50, 38, 50, 46, c=IRON[7], t=2); a.box(16, 47, 33, 6, WOOD[5], INK)
    return a


def blot(w, h, seed, grow=.62, edge=.33):
    """A ragged round patch, from 1 in the middle to 0 outside."""
    rng = np.random.default_rng(seed)
    y, x = np.mgrid[0:h, 0:w].astype(float)
    d = np.hypot((x - w / 2) / (w / 2), (y - h / 2) / (h / 2)) + smooth(rng, w, h, w // 9, h // 9) * .13
    return np.clip((grow + edge / 2 - d) / edge, 0, 1)


def under(tone, ramp, alpha):
    p = ink(tone, ramp); p[..., 3] = np.clip(alpha * 255, 0, 255)
    a = Art(p.shape[1], p.shape[0], 2); a.image = Image.fromarray(p, "RGBA"); a.pen = ImageDraw.Draw(a.image)
    return a


def ground(what, seed=3):
    rng = np.random.default_rng(seed)
    n = smooth(rng, 64, 64, 6, 4)
    a = Art(64, 64, seed)
    if what in ("puddle", "pool"):
        m = blot(64, 64, 4 if what == "puddle" else 11, .55 if what == "puddle" else .8, .1)
        m[:12] = m[52:] = 0
        big = Image.fromarray((m * 255).astype("uint8")).resize((64, 40)); m = np.zeros((64, 64)); m[14:54] = np.array(big) / 255
        rim = np.array(Image.fromarray(((m > .4) * 255).astype("uint8")).filter(ImageFilter.MaxFilter(5))) > 0
        a = under(np.where(m > .4, 2.4 + n * .5, 1.6), EARTH, rim * .85)
        p = np.array(a.image); wet = m > .4
        p[wet] = np.array(Image.fromarray(ink(1.7 + n * .5, BLUE), "RGBA"))[wet]; p[wet, 3] = 225
        a.image = Image.fromarray(p, "RGBA"); a.pen = ImageDraw.Draw(a.image)
        a.line(23, 30, 34, 29, c=BLUE[5], t=2); a.line(36, 36, 41, 36, c=BLUE[4])
    elif what in ("ruts", "ruts_down"):
        y, x = np.mgrid[0:64, 0:64].astype(float)
        u, v = (y, x) if what == "ruts" else (x, y)
        t = np.zeros((64, 64)); lit = np.zeros((64, 64))
        for c in (18, 44):
            d = u - c - 2 * np.sin(v / 64 * math.tau)
            t += np.clip(1 - np.abs(d) / 4, 0, 1); lit += np.clip(1 - np.abs(d - 5) / 2, 0, 1)
        p = ink(1.5 + n * .5, EARTH); p[..., 3] = np.clip(t * 200, 0, 170)
        q = lit > .4; p[q] = (*ink(np.full((1, 1), 6.2), EARTH)[0, 0][:3], 120)
        a.image = Image.fromarray(p, "RGBA")
    elif what == "prints":
        for i, j in ((14, 58), (26, 48), (18, 36), (31, 27), (24, 14), (40, 52), (47, 40), (43, 26), (52, 14)):
            a.oval(i, j, 3, 4, (22, 13, 14, 130)); a.oval(i, j + 5, 2, 2, (22, 13, 14, 130)); a.line(i - 2, j + 8, i + 2, j + 8, c=(140, 104, 82, 110))
    elif what in ("tuft", "grass"):
        for k in range(26 if what == "tuft" else 60):
            i = int(rng.integers(14, 50) if what == "tuft" else rng.integers(4, 60)); j = int(rng.integers(44, 54) if what == "tuft" else rng.integers(22, 60)); h = int(rng.integers(8, 20))
            a.line(i, j, i + int(rng.integers(-4, 5)), j - h, c=MOSS[int(rng.integers(3, 8))], t=2 if k % 3 else 1)
    elif what == "stones":
        for i, j, r in ((14, 22, 4), (24, 34, 6), (42, 26, 5), (35, 48, 4), (50, 44, 6), (17, 50, 3)):
            a.oval(i, j, r, r * .7, STONE[4], INK); a.line(i - r // 2, j - 1, i + 1, j - 2, c=STONE[7])
    elif what in ("chips", "straw", "sticks"):
        c = {"chips": WOOD, "straw": THATCH["fresh"], "sticks": WOOD}[what]
        for k in range({"chips": 46, "straw": 70, "sticks": 9}[what]):
            i, j = rng.normal(32, 13), rng.normal(36, 9); t = rng.random() * math.pi; r = {"chips": 2, "straw": 5, "sticks": 10}[what]
            a.line(i, j, i + r * math.cos(t), j + r * .6 * math.sin(t), c=c[int(rng.integers(4, 8)) if what != "sticks" else 3], t=1 if what == "straw" else 2)
    elif what == "mud":
        a = under(3.3 + n * .9, EARTH, (blot(64, 64, 21, .8, .3) > rng.random((64, 64))) * .75)
    return a


def bank(k):
    """A swell of the ground: the slope to the light is brighter and the
    one away from it dark, and coarse grass hangs over the drop."""
    w, h = 256, 128
    rng = np.random.default_rng(70 + k)
    y, x = np.mgrid[0:h, 0:w].astype(float)
    rise = np.zeros((h, w))
    for _ in range(3 + k % 2):
        i, j = rng.uniform(74, w - 74), rng.uniform(46, h - 50); r, s = rng.uniform(42, 66), rng.uniform(22, 34)
        rise = np.maximum(rise, 1 - np.hypot((x - i) / r, (y - j) / s))
    rise = rise + smooth(rng, w, h, 14, 9) * .06
    top = np.clip((rise - .16) * 2.4, 0, 1)
    dy = np.gradient(top, axis=0) * 26; dx = np.gradient(top, axis=1) * 40
    slope = dy * .85 + dx * .5          # rising away from the light: lit
    p = np.zeros((h, w, 4)); lit = slope > 0
    p[lit, :3] = (128, 126, 78); p[~lit, :3] = (10, 9, 16)
    dither = rng.random((h, w)) * .5 - .1
    p[..., 3] = np.clip(np.where(lit, slope * 80, -slope * 215) * (1 + dither) // 18 * 18, 0, 150)
    a = Art(w, h, k); a.image = Image.fromarray(p.astype("uint8"), "RGBA"); a.pen = ImageDraw.Draw(a.image)
    foot = np.argwhere((slope < -.38) & (rng.random((h, w)) < .05))
    for j, i in foot:
        a.line(int(i), int(j), int(i) + int(rng.integers(-2, 3)), int(j) - int(rng.integers(4, 9)), c=MOSS[int(rng.integers(3, 7))], t=2)
    for j, i in np.argwhere((slope < -.5) & (rng.random((h, w)) < .0025)):
        a.oval(int(i), int(j) + 2, 4, 3, STONE[4], INK); a.line(int(i) - 1, int(j) + 1, int(i) + 1, int(j) + 1, c=STONE[7])
    return a


def works(what):
    a = Art(64, 64, 6)
    if what.startswith("timber"):
        shadow(a, 32, 57, 30, 4)
        rows = ((2, 53, 58), (4, 44, 56), (1, 35, 56), (6, 26, 52), (4, 17, 54)) if what == "timber" else ((2, 53, 58), (4, 44, 56))
        for k, (x, y, w) in enumerate(rows):
            log(a, x, y, w - 2, 5, 5 + (k % 2))
    elif what == "trestle":
        shadow(a, 32, 57, 28, 4)
        for i in (14, 46):
            a.line(i - 8, 58, i + 6, 36, c=INK, t=5); a.line(i - 8, 58, i + 6, 36, c=WOOD[5], t=3); a.line(i + 8, 58, i - 6, 36, c=INK, t=5); a.line(i + 8, 58, i - 6, 36, c=WOOD[6], t=3)
        log(a, 4, 36, 44, 5, 6); a.poly([(47, 31), (62, 36), (47, 41)], WOOD[8], INK)
        for i, j in ((50, 56), (56, 58), (44, 59), (53, 52)):
            a.line(i, j, i + 4, j - 2, c=WOOD[8], t=2)
    elif what == "trench":
        a.poly([(0, 34), (64, 34), (64, 50), (0, 50)], EARTH[1]); a.line(0, 34, 63, 34, c=INK, t=2); a.line(0, 37, 63, 37, c=EARTH[0], t=3); a.line(0, 50, 63, 50, c=EARTH[5], t=2)
        for i in range(-2, 64, 9):
            a.oval(i + 4, 56, 7, 4, EARTH[4 + i % 2], EARTH[2]); a.line(i + 1, 54, i + 6, 54, c=EARTH[7])
    elif what == "trench_down":
        a.poly([(24, 0), (40, 0), (40, 64), (24, 64)], EARTH[1]); a.line(24, 0, 24, 63, c=INK, t=2); a.line(28, 0, 28, 63, c=EARTH[0], t=3)
        for j in range(0, 64, 9):
            a.oval(46, j + 4, 5, 5, EARTH[4 + j % 2], EARTH[2]); a.line(43, j + 2, 48, j + 2, c=EARTH[7])
    elif what in ("set", "set_down"):
        a = works("trench" if what == "set" else "trench_down")
        for i, h in (((8, 14), (24, 20), (41, 26)) if what == "set" else ((32, 6), (32, 30))):
            a.poly([(i - 5, 48 + (h - 14 if what != "set" else 0)), (i - 5, h + 8), (i, h), (i + 5, h + 8), (i + 5, 48 + (h - 14 if what != "set" else 0))], WOOD[5], INK)
            a.line(i - 2, h + 9, i - 2, 44 + (h - 14 if what != "set" else 0), c=WOOD[8], t=2); a.poly([(i - 4, h + 8), (i, h + 1), (i + 4, h + 8)], WOOD[8])
    elif what == "pole":                    # over the shoulder of whoever has it
        a.line(2, 24, 62, 17, c=INK, t=9); a.line(2, 24, 61, 17, c=WOOD[5], t=7); a.line(2, 22, 61, 15, c=WOOD[7], t=2); a.oval(4, 24, 3, 4, WOOD[8], INK)
    return a


def trodden(_kind):
    """Four by four tiles of ground that a camp has walked bare, in the
    colours of the moor, joining on every side."""
    side, soil = 128, moor.SOIL
    tones = [bytes.fromhex(c[1:]) for c in (soil[1], soil[2], soil[2], soil[3], soil[3], soil[4])]
    r = Random(4300)
    broad, fine = moor.noise(r, (side, side), 40), moor.noise(r, (side, side), 8)
    dice = r.randrange(1 << 30)
    grit = [[r.uniform(-.8, .8) for _ in range(side)] for _ in range(side)]
    im = Image.new("RGB", (side * 3, side * 3))
    d = ImageDraw.Draw(im)
    for y in range(side * 3):
        for x in range(side * 3):
            u, v = x % side, y % side
            t = 2.6 + 1.3 * broad(u, v) + .9 * fine(u, v) + grit[v][u]
            im.putpixel((x, y), tuple(tones[max(0, min(5, int(t)))]))
    for oy in (0, side, 2 * side):
        for ox in (0, side, 2 * side):
            m = Random(dice)
            for _ in range(150):
                x, y, what, w = ox + m.randrange(side), oy + m.randrange(side), m.random(), m.randint(2, 5)
                if what < .4:                       # scuffs
                    d.line((x, y, x + w, y), soil[m.choice([1, 1, 4, 5])])
                elif what < .62:                    # a heel, the light on its rim
                    d.line((x, y, x + 1, y), soil[0]); d.line((x, y + 1, x + 2, y + 1), soil[1]); d.line((x, y + 2, x + 2, y + 2), soil[4])
                elif what < .82:                    # a pebble trodden in
                    d.line((x, y, x + 1, y), moor.STONE[m.randint(5, 7)]); d.line((x, y + 1, x + 2, y + 1), moor.STONE[2])
                else:                               # grass that has not given up
                    moor.tuft(d, m, x, y, m.randint(3, 6), 3)
    return im.crop((side, side, side * 2, side * 2))


def main():
    moor.ground(["trodden"], trodden).save(OUT / "trodden.png")
    moor.ground_corners(["trodden"], trodden).save(OUT / "trodden_corners.png")
    strip([clutter(w).image for w in CLUTTER]).save(OUT / "clutter.png")
    strip([ground(w).image for w in GROUND]).save(OUT / "ground.png")
    strip([bank(k).image for k in range(BANKS)]).save(OUT / "banks.png")
    strip([works(w).image for w in WORKS]).save(OUT / "works.png")


if __name__ == "__main__":
    main()
