"""Those who walk beside the looter: the hired hands, Maelis and the three
Whisperers, in the manner of `heroes.py`.

`ALL` holds what has the usual beats (rest, rest, blow, fallen). `POSED`
holds the Whisperers, whose four frames are still, speaking, kneeling and
watching.
"""
import math

import numpy as np
from PIL import Image

import heroes
from folk import MAN, WOMAN, coat, cloak, face, legs, mail
from heroes import (Fig, FIRE, FIRES, GOLD, HEX, arm, belt, bracer, chest, closed, fist_at, fore, hang, held, keys, leg, neck,
                    shoe)


def blowing():
    return heroes.KIT.strike


def serpent_shield(f, x=17, y=37):
    """Black hide in a bronze rim, with a serpent on it."""
    f.lump("rim", x, y, 10.2, 11, "gold", bias=-.08)
    f.lump("face", x + .2, y, 8.4, 9.2, "black", bias=.04)
    f.art(x - 4, y - 7, """
..bcdde..
.bcd.dee.
.bc...kd.
.bcd.....
..bccd...
....ccd..
.....cdd.
......cd.
.b...bcd.
.bccccd..
..bbcc...
""", {**GOLD, "k": HEX["red"][5]}, "snake")
    for k in range(10):
        a = k * math.pi / 5 + .2
        f.dot(round(x + 9.2 * math.cos(a)), round(y + 10 * math.sin(a)), HEX["gold"][4 if k in (1, 2, 3, 4) else 7])


def man_at_arms():
    """Paid by the week, and has lived through several."""
    f = Fig(201)
    # The crest first: horsehair, down the back.
    for pts, b in (([(31, 3, 1.6), (24, 2.6, 2.4), (18.6, 6.6, 2.7), (15.4, 13, 2.2), (13.6, 20, .4)], -.06),
                   ([(33, 2.6, 1.4), (26, 1.8, 1.9), (20.6, 4.4, 1.9), (17.6, 10, 1.6), (17, 16, .3)], .08)):
        f.lock("mane", pts, "red", bias=b)
    leg(f, "farleg", (35.4, 38), (40.4, 47), (41, 56), "leather", .94, .0)
    leg(f, "leg", (27, 38), (22, 47), (18.6, 56), "leather", 1., -.06)
    for p, x, b in (("farboot", 41.2, .0), ("boot", 18.6, -.08)):
        shoe(f, p, x, 58, "leather", b, 6.4)
        f.limb(p + "g", [(x + .4, 48.4, 3.2), (x + .6, 52, 2.9), (x, 56.4, 2.2)], "steel", (p,), bias=b - .06)
        f.stroke([(x + 1.2, 48), (x + .8, 56)], .22, .4, p + "g")
        f.lump(p + "k", x + .6, 47.4, 2.8, 2.4, "gold", bias=b)
    coat(f, "iron", 1.08, .04, skirt="iron", long=45)
    mail(f, 22, 41, 20, 46, "skirt"); mail(f, 22, 41, 19, 37)
    f.cloth("kilt", [(28, 37), (27.4, 44), (27, 51)], [(35.6, 37), (37, 44), (36, 50)], "red", 2.6, .1, bias=.0, hem="gold")
    f.limb("plate", [(30.4, 21, 5.8), (31, 25, 7), (31.2, 29.6, 5.4)], "steel", (), bias=-.14, gain=.92)
    f.swell("plate", 27.4, 24, 4, 3.6, .1, -.04); f.swell("plate", 35.2, 24, 3.6, 3.6, -.1, .04)
    f.stroke([(31.6, 20), (31.4, 33)], -.3, .4, "plate"); f.stroke([(25, 27.4), (31, 29), (37.4, 27.2)], -.3, .45, "plate")
    belt(f, [(23.4, 35.4, 1.6), (31, 37.4, 1.8), (39, 35.4, 1.5)], studs=((27, 37), (36, 37)))
    f.art(30, 36, "bcd\nckd\ncde", {**GOLD, "k": "1f0d0c"})
    fore(f, (39.8, 21.8), (46.8, 26.6), (45.2, 31.2), "skin", 1.02, cuff="steel", r=2.5, cbias=-.12)
    f.lump("spaul", 40, 21, 4, 3.6, "steel", .4, bias=-.06); f.stroke([(37, 23), (43, 23)], -.3, .4, "spaul")
    held(f, "sword")
    closed(f, "leather")
    arm(f, "arm", (20.4, 22.4), (14.8, 30), (17.4, 37.4), "skin", 1.14)
    f.lump("spauln", 20, 21.6, 4.7, 4.2, "steel", -.4, bias=-.18); f.stroke([(16, 23.6), (24, 24.2)], -.3, .45, "spauln")
    serpent_shield(f)
    neck(f, "skin", w=1.1)
    face(f, 29, 6, "skin")
    f.art(29, 13, "..hhkkhH.\n...hHHHJ.\n....hHJ..", {"h": HEX["auburn"][1], "H": HEX["auburn"][2], "J": HEX["auburn"][4], "k": "1a0c10"}, "beard")
    f.art(25, 1, """
......RSS......
....234S556....
...22345S666...
..2233445S666..
.122334455S666.
.bccccddddeeee.
.1233.....46...
.1233.....46...
.1233......4...
.1223..........
.1123..........
..1233.........
..1123.........
...112.........
""", {**keys("steel"), **GOLD, "R": HEX["red"][3], "S": HEX["red"][5]}, "helm")
    return f


def torchbearer():
    """Fourteen or so. Says sixteen. Holds the light up all the same."""
    f = Fig(203)
    # Spare brands in a sling.
    for x0, y0, x1, y1, b in ((20, 34, 10, 14, -.08), (22, 33, 14.6, 11.4, .0), (23, 32, 19, 10.4, .06)):
        f.limb("stick", [(x0, y0, 1.1), (x1, y1, 1.1)], "leather", (), bias=b)
        f.limb("wad", [(x1 + .5, y1 + 2.6, 1.9), (x1 - .4, y1 - .6, 2.2)], "bone", (), bias=b - .12)
        f.stroke([(x1 - 1.6, y1 + 1.4), (x1 + 2.2, y1 + .6)], -.3, .4, "wad")
    legs(f, "leather", "leather", cuff="fur", size=.82, bias=-.10)
    coat(f, "blue", .92, .02, hem="gold", long=45)
    f.stroke([(31.6, 23), (31.4, 36)], -.32, .45, "body")
    f.limb("strap", [(24.6, 20, 1.1), (30, 28, 1.2), (36.6, 35, 1.1)], "leather", (), bias=.12)
    belt(f, [(24.8, 35.4, 1.4), (31, 37.2, 1.5), (37.6, 35.4, 1.4)], studs=((31, 37),))
    f.lump("purse", 26, 40.6, 2.8, 3, "leather", bias=.06); f.stroke([(23.8, 39), (28.6, 39)], .34, .45, "purse")
    f.dot(26, 41, HEX["gold"][6])
    if blowing():
        fore(f, (38.6, 22), (46, 27), (45.2, 31), "blue", .84, bias=.04)
        x, y = fist_at()
        f.limb("cuff", [(x - 6, y + .6, 2.2), (x - 3.4, y + .4, 2.1)], "gold", (), bias=-.06)
        held(f, "torch")
        closed(f, "skin")
    else:
        # The light carried over his head, out of his own eyes.
        f.limb("far", [(38.6, 22, 3.3), (43.6, 25.4, 2.6), (47, 21, 2)], "blue", ("body",), bias=.06)
        f.stroke([(41.8, 23), (43.6, 27)], -.24, .4, "far")
        f.limb("cuff", [(46, 22.4, 2.2), (47, 20.8, 2.2)], "gold", ("far",), bias=-.06)
        f.limb("haft", [(46.6, 25, .95), (48.8, 14.6, .95)], "leather", bias=.12)
        f.limb("wad", [(48.6, 15.6, 1.7), (49, 12.8, 2.1)], "fur", bias=.06)
        f.art(44, 1, FIRE, FIRES, "fire", True)
        f.lump("fist", 47.6, 19, 2.5, 2.3, "skin", bias=.08)
        for k in (-1, .2, 1.3):
            f.stroke([(47.4, 19 + k), (50, 19.2 + k)], -.3, .3, "fist")
    arm(f, "arm", (21.8, 22.8), (16.8, 30.4), (18.4, 37.4), "blue", .88)
    f.limb("cuffn", [(17.6, 34.8, 2.2), (18.4, 37, 2)], "gold", ("arm",), bias=-.10)
    hang(f, 19, 39.8, "skin")
    f.limb("scarf", [(25.6, 20.2, 2.2), (31.2, 21.8, 2.1), (36.6, 20, 1.9)], "gold", (), bias=-.16)
    neck(f, "skin", w=.86)
    f.art(25, 2, """
....h.HJ.J....
..hhHHJJHJJj..
.hhHJHJJHJJJj.
hhHJHHJJJHJJJj
.hHHJHJHJJ5J6.
.hhHH34H4556..
hhHJ2334455 66.
.hHH2kkk4kkk5.
.hh32kww4kww6.
..h433445556 6
...2233455566.
....12233556..
....11223kk5..
.....1122345..
......112234..
.......1223...
""".replace(" ", ""), {**keys("skin"), "h": HEX["auburn"][0], "H": HEX["leather"][2], "J": HEX["leather"][3], "j": HEX["leather"][5],
      "k": "1a0c10", "w": "ece0c4"}, "head")
    return f


def porter():
    """Whatever you find, it is heavier than it looked."""
    f = Fig(205)
    f.limb("roll", [(5, 7.6, 3.6), (13, 6.4, 3.8), (22, 7.4, 3.6)], "red", (), bias=-.02)
    for x in (9, 17):
        f.stroke([(x, 3), (x + .6, 10.6)], -.44, .7, "roll")
    f.lump("rollend", 5, 7.8, 2.2, 3.4, "red", bias=.10); f.dot(5, 8, HEX["red"][1])
    f.poly("pack", [(4, 11), (24, 11), (23, 41), (7, 41)], "leather", lambda X, Y: .52 + .012 * (X - 14) - .008 * (Y - 26), ())
    L = HEX["leather"]                                           # wicker, over and under the stakes
    for j in range(13, 41):
        for i in range(6, 24):
            over = (i // 3 + j // 2) % 2
            c = (5 if over else 3) - (j % 2) - (i < 10) + (i > 19 and over)
            f.dot(i, j, L[c], "pack")
    for j in (20, 30):
        f.limb("hoop", [(4.6, j, .8), (23.6, j, .8)], "fur", (), bias=.06, line=1)
    f.limb("rimp", [(4, 11.6, 1.2), (24, 11.6, 1.2)], "fur", (), bias=.10)
    f.lump("pot", 8.6, 36, 4.4, 4, "iron", bias=.12); f.limb("potr", [(4.6, 33.4, .9), (12.4, 33.4, .9)], "iron", (), bias=.26)
    legs(f, "moss", "leather", cuff="fur", size=1., bias=-.02)
    chest(f, "umber", w=1.1)
    f.limb("vest", [(25, 21, 3.4), (24.8, 28, 3.6), (25.6, 35, 3)], "bone", (), bias=-.14); f.limb("vestf", [(38, 21, 2.4), (38.2, 28, 2.4), (37, 35, 2.4)], "bone", (), bias=-.02)
    f.cloth("skirt", [(24, 36), (22, 42), (22, 47)], [(38, 36), (40, 42), (40, 46)], "bone", 4, .1, bias=-.10, ragged=.12)
    f.limb("sash", [(23.4, 35, 2), (31, 37, 2.2), (38.8, 35, 1.9)], "red", (), bias=-.02); f.stroke([(24, 36), (31, 38), (38, 36)], -.24, .4, "sash")
    f.cloth("tails", [(33, 38), (33.4, 43), (32, 49)], [(36.6, 38), (38, 43), (36.4, 48)], "red", 1.4, .2, bias=.02, ragged=.2)
    f.limb("strap", [(24.4, 19.6, 1.5), (25.8, 26, 1.5), (24, 33, 1.3)], "leather", (), bias=.10); f.limb("strapf", [(37, 19.6, 1.3), (37.4, 26, 1.3), (38, 32, 1.1)], "leather", (), bias=.16)
    fore(f, (40, 21.8), (47, 26.6), (45.2, 31.2), "umber", 1.1, cuff="leather", r=2.4, bias=.05)
    x, y = fist_at()
    if blowing():
        f.limb("club", [(x - 5, y - 3, 1), (x + 5, y + 5, 1.7), (x + 10, y + 10, 3)], "fur", bias=.06)
        knots = ((x + 8, y + 7), (x + 11, y + 11), (x + 9, y + 11))
    else:
        f.limb("club", [(x - .4, y + 7, 1), (x + .6, y - 7, 1.6), (x + 1.4, y - 15, 3.1)], "fur", bias=.06)
        knots = ((x, y - 14), (x + 3, y - 16), (x + 1, y - 10))
    for a, b in knots:
        f.shade(a, b, 1.2, 1.2, -.36, 0, "club"); f.dot(a + 1, b - 1, HEX["fur"][7])
    closed(f, "umber", bias=.06)
    arm(f, "arm", (20, 22.2), (14.4, 29), (22, 26), "umber", 1.2, bias=.03)
    f.lump("hand", 23.6, 25.4, 2.6, 2.5, "umber", .1, bias=.06)     # a thumb under the strap
    f.stroke([(22.6, 25), (25.6, 25.4)], -.3, .3, "hand"); f.stroke([(22.6, 26.6), (25.4, 26.8)], -.3, .3, "hand")
    f.limb("band", [(13.6, 27.6, 2.6), (15.8, 28.6, 2.6)], "gold", ("arm",), bias=-.10)
    neck(f, "umber", w=1.2)
    face(f, 29, 6, "umber")
    f.art(29, 13, "..h.kkhh.\n..hhhhhh.\n...hhh...", {"h": HEX["hair"][1], "k": "100608"}, "beard")
    f.art(24, 1, """
.....334455....
...3344455566..
..233444555666.
.22334455556667
.12233444555667
.11kkkkkkkkkkk.
2233...........
23.33..........
3..23..........
.2.3...........
.3.............
""", {**keys("red"), "k": HEX["red"][1]}, "cloth")
    f.dot(28, 12, HEX["gold"][6]); f.dot(28, 13, HEX["gold"][4])
    return f


def hireling():
    """Knows who is sober, who is brave and who owes money."""
    f = Fig(207)
    f.lump("pack", 15, 27, 8.6, 11.6, "leather", .06, bias=-.06)
    f.stroke([(7, 24), (23, 25)], -.34, .5, "pack"); f.stroke([(7, 31), (23, 32)], -.34, .5, "pack")
    f.limb("roll", [(7.4, 15.4, 3), (14, 14, 3.2), (21, 14.6, 3)], "red", (), bias=-.06); f.lump("rollend", 7.4, 15.6, 1.8, 2.8, "red", bias=.08)
    f.limb("axeh", [(5.4, 42, .8), (12, 26, .8)], "leather", (), bias=.14)
    f.poly("axe", [(3, 36.6), (9.6, 38), (7.4, 44.6), (1.8, 42.6)], "steel", lambda X, Y: .36 + .03 * (X - 3) + .03 * (Y - 38))
    f.fur("cloak", [(20, 25, 5), (16.6, 34, 5.6), (15, 43, 5.4), (14.6, 49, 4.6)], "fur", ang=1.75, spread=.3, length=5, w=1.1, bias=-.08)
    legs(f, "black", "leather", cuff="fur", bias=.08)
    coat(f, "leather", 1.06, -.02, long=48)
    f.stroke([(31.6, 24), (31.4, 36)], -.34, .45, "body")
    f.limb("strap", [(24.8, 22, 1.2), (31, 29, 1.3), (38, 35.4, 1.2)], "fur", (), bias=.16)
    belt(f, [(24, 35.4, 1.6), (31, 37.4, 1.8), (38.6, 35.4, 1.6)], studs=((27, 37), (35, 37)))
    f.art(30, 36, "bcd\nckd\ncde", {**GOLD, "k": "1f0d0c"})
    f.lump("purse", 35.6, 42, 3, 3.4, "leather", bias=.12); f.stroke([(33, 40), (38, 40)], .4, .5, "purse"); f.dot(36, 43, HEX["gold"][6]); f.dot(35, 42, HEX["gold"][5])
    for k, y in enumerate((39, 41, 43, 45)):                     # tallies: one for each man out
        f.dot(27, y, HEX["bone"][6 - k % 2]); f.dot(28, y, HEX["bone"][4])
    fore(f, (39.6, 21.8), (46.6, 26.6), (45.2, 31.2), "leather", .98, cuff="fur", r=2.5, bias=.04, cbias=.10)
    held(f, "torch")
    closed(f, "tan", bias=.04)
    arm(f, "arm", (20.6, 23), (15.6, 30.6), (21, 36.6), "leather", 1.04, bias=-.02)
    f.limb("cuffn", [(18.6, 34.4, 2.6), (20.6, 36.2, 2.3)], "fur", ("arm",), bias=.08)
    f.lump("hand", 22.6, 37.4, 2.3, 2, "tan", .2)
    f.fur("mantle", [(18.6, 24.4, 3), (24, 21, 3.4), (31, 22.6, 2.6)], "fur", ang=1.7, spread=.45, length=4.6, w=1, bias=-.08)
    f.fur("mantlef", [(35, 22.4, 2.6), (41, 22.6, 3)], "fur", ang=1.3, spread=.45, length=4.4, w=1, bias=.02)
    neck(f, "tan")
    f.limb("hood", [(27.4, 17, 4.4), (26.8, 11, 5), (29.6, 7, 5)], "leather", (), bias=.06)
    f.limb("peak", [(26, 7, 3.4), (22, 9, 2), (19.6, 12, .5)], "leather", ("hood",), bias=.0)
    f.stroke([(24, 8), (23, 14), (24, 19)], -.28, .5, "hood")
    f.lump("dark", 31.6, 10, 4.6, 5.6, "black", bias=-.2)
    face(f, 29, 6, "tan")
    f.fur("brim", [(28.4, 14.6, 1.1), (28, 9, 1.2), (30, 5.4, 1.3), (35, 4.8, 1.2), (38, 6.4, .9)], "fur", ang=1.9, spread=.8, length=1.9, w=.8, bias=.24)
    f.art(29, 12, "..hkkkh..\n..hHHJJ..\n...hHJ...", {"h": HEX["auburn"][0], "H": HEX["auburn"][1], "J": HEX["auburn"][3], "k": "1a0c10"}, "beard")
    return f


HERS = """
....hHJJJJjj....
..hhHJJjjJjjjj..
.hhHJJjJJJjJjjj.
.hHJJaabcGdeejj.
.hHJJ44455G5jjj.
hhHJ344455566jj.
hhHJ344455566jJ.
hhJ33kkk45kk6jJ.
hhJ33%%%45%%6JJ.
hhHJ3344455 66JJ.
.hHJ3344456 6JjH.
.hHJJ33456 6JJJH.
hhHJJ234RS6JJjH.
hhHHJ1234566JJH.
.hhHHh12345hJJH.
.hhHHh.1123.HJJ.
"""


def maelis(chained, awake):
    """Heir of Corvanne: sold, chained and dreaming, and not beaten."""
    f = Fig(211)
    up = blowing()
    # Hair to the hip, in waves.
    for x, b, w in ((8, .06, 2.4), (12, .14, 2.8), (16, .10, 3), (20, .20, 2.8), (23.4, .14, 2.4)):
        k = (27 - x) / 19
        f.lock("mane", [(29.6 - 3 * k, 6 + 2 * k, 2), (26 - 5 * k, 13 + k, w), (24.6 - 9.6 * k, 20 + 2 * k, w), (26 - 11 * k, 27 + 2 * k, w * .95),
                        (23.6 - 14.6 * k, 34 + 2 * k, w * .8), (24 - 17 * k, 40 + 3 * k, .3)], "blond", bias=b, gain=.9)
    # Torn to the knee on the side she steps with.
    leg(f, "farleg", (34.6, 39), (39, 47.6), (39.4, 56), "skin", .78, .06)
    f.limb("farfoot", [(39.2, 56, 1.7), (40.4, 58.6, 1.8), (45, 59.6, 1)], "skin", ("farleg",), bias=.06)
    f.limb("anklet", [(37.6, 54.6, .8), (41, 54.8, .8)], "gold", (), bias=.05, line=1)
    f.cloth("train", [(25.6, 35), (19, 45), (8, 59.4)], [(36, 35), (37.6, 44), (33, 60)], "ivory", 4.2, .1, deep=.26, bias=.26, ragged=.10, sway=.5)
    f.cloth("gownf", [(31, 36), (32.4, 44), (31, 56)], [(37, 35.4), (39.8, 42), (39.6, 50)], "ivory", 2, .2, deep=.26, bias=.30, ragged=.2)
    f.limb("body", [(31, 20, 4.7), (31.2, 24, 5.7), (31.2, 30, 4), (31.2, 35.4, 5.6)], "ivory", (), bias=.10, gain=.9)
    f.limb("bare", [(27.4, 19.4, 2.3), (31.6, 20, 2.6), (35.6, 19.2, 2.1)], "skin", (), bias=.02)
    f.swell("body", 28.4, 24.4, 3.4, 3.1, 0, .0); f.swell("body", 34.6, 24.4, 3.1, 3.1, 0, .08)
    f.stroke([(26.4, 27.4), (31, 28.6), (36.4, 27.2)], -.26, .4, "body")
    f.stroke([(27, 32), (30, 30.4)], -.2, .35, "body"); f.stroke([(33, 33), (35.6, 30.8)], -.2, .35, "body")
    f.limb("girdle", [(25.8, 34, 1.2), (31.4, 36.4, 1.5), (37, 34, 1.2)], "gold", (), bias=.02)
    f.art(30, 35, ".cd.\nbGWe\ncgGe\n.de.", {**GOLD, "g": HEX["ghost"][3], "G": HEX["ghost"][4], "W": HEX["ghost"][6]})
    f.limb("tail", [(31.6, 39, .8), (31, 46, .8), (30.6, 51, .5)], "gold", (), bias=.05, line=1)
    f.limb("neck", [(32.2, 14, 1.7), (31.6, 19.6, 2.1)], "skin", (), bias=-.12)
    f.dot(31, 21, HEX["gold"][5]); f.dot(32, 22, HEX["ghost"][5]); f.dot(33, 21, HEX["gold"][6]); f.dot(30, 20, HEX["gold"][4]); f.dot(34, 20, HEX["gold"][6])
    # Arms: held out limp in sleep, open when she wakes, up when she fights it.
    if up:
        el, wr = (45, 21.6), (49.4, 13.4)
    elif awake:
        el, wr = (43.6, 28.4), (50, 26)
    else:
        el, wr = (43, 28.6), (48.6, 31.4)
    f.limb("far", [(37.4, 21, 2.3), (*el, 1.7), (*wr, 1.2)], "skin", ("bare",), bias=.05)
    f.swell("far", 39.4, 23, 2.6, 1.9, .7, .12)
    f.limb("ring", [(39.4, 24.6, 1.9), (40.8, 25.4, 1.8)] if not up else [(40.4, 21, 2.1), (41.8, 21.2, 2)], "gold", ("far",), bias=.04)
    if up:
        f.art(round(wr[0]) - 2, round(wr[1]) - 7, "...5.6\n.4.5.6\n.45566\n6.4566\n.45566\n..456.\n..45..", keys("skin"), "palm")
    elif awake:
        f.art(round(wr[0]) - 1, round(wr[1]) - 3, "...5...\n..5..6.\n455..66\n4556666\n.45566.", keys("skin"), "palm")
    else:
        f.art(round(wr[0]) - 1, round(wr[1]) - 1, "4556..\n45566.\n.45.66\n.4.5.6\n..4.5.", keys("skin"), "palm")
    near = (18.6, 38.4)
    f.limb("arm", [(24.4, 21.6, 2.6), (20, 30, 1.9), (*near, 1.3)], "skin", ("body",), bias=-.04)
    f.swell("arm", 23, 24.4, 2.4, 2, 1.1, .08)
    f.limb("ringn", [(21, 26, 2.1), (22.8, 26.8, 2.1)], "gold", ("arm",), bias=-.04)
    f.art(16, 39, ".345.\n34556\n3.455\n3.4.5\n..4.5", keys("skin"), "hand")
    # A lock over the near shoulder, over arm and gown.
    f.lock("lockn", [(27, 13, 1.8), (25.6, 20, 2), (26.6, 27, 1.6), (25.4, 33, .3)], "blond", bias=.10)
    f.lock("lockf", [(37.4, 13, 1.3), (38, 19, 1.4), (37, 25, .3)], "blond", bias=.16)
    if chained:
        far = (el[0] * .22 + wr[0] * .78, el[1] * .22 + wr[1] * .78)
        f.limb("iron", [(17.4, 36.4, 1.7), (20.4, 37, 1.7)], "steel", (), bias=-.08)
        a = math.atan2(wr[1] - el[1], wr[0] - el[0]) + math.pi / 2
        f.limb("ironf", [(far[0] - 1.5 * math.cos(a), far[1] - 1.5 * math.sin(a), 1.6), (far[0] + 1.5 * math.cos(a), far[1] + 1.5 * math.sin(a), 1.6)], "steel", (), bias=.08)
        n = 21
        for k in range(1, n):                                    # links, by turns face on and edge on
            t = k / n
            x = 19 + (far[0] - 19) * t
            y = 38 + (far[1] + 1.4 - 38) * t + (13 if not up else 9) * 4 * t * (1 - t)
            f.limb("chain%d" % (k % 2), [(x - .5, y, .8 if k % 2 else .55), (x + .5, y, .8 if k % 2 else .55)], "steel", (), bias=.16 if k % 2 else -.22, line=1)
    ink = {**keys("skin"), **{c: HEX["blond"][i] for c, i in zip("hHJj", (1, 3, 4, 6))},
           **{c: HEX["gold"][i] for c, i in zip("abcde", (3, 4, 5, 6, 7))},
           "G": HEX["ghost"][5], "R": HEX["red"][3], "S": HEX["red"][5], "k": "3a1814"}
    rows = HERS.replace(" ", "")
    if awake:
        rows = rows.replace("%%%45%%", "wwB45wB")
        ink.update(w="f4f0e4", B="1c6a78")
    else:                                                        # lids down, lashes on the cheek
        rows = rows.replace("3kkk45kk6", "344555566").replace("%%%45%%", "kkk45kk")
    f.art(24, 3, rows, ink, "head")
    f.art(28, 1, "..c..e..d.\n..c..e..d.\n..bc.e.dd.\n..bccedde.", {k: ink[k] for k in "bcde"}, "tiara")
    return f


def fallen_maelis(f):
    """Her eyes are shut then, whatever they were before."""
    return maelis(False, False).lie()


FALLEN = {"princess_free": fallen_maelis}


def princess():
    return maelis(True, False)


def princess_sleeping():
    return maelis(False, False)


def princess_free():
    return maelis(False, True)


# --- the Whisperers ---------------------------------------------------

STILL, SPEAKING, KNEELING, WATCHING = range(4)
SPIRIT = """
.2344556.
.33445566
.2kkk4kkk
.2k%k4k%k
.23345556
.12234556
..123kk5.
..112345.
...11234.
....112..
"""


def shroud(ink, down):
    """What is left of them below the waist."""
    f = Fig(5)
    if down:
        f.cloth("train", [(22, 44), (13, 51), (3, 58)], [(41, 44), (46, 52), (47, 60)], ink, 6, .2, deep=.34, bias=-.08, ragged=.24, sway=.6)
        f.limb("knee", [(33, 46, 4.6), (43, 45.6, 3.8), (45, 50, 2.6), (44, 58, 1.8)], ink, (), bias=-.16)
        f.cloth("lap", [(30, 46), (29, 52), (25, 59)], [(42, 45), (40, 52), (36, 60)], ink, 3, .1, deep=.3, bias=.0, ragged=.2)
    else:
        f.cloth("train", [(23, 32), (18, 44), (9, 53), (1, 57)], [(39, 32), (40, 44), (34, 54), (20, 62)], ink, 6, .2, deep=.36, bias=-.06, ragged=.42, sway=.9)
        f.cloth("rag", [(27, 34), (26, 46), (21, 58)], [(37, 34), (38.6, 44), (36, 56)], ink, 2.6, .1, deep=.3, bias=.06, ragged=.34, sway=.4)
    return f


def spirit_face(f, ink, pose, x=29, y=6, art=SPIRIT):
    """Hollow until they are listened to. Watching, only the eyes are there."""
    c = keys(ink)
    lit = pose == SPEAKING
    if pose == WATCHING:
        art = "".join("k" if ch in "3456" else "1" if ch == "2" else ch for ch in art)
    elif not lit:
        art = "".join(str(max(1, int(ch) - 1)) if ch.isdigit() else ch for ch in art)
    f.art(x, y, art, {**c, "k": c["0"], "%": c["7"] if pose in (SPEAKING, WATCHING) else c["5"]}, "head")


def limbs(f, ink, pose, near, hand):
    """Near arm to `near`; the forward one to `hand`, bony and bare."""
    f.limb("far", [(38.6, 22, 3), (44, 28 if hand[1] > 24 else 25, 2.1), (*hand, 1.5)], ink, ("body",), bias=.06)
    f.lump("fist", hand[0] + .6, hand[1], 2.5, 2.3, ink, bias=.14)
    for k in (-1, .2, 1.3):
        f.stroke([(hand[0] + .4, hand[1] + k), (hand[0] + 3, hand[1] + k)], -.3, .3, "fist")
    f.limb("arm", [(21.8, 22.6, 3.6), (16, 30.6, 2.8), (*near, 1.6)], ink, ("body",), bias=-.04)


def witness(pose):
    """Counted the king's dead for him, then was counted."""
    ink = "hesk"
    f = Fig(221)
    hand = (45, 31) if pose != SPEAKING else (46, 26)
    f.cloth("cape", [(20, 20), (14, 31), (11, 42)], [(29, 20), (26, 31), (23, 43)], ink, 3, .2, deep=.3, bias=-.16, ragged=.2, sway=.5)
    f.limb("body", [(30.6, 21, 6.2), (31, 26, 7), (31.2, 32, 5.4), (31, 37, 5.6)], ink, (), bias=-.12, gain=.86)
    f.cloth("robe", [(25, 27), (23.6, 38), (22, 50)], [(37.4, 27), (39, 38), (40, 49)], ink, 5, .1, deep=.26, bias=-.02, ragged=.2)
    f.limb("girdle", [(25, 35, 1.2), (31, 36.8, 1.4), (38, 35, 1.2)], ink, (), bias=.2)
    f.limb("staff", [(46, 60, .6), (46, 14, .8)], ink, (), bias=.22)
    f.art(41, 1, """
.....6.....
....567....
...56.67...
..56.5.67..
.56.567.67.
..56.6.67..
...56.67...
5...567...6
.55..6..66.
..555666...
.....6.....
.....6.....
""", keys(ink), "finial")
    limbs(f, ink, pose, (19, 38), hand)
    # The tally tablet, held to the hip.
    f.poly("tablet", [(9, 35), (20, 34), (21, 47), (10, 48)], ink, lambda X, Y: .52 + .02 * (X - 14))
    for y in (37, 39, 41, 43, 45):
        for x in range(11, 20, 1):
            if (x * 7 + y * 3) % 5 > 1:
                f.dot(x, y, HEX[ink][2], "tablet")
    f.lump("hand", 20, 39, 2.2, 2, ink, bias=.10)
    # The broad collar, in rows of beads.
    for r, b in ((0, -.08), (1, .08), (2, .22)):
        f.limb("collar%d" % r, [(20 + 2 * r, 23.4 - r, 1.5), (26 + r, 25.6 - 1.7 * r, 1.5), (31.6, 27.6 - 2.1 * r, 1.5), (37 - r, 25.2 - 1.7 * r, 1.4), (42 - 2 * r, 22.8 - r, 1.3)], ink, (), bias=b, line=1)
    f.art(30, 26, ".5.\n567\n676\n.6.", keys(ink), "gem")
    f.limb("neck", [(32.4, 14, 2), (31.6, 19, 2.4)], ink, (), bias=-.16)
    # The tall headdress, its lozenge and the strings behind the ear.
    for k in range(4):
        for j in range(13 - k % 2):
            f.dot(23 + 1.6 * k - j * .14, 9 + j, HEX[ink][(5, 3)[j % 2] - (k == 0)], "mane")
    spirit_face(f, ink, pose, 29, 8)
    f.art(24, 1, """
.....4556.....
....445566....
...33445566...
...334507566..
..2334507566..
..23344575666.
..22334456666.
.222334455666.
.777777777777.
""", keys(ink), "crown")
    return f


def river_dweller(pose):
    """Died before there were kings to die for."""
    ink = "bronzed"
    f = Fig(223)
    hand = (43, 30) if pose != SPEAKING else (46, 24)
    for pts, b in (([(29, 7, 2.6), (22.6, 13, 3), (18, 22, 3), (14, 32, 2.4), (9, 38, .3)], -.10), ([(28, 8, 2.2), (24, 18, 2.6), (20, 28, 2.2), (17.6, 36, .3)], .04)):
        f.lock("mane", pts, ink, bias=b)
    f.limb("body", [(30.8, 21, 5.8), (31, 25, 6.6), (31.2, 31, 4.8), (31, 36, 5.4)], ink, (), bias=-.04, gain=.9)
    f.swell("body", 28, 25, 3.4, 3, 0, .0); f.swell("body", 34.6, 25, 3.2, 3, 0, .10)
    f.stroke([(25, 28), (31, 29.4), (37, 28)], -.3, .45, "body")
    f.limb("girdle", [(25, 35, 1.4), (31, 37, 1.6), (37.4, 35, 1.3)], ink, (), bias=.16)
    for k, x in enumerate((26, 28, 30, 32, 34, 36)):             # bone rattles
        for j in range(3 + k % 2):
            f.dot(x, 39 + 2 * j, HEX[ink][6 - j]); f.dot(x, 40 + 2 * j, HEX[ink][3])
    f.limb("far", [(38, 22, 2.7), (43, 28 if pose != SPEAKING else 26, 2), (*hand, 1.4)], ink, ("body",), bias=.06)
    f.limb("arm", [(22.6, 22.6, 3), (19, 31, 2.3), (*((34, 33) if pose != SPEAKING else (22, 37)), 1.4)], ink, ("body",), bias=.0)
    f.limb("band", [(20, 26, 2.8), (22, 27, 2.8)], ink, ("arm",), bias=.2)
    if pose == SPEAKING:
        f.lump("hand", 22.6, 38.6, 2, 2.3, ink, bias=.06)
    # The bronze bird, let up a little when she speaks.
    bx, by = (41, 17) if pose != SPEAKING else (42, 12)
    f.art(bx - 2, by - 1, """
.5...............
.556.......667...
..5566....667....
..45566..6677....
...455667766.77..
....455667777667.
6....45566666....
.55..34556666....
..5445345566.....
...33344455......
.....2233........
""", keys(ink), "bird")
    f.dot(bx + 12, by + 3, HEX[ink][0], "bird")
    f.art(bx + 1, by + (10 if pose == SPEAKING else 11), "4556667.\n.455666.\n..4556..", keys(ink), "palm")
    f.fur("collar", [(19.4, 23.6, 2.6), (25, 20.6, 2.8), (31, 22, 2)], ink, ang=1.7, spread=.45, length=4.4, w=.9, bias=.06)
    f.fur("collarf", [(35, 21.6, 2.2), (40.4, 22, 2.4)], ink, ang=1.3, spread=.45, length=4, w=.9, bias=.18)
    f.limb("neck", [(32.4, 14, 1.8), (31.6, 19.4, 2.2)], ink, (), bias=-.14)
    for x, y in ((27, 20), (29, 22), (31, 23), (33, 22), (35, 20)):
        f.dot(x, y, HEX[ink][7]); f.dot(x, y + 1, HEX[ink][4])
    f.art(25, 2, """
...1233344...
..123344556..
.12334455566.
.1233444.....
1233.........
1233.........
123..........
1233.........
.123.........
.1233........
""", keys(ink), "hair")
    spirit_face(f, ink, pose)
    for x in range(28, 39, 2):                                   # the beaded brow
        f.dot(x, 6, HEX[ink][7]); f.dot(x + 1, 6, HEX[ink][4])
    for x0, x1, y1 in ((27, 21, 1), (28, 25, 1), (26, 19, 5)):   # pins of heron bone
        f.limb("pin%d" % x1, [(x0, 7, .7), (x1, y1, .5)], ink, (), bias=.32, line=1)
    f.art(27, 13, ".6.\n6.7\n.7.", keys(ink), "earring")
    return f


def lost_one(pose):
    """Went in with five friends. Is still waiting for them to catch up."""
    ink = "lost"
    f = Fig(225)
    hand = (45, 31) if pose != SPEAKING else (46, 25)
    f.lump("pack", 15.4, 27, 7.8, 10.6, ink, .06, bias=-.12)
    f.stroke([(8, 23), (23, 24)], -.3, .5, "pack"); f.stroke([(8, 31), (23, 32)], -.3, .5, "pack")
    f.limb("roll", [(9, 16, 2.8), (15.6, 14.8, 3), (22, 15.4, 2.8)], ink, (), bias=.0); f.lump("rollend", 8.6, 16.2, 1.8, 2.6, ink, bias=.14)
    f.limb("body", [(30.6, 21, 6.6), (31, 26, 7.4), (31.2, 32, 5.8), (31, 37, 6.2)], ink, (), bias=-.10, gain=.86)
    f.stroke([(31.6, 22), (31.4, 37)], -.3, .45, "body")
    f.cloth("robe", [(24.6, 35), (22.6, 42), (21, 50)], [(38, 35), (40, 42), (41, 49)], ink, 4, .1, deep=.28, bias=-.04, ragged=.26)
    f.limb("strap", [(24.6, 20, 1.2), (31, 28, 1.3), (37.8, 35.4, 1.2)], ink, (), bias=.20)
    f.limb("belt", [(24.4, 35.4, 1.4), (31, 37.2, 1.6), (38.2, 35.4, 1.4)], ink, (), bias=.10)
    f.art(33, 28, ".56.\n5..7\n6..7\n.77.", keys(ink), "brooch")
    limbs(f, ink, pose, (18, 38), hand)
    x, y = hand[0] + .4, hand[1]
    # A sword with most of it somewhere else.
    x, y = round(x), round(y)
    f.art(x - 5, y - 19, """
........6..
.......6...
...........
.....6.....
.......7...
...4.......
.....6.....
....476....
....476.7..
....47667..
....4766...
....476....
....476....
....476....
....476....
.55566677766
.5.......6.
""", keys(ink), "stub")
    f.limb("hilt", [(x, y + 2.6, .9), (x, y + 5, .9)], ink, (), bias=.1); f.lump("pommel", x, y + 6, 1.6, 1.6, ink, bias=.2)
    f.lump("hand", 18.4, 40.4, 2.1, 2.5, ink, bias=.04)
    f.limb("mantle", [(19.6, 25, 3), (24.6, 21, 3.4), (31.4, 22.6, 2.6), (39, 21.8, 3)], ink, (), bias=.0)
    f.stroke([(18, 27.6), (25, 24.4), (31.4, 25.4), (41, 24.6)], -.3, .5, "mantle")
    f.art(21, 1, """
.......23445.......
.....12233445......
....1122334455.....
...112233344556....
...11223344445566..
..1122334400000566.
..11223340000000056
..1122334000000006.
.11222334000000006.
.1122233400000000..
.112223344000000...
1122233344400000...
11222333444450.....
112223334444555....
1122233344455566...
.11222333444555666.
""", keys(ink), "hood")
    spirit_face(f, ink, pose)
    f.art(29, 5, "667.77667\n.4566556.", keys(ink), "bandage")
    f.art(30, 12, "2.00..4\n2233445\n.22344.\n..233..", keys(ink), "beard")
    return f


def apparition(make, ink):
    """Four frames of one of them, thinning out towards the ground."""
    out = []
    for pose in (STILL, SPEAKING, KNEELING, WATCHING):
        down = pose == KNEELING
        upper = make(pose).done(0)
        im = shroud(ink, down).done(pose)
        im.alpha_composite(Image.fromarray(fade_waist(np.asarray(upper).copy())), (0, 0)) if not down else im.alpha_composite(
            Image.fromarray(fade_waist(np.asarray(upper).copy())).crop((0, 0, 61, 52)), (3, 12))
        out.append(thin(im, ink, pose))
    return out


def fade_waist(a):
    return a


def thin(im, ink, pose):
    a = np.asarray(im).copy()
    solid = a[..., 3] > 0
    c = [tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) for h in HEX[ink]]
    start = {KNEELING: 48}.get(pose, 38)
    base = {STILL: 186, SPEAKING: 236, KNEELING: 200, WATCHING: 150}[pose]
    for y in range(64):
        for x in range(64):
            if not solid[y, x]:
                continue
            edge = any(not (0 <= y + j < 64 and 0 <= x + i < 64) or not solid[y + j, x + i] for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)))
            t = max(0, y - start) / (62 - start)
            if t > .15 and (x * 7 + y * 13 + x * y) % 17 < 15 * (t - .15):
                a[y, x, 3] = 0
                continue
            al = base * (1 - .75 * t)
            if edge:                                             # they carry their own cold light
                right = x + 1 >= 64 or not solid[y, x + 1] or not solid[y - 1, x]
                a[y, x, :3] = c[5 if right else 3]
                al = 235 * (1 - .8 * t)
            a[y, x, 3] = int(round(al / 24) * 24)
    return Image.fromarray(a, "RGBA")


ALL = {f.__name__: f for f in (hireling, man_at_arms, torchbearer, porter, princess, princess_sleeping, princess_free)}
POSED = {"whisperer": lambda: apparition(witness, "hesk"), "whisperer_bronze": lambda: apparition(river_dweller, "bronzed"),
         "whisperer_lost": lambda: apparition(lost_one, "lost")}
