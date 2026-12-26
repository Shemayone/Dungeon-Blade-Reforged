"""The looter's horse and mule, at the size they have beside a man: sheets of
96×96 frames, so that a horse stands over the edges of its own tile. A bay
with a black mane and one white foot, and a grey mule with a cross over the
shoulders, each with a saddle and again with its bags full.

The legs are worked out, not drawn: `Leg` puts every hoof on its path over
the ground and bends the joints to reach it. The frames of a sheet, looking
right, are in `POSES`: four at rest, two grazing, six of a walk and, for the
horse, six of a gallop. `beasts.rs` in the front end counts on that order, and on `lift` for
how a rider goes up and down.

`rider.png` is the near leg of whoever sits up there, one frame for each way
of dressing it (`DRESSED`). The looter is drawn from their own sheet down to
the hips, and the leg goes over that.

    python3 tools/art/horses.py              # writes godot/art/creatures
    python3 tools/art/horses.py --board X    # and a proof sheet at X
"""
import math
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from PIL import Image

import sculpt
from heroes import HEX

SIDE = 96
GROUND = 90.
sculpt.N = SIDE
sculpt.M = SIDE * sculpt.K
_y, _x = np.mgrid[0:sculpt.M, 0:sculpt.M].astype(float)
sculpt.X = (_x + .5) / sculpt.K - .5
sculpt.Y = (_y + .5) / sculpt.K - .5

import wildlife  # noqa: E402  (after the canvas is set)

HARNESS = "harness"
REST, GRAZE, WALK, GALLOP = "rest", "graze", "walk", "gallop"
POSES = [(REST, n) for n in range(4)] + [(GRAZE, n) for n in range(2)] \
    + [(WALK, n) for n in range(6)] + [(GALLOP, n) for n in range(6)]


class Look:
    def __init__(self, **k):
        self.__dict__.update(k)


HORSE = Look(mule=False, coat="umber", points="black", mane="black", ear=5.4, neck=1., head=1., bulk=1., pack="leather")
MULE = Look(mule=True, coat="stone", points="iron", mane="black", ear=10.4, neck=.86, head=1.06, bulk=.95, pack="fur")


def lift(pose, n):
    """How far the back has come up, in whole pixels."""
    if pose == WALK:
        return (0, 1, 0, 0, 1, 0)[n]
    if pose == GALLOP:
        return (0, 1, 3, 4, 2, 0)[n]
    return 0


def pitch(pose, n):
    """How much higher the shoulders are than the croup."""
    if pose == GALLOP:
        return (2.4, 1., -.6, -2., -1.6, .8)[n]
    return 0.


def path(pose, t):
    """Where a hoof is at `t` of its round, from under its joint: along the
    ground, above it, and how far it is folded back."""
    t %= 1.
    if pose == WALK:
        down, reach, high = .62, 8.6, 5.
    else:
        down, reach, high = .30, 17., 11.
    if t < down:
        return reach * (1 - 2 * t / down), 0., 0.
    u = (t - down) / (1 - down)
    ease = u * u * (3 - 2 * u)
    up = math.sin(math.pi * min(1., u * 1.12)) if u < .89 else 0.
    return reach * (2 * ease - 1), high * max(0., up), max(0., math.sin(math.pi * u * 1.05)) if u < .8 else 0.


def bend(a, b, first, second, way):
    """The joint between `a` and `b` for bones of the given lengths, bent to
    the side of `way`."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    d = min(math.hypot(dx, dy), first + second - .05)
    d = max(d, abs(first - second) + .05)
    along = (first * first - second * second + d * d) / (2 * d)
    off = math.sqrt(max(0., first * first - along * along))
    ux, uy = dx / math.hypot(dx, dy), dy / math.hypot(dx, dy)
    return a[0] + ux * along + way * uy * off, a[1] + uy * along - way * ux * off


BEATS = {
    WALK: dict(hind=0., fore=.75, farhind=.5, farfore=.25),
    GALLOP: dict(farhind=.0, hind=.12, farfore=.42, fore=.56),
}
STANDS = dict(hind=-3.4, fore=.2, farhind=2.6, farfore=4.6)


def leg(f, look, part, pose, n, rise, tilt):
    far = part.startswith("far")
    hind = part.endswith("hind")
    ramp, bias = look.coat, -.24 if far else .0
    root = (27. + 2.4 * far, 58. - rise + tilt) if hind else (62. + 2.2 * far, 60. - rise - tilt)
    if pose in (WALK, GALLOP):
        x, up, fold = path(pose, n / 6 + BEATS[pose][part])
    else:
        x, up, fold = STANDS[part], 0., 0.
    hoof = (root[0] + x + (0 if hind else 1.), GROUND - .6 - up)
    # The pastern slopes forward when it bears weight and folds in the air.
    slant = -2. + 5.2 * fold * (1 if hind else -1) * -1
    fetlock = (hoof[0] + (slant if not fold else -2. - 1.6 * fold), hoof[1] - (4.4 - 1.6 * fold))
    if hind:
        stifle = (root[0] + 3.4 + x * .20, root[1] + 7.6 - up * .16)
        hock = bend(stifle, fetlock, 10.8, 10.4, 1.)
        joints = [root, stifle, hock, fetlock]
        widths = (8.2 * look.bulk, 5.4, 2.7, 1.9)
    else:
        knee = bend(root, fetlock, 13.2, 12.6, -1.)
        joints = [root, ((root[0] + knee[0]) / 2, (root[1] + knee[1]) / 2 - .4), knee, fetlock]
        widths = (6., 4., 2.6, 1.8)
    behind = () if far else ("body",)
    f.limb(part, [(*p, w) for p, w in zip(joints, widths)], ramp, behind, bias=bias, line=2)
    # Black from the knee down on the bay, darker on the mule.
    low = [(*joints[2], 2.55), ((joints[2][0] + fetlock[0]) / 2, (joints[2][1] + fetlock[1]) / 2, 1.9), (*fetlock, 2.1)]
    f.limb(part + "low", low, look.points, (part,), bias=bias + .10, line=0)
    f.limb(part + "past", [(*fetlock, 2.), (hoof[0] - .6, hoof[1] - 1.6, 1.9)], look.points, (part + "low",), bias=bias + .12, line=0)
    if part == "hind" and not look.mule:
        f.limb("sock", [(fetlock[0], fetlock[1] - 2., 2.), (*fetlock, 2.2), (hoof[0] - .6, hoof[1] - 1.8, 2.)], "bone", (part + "low",), bias=-.04, line=0)
    f.limb(part + "hoof", [(hoof[0] - .5, hoof[1] - .9, 1.9), (hoof[0] + 1., hoof[1] - .3, 2.2)], "leather" if not look.mule else "black", (part + "past",), bias=bias + .06, line=1)
    if not far:
        f.swell(part, joints[1][0] - (1. if hind else .4), joints[1][1] - 3., 4.4 if hind else 3., 6., .25, .03, .8)


def beast(look, pose, n, packed):
    f = sculpt.Fig(83, fall=.006, mid=46)
    c = look.coat
    rise, tilt = lift(pose, n), pitch(pose, n)
    breath = .5 if pose == REST and n in (1, 3) else 0.
    swish = {REST: (0., .6, 2.6, .8), GRAZE: (0., 1.6)}.get(pose, (0,) * 6)[n]
    b = look.bulk

    def at(x, y):
        """A place on the trunk, as it is carried now."""
        return x, y - rise + tilt * (1 - (x - 20) / 24)

    leg(f, look, "farhind", pose, n, rise, tilt)
    leg(f, look, "farfore", pose, n, rise, tilt)
    # The tail, which streams at a gallop.
    tx, ty = at(17.6, 49.)
    if pose == GALLOP:
        wave = math.sin(n / 6 * 2 * math.pi)
        drop = [(tx, ty - .6, 2.), (tx - 6.4, ty - 1. + wave, 3.2), (tx - 13.4, ty + 3.6 + 2 * wave, 2.2)]
        way = 2.7
    else:
        way = 1.65
        sway = math.sin(n / 6 * 2 * math.pi) * 1.2 if pose == WALK else 0.
        drop = [(tx, ty, 2.), (tx - 4.4 - swish * .6 + sway * .4, ty + 9, 3.2), (tx - 4.6 - swish * 1.8 + sway, ty + 22, 2.6)]
    if look.mule:
        mid = drop[1]
        f.limb("tail", [(*drop[0][:2], 1.6), (*mid[:2], 1.2)], c, (), bias=-.06, line=1)
        f.fur("tuft", [(*mid[:2], 1.5), (drop[2][0], drop[2][1] - 3, 2.)], look.mane, ("tail",), ang=way, length=5, w=.9, bias=.06)
    else:
        f.fur("tail", drop, look.mane, (), ang=way, length=7, w=1., bias=.08)

    # The trunk: croup, loin, barrel, chest.
    trunk = [(*at(25.6, 53.4), 9.4 * b), (*at(35, 54), 9. * b), (*at(47, 54.8), 9.8 * b + breath), (*at(58, 54), 10. * b), (*at(65, 53.4), 8.2 * b)]
    f.limb("body", trunk, c, (), bias=-.05)
    f.swell("body", *at(26, 51), 9, 8, .2, .03, .8)
    f.swell("body", *at(61, 51.6), 6.6, 9, -.25, .04, .8)
    f.swell("body", *at(46, 52), 12, 6.4, 0, .0, .5)
    f.stroke([at(31, 61.6), at(44, 63.8), at(56, 62.8)], -.16, 1.8, "body")
    f.stroke([at(37, 46), at(34.6, 56)], -.10, 1.4, "body")
    leg(f, look, "hind", pose, n, rise, tilt)
    leg(f, look, "fore", pose, n, rise, tilt)

    # Neck and head.
    nod = 0.
    if pose == WALK:
        nod = 1.4 * math.sin((n / 6) * 4 * math.pi + .6)
    root = at(62, 49.6)
    if pose == GRAZE:
        poll, crest, turn = (79., 70. + n * .8), (75.2, 58.6), 1.62 + .06 * n
    elif pose == GALLOP:
        poll, crest, turn = (80.4, 30. - rise - tilt * .7), (73.4, 38.4 - rise - tilt * .5), .60
    else:
        poll, crest, turn = (75.6, 24.4 + nod + breath * .8), (71.6, 36.4 + nod * .5), .92
    if look.mule and pose != GRAZE:
        poll, crest = (poll[0] + .4, poll[1] + 2.2), (crest[0], crest[1] + 1.4)
    w = look.neck
    f.limb("neck", [(*root, 9.4 * w), (*crest, 6.6 * w), (poll[0] - 1., poll[1] + 1.4, 4.5 * w)], c, ("body",), bias=-.01, line=2)
    f.swell("neck", (root[0] + crest[0]) / 2 + 1.6, (root[1] + crest[1]) / 2, 4.6, 8, -.5, .03, .7)
    h = look.head
    ux, uy = math.cos(turn), math.sin(turn)

    def on(along, up=0.):
        """A place on the head, from the poll toward the nose, and up from
        the line of it."""
        return poll[0] + (ux * along + uy * up) * h, poll[1] + (uy * along - ux * up) * h

    # The far ear first, then the skull, the jaw, the nose.
    flick = {(REST, 2): -.8, (WALK, 3): -.2}.get((pose, n), 0.)
    lean = {GALLOP: -1.5, GRAZE: -1.3}.get(pose, -1.5)
    if look.mule:
        lean -= .12
    long = look.ear

    def ear(part, x, y, turned, bias):
        a = (turn - math.pi / 2) + .45 + lean * .55 + turned
        e = (x + math.cos(a) * long, y + math.sin(a) * long)
        m = (x + math.cos(a) * long * .5, y + math.sin(a) * long * .5)
        f.limb(part, [(x, y, 1.5), (*m, 1.7 if not look.mule else 1.9), (*e, .5)], c, (), bias=bias, line=1)

    ear("farear", *on(1.8, 3.), .24, -.2)
    f.limb("head", [(*on(.4, .2), 4.7 * h), (*on(6.4, .5), 3.9 * h), (*on(12.4, .6), 2.9 * h), (*on(16.2, .1), 2.7 * h)], c, ("neck",), bias=.03, line=2)
    f.swell("head", *on(2.6, -1.8), 3.8, 3.8, 0, .06, .9)
    nose = "bone" if look.mule else "black"
    f.limb("muzzle", [(*on(15.2, .0), 2.5 * h), (*on(16.8, -.3), 2.4 * h)], nose, ("head",), bias=.06 if not look.mule else -.12, line=0)
    # The mane falls on a horse and stands on a mule.
    side = (-uy, ux)
    ridge = [(poll[0] + side[0] * -.0 - 2.4, poll[1] - 1.6, 1.7), (crest[0] - 4.6 * w, crest[1] - 3.2, 2.4), (*at(57.4, 44.6), 1.9)]
    if pose == GRAZE:
        ridge = [(poll[0] + 2.6, poll[1] - 3.4, 1.6), (crest[0] + 3.4, crest[1] - 4.4, 2.2), (*at(63, 43.4), 1.9)]
    if look.mule:
        f.fur("mane", ridge, look.mane, ("neck",), ang=-2.2 if pose != GRAZE else -1., length=2.8, w=.9, bias=.08)
        f.stroke([at(57, 45), at(58, 52), at(57, 60)], -.30, 1.3, "body")
        f.stroke([at(18, 46.6), at(30, 45.6), at(42, 46)], -.24, 1., "body")
    else:
        f.fur("mane", ridge, look.mane, ("neck",), ang={GALLOP: 2.8, GRAZE: 1.3}.get(pose, 1.9), length=6.4, w=1.1, bias=.08)
        f.fur("lock", [(*on(.8, 3.6), 1.4), (*on(4, 3.2), 1.)], look.mane, ("head",), ang=turn + .1, length=3., w=.8, bias=.10)
        f.stroke([on(6.4, 2.8), on(11, 2.4), on(14, 1.6)], .55, .9, "head")
    ear("ear", *on(-.6, 3.2), flick, .06)
    # The eye, the nostril, the mouth.
    ex, ey = on(5., 1.3)
    f.dot(ex, ey, "0c070b"); f.dot(ex + 1, ey, "0c070b"); f.dot(ex, ey - 1, HEX[c][6] if c in HEX else "eec493")
    f.dot(ex, ey, "0c070b")
    sx, sy = on(16.6, .9)
    f.dot(sx, sy, "0c070b")

    # Bridle, rein, girth, cloth, saddle.
    f.stroke([on(11.6, 2.8), on(11.2, -2.6)], -.9, .7, "head")
    f.stroke([on(2., 4.), on(3., -4.)], -.9, .7, "head")
    f.stroke([on(3., -3.), on(11.4, -1.)], -.7, .6, "head")
    if pose != GRAZE:
        bit = on(13.4, -2.)
        f.limb("rein", [(*bit, .6), ((bit[0] + root[0]) / 2 + 1., (bit[1] + root[1]) / 2 + 6., .6), (*at(56, 45.6), .6)], "leather", (), bias=.10, line=0)
    if packed == HARNESS:
        # For the shafts of a cart: a pad and its girth, a stuffed collar,
        # the breeching round behind and the traces between them.
        f.limb("girth", [(*at(50.4, 45), 1.4), (*at(51., 56), 1.4), (*at(50.4, 64.4), 1.2)], "leather", ("body",), bias=-.02, line=1)
        f.limb("breech", [(*at(17.4, 54), 1.1), (*at(30, 55.6), 1.1), (*at(50, 55), 1.1)], "leather", ("body",), bias=.04, line=1)
        f.limb("breech", [(*at(28, 44.6), .9), (*at(27, 55), .9)], "leather", ("body", "breech"), bias=.02, line=1)
        f.limb("trace", [(*at(50, 55), 1.1), (*at(64, 53.6), 1.1)], "leather", ("body", "girth"), bias=.06, line=1)
        f.limb("pad", [(*at(48, 44.4), 2.), (*at(53, 44.2), 2.)], "red", ("body",), bias=.02, line=1)
        if pose != GRAZE:
            f.limb("collar", [(*at(60.6, 41.4), 2.3), (*at(67.6, 49), 2.5), (*at(66.4, 60), 2.3)], "red", ("body", "neck"), bias=-.02, line=2)
            f.stroke([at(63, 42), at(69.6, 50), at(68.4, 59)], .42, .9, "collar")
        return f
    f.limb("girth", [(*at(50.4, 47), 1.2), (*at(51., 56), 1.3), (*at(50.4, 64.4), 1.2)], "leather", ("body",), bias=-.02, line=1)
    f.limb("pad", [(*at(37.6, 46.6), 3.), (*at(46, 48.4), 4.2), (*at(54.6, 46.4), 3.)], "red", ("body",), bias=-.02, line=2)
    f.stroke([at(35.6, 49.4), at(46, 52), at(56, 49.2)], .32, .8, "pad")
    f.limb("saddle", [(*at(38.4, 42.6), 1.8), (*at(42, 44.8), 2.2), (*at(48, 45.2), 2.2), (*at(52.6, 41.6), 1.7)], "leather", ("pad",), bias=.08, line=2)
    f.limb("flap", [(*at(46.4, 46.6), 2.6), (*at(47, 52), 2.8)], "leather", ("saddle",), bias=.0, line=1)
    if packed:
        wide = 1.14 if look.mule else 1.
        x, y = at(33.4, 54.6)
        f.limb("bag", [(x - 3.6 * wide, y - 1.6, 5. * wide), (x - 3.6 * wide, y + 3.6, 5.2 * wide)], look.pack, ("body",), bias=.02, line=3)
        f.limb("bag", [(x + 3. * wide, y - 1.6, 5. * wide), (x + 3. * wide, y + 3.6, 5.2 * wide)], look.pack, ("bag",), bias=.02, line=3)
        f.limb("bagflap", [(x - 6.4 * wide, y - 3.4, 2.6), (x, y - 3., 3.2), (x + 6. * wide, y - 3.4, 2.6)], "leather", ("bag",), bias=-.04, line=2)
        for dx in (-3.6, 3.):
            sx, sy = x + dx * wide, y
            f.limb("strap", [(sx, sy - 3, .9), (sx, sy + 3.6, .9)], "leather", ("bag",), bias=-.10, line=0)
            f.dot(sx, sy + 1, HEX["gold"][6]); f.dot(sx, sy + 2, HEX["gold"][4])
        rx, ry = at(29, 43.4)
        f.limb("roll", [(rx - 6, ry + 1.4, 3.1), (rx + 5.6, ry - .4, 3.3)], "moss", ("body",), bias=.02, line=2)
        for dx in (-3., 2.6):
            f.limb("tie", [(rx + dx, ry - 2.4, .8), (rx + dx + .3, ry + 3.6, .8)], "leather", ("roll",), bias=.04, line=0)
    return f


# How a looter's leg is dressed: cloth of the thigh, of the shin, the boot.
DRESSED = [("black", "leather", False), ("skin", "leather", False), ("iron", "leather", False),
           ("hair", "hair", True), ("bog", "bog", True), ("violet", "violet", True)]


def rider(thigh, boot, robe):
    """The near leg of whoever is up there, and the stirrup."""
    f = sculpt.Fig(89, fall=.006, mid=46)
    f.limb("leather", [(48, 48, .9), (51.4, 66, .9)], "leather", (), bias=-.04, line=1)
    if robe:
        f.limb("shin", [(54.6, 55, 3.), (51.4, 65, 2.3)], "leather", (), bias=-.02, line=2)
        f.cloth("skirt", [(41, 44), (47, 43.6), (53, 46)], [(42, 58), (50, 63.4), (57.6, 58)], thigh, folds=3.4, bias=-.08)
        f.limb("knee", [(45, 47.6, 4.4), (54.4, 53.4, 3.9)], thigh, ("skirt",), bias=-.10, line=1)
    else:
        f.limb("thigh", [(44.6, 46.6, 5.), (50, 50., 4.6), (55, 54.6, 3.6)], thigh, (), bias=-.10, line=2)
        f.limb("shin", [(55, 54.6, 3.5), (54, 60, 3.1), (52, 66, 2.4)], boot, ("thigh",), bias=-.12, line=2)
        f.limb("cuff", [(52.4, 55.6, 1.5), (57.2, 57.2, 1.5)], "fur", ("shin",), bias=-.02, line=1)
    f.limb("boot", [(51.8, 65, 2.4), (51.6, 68.4, 2.3), (56.6, 69.4, 1.7)], "leather", ("shin",), bias=-.12, line=2)
    f.limb("iron", [(50, 71.2, .8), (55.6, 71.6, .8)], "steel", (), bias=.10, line=1)
    return f


def sheet(look, packed):
    # A mule does not run, nor does anything before a cart.
    poses = [p for p in POSES if not ((look.mule or packed == HARNESS) and p[0] == GALLOP)]
    out = Image.new("RGBA", (SIDE * len(poses), SIDE))
    with ProcessPoolExecutor() as many:
        for k, frame in enumerate(many.map(frame_of, [(look.mule, *pose, packed) for pose in poses])):
            out.paste(frame, (SIDE * k, 0))
    return out


def frame_of(what):
    mule, pose, n, packed = what
    return beast(MULE if mule else HORSE, pose, n, packed).done()


def main(args):
    legs = Image.new("RGBA", (SIDE * len(DRESSED), SIDE))
    for k, dress in enumerate(DRESSED):
        legs.paste(rider(*dress).done(), (SIDE * k, 0))
    # The leg of a looter with a body of their own (`looters_build.py`): in
    # trousers and in a robe, for the game to put into colours.
    own = Image.new("RGBA", (SIDE * 2, SIDE))
    for k, robe in enumerate((False, True)):
        own.paste(rider("dye", "dye" if robe else "skin", robe).done(), (SIDE * k, 0))
    own.save(wildlife.OUT.parent / "heroic" / "looter" / "rider.png")
    if "--leg" in args:
        return
    sheets = {
        "horse": sheet(HORSE, False), "horse_packed": sheet(HORSE, True),
        "mule": sheet(MULE, False), "mule_packed": sheet(MULE, True),
        "horse_harness": sheet(HORSE, HARNESS), "mule_harness": sheet(MULE, HARNESS),
        "rider": legs,
    }
    if "--board" in args:
        rows = list(sheets.values())
        proof = Image.new("RGBA", (max(s.width for s in rows), SIDE * len(rows)), "#4a5a36")
        for n, s in enumerate(rows):
            proof.alpha_composite(s, (0, SIDE * n))
        proof.save(args[args.index("--board") + 1])
    if "--dry" not in args:
        for name, s in sheets.items():
            s.save(wildlife.OUT / f"{name}.png")


if __name__ == "__main__":
    main(sys.argv[1:])
