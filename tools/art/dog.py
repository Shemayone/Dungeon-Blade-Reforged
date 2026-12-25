"""The looter's dog: a goat-hut dog, black over white and tan, with its tail
over its back. Drawn as `wildlife.py` draws the fox, five frames looking
right: at ease, the breath, at a run, asleep with its nose under its tail,
and with its nose to the ground.

    python3 tools/art/dog.py              # writes godot/art/creatures/dog.png
    python3 tools/art/dog.py --board X    # and a proof sheet at X
"""
import wildlife
from heroes import HEX
from sculpt import Fig
from wildlife import DEAD, FEED, RUN, shank

COAT, PALE, TAN = "black", "bone", "auburn"


def face(f, hx, hy, tip):
    f.stroke([(hx + 1.4, hy + 2.6), (tip[0] - 1, tip[1] + .9)], .5, 1.2, "head")
    f.dot(hx + 1, hy - 2, HEX[TAN][5])
    f.dot(hx + 2, hy - 2, HEX[TAN][6])
    f.dot(tip[0] + 1, tip[1], "0c070b")
    f.dot(tip[0] + 1, tip[1] - 1, "0c070b")
    f.art(round(hx + 2), round(hy - 1), "kY\n.k", {"k": "0c070b", "Y": "f0d8a0"}, "eye")


def asleep():
    f = Fig(71)
    f.limb("body", [(20, 53, 6), (28, 51, 6.8), (36, 53, 6)], COAT, (), bias=-.08)
    f.limb("bib", [(38, 56, 3), (33, 58, 2.4)], PALE, ("body",), bias=-.04, line=1)
    f.limb("leg", [(20, 56, 4), (25, 59, 1.7), (32, 59.4, 1.3)], COAT, ("body",), bias=.12)
    f.limb("fore", [(37, 57, 2), (42, 59.4, 1.4)], PALE, ("body",), bias=.02)
    hx, hy = 40, 54
    for part, a, b, t in (("farear", (hx + 1, hy - 3), (hx + 2, hy - 7), .0), ("ear", (hx - 2, hy - 3), (hx - 3.4, hy - 6.6), .16)):
        f.limb(part, [(*a, 1.7), (*b, .5)], COAT, (), bias=t, line=1)
    tip = (hx + 7, hy + 4)
    f.limb("head", [(hx, hy, 3.8), (hx + 3.4, hy + 2, 2.5), (*tip, 1.3)], COAT, ("body",), bias=-.02, line=2)
    f.stroke([(hx + 1.4, hy + 3), (tip[0] - 1, tip[1] + .9)], .5, 1.1, "head")
    f.dot(hx + 1, hy - 1, HEX[TAN][5])
    f.stroke([(hx + 2, hy + 1), (hx + 3.4, hy + 1.4)], -.4, .5, "head")
    f.fur("tail", [(15, 55, 2.6), (22, 59, 2.8), (30, 60, 1.6)], COAT, ("body",), ang=.4, length=3, w=.8, bias=.14)
    f.limb("tag", [(31, 60, 1.6), (35, 60, .8)], PALE, ("tail",), bias=.06, line=1)
    return f


def dog(pose):
    if pose == DEAD:
        return asleep()
    f = Fig(67)
    run, down = pose == RUN, pose == FEED
    if run:
        shank(f, "farhind", [(20, 47), (13, 50.6), (7, 53)], (3, 1.8, 1.2), TAN, -.24)
        shank(f, "farfore", [(38, 47), (45.6, 50), (52, 51)], (2.6, 1.5, 1.2), PALE, -.24)
        f.fur("tail", [(16, 41, 2.2), (9, 36.6, 3), (3, 37, 1.8)], COAT, (), ang=2.8, length=3, w=.8, bias=.06)
        body, (hx, hy) = [(18, 44, 5.2), (28, 43.4, 5.2), (37.4, 42.4, 6)], (47.4, 36.6)
    else:
        shank(f, "farhind", [(21, 48), (22.8, 53), (20.6, 58.6)], (3, 1.7, 1.2), TAN, -.24)
        shank(f, "farfore", [(38, 48), (38.4, 53.4), (38.6, 58.6)], (2.6, 1.4, 1.2), PALE, -.24)
        body = [(18.4, 45, 5.2), (28, 44.2, 5), (37, 43.4, 6)]
        hx, hy = (45, 34) if not down else (47, 48)
    f.limb("body", body, COAT, (), bias=-.10)
    x, y = body[-1][:2]
    f.stroke([(22, body[1][1] + 4.2), (33, body[1][1] + 4.6)], .42, 1.2, "body")
    f.fur("coat", [(x - 1, y - 3.4, 2.8), (27, body[1][1] - 3, 2.2), (18, body[0][1] - 3, 1.8)], COAT, ("body",), ang=2.7, length=3, w=.8, bias=.16)
    if not run:                                                 # over the back, tip down
        f.fur("tail", [(14.6, 41, 2.2), (11.4, 35.4, 2.8), (15, 31, 2.8), (20.4, 32.4, 2)], COAT, ("body",), ang=3.6, length=2.6, w=.8, bias=.12)
        f.limb("tag", [(19.6, 32.4, 2), (22.6, 35, 1)], PALE, ("tail",), bias=.04, line=1)
    f.limb("neck", [(x + .6, y - 1, 5.6), ((x + hx) / 2 + .6, (y + hy) / 2, 4.8), (hx - .8, hy + .8, 3.8)], COAT, ("body",), bias=-.10)
    bib = [(hx + .2, hy + 3.8, 2.2), ((x + hx) / 2 + 3, (y + hy) / 2 + 3, 2.9), (x + 4.6, y + 3, 2.7)]
    if down:
        bib = [(x + 4, y + 4, 2.6), (hx - 3, hy + 3, 1.8)]
    f.fur("bib", bib, PALE, ("neck", "body"), ang=1.6, length=2.6, w=.9, bias=-.02)
    if run:
        shank(f, "hind", [(18.4, 45.6), (12.4, 51.4), (5.4, 56.4)], (4.2, 2.1, 1.4), COAT, -.06, ("body",), PALE)
        shank(f, "fore", [(37.6, 45), (44, 49.6), (49.4, 55.6)], (3.4, 1.9, 1.4), PALE, .0, ("body",), PALE)
    else:
        shank(f, "hind", [(18.6, 47), (20.2, 53), (16.4, 59)], (4.4, 2.1, 1.4), COAT, -.06, ("body",), PALE)
        shank(f, "fore", [(36.4, 47), (36.2, 53), (35.6, 59)], (3.4, 1.8, 1.4), PALE, .0, ("body",), PALE)
        f.stroke([(19.4, 51.6), (16.8, 58)], .34, 1, "hind")
    for part, a, b, t in (("farear", (hx + 1.4, hy - 2.8), (hx + 2.8, hy - 7.4), .02), ("ear", (hx - 2.2, hy - 2.6), (hx - 3, hy - 7.8), .04)):
        f.limb(part, [(*a, 1.8), (*b, .5)], COAT, (), bias=t, line=1)
    tip = (hx + 8.2, hy + 2.6) if not down else (hx + 6.4, hy + 6.4)
    f.limb("head", [(hx, hy, 4), (hx + 3.8, hy + 1.2 + (1.4 if down else 0), 2.7), (*tip, 1.4)], COAT, ("neck",), bias=-.04, line=2)
    face(f, hx, hy, tip)
    if run:
        f.dot(tip[0] - 1, tip[1] + 2, HEX["red"][5])
        f.dot(tip[0] - 2, tip[1] + 2, HEX["red"][5])
    return f


ALL = {"dog": dog}

if __name__ == "__main__":
    import sys
    wildlife.ALL, wildlife.dead = ALL, lambda name: asleep()
    wildlife.main(sys.argv[1:])
