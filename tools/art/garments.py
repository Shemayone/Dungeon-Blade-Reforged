"""Everything a looter can wear, drawn to fit each of the six bodies of
`bodies.py`.

A garment is a set of planes, each a function of the figure and the body,
so that what is worn over it, under it and beside it falls right. Cloth
that comes in colours is drawn in the ramp `dye`, which the game swaps for
the colour of the piece.
"""
import math

import heroes
from bodies import HAND, across, bosom, both, far_arm, feet, legs, near_arm, wide
from heroes import GOLD, HEX, belt, closed, fist_at, hang, keys, leg, shoe

WEAR = {}


def wear(kind, plane):
    def put(fn):
        WEAR.setdefault(kind, {})[plane] = fn
        return fn
    return put


# ------------------------------------------------------------ what recurs

def part_way(a, b, t):
    return a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t


def sleeves(f, b, ramp, reach=1., more=.35, bias=0., gain=.78, hem=None, loose=0., only=None):
    """A sleeve on each arm, `reach` of the way: 1 the elbow, 2 the wrist."""
    for part, (sh, el, wr), z, lit in both(b):
        if only and part != only:
            continue
        p = part + "sleeve"
        r = lambda q: q * z + more
        pts = [(*sh, r(3.9)), (*part_way(sh, el, .5), r(3.4))]
        if reach <= 1:
            end = part_way(sh, el, reach)
            pts = [(*sh, r(3.9)), (*part_way(sh, el, reach * .5), r(3.5)), (*end, r(3.1 if reach > .7 else 3.5) + loose)]
        else:
            g = reach - 1
            end = part_way(el, wr, g)
            pts += [(*el, r(2.6)), (*part_way(el, wr, g * .5), r(2.6) + loose * .5), (*end, r(1.9) + loose)]
        f.limb(p, pts, ramp, (), bias=bias + lit, gain=gain)
        ux, uy = el[0] - sh[0], el[1] - sh[1]
        n = math.hypot(ux, uy)
        a, c = part_way(sh, el, .62)
        w = r(2.6)
        f.stroke([(a - uy / n * w, c + ux / n * w), (a + ux / n * 1.4, c + uy / n * 1.4), (a + uy / n * w, c - ux / n * w)], -.24, .45, p)
        if reach > 1:
            f.stroke([(el[0] - w, el[1] - .6), (el[0] + w, el[1] + .8)], -.28, .45, p)
        if hem:
            s = part_way(*((sh, el, reach - .16) if reach <= 1 else (el, wr, reach - 1.16)))
            f.limb(p + "hem", [(*s, pts[-1][2] + .15), (*end, pts[-1][2] + .15)], hem, (), bias=lit, line=1)


def shell(f, b, ramp, more=.7, bias=0., gain=.72, low=None, part="coat"):
    """The trunk of a coat."""
    path = wide(b.torso, more)
    if low:
        path = tuple((x, y, r) for x, y, r in path if y < low)
    f.limb(part, path, ramp, bias=bias, gain=gain)
    x, w = across(b, 18.6)
    f.shade(33, 18, 4.4, 2.6, -.26, 0, part)
    return path


def skirt(f, b, ramp, long=46, flare=2.4, folds=4., bias=0., hem=None, ragged=0., part="skirt", deep=.3, slit=False):
    """What falls from the hips."""
    x, w = across(b, 36)
    w += .8
    g = (long - 36) / 10
    f.cloth(part, [(x - w, 35.6), (x - w - flare * .6 * g, 36 + 5 * g), (x - w - flare * g, long)],
            [(x + w, 35.6), (x + w + flare * .7 * g, 36 + 5 * g), (x + w + flare * g, long - .6)], ramp, folds, .15, bias=bias, hem=hem, ragged=ragged, deep=deep)
    if slit:
        f.stroke([(x + 1, 38), (x + 1.6, long)], -.45, .7, part)


def rings(f, x0, x1, y0, y1, part):
    """Mail: every row set off from the last."""
    for y in range(int(y0), int(y1)):
        for x in range(int(x0), int(x1)):
            f.shade(x, y, .8, .8, -.34 if (x + 2 * (y % 2)) % 4 < 2 else .14, 0, part)


def scales(f, x0, x1, y0, y1, part):
    for y in range(int(y0), int(y1), 3):
        for x in range(int(x0), int(x1), 3):
            ox = x + (1.5 if (y // 3) % 2 else 0)
            f.stroke([(ox - 1.4, y), (ox - .9, y + 1.6), (ox + .9, y + 1.6), (ox + 1.4, y)], -.42, .42, part)
            f.shade(ox, y + .1, 1, .9, .20, 0, part)


def girdle(f, b, ramp="leather", y=35.6, buckle=True, more=1., bias=.04, r=1.45):
    x, w = across(b, y)
    w += more - .6
    f.limb("belt", [(x - w, y - .6, r), (x, y + 1.1, r + .2), (x + w, y - .6, r)], ramp, bias=bias)
    if buckle:
        f.art(round(x) - 1, round(y) - 1, ".cd\nbke\n.de", {**GOLD, "k": "1f0d0c"})


def hose(f, b, ramp, more=.05, bias=0., down=56, boots=False):
    for (part, hip, knee, ankle), size, lit in zip(legs(b), (b.leg * .93, b.leg), (.02, 0.)):
        leg(f, part, hip, knee, (ankle[0], ankle[1]), ramp, size + more, lit + bias)
        f.stroke([(knee[0] - 2.4, knee[1] - 2), (knee[0] + 2.6, knee[1] - .4)], -.22, .45, part)
        f.stroke([(ankle[0] - 1.6, 53), (ankle[0] + 2.2, 54)], -.24, .45, part)
    x, w = across(b, 37)
    f.limb("seat", [(x - w + 1.4, 37.4, 2.5), (x, 39.4, 3.1), (x + w - 1.4, 37.4, 2.4)], ramp, (), bias=bias - .02, gain=.7)


def boots(f, b, ramp, top=48.6, bias=.02, trim=None, laces=False, sole=None, thick=0.):
    for (x, y), part, (_, hip, knee, ankle), lit in zip(feet(b), ("farboot", "boot"), legs(b), (.03, 0.)):
        x += .1
        z = b.leg
        shoe(f, part, x, y, ramp, bias + lit, 6.2 - .5 * b.woman)
        kx = part_way(knee, ankle, max(0, (top - knee[1]) / (ankle[1] - knee[1])))[0]
        f.limb(part, [(kx, top, 2.75 * z + .5 + thick), ((kx + x) / 2, (top + y - 2) / 2, 2.6 * z + .4 + thick), (x, y - 2, 2.1 + thick)], ramp, (part,), bias=bias + lit)
        if trim:
            f.limb(part + "t", [(kx - 2 * z - .4, top, 1.05), (kx + 2 * z + .6, top - .2, 1.05)], trim, (), bias=.1 + lit)
        if laces:
            for k in (8, 5.6, 3.4):
                if y - k > top:
                    f.stroke([(x - 2, y - k), (x + 3, y - k + .8)], -.3, .35, part)
        if sole:
            for k in (-1, 1, 3, 5):
                f.dot(round(x) + k, y + 2, HEX[sole][5])


# ------------------------------------------------------------ next the skin

@wear("linen_tunic", "trunk")
def _(f, b):
    shell(f, b, "ivory", .45, -.10, .78)
    bosom(f, b, "ivory", "coat", -.08)
    x, w = across(b, 24)
    f.stroke([(32.4, 18), (31.8, 23)], -.4, .5, "coat")
    f.stroke([(x - w * .7, 28), (x - 1, 33)], -.18, .45, "coat")
    f.stroke([(x + w * .7, 28), (x + 2, 33)], -.18, .45, "coat")
    skirt(f, b, "ivory", 44.6, 1.6, 4.4, -.08, deep=.24, ragged=.05)
    girdle(f, b, buckle=False, r=1.05)


@wear("linen_tunic", "arms")
def _(f, b):
    sleeves(f, b, "ivory", .8, .35, -.08)


@wear("wool_tunic", "trunk")
def _(f, b):
    shell(f, b, "dye", .6, -.02, .8)
    bosom(f, b, "dye", "coat", 0)
    x, w = across(b, 24)
    f.stroke([(x - w * .7, 28), (x - 1, 34)], -.18, .45, "coat")
    f.stroke([(x + w * .7, 28), (x + 2, 34)], -.18, .45, "coat")
    skirt(f, b, "dye", 46, 2.2, 4.2, .02, hem="wool")
    f.limb("neckline", [(28.6, 19.6, .8), (31.8, 21.4, .9), (36, 19.4, .8)], "wool", (), bias=.12, line=1)
    girdle(f, b)


@wear("wool_tunic", "arms")
def _(f, b):
    sleeves(f, b, "dye", 1.86, .4, .0, hem="wool")


@wear("padded_jack", "trunk")
def _(f, b):
    path = shell(f, b, "wool", 1., -.02, .72)
    skirt(f, b, "wool", 45, 1.6, 1., 0, deep=.1, part="coat")
    x, w = across(b, 27)
    for k in range(-3, 5):                                       # quilted in long rows
        f.stroke([(31.4 + k * 2.5 * w / 8, 19), (31.4 + k * 2.4 * w / 8, 30), (31.4 + k * 2.9 * w / 8, 45)], -.40, .42, "coat")
        f.stroke([(32.3 + k * 2.5 * w / 8, 19), (32.3 + k * 2.4 * w / 8, 30), (32.3 + k * 2.9 * w / 8, 45)], .12, .4, "coat")
    for y in (22, 26, 30, 34):
        f.dot(32, y, HEX["bone"][6])
    girdle(f, b)


@wear("padded_jack", "arms")
def _(f, b):
    sleeves(f, b, "wool", 1.8, .7, -.02)
    for part, (sh, el, wr), z, lit in both(b):
        for a, c, ts in ((sh, el, (.2, .5, .8)), (el, wr, (.15, .45))):
            for t in ts:
                x, y = part_way(a, c, t)
                ux, uy = c[0] - a[0], c[1] - a[1]
                n = math.hypot(ux, uy)
                f.stroke([(x - uy / n * 4, y + ux / n * 4), (x + uy / n * 4, y - ux / n * 4)], -.26, .35, part + "sleeve")


# ------------------------------------------------------------ on the body

@wear("hide_vest", "trunk")
def _(f, b):
    x, w = across(b, 26)
    m = b.torso
    for s, lit in ((-1, -.06), (1, .08)):                        # open down the front
        f.fur("coat", [(x + s * w * .62, 20.4, 2.9), (x + s * w * .66, 26, 3.3), (x + s * w * .56, 32, 2.7), (x + s * w * .66, 37.4, 2.7)],
              "fur", ang=1.6, spread=.35, length=4, w=1., bias=.10 + lit)
    girdle(f, b, y=35.4, more=1.4)
    for y in (25, 29):
        f.stroke([(x - 2.6, y), (x + 3.6, y + 1)], -.5, .45)


@wear("robe", "trunk")
def _(f, b):
    x, w = across(b, 24)
    hx, hw = across(b, 37)
    f.cloth("robe", [(x - w * .8, 24), (hx - hw - 4, 42), (hx - hw - 8.6, 59.6)], [(x + w * .9, 24), (hx + hw + 4.4, 42), (hx + hw + 8.4, 59.6)], "dye", 6.2, .15,
            bias=.0, hem="gold", sway=.3)
    shell(f, b, "dye", .8, -.02, .84)
    bosom(f, b, "dye", "coat", .0)
    f.stroke([(29, 19), (31.6, 27), (31.4, 36)], -.35, .5, "coat")
    f.limb("collar", [(28, 19.4, .8), (31.6, 26.6, .9), (36.4, 19, .8)], "gold", (), bias=-.06, line=1)
    f.cloth("front", [(x - 1, 38), (x - 2, 48), (x - 3.4, 59.6)], [(x + 4, 38), (x + 5.6, 48), (x + 6.4, 59.6)], "dye", 2.2, .1, bias=.10, hem="gold")
    girdle(f, b, "gold", y=35.4, buckle=False, bias=-.06)
    f.limb("cord", [(x + .6, 37, .9), (x, 43, .8), (x + 1, 48, .7)], "gold", (), bias=-.04)


@wear("robe", "arms")
def _(f, b):
    sh, el, wr = far_arm(b)
    heroes.sleeve(f, sh, "dye", "skin", bias=.06)
    sh, el, wr = near_arm(b)
    f.cloth("sleeven", [(sh[0] - 3.4, sh[1]), (el[0] - 2.6, el[1] + 3), (el[0] - 3, 44)], [(sh[0] + 3.6, sh[1] + 1), (el[0] + 5.6, el[1] + 3), (el[0] + 6.4, 42.4)],
            "dye", 3, .2, bias=.02, hem="gold")
    f.lump("sleeven", sh[0], sh[1] + .4, 4 * b.arm + 1, 4 * b.arm + .6, "dye", joins=("sleeven",), bias=.02)


def lappets(f, b, ramp, long, n=6, studs="gold", bias=.1):
    """Strips that hang from the belt."""
    x, w = across(b, 37)
    for k in range(n):
        t = k / (n - 1) * 2 - 1
        a, c = x + t * w * .95, x + t * (w + 2.6)
        f.limb("strips", [(a, 36.6, 1.3), ((a + c) / 2, 41, 1.35), (c, long, 1.25)], ramp, (), bias=bias + .05 * t, line=2)
        f.dot(round(c), round(long + .5), HEX[studs][4 + (t > 0)])


@wear("leather_coat", "trunk")
def _(f, b):
    path = shell(f, b, "leather", .8, .0, .74)
    bosom(f, b, "leather", "coat", -.02)
    x, w = across(b, 26)
    f.stroke([(32, 19), (31.8, 36)], -.42, .5, "coat")
    for y in (22, 25, 28, 31):
        f.stroke([(30, y), (33.8, y + .8)], .3, .35, "coat")
    f.stroke([(x - w, 21.6), (x - w * .5, 27), (x - w * .5, 35)], -.2, .45, "coat")
    skirt(f, b, "leather", 45.4, 2., 3.2, .0, deep=.22, hem="umber", slit=True)
    girdle(f, b, "umber")


@wear("leather_coat", "arms")
def _(f, b):
    sleeves(f, b, "leather", .9, .7, .0, hem="umber")


@wear("studded_coat", "trunk")
def _(f, b):
    shell(f, b, "black", 1., .06, .80)
    x, w = across(b, 26)
    skirt(f, b, "black", 45, 2., 2.6, .10, deep=.16, hem="leather")
    for j, y in enumerate(range(20, 45, 3)):
        cx, cw = across(b, min(y, 37))
        cw += .6 + max(0, y - 36) * .18
        n = 5 + (b.leg > 1.05)
        for k in range(n):
            t = (k + (.5 if j % 2 else 0)) / (n - .5) * 2 - 1
            f.dot(round(cx + t * (cw - .8)), y, HEX["steel"][4 if t < -.3 else 6])
    f.stroke([(32, 19), (31.8, 34)], -.4, .45, "coat")
    girdle(f, b)


@wear("studded_coat", "arms")
def _(f, b):
    sleeves(f, b, "black", .92, .8, .10, hem="leather")
    for part, (sh, el, wr), z, lit in both(b):
        for t, s in ((.0, -1), (.05, 1), (.35, 0), (.6, -1), (.62, 1)):
            x, y = part_way(sh, el, t)
            f.dot(round(x + s * 2), round(y), HEX["steel"][5 if part == "far" else 4])


@wear("scale_coat", "trunk")
def _(f, b):
    shell(f, b, "gold", 1.1, .02, .80)
    skirt(f, b, "gold", 46, 2.4, 1.2, .06, deep=.1, part="coat")
    x, w = across(b, 37)
    scales(f, x - w - 5, x + w + 6, 19, 47, "coat")
    f.limb("yoke", [(27.4, 19.6, 1.3), (31.8, 21.6, 1.4), (37, 19.4, 1.2)], "leather", (), bias=.05)
    girdle(f, b, "umber")


@wear("scale_coat", "arms")
def _(f, b):
    sleeves(f, b, "gold", .8, 1., .0, hem="leather")
    for part, (sh, el, wr), z, lit in both(b):
        scales(f, min(sh[0], el[0]) - 5, max(sh[0], el[0]) + 5, sh[1] - 5, el[1] + 3, part + "sleeve")


def mail_trunk(f, b, long):
    shell(f, b, "iron", .9, .04, .78)
    bosom(f, b, "iron", "coat", .02)
    skirt(f, b, "iron", long, 2.2, 1.6, .08, deep=.12, part="coat", ragged=.08)
    x, w = across(b, 37)
    rings(f, x - w - 7, x + w + 8, 16, long + 2, "coat")


@wear("chainmail_coat", "trunk")
def _(f, b):
    mail_trunk(f, b, 44)
    f.limb("yoke", [(27.4, 19.6, 1.2), (31.8, 21.4, 1.3), (37, 19.4, 1.1)], "leather", (), bias=.08)
    girdle(f, b)


@wear("chainmail_coat", "arms")
def _(f, b):
    sleeves(f, b, "iron", .78, .8, .08)
    for part, (sh, el, wr), z, lit in both(b):
        rings(f, min(sh[0], el[0]) - 6, max(sh[0], el[0]) + 6, sh[1] - 6, el[1] + 4, part + "sleeve")


@wear("mail_hauberk", "trunk")
def _(f, b):
    mail_trunk(f, b, 50)
    x, w = across(b, 37)
    f.stroke([(x + 1, 40), (x + 1.4, 51)], -.6, .8, "coat")
    f.limb("yoke", [(26.8, 19.8, 1.3), (31.8, 22, 1.4), (37.6, 19.6, 1.2)], "gold", (), bias=-.04)
    girdle(f, b, "umber", more=1.4)


@wear("mail_hauberk", "arms")
def _(f, b):
    sleeves(f, b, "iron", 1.9, .7, .08)
    for part, (sh, el, wr), z, lit in both(b):
        rings(f, min(sh[0], el[0], wr[0]) - 6, max(sh[0], el[0], wr[0]) + 6, min(sh[1], wr[1]) - 6, max(el[1], wr[1]) + 4, part + "sleeve")


@wear("cuirass", "trunk")
def _(f, b):
    lappets(f, b, "leather", 45.4)
    path = shell(f, b, "gold", 1.1, -.04, .86, low=36)
    x, w = across(b, 23.5)
    n = w / 8.6
    f.swell("coat", x - 4.4 * n, 22.6, 5 * n, 4, .12, .02)
    f.swell("coat", x + 4.8 * n, 22.6, 4.2 * n, 4, -.14, .10)
    f.stroke([(x + .6, 20), (x + .7, 34)], -.3, .45, "coat")
    f.stroke([(x - 8.6 * n, 24.6), (x - 5 * n, 26.6), (x, 25.6), (x + 5 * n, 26.6), (x + 8 * n, 24.8)], -.40, .5, "coat")
    for y in (29, 31.6):
        f.stroke([(x - 3.8 * n, y), (x + 4.4 * n, y)], -.18, .4, "coat")
    f.limb("rim", [(27.6, 19.6, .9), (31.8, 21.4, 1.), (36.8, 19.4, .9)], "gold", (), bias=.10)
    hx, hw = across(b, 35)
    f.limb("rim", [(hx - hw - .6, 34.6, 1.1), (hx, 36.4, 1.2), (hx + hw + .6, 34.6, 1.1)], "gold", (), bias=.04)


@wear("cuirass", "arms")
def _(f, b):
    for part, (sh, el, wr), z, lit in both(b):
        for k in range(3):                                       # strips over the shoulder
            t = .12 + k * .02
            x, y = part_way(sh, el, .30)
            ux, uy = el[0] - sh[0], el[1] - sh[1]
            n = math.hypot(ux, uy)
            d = (k - 1) * 2.5 * z
            f.limb(part + "strip", [(sh[0] - uy / n * d, sh[1] + ux / n * d, 1.4 * z + .3), (x + ux / n * 2 - uy / n * d * 1.15, y + uy / n * 2 + ux / n * d * 1.15, 1.35 * z + .2)], "leather", (), bias=.08 + lit, line=2)
        f.limb(part + "cap", [(sh[0] - 2.6 * z, sh[1] - 1.4, 1.7 * z), (sh[0] + 1.6 * z, sh[1] - 2.2, 1.8 * z)], "gold", (), bias=lit, line=2)


@wear("breastplate", "trunk")
def _(f, b):
    skirt(f, b, "steel", 43, 3.4, .6, -.02, deep=.06, part="faulds")
    for y in (38.4, 40.8):
        x, w = across(b, 37)
        f.stroke([(x - w - 4, y - .6), (x, y + 1), (x + w + 4, y - .6)], -.40, .45, "faulds")
        f.stroke([(x - w - 4, y + .5), (x, y + 2.1), (x + w + 4, y + .5)], .16, .4, "faulds")
    shell(f, b, "steel", 1.3, -.06, .84, low=36)
    x, w = across(b, 25)
    f.stroke([(x + 1.8, 20), (x + 2.2, 35)], .28, .55, "coat")
    f.stroke([(x + .8, 20), (x + 1, 35)], -.22, .45, "coat")
    f.stroke([(x - w, 30.6), (x, 32.6), (x + w, 30.4)], -.34, .45, "coat")
    f.stroke([(x - w, 31.7), (x, 33.7), (x + w, 31.5)], .16, .4, "coat")
    f.limb("rim", [(27.4, 19.4, 1.1), (31.8, 21.2, 1.2), (37, 19.2, 1.1)], "gold", (), bias=-.02)
    for s in (-.8, .84):
        f.dot(round(x + s * w), 22, HEX["gold"][5])
    girdle(f, b, y=35, more=1.6)


@wear("breastplate", "arms")
def _(f, b):
    for part, (sh, el, wr), z, lit in both(b):
        p = part + "plate"
        for t, r in ((.56, 3.7), (.30, 4.2), (.02, 4.7)):        # three plates, the top one last
            x, y = part_way(sh, el, t)
            f.limb(p, [(x - 2.4 * z, y + .8, r * z * .72), (x, y - .4, r * z * .86), (x + 2.2 * z, y + .2, r * z * .72)], "steel", (p,), bias=lit - .04, line=2)
        f.stroke([(sh[0] - 3 * z, sh[1] - 3), (sh[0] + 2 * z, sh[1] - 3.4)], .24, .5, p)


# ------------------------------------------------------------ over all

def mantle(f, b, ramp, bias=0., gain=.8, thick=0.):
    (nx, ny), (fx, fy) = b.near[0], b.far
    f.limb("mantle", [(nx - 1.4, ny + 1.8, 3.2 * b.arm + .9 + thick), (nx + 3, ny - 1.8, 3.3 + thick), (31, 21, 2.9 + thick), (fx - 1.6, fy - .4, 2.6 + thick), (fx + .6, fy + 1, 2.6 * b.arm + .5 + thick)], ramp, (), bias=bias, gain=gain)
    f.stroke([(nx - 3.6, ny + 4), (nx + 3, ny + .8), (31, 23), (fx, fy + 2.6)], -.26, .45, "mantle")
    f.stroke([(nx - 1, ny - 1), (nx + 5, ny - 2.6)], .12, .5, "mantle")


def cape(f, b, ramp, bias=-.06, long=56, ragged=.08, hem=None, deep=.3):
    nx = b.near[0][0]
    f.cloth("cape", [(nx - .6, 20), (nx - 7.4, 32), (nx - 11.6, 45), (nx - 13.6, long)], [(33, 19.4), (29, 32), (26.6, 45), (26, long + 1)], ramp, 4.6, .2, deep=deep, bias=bias, ragged=ragged, sway=.5, hem=hem)


@wear("wool_cloak", "back")
def _(f, b):
    cape(f, b, "dye", hem="wool", ragged=0)


@wear("wool_cloak", "front")
def _(f, b):
    mantle(f, b, "dye", .02)
    f.art(33, 21, ".de.\nckSe\n.bd.", {**GOLD, "k": HEX["red"][3], "S": HEX["red"][6]})


@wear("dark_cloak", "back")
def _(f, b):
    cape(f, b, "black", .06, 58, .14)


@wear("dark_cloak", "front")
def _(f, b):
    mantle(f, b, "black", .10, .9, .3)
    f.limb("mantle2", [(26, 19, 2.4), (31, 21.6, 2.3), (36.6, 19, 2.1)], "black", (), bias=.16)
    f.art(32, 22, "ab\nba", {"a": HEX["steel"][5], "b": HEX["steel"][3]})


@wear("fur_cloak", "back")
def _(f, b):
    nx = b.near[0][0]
    f.fur("cloak", [(nx - .6, 24, 5.4), (nx - 5, 34, 6), (nx - 7.6, 44, 5.8), (nx - 8.6, 52, 4.6)], "fur", ang=1.72, spread=.3, length=6.2, w=1.15, bias=.06)


@wear("fur_cloak", "front")
def _(f, b):
    (nx, ny), (fx, fy) = b.near[0], b.far
    f.fur("collar", [(nx - 3, ny + 3.4, 3.4 * b.arm + .6), (nx + .6, ny - .6, 4), (28, 20.2, 3), (36, 20.2, 3), (fx + 1, fy + 1, 2.8 * b.arm + .8)], "fur", ang=1.65, spread=.45, length=5, w=1.0, bias=.16)
    f.art(32, 22, "567\n456", keys("bone"))


@wear("surcoat", "trunk")
def _(f, b):
    x, w = across(b, 26)
    shell(f, b, "dye", 1.5, .02, .84)
    f.stroke([(x - w * .8, 27), (x - 1, 34)], -.2, .45, "coat")
    f.stroke([(x + w * .8, 27), (x + 2, 34)], -.2, .45, "coat")
    skirt(f, b, "dye", 51, 1.4, 3.4, .04, hem="gold", slit=True)
    f.art(29, 23, ".d.\\nbSd\\ncSe\\n.e.".replace("\\n", "\n"), {**GOLD, "S": HEX["gold"][7]})
    f.art(28, 24, "c...e", GOLD)
    girdle(f, b, more=1.9)


# ------------------------------------------------------------ on the arms

def cuffs(f, b, ramp, a=.25, c=.95, r=2.75, bias=.02, studs=None, rim=None, joins=()):
    for part, (sh, el, wr), z, lit in both(b):
        p = part + "cuff"
        s, e = part_way(el, wr, a), part_way(el, wr, c)
        f.limb(p, [(*s, r * z + .55), (*part_way(s, e, .5), r * z * .92 + .4), (*e, r * z * .68 + .5)], ramp, joins, bias=bias + lit)
        if studs:
            for t in (.2, .6):
                q = part_way(s, e, t)
                f.dot(round(q[0]), round(q[1]), HEX[studs][5])
        if rim:
            f.limb(p + "r", [(s[0] - 1.6 * z, s[1], 1.), (s[0] + 1.6 * z, s[1] + (.4 if part == "arm" else -.2), 1.)], rim, (), bias=lit + .05, line=1)


@wear("leather_bracers", "arms")
def _(f, b):
    cuffs(f, b, "leather", studs="gold", bias=.04)


@wear("armguards", "arms")
def _(f, b):
    cuffs(f, b, "gold", .10, .95, 2.9, -.06, rim="gold")
    for part, (sh, el, wr), z, lit in both(b):
        s, e = part_way(el, wr, .3), part_way(el, wr, .9)
        f.stroke([(s[0] + .8, s[1]), (e[0] + .6, e[1])], .3, .4, part + "cuff")


@wear("mail_mittens", "arms")
def _(f, b):
    cuffs(f, b, "iron", .1, 1., 2.9, .06)
    for part, (sh, el, wr), z, lit in both(b):
        rings(f, min(el[0], wr[0]) - 5, max(el[0], wr[0]) + 5, min(el[1], wr[1]) - 4, max(el[1], wr[1]) + 4, part + "cuff")
    closed(f, "iron", .06)
    hang(f, *HAND, "iron", bias=.04)


@wear("gauntlets", "arms")
def _(f, b):
    cuffs(f, b, "steel", .05, 1., 3.1, -.06, rim="steel")
    for part, (sh, el, wr), z, lit in both(b):
        s = part_way(el, wr, .62)
        f.stroke([(s[0] - 3, s[1]), (s[0] + 3, s[1] + .4)], -.36, .4, part + "cuff")
    closed(f, "steel", -.04)
    hang(f, *HAND, "steel", bias=-.06)


# ------------------------------------------------------------ on the legs

@wear("wool_trousers", "trunk")
def _(f, b):
    hose(f, b, "wool", .08, -.02)


@wear("hide_kilt", "trunk")
def _(f, b):
    x, w = across(b, 37)
    for k, t in enumerate((-.9, -.45, 0, .45, .9)):
        f.fur("kilt", [(x + t * w, 37.6, 2.1), (x + t * (w + 1.6), 42, 2.2)], "fur", ang=1.57, spread=.3, length=4.6, w=.95, bias=.10 + .05 * t)
    girdle(f, b, y=35.8)


@wear("leather_legs", "trunk")
def _(f, b):
    hose(f, b, "leather", .10, .02)
    for (part, hip, knee, ankle), lit in zip(legs(b), (.02, 0)):
        for t in (.2, .45, .7):
            x, y = part_way(hip, knee, t)
            f.dot(round(x + (3 if part == "farleg" else -2)), round(y), HEX["fur"][6])


@wear("chainmail_legs", "trunk")
def _(f, b):
    hose(f, b, "iron", .14, .08)
    for part, hip, knee, ankle in legs(b):
        rings(f, min(hip[0], ankle[0]) - 7, max(hip[0], ankle[0]) + 7, 36, 57, part)
    x, w = across(b, 37)
    rings(f, x - w - 3, x + w + 3, 34, 44, "seat")


def greaves(f, b, ramp, bias=-.04, thigh=False, trim=None):
    for (part, hip, knee, ankle), lit in zip(legs(b), (.03, 0.)):
        z = b.leg
        (kx, ky), (ax, ay) = knee, ankle
        p = part + "g"
        if thigh:
            mx, my = part_way(hip, knee, .5)
            f.limb(part + "th", [(*part_way(hip, knee, .22), 4.6 * z), (mx, my, 4.4 * z), (kx, ky - 1.4, 3.3 * z)], ramp, (), bias=bias + lit, gain=.88)
            f.stroke([(mx + 1.4, my - 3), (kx + 1, ky - 3)], .24, .45, part + "th")
            f.stroke([(mx - 4, my + 1.6), (mx + 4, my + 2.4)], -.3, .4, part + "th")
        f.limb(p, [(kx - .1, ky + 2.4, 3.1 * z + .3), ((kx + ax) / 2 - .3, ky + 5.6, 3. * z + .3), (ax, 55, 2. * z + .3)], ramp, (), bias=bias + lit)
        f.stroke([(kx + .9, ky + 2.6), (ax + .7, 55)], .26, .42, p)
        f.stroke([(kx - 3, ky + 5), (kx + 3.4, ky + 5.2)], -.26, .35, p)
        f.lump(p + "k", kx + .4, ky, 2.9 * z + .2, 2.4 * z + .2, ramp, bias=bias + lit + .08)
        f.stroke([(kx - 2.2, ky + .4), (kx + 3, ky + .2)], -.22, .35, p + "k")


@wear("greaves", "trunk")
def _(f, b):
    greaves(f, b, "gold", -.06)


@wear("leg_plates", "trunk")
def _(f, b):
    x, w = across(b, 37)
    f.limb("seat", [(x - w + 1.4, 37.4, 2.5), (x, 39.4, 3.1), (x + w - 1.4, 37.4, 2.4)], "black", (), bias=.02, gain=.7)
    greaves(f, b, "steel", -.06, thigh=True)
    for (x, y), part, lit in zip(feet(b), ("farsab", "sab"), (.02, -.02)):
        shoe(f, part, x, y, "steel", lit - .04, 6.4)
        for k in (2, 4):
            f.stroke([(x + k, y - .4), (x + k + .5, y + 2)], -.32, .35, part)


# ------------------------------------------------------------ on the feet

@wear("sandals", "trunk")
def _(f, b):
    for (x, y), part, lit in zip(feet(b), ("farsole", "sole"), (.05, 0.)):
        f.limb(part, [(x - 1.6, y + 1.7, .8), (x + 2.6, y + 2, .8), (x + 5.8, y + 2, .7)], "leather", (), bias=.04 + lit, line=1)
        for a, c in (((x - 2.2, y - 1), (x + 2, y - .4)), ((x - 2.2, y - 4), (x + 1.8, y - 3)), ((x + 2.8, y - .4), (x + 3.6, y + 1.4))):
            f.limb(part + "s", [(*a, .5), (*c, .5)], "leather", (), bias=.06 + lit, line=1)


@wear("linen_boots", "trunk")
def _(f, b):
    boots(f, b, "ivory", 51, -.14, laces=True)


@wear("leather_boots", "trunk")
def _(f, b):
    boots(f, b, "leather", 48.4, .02, trim="umber", laces=True)


@wear("fur_boots", "trunk")
def _(f, b):
    for (x, y), part, lit in zip(feet(b), ("farboot", "boot"), (.05, 0.)):
        shoe(f, part, x, y, "leather", lit, 6)
        f.fur(part, [(x + .4, y - 8, 2.7), (x + .1, y - 3, 2.4)], ang=1.65, spread=.35, length=3.6, w=.85, bias=.24 + lit)
        f.stroke([(x - 3, y - 7), (x + 3, y - 5.2)], -.38, .4, part)
        f.stroke([(x + 3, y - 5.2), (x - 2.6, y - 2.8)], -.34, .4, part)


@wear("nailed_boots", "trunk")
def _(f, b):
    boots(f, b, "black", 47.4, .12, trim="leather", sole="steel", thick=.2)


# ------------------------------------------------------------ on the head

CX, CY = 33.6, 9.                              # the middle of every head


def crown_of(kind):
    def put(f, b=None):
        kept, heroes.KIT = heroes.KIT, heroes.Kit(helm=kind, strike=heroes.KIT.strike)
        heroes.crown(f, CX, CY, 1.)
        heroes.KIT = kept
    return put


def open_face(f, rx=4.1, ry=4.7, dx=2.4, dy=2.2):
    """Leaves the face free of what was just put round the head."""
    d, *_ = f.egg(CX + dx, CY + dy, rx, ry, 0)
    f.mat[d <= 1] = -1


WEAR["leather_cap"] = {"head": crown_of("cap")}
WEAR["lampbearers_helm"] = {"head": crown_of("lamp")}
WEAR["crown_of_the_low_door"] = {"head": crown_of("crown")}


def drape(f, part, ramp, bias=0.):
    """What a hood or a coif spreads over the neck and shoulders."""
    f.lump(part, 31.2, 20.2, 8.2, 3.7, ramp, joins=(), bias=bias - .02, gain=.8)
    f.limb(part, [(CX - 1.4, CY + 5, 4.8), (CX - 2, CY + 9, 5.2)], ramp, (), bias=bias, gain=.8, line=1)


@wear("chainmail_coif", "head")
def _(f, b=None):
    drape(f, "coif", "iron", .02)
    f.lump("coif", CX - .5, CY, 7.1, 8, "iron", joins=("coif",), bias=.04, gain=.8)
    rings(f, CX - 11, CX + 10, CY - 9, CY + 18, "coif")
    open_face(f)


def hood_shape(f, ramp, bias=.02):
    drape(f, "hood", ramp, bias)
    f.lump("hood", CX - .8, CY - .4, 7.4, 8.4, ramp, joins=("hood",), bias=bias, gain=.84)
    f.stroke([(CX - 1.2, CY + 1.4), (CX + 1, CY - 2.8), (CX + 5, CY - 2.4)], .22, .55, "hood")
    f.stroke([(CX - 5, CY - 5), (CX - 6, CY + 3), (CX - 4, CY + 8)], -.2, .5, "hood")
    open_face(f)


@wear("mourners_hood", "head")
def _(f, b=None):
    hood_shape(f, "black", .06)


@wear("wool_hood", "head")
def _(f, b=None):
    hood_shape(f, "dye", .0)


@wear("felt_hat", "head")
def _(f, b=None):
    f.art(24, 0, """
......1233445......
.....123344556.....
....11233445556....
....11223344555....
....rrRRRSSSSSS....
...11122334455666..
.1111222233344455666
00000000000000000000
""", {**keys("wool"), "r": HEX["black"][1], "R": HEX["black"][2], "S": HEX["black"][4]}, "hat")


@wear("wolf_hood", "head")
def _(f, b=None):
    f.fur("hood", [(CX - 3, CY + 8, 5), (CX - 4, CY + 2, 4.6), (CX - 2, CY - 3.4, 5.2)], "fur", ang=1.8, spread=.35, length=4, w=1, bias=.10)
    open_face(f, 4.4, 5, 2.4, 2.6)
    f.art(25, 0, """
..12.....24......
..123...2345.....
..1233.334565....
.1123334455665...
.112334455566776.
1122334455k667777
112233444455566kk
.12233.45.5.6.6..
.......7..7.7.7..
""", {**keys("fur"), "k": "0f0a0d"}, "wolf")


def dome(f, ramp, bias=0., tall=6., low=0.):
    f.lump("dome", CX - .5, CY - 2.4 + low, 6.9, tall, ramp, joins=(), bias=bias, gain=.84, line=2)
    cut = f.mat[:].copy()
    from sculpt import Y
    cut = (Y > CY + 1.2 + low) & (f.part == f.pid("dome"))
    f.mat[cut] = -1


def band(f, ramp, bias=.0, r=1.15, y=0.):
    f.limb("brim", [(CX - 7.1, CY + .6 + y, r), (CX - .4, CY + 1. + y, r), (CX + 6.3, CY + .2 + y, r)], ramp, (), bias=bias, line=1)


@wear("skullcap", "head")
def _(f, b=None):
    dome(f, "steel", -.10)
    f.stroke([(CX - .4, CY - 8), (CX + .8, CY)], .26, .5, "dome")
    band(f, "iron", .14, y=-1.4)
    for x in (-5, -2, 1, 4):
        f.dot(round(CX + x), round(CY - .8), HEX["steel"][6])


def nose(f, ramp="steel", x=4.):
    f.limb("nasal", [(CX + x, CY - 1, 1.1), (CX + x + .5, CY + 4, .8)], ramp, (), bias=.08, line=1)


@wear("nasal_helm", "head")
def _(f, b=None):
    f.lump("neckpiece", CX - 5.4, CY + 3.6, 2.5, 5.6, "iron", joins=(), bias=.02, line=1)
    rings(f, CX - 9, CX - 2, CY - 2, CY + 11, "neckpiece")
    dome(f, "steel", -.08, 6.8)
    f.stroke([(CX - .2, CY - 9), (CX + 1.4, CY)], .3, .5, "dome")
    f.stroke([(CX + .8, CY - 9), (CX + 2.4, CY)], -.3, .4, "dome")
    band(f, "gold", -.02, y=-1.4)
    nose(f)


@wear("horned_helm", "head")
def _(f, b=None):
    f.limb("horn", [(CX - 5.4, CY - 1.6, 1.9), (CX - 10, CY - 2.4, 1.8), (CX - 12.6, CY - 5.4, 1.2), (CX - 12.2, CY - 8.6, .4)], "bone", (), bias=-.05)
    f.limb("horn", [(CX + 4.6, CY - 2.4, 1.8), (CX + 7.6, CY - 3.4, 1.6), (CX + 8.8, CY - 6, 1.1), (CX + 7.8, CY - 8.6, .4)], "bone", (), bias=.08)
    for a, c in (((CX - 8, CY - 4.6), (CX - 8.4, CY - .4)), ((CX - 11, CY - 5.6), (CX - 9.4, CY - 2.6)), ((CX + 6, CY - 5), (CX + 6.6, CY - 2))):
        f.stroke([a, c], -.3, .3, "horn")
    f.lump("neckpiece", CX - 5.4, CY + 3.2, 2.4, 5, "iron", joins=(), bias=.08, line=1)
    dome(f, "iron", .06, 6.4)
    f.stroke([(CX - .2, CY - 9), (CX + 1.4, CY)], .26, .5, "dome")
    band(f, "gold", -.02, y=-1.2)
    nose(f, "gold")


@wear("crested_helm", "head")
def _(f, b=None):
    f.art(26, 0, """
.......rRRSS....
.....rrRRRRSS...
...rrRRRRRRRSS..
..rrRRqqqqRRRS..
.rrRqabbbccqRS..
.rRqabbccddcq...
rrRqabbcddddd...
rrqabbbccddeed..
rrqabbbccdddeee.
rrqabb...kd...d.
rrqabb...kd....
.rqabbb...d.....
.rqaabbc........
.rrqabbc........
..rqaabc........
..rr.aab........
...r............
""", {**GOLD, "k": HEX["gold"][1], "r": HEX["red"][2], "R": HEX["red"][4], "S": HEX["red"][6], "q": HEX["gold"][1]}, "helm")


@wear("great_helm", "head")
def _(f, b=None):
    f.art(26, 1, """
....2344556.....
..12334455667...
.1123344556677..
.1123344556677..
.1122334455667..
.1122334455666..
.aabbbccdcddde..
.11kkkkkbkkkk6..
.112233kdk4566..
.1122334c5k5k6..
.11223344c5k56..
.1122334c5k5k6..
.1122334c55666..
.112233445566...
..11223344556...
...112233445....
""", {**keys("steel"), **GOLD, "k": "08060a"}, "helm")
