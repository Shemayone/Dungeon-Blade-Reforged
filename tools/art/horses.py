"""The looter's horse and mule: a brown moor horse with a black mane and one
white foot, and a grey mule with a cross over the shoulders. Drawn as
`wildlife_more.py` draws the elk, looking right, each bare but for a saddle
pad and again with its bags on. Five frames: at ease, the breath, stretched
out at a run, gathered under itself, and head down to graze.

`rider.png` is what is seen of whoever sits up there, over the near side:
the leg and the stirrup. The looter themselves are drawn behind the beast.

    python3 tools/art/horses.py              # writes godot/art/creatures
    python3 tools/art/horses.py --board X    # and a proof sheet at X
"""
import sys

from PIL import Image

import wildlife
from heroes import HEX
from sculpt import Fig
from wildlife import EASE, FEED, RUN, shank

GATHER = "gather"


class Look:
    def __init__(self, coat, mane, legs, foot, muzzle, ears, neck, tail):
        self.coat, self.mane, self.legs, self.foot = coat, mane, legs, foot
        self.muzzle, self.ears, self.neck, self.tail = muzzle, ears, neck, tail


HORSE = Look("umber", "black", "umber", "bone", "umber", 4.6, 5.2, 4.6)
MULE = Look("stone", "black", "stone", "stone", "bone", 8.6, 4.6, 2.6)

LEGS = {
    RUN: ([("farhind", [(18, 37), (11, 43), (5.6, 45.4), (1.6, 50)]), ("farfore", [(41, 37), (48, 41), (54.6, 42), (60, 46)])],
          [("hind", [(16, 37), (11, 44.6), (6, 49.6), (3, 55)]), ("fore", [(39, 37), (46.6, 42.4), (52, 46), (56.6, 51)])]),
    GATHER: ([("farhind", [(18, 37), (22.6, 44), (22, 50), (27, 54)]), ("farfore", [(41, 37), (43, 44.6), (37, 47), (35.6, 51.6)])],
             [("hind", [(16, 37), (19, 45), (17, 51), (22, 56)]), ("fore", [(38.6, 37), (40.6, 45.6), (34.6, 49.6), (31.6, 54)])]),
    EASE: ([("farhind", [(20, 38), (22, 45), (19.4, 51.4), (20.8, 58)]), ("farfore", [(41, 38), (42, 46), (41.8, 52), (42.4, 58)])],
           [("hind", [(15.8, 38), (17.4, 45.4), (13.8, 52), (15, 59)]), ("fore", [(37.6, 38), (37.6, 46.4), (37, 52.6), (37.4, 59)])]),
}
LEGS[FEED] = LEGS[EASE]


def beast(look, pose, packed):
    f = Fig(83)
    c = look.coat
    moves = pose in (RUN, GATHER)
    lift = {RUN: -2, GATHER: -1}.get(pose, 0)
    far, near = LEGS[pose]
    for part, pts in far:
        shank(f, part, pts, (4.4, 2.4, 1.5, 1.4), look.legs, -.28)
    # the tail behind everything
    drop = [(8.4, 30 + lift, 1.8), (5.6, 36 + lift, look.tail * .6), (6.4, 45 + lift, look.tail * .44)]
    if moves:
        drop = [(8.6, 29 + lift, 1.8), (3.6, 30 + lift, look.tail * .56), (.8, 35 + lift, look.tail * .36)]
    if look is MULE:
        f.limb("tail", [(*drop[0][:2], 1.2), (*drop[1][:2], .9)], c, (), bias=-.04, line=1)
        f.fur("tuft", [(*drop[1][:2], 1.2), (*drop[2][:2], 1.4)], look.mane, ("tail",), ang=1.7 if not moves else 2.8, length=4, w=.8, bias=.06)
    else:
        f.fur("tail", drop, look.mane, (), ang=1.6 if not moves else 2.8, length=5, w=.9, bias=.10)
    body = [(14.4, 33 + lift, 7.2), (23, 33.4 + lift, 7.2), (31, 33 + lift, 7.4), (38.6, 32.4 + lift, 7.4)]
    f.limb("body", body, c, (), bias=-.06)
    f.swell("body", 14.4, 32 + lift, 6, 6.6, 0, .03)
    f.swell("body", 38, 32.4 + lift, 5.6, 6.6, 0, .03)
    f.stroke([(20, 39.4 + lift), (33, 39.8 + lift)], .20, 1.2, "body")
    for part, pts in near:
        shank(f, part, pts, (5.4, 2.7, 1.7, 1.5), look.legs, .0, ("body",))
        f.stroke([pts[1], pts[2]], .22, 1.2, part)
        if part == "hind":                                       # the one white foot
            (ax, ay), (bx, by) = pts[2], pts[3]
            sock = [((ax + bx) / 2, (ay + by) / 2, 1.7), (bx, by - 1.2, 1.7)]
            if look is HORSE:
                f.limb("sock", sock, look.foot, (part,), bias=.02, line=0)
    # neck and head
    hx, hy, bend = (49.4, 17.4 + lift, (45.6, 22.6 + lift))
    if pose == RUN:
        hx, hy, bend = 52, 20 + lift, (46.6, 24 + lift)
    if pose == FEED:
        hx, hy, bend = 50.6, 47, (47.6, 38.4)
    f.limb("neck", [(39.6, 29.6 + lift, 6.8), (*bend, look.neck), (hx - .6, hy + .4, 3.7)], c, ("body",), bias=-.02)
    tip = {EASE: (hx + 7.6, hy + 7.4), GATHER: (hx + 7.2, hy + 7.8), RUN: (hx + 8.6, hy + 5.2), FEED: (hx + 5.4, hy + 9.6)}[pose]
    ear = look.ears
    back = -2.6 if pose == RUN else .6
    if pose == FEED:
        back = 1.2
    f.limb("farear", [(hx + 1, hy - 2.6, 1.5), (hx + 1.8 + back, hy - 2.6 - ear, .5)], c, (), bias=-.2, line=1)
    mid = ((hx + tip[0]) / 2 + .8, (hy + tip[1]) / 2 - .4)
    f.limb("head", [(hx, hy, 3.8), (*mid, 2.9), (*tip, 2.3)], c, ("neck",), bias=.04, line=2)
    if look.muzzle != c:
        f.limb("muzzle", [(tip[0] - .8, tip[1] - .6, 2.2), (tip[0] + .2, tip[1] + .3, 2.1)], look.muzzle, ("head",), bias=-.1, line=1)
    f.swell("head", hx + 1, hy + 2, 2.6, 2.6, 0, .06)
    # the mane stands on a mule and falls on a horse
    ridge = [(hx - 2.6, hy - 2, 1.6), (bend[0] - 3.8, bend[1] - 3, 2), (37.4, 26 + lift, 1.6)]
    if pose == FEED:
        ridge = [(hx - 1, hy - 4, 1.5), (bend[0] + 1.6, bend[1] - 4.6, 1.8), (41, 27.6, 1.5)]
    if look is MULE:
        f.fur("mane", ridge, look.mane, ("neck",), ang=-2.0, length=2.2, w=.8, bias=.10)
        f.stroke([(35.6, 26.6 + lift), (36, 32 + lift), (35.4, 36.6 + lift)], .42, 1.1, "body")   # the cross
        f.stroke([(12, 26.4 + lift), (24, 26.8 + lift), (34, 26 + lift)], .34, .9, "body")
    else:
        f.fur("mane", ridge, look.mane, ("neck",), ang=1.9 if not moves else 2.7, length=4.6, w=.9, bias=.10)
        f.fur("lock", [(hx + 1.6, hy - 2.6, 1.2), (hx + 3.4, hy + .6, .9)], look.mane, ("head",), ang=1.1, length=2.4, w=.7, bias=.10)
        f.stroke([(hx + 4, hy + 1), (tip[0] + .4, tip[1] - 1.6)], -.6, .8, "head")               # the blaze
    f.limb("ear", [(hx - 1.2, hy - 2.6, 1.6), (hx - .8 + back, hy - 3 - ear, .5)], c, (), bias=.10, line=1)
    f.dot(hx + 2.4, hy + .4, "0c070b"); f.dot(hx + 3.4, hy + .4, "0c070b"); f.dot(hx + 2.4, hy - .6, HEX["bone"][6])
    f.dot(tip[0] + 1, tip[1] - .4, "0c070b")
    # the halter, the pad and the girth
    f.stroke([(mid[0] - 1.8, mid[1] + 3), (mid[0] + 1.6, mid[1] - 2.4)], .5, .8, "head")
    f.limb("girth", [(28, 32 + lift, 1.1), (28.4, 40.4 + lift, 1.1)], "leather", ("body",), bias=-.06, line=1)
    f.limb("pad", [(22, 27.4 + lift, 2.4), (28, 27.8 + lift, 2.8), (33.6, 27 + lift, 2.4)], "red", ("body",), bias=-.05, line=2)
    f.limb("saddle", [(23, 24.8 + lift, 1.6), (28, 25.8 + lift, 1.8), (33.4, 23.8 + lift, 1.6)], "leather", ("pad",), bias=.08, line=1)
    if packed:
        for part, x, y, b in (("bagback", 21.6, 34.6, -.04), ("bagfront", 32.4, 34.8, .02)):
            f.limb(part, [(x, y - 2.6 + lift, 4.6), (x, y + 2.6 + lift, 5)], "leather", ("body",), bias=b, line=3)
            f.stroke([(x - 4, y - 1.4 + lift), (x + 4, y - 1.4 + lift)], .42, .9, part)
            f.dot(x, y - .4 + lift, HEX["gold"][5]); f.dot(x, y + .6 + lift, HEX["gold"][3])
        f.limb("roll", [(17.4, 24.4 + lift, 2.6), (24.6, 23.6 + lift, 2.8)], "moss", ("body",), bias=.02, line=2)
        f.stroke([(20, 21.6 + lift), (20.4, 26.6 + lift)], .5, .8, "roll")
    return f


def rider():
    """The near leg of whoever is up there, and the stirrup."""
    f = Fig(89)
    f.limb("strap", [(29.4, 27, .8), (31.6, 40, .8)], "leather", (), bias=-.1, line=1)
    f.limb("thigh", [(26.6, 25, 3.6), (32.6, 31.6, 3)], "fur", (), bias=.04, line=2)
    f.limb("shin", [(32.8, 31.4, 2.7), (30.8, 39.4, 2.1)], "fur", ("thigh",), bias=-.02, line=2)
    f.limb("boot", [(31, 37, 2.4), (30.6, 41.4, 2.1), (34.4, 42.6, 1.4)], "leather", ("shin",), bias=.06, line=2)
    f.stroke([(28.8, 43.8), (33.6, 44.2)], -.7, .7, "boot")
    return f


def sheet(look, packed):
    out = Image.new("RGBA", (320, 64))
    for n, pose in enumerate((EASE, None, RUN, GATHER, FEED)):
        frame = beast(look, pose or EASE, packed)
        if pose is None:
            out.paste(frame.done(3), (64 * n, 0))
        else:
            out.paste(frame.done(), (64 * n, 0))
    return out


def main(args):
    sheets = {
        "horse": sheet(HORSE, False), "horse_packed": sheet(HORSE, True),
        "mule": sheet(MULE, False), "mule_packed": sheet(MULE, True),
        "rider": rider().done(),
    }
    if "--board" in args:
        rows = list(sheets.values())
        proof = Image.new("RGBA", (320, 64 * len(rows)), "#4a5a36")
        for n, s in enumerate(rows):
            proof.alpha_composite(s, (0, 64 * n))
        proof.resize((960, 192 * len(rows)), Image.NEAREST).save(args[args.index("--board") + 1])
    if "--dry" not in args:
        for name, s in sheets.items():
            s.save(wildlife.OUT / f"{name}.png")


if __name__ == "__main__":
    main(sys.argv[1:])
