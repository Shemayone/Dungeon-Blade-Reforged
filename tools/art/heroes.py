"""The looters as the covers of old paperbacks had them, with Radnar and
the barrow lord. `heroes_build.py` turns them into the sheets of
`godot/art/heroic`. Each function models one figure as `Kit` asks for it:
with its own weapon or bare, armoured, helmed, at rest or striking.

Whatever is worn is drawn in its place in the figure, under the hair and
the arms; its sheet is what differs from the bare figure. What is held is
the same for all, and closes round the fist at `FIST` (`BLOW` in a strike).
"""
import math
from dataclasses import dataclass

from sculpt import Fig as Clay, LEAN, RAMPS

FIST, BLOW = (44.2, 32), (48.2, 22)


@dataclass
class Kit:
    own: bool = True            # their own weapon, shield and fire
    armour: str = ""            # leather, mail
    helm: str = ""              # cap, coif, lamp, hood, crown
    strike: bool = False


KIT = Kit()


def Fig(*a, **k):
    f = Clay(*a, **k)
    f.striking = KIT.strike
    return f


def fist_at():
    """Where the forward fist is, before the lean of a strike."""
    return (BLOW[0] - LEAN[0], BLOW[1] - LEAN[1]) if KIT.strike else FIST


def fore(f, shoulder, elbow, wrist, ramp, size, bias=.03, cuff=None, r=2.2, cbias=.03):
    """The forward arm, bent at rest and thrown out in a blow."""
    if KIT.strike:
        x, y = fist_at()
        elbow, wrist = ((shoulder[0] + x) / 2 + .4, (shoulder[1] + y) / 2 + 1.6), (x - 1.4, y + .3)
    arm(f, "far", shoulder, elbow, wrist, ramp, size, bias=bias)
    if cuff:
        g = lambda t: (elbow[0] + (wrist[0] - elbow[0]) * t, elbow[1] + (wrist[1] - elbow[1]) * t)
        bracer(f, "cuff", g(.36), g(.86), cuff, r, ("far",), bias=cbias)


def closed(f, ramp, bias=0.):
    grip(f, *fist_at(), ramp, bias=bias)


def wear(f, path=((30.2, 20, 7.3), (31, 24, 8.9), (31.2, 28.6, 7.2), (31.2, 33, 6.2), (31, 36.4, 6.7))):
    """A coat over the body, before belt, arms and hair are drawn."""
    if not KIT.armour:
        return
    p = "coat"
    lean = lambda y: 0
    at = lambda t: path[min(len(path) - 1, int(t * len(path)))]
    x0, x1 = path[0], path[-1]
    if KIT.armour == "mail":
        f.limb(p, path, "iron", bias=.02, gain=.72)
        for y in range(int(x0[1]) - 6, int(x1[1]) + 8):
            for x in range(18, 44):
                k = (x + 2 * (y % 2)) % 4
                f.shade(x, y, .8, .8, -.34 if k < 2 else .14, 0, p)
        f.limb("yoke", [(x0[0] - 5.4, x0[1] + 1, 1.5), (x0[0], x0[1] + 2.6, 1.6), (x0[0] + 5.6, x0[1] + 1, 1.4)], "leather", (), bias=.08)
    else:
        f.limb(p, path, "leather", bias=-.05, gain=.62)
        for k in range(1, 5):                                    # overlapping bands, laced down the front
            t = k / 4.6
            i = min(len(path) - 2, int(t * (len(path) - 1)))
            g = t * (len(path) - 1) - i
            x, y, w = (a + (b - a) * g for a, b in zip(path[i], path[i + 1]))
            f.stroke([(x - w, y - .4), (x, y + 1.2), (x + w, y - .4)], -.40, .5, p)
            f.stroke([(x - w, y + .7), (x, y + 2.3), (x + w, y + .7)], .16, .35, p)
            f.dot(x + 1, y + 2, HEX["gold"][5])
            f.dot(x - w * .62, y + 1, HEX["steel"][5])
            f.dot(x + w * .66, y + 1, HEX["steel"][6])
        f.stroke([(x0[0] + 1, x0[1] - 4), (x1[0] + .6, x1[1] + 3)], -.28, .4, p)


FIRE = """
.....r....
....rR....
.r..RRr...
.R.rRSR.r.
rR.RSYSrR.
rRrSYYSRR.
.RSYWYYSRr
.RSYWWYSRr
rRSWWWWYR.
rRSYWWYSR.
.rRSYYSR..
..rRSSRr..
"""
FIRES = {"r": "6a1420", "R": "c0302a", "S": "ee7034", "Y": "fbcf5e", "W": "fffbe0"}
GHOST = {"r": "12343c", "R": "2f7c7a", "S": "4eaaa0", "Y": "86d6c4", "W": "f4fff4"}


def burning():
    """Fire in the open hand: only at rest, and only when nothing else is
    held. In a strike it is thrown from the fist."""
    return KIT.own and not KIT.strike


def thrown(f):
    """The caster's fire leaving the fist."""
    if KIT.own and KIT.strike:
        x, y = fist_at()
        f.art(round(x) - 1, round(y) - 12, FIRE, FIRES, "fire", True)


def sleeve(f, shoulder, ramp, skin, hem="gold", w=1., bias=.04):
    """The forward arm in a wide sleeve, closing on whatever is held."""
    (sx, sy), (x, y) = shoulder, fist_at()
    if KIT.strike:
        ex, ey, wx, wy = (sx + x) / 2, (sy + y) / 2 + 1.4, x - 2.6, y + .2
        f.cloth("sleeve", [(sx, sy - 2), (ex, ey + 4), (ex + 1, ey + 9 * w)], [(x - 3.4, y - 2.2), (x - 2.6, y + 2), (x - 3.8, y + 7 * w)], ramp, 2, .2, bias=bias, hem=hem)
    else:
        ex, ey, wx, wy = sx + 6, sy + 5, x + .8, y - 2.4
        f.cloth("sleeve", [(ex - 4.4, ey - 1), (ex - 5, ey + 5), (ex - 6, ey + 10 * w)], [(ex + 2, ey - 1), (ex + 1.6, ey + 4), (ex - .6, ey + 9 * w)], ramp, 2, .2, bias=bias, hem=hem)
    f.limb("sleeve", [(sx, sy, 3.6), (ex, ey, 3.1), (wx, wy, 2.3)], ramp, ("sleeve",), bias=bias, gain=.9)
    f.limb("cuffs", [(wx - .2, wy, 2.3), (wx + .1, wy + .1, 2.3)], hem, (), bias=-.05, line=1)


def crown(f, x, y, wide=1.):
    """A cap or a coif over a head whose middle is at (x, y)."""
    if KIT.helm == "cap":
        f.lump("cap", x - .6, y - 2.6, 6.3 * wide, 5.2, "leather", joins=(), bias=-.02, gain=.72, line=2)
        f.stroke([(x - .4, y - 8), (x + .4, y - 3)], .20, .5, "cap")
        f.stroke([(x - 4.4, y - 6), (x - 3.6, y - 2)], -.22, .4, "cap")
        f.stroke([(x + 3.4, y - 6), (x + 3.6, y - 2)], -.22, .4, "cap")
        f.limb("brim", [(x - 6.8 * wide, y - .4, 1.2), (x, y + .5, 1.2), (x + 6.6 * wide, y - .8, 1.1)], "fur", (), bias=.02, line=2)
        f.limb("strap", [(x - 3.4, y + .6, .8), (x - 2.6, y + 4.4, .7)], "leather", (), bias=.05, line=1)
        f.dot(x, y - 8, HEX["gold"][5])
    elif KIT.helm == "coif":
        face, *_ = f.egg(x + 2.4, y + 2.1, 4.3, 4.5, 0)
        kept = {n: getattr(f, n).copy() for n in ("mat", "tone", "part", "raw")}
        f.limb("coif", [(x - 1.6, y + 5, 5.6), (x - 1.8, y + 9.4, 7.4)], "iron", (), bias=-.04, gain=.72)
        f.lump("coif", x - .4, y, 7. * wide, 8., "iron", joins=("coif",), bias=.0, gain=.76)
        for j in range(int(y) - 9, int(y) + 17):
            for i in range(int(x) - 10, int(x) + 10):
                k = (i + 2 * (j % 2)) % 4
                f.shade(i, j, .8, .8, -.32 if k < 2 else .14, 0, "coif")
        for n, a in kept.items():
            m = (face <= 1) & (kept["mat"] >= 0)
            getattr(f, n)[m] = a[m]
        f.stroke([(x - 1.6, y + .4), (x + 1, y - 2.4), (x + 5, y - 1.6)], .3, .45, "coif")
    elif KIT.helm == "lamp":
        f.lump("cap", x - .6, y - 2.2, 6.6 * wide, 6., "iron", joins=(), bias=.0, gain=.76, line=2)
        f.limb("brim", [(x - 6.9 * wide, y + .2, 1.1), (x, y + .8, 1.1), (x + 6.7 * wide, y - .2, 1.)], "gold", (), bias=.0, line=2)
        f.lump("lamp", x + 2.6, y - 5.4, 3., 3., "gold", bias=.1, line=1)
        for i, j in ((2, -6), (3, -6), (2, -5), (3, -5), (1, -5), (4, -5), (2, -4), (3, -4)):
            f.dot(x + i, y + j, "fff096")
    elif KIT.helm == "hood":
        face, *_ = f.egg(x + 2.8, y + 1.8, 4., 4.4, 0)
        kept = {n: getattr(f, n).copy() for n in ("mat", "tone", "part", "raw")}
        f.limb("hood", [(x - 1.6, y + 5, 5.4), (x - 1.8, y + 9, 7.2)], "black", (), bias=.02, gain=.72)
        f.lump("hood", x - .6, y - .6, 7.2 * wide, 8.6, "black", joins=("hood",), bias=.04, gain=.8)
        for n, a in kept.items():
            m = (face <= 1) & (kept["mat"] >= 0)
            getattr(f, n)[m] = a[m]
        f.stroke([(x - 1., y + 1.4), (x + 1, y - 2.8), (x + 5, y - 2)], .3, .5, "hood")
    elif KIT.helm == "crown":
        f.limb("brim", [(x - 6.2 * wide, y - 3.4, 1.4), (x, y - 2.6, 1.4), (x + 6. * wide, y - 3.8, 1.3)], "iron", (), bias=.1, line=2)
        for i, h in ((-5, 3), (-2.4, 4), (.4, 6), (3.2, 4), (5.4, 3)):
            f.limb("spike", [(x + i * wide, y - 4, .9), (x + i * wide, y - 4 - h, .5)], "iron", ("brim",), bias=.16, line=1)
        f.dot(x + .4, y - 3, "96c8fa")

HEX = {k: ["%02x%02x%02x" % tuple(int(v) for v in c) for c in r] for k, r in RAMPS.items()}


def keys(ramp, **more):
    """Digits 0 to 7 as the inks of a ramp, letters for the rest."""
    return {**{str(i): c for i, c in enumerate(HEX[ramp])}, **more}


HAIR = dict(h=HEX["hair"][1], H=HEX["hair"][3], J=HEX["hair"][5], k="0e080d")
GOLD = dict(a=HEX["gold"][2], b=HEX["gold"][3], c=HEX["gold"][4], d=HEX["gold"][5], e=HEX["gold"][7])


def chest(f, ramp, x=31, w=1., lean=0.):
    """Broad chest and narrow waist, turned a little to the right."""
    p = "body"
    f.limb(p, [(x - 1.2 + lean, 19.5, 6.6 * w), (x - .3 + lean, 23.5, 8.4 * w), (x + .3 + lean / 2, 28.5, 6.6 * w),
               (x + .2, 33, 5.3 * w), (x, 37, 5.8 * w)], ramp, gain=.72, bias=.02)
    x += lean
    f.swell(p, x - 7, 26, 2.8, 5, .25, -.12)                     # lats
    f.swell(p, x + 7.2, 26, 2.2, 4.6, -.25, .02)
    f.swell(p, x - 4.6, 22.2, 5 * w, 3.7, .12, .06)             # pectorals
    f.swell(p, x + 4.8, 22.2, 4.2 * w, 3.7, -.14, .10)
    f.stroke([(x + .6, 19.5), (x + .7, 25)], -.28, .45, p)
    f.stroke([(x - 9, 23.8), (x - 6, 26), (x - 2, 26), (x + .6, 24.9)], -.42, .55, p)
    f.stroke([(x + .8, 24.9), (x + 4, 26), (x + 7.4, 25)], -.34, .5, p)
    for k, y in enumerate((27.9, 30.4, 32.9)):                   # belly
        f.swell(p, x - 1.6 - .1 * k, y, 2.1, 1.35, 0, .02)
        f.swell(p, x + 2.7 - .2 * k, y, 1.8, 1.35, 0, .16)
        f.stroke([(x - 3.6, y + 1.25), (x + 4.2, y + 1.25)], -.16, .35, p)
    f.stroke([(x + .6, 26.4), (x + .5, 35)], -.26, .4, p)
    f.stroke([(x - 4.2, 27), (x - 3.9, 34)], -.26, .5, p)
    for y in (26.4, 28.2, 30):                                   # the ribs' teeth
        f.stroke([(x - 7.2 + (y - 26) * .3, y), (x - 4.8, y + 1.2)], -.18, .35, p)
    f.stroke([(x - 7, 18.6), (x - 2, 19.4)], .10, .5, p)
    f.stroke([(x + 2, 19.4), (x + 7, 18.4)], .14, .5, p)
    f.shade(x + 1, 18.6, 4.6, 3, -.34, 0, p)                     # the head's shadow


def arm(f, part, sh, el, wr, ramp, size=1., bias=0., joins=("body",), upper=True):
    (sx, sy), (ex, ey), (wx, wy) = sh, el, wr
    z = size
    ux, uy = ex - sx, ey - sy
    fx, fy = wx - ex, wy - ey
    f.limb(part, [(sx, sy, 3.9 * z), (sx + ux * .45, sy + uy * .45, 3.5 * z), (ex, ey, 2.4 * z),
                  (ex + fx * .3, ey + fy * .3, 2.75 * z), (wx, wy, 1.65 * z)], ramp, joins, bias=bias, gain=.85)
    a = math.atan2(uy, ux)
    f.swell(part, sx, sy - .2, 3.9 * z, 3.6 * z, a, bias + .03)
    f.swell(part, sx + ux * .58, sy + uy * .58, 3.1 * z, 2.5 * z, a, bias + .03)
    n = (-uy, ux)
    L = math.hypot(*n) or 1
    n = (n[0] / L, n[1] / L)
    c = (sx + ux * .33, sy + uy * .33)
    f.stroke([(c[0] - n[0] * 3 * z, c[1] - n[1] * 3 * z), (c[0] + ux * .08, c[1] + uy * .08),
              (c[0] + n[0] * 3 * z, c[1] + n[1] * 3 * z)], -.26, .45, part)
    f.stroke([(ex - n[0] * 2, ey - n[1] * 2), (ex + n[0] * 2, ey + n[1] * 2)], -.16, .5, part)
    f.swell(part, ex + fx * .33, ey + fy * .33, 2.9 * z, 2.2 * z, math.atan2(fy, fx), bias + .05)


def grip(f, x, y, ramp, part="fist", bias=0.):
    """A fist closed round a shaft that runs up and down."""
    f.lump(part, x, y, 2.7, 2.5, ramp, bias=bias + .04)
    for k in (-1.1, .1, 1.3):
        f.stroke([(x - .4, y + k), (x + 2.5, y + k + .1)], -.3, .3, part)
    f.stroke([(x - 2, y - .9), (x - .3, y - 1.2)], .15, .5, part)


def hang(f, x, y, ramp, part="hand", bias=0.):
    """A loose fist at the end of a hanging arm."""
    f.lump(part, x, y, 2.3, 2.6, ramp, .2, joins=("arm",), bias=bias)
    f.stroke([(x + .1, y + .2), (x + .5, y + 2.4)], -.3, .3, part)
    f.stroke([(x + 1.3, y), (x + 1.5, y + 2)], -.25, .3, part)


def leg(f, part, hip, knee, ankle, ramp, size=1., bias=0., joins=()):
    (hx, hy), (kx, ky), (ax, ay) = hip, knee, ankle
    z = size
    mx, my = (hx + kx) / 2, (hy + ky) / 2
    f.limb(part, [(hx, hy, 4.8 * z), (mx, my, 4.5 * z), (kx, ky, 2.9 * z), (kx + (ax - kx) * .35 - .7, ky + (ay - ky) * .35, 3.3 * z),
                  (ax, ay, 1.8 * z)], ramp, joins, bias=bias, gain=.85)
    a = math.atan2(ky - hy, kx - hx)
    f.swell(part, mx + 1.2 * z, my, 5.2 * z, 2.5 * z, a, bias + .06)
    f.swell(part, mx - 1.9 * z, my + 1.4, 3.6 * z, 1.9 * z, a, bias - .06)
    f.stroke([(hx - .6, hy + 2), (mx - .7, my + .6), (kx - .5, ky - 2)], -.2, .45, part)
    f.swell(part, kx + .5, ky, 2 * z, 1.8 * z, 0, bias + .08)
    f.stroke([(kx - 1.8, ky + 1.7), (kx + 1.7, ky + 1.7)], -.22, .4, part)
    f.swell(part, kx + (ax - kx) * .4 - 1.2, ky + (ay - ky) * .4, 2.2 * z, 3.6 * z, 0, bias)


def shoe(f, part, x, y, ramp, bias=0., long=6.5):
    f.limb(part, [(x - .6, y - 3.2, 2.2), (x - .3, y - .4, 2.2), (x + 2.6, y + .5, 1.7), (x + long, y + 1.1, 1.05)], ramp, bias=bias)
    f.stroke([(x - 2.4, y + 1.7), (x + long + .6, y + 2)], -.3, .4, part)


def neck(f, ramp, x0=33, x1=31.6, w=1.):
    f.limb("neck", [(x0, 13.5, 2.5 * w), (x1, 18.6, 3.2 * w)], ramp, ("body",), bias=-.08, gain=.8)
    f.stroke([(x0 - .4, 14.5), (x1 + 1.6, 19)], -.18, .4, "neck")
    f.shade(x0 + .4, 14.4, 3.2, 2, -.25, 0, "neck")


def bracer(f, part, a, b, ramp, r=2.6, joins=(), studs=None, bias=.03):
    f.limb(part, [(*a, r + .25), ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, r), (*b, r - .15)], ramp, joins, bias=bias)
    f.stroke([(a[0] - r, a[1] + .9), (a[0] + r, a[1] + .9)], -.2, .3, part)


def belt(f, pts, ramp="leather", part="belt", bias=.04, studs=()):
    f.limb(part, pts, ramp, bias=bias)
    for x, y in studs:
        f.dot(x, y, HEX["gold"][5])


def shield(f, x=16.4, y=38.6):
    """Bronze and black hide, on the near arm."""
    f.lump("rim", x, y, 10.6, 12.2, "gold", bias=-.06, gain=.95)
    f.lump("face", x + .2, y, 8.7, 10.2, "black", bias=.02)
    f.lump("ring", x + .4, y - .1, 5.6, 6.6, "gold", bias=-.14)
    f.lump("well", x + .5, y - .1, 4.7, 5.6, "red", bias=-.02)
    f.lump("boss", x + .9, y - .4, 2.7, 3.1, "gold", bias=.06)
    for k in range(12):
        a = k * math.pi / 6 + .26
        f.dot(round(x + .1 + 7.2 * math.cos(a)), round(y + 8.6 * math.sin(a)), HEX["gold"][4 if math.cos(a) + -math.sin(a) < 0 else 6])


def held(f, kind):
    """A weapon or tool in the forward fist: `s` runs up it from the fist
    and `v` across it, to the side that strikes."""
    if KIT.strike:
        x, y = fist_at() if f.striking else BLOW
        a = {"spear": .05, "pole": .05, "dagger": .15, "bow": 0, "torch": -.5, "lamp": 0, "pike": .05, "javelin": .05,
             "staff": .3, "estoc": .1, "hornbow": 0, "longbow": 0, "crossbow": 0, "heavybow": 0, "handbow": 0,
             "sling": .8, "flail": 1.22}.get(kind, .95)
        # With the fist extended only thirteen pixels remain to the outline.
        # Bring long edges down steeper and thrusts nearer the viewer.
        if not f.striking:   # a separate layer, already at the leaned fist
            a = {"blade": 1.08, "greatsword": 1.1, "longsword": 1.08, "speaking": 1.07,
                 "hungry": 1.07, "maul": 1.26, "pick": 1.4}.get(kind, a)
        ux, uy = math.cos(a), math.sin(a)
    else:
        (x, y), (ux, uy) = FIST, (0, -1)
        if kind == "dagger":
            ux, uy = math.cos(-.5), math.sin(-.5)
        elif kind in ("crossbow", "heavybow", "handbow"):        # carried level, its nose a little down
            ux, uy = math.cos(.18), math.sin(.18)
    p = lambda s, v=0.: (x + ux * s - uy * v, y + uy * s + ux * v)
    q = lambda s, v, w: (*p(s, v), w)
    n = 1 if not KIT.strike else .8                              # what is long is foreshortened

    def haft(up, down, w=.75, ramp="leather", bias=.1):
        f.limb("haft", [q(-down * n, 0, w), q(up * n, 0, w)], ramp, bias=bias)
        for k in (-4, -5.2, -6.4, -8.4):
            if -k < down:
                f.stroke([p(k, -1), p(k - .5, 1)], -.25, .3, "haft")

    def bar(s, wide, ramp="gold", curl=1.2, w=1.):
        f.limb("guard", [q(s + curl, -wide, .8 * w), q(s, -wide * .5, 1.1 * w), q(s - .3, 0, 1.5 * w), q(s, wide * .5, 1.1 * w), q(s + curl, wide, .8 * w)], ramp)

    def hilt(down, ramp="gold", gem="red", r=1.8):
        f.limb("hilt", [q(2, 0, .9), q(-down, 0, .9)], "leather")
        f.lump("pommel", *p(-down - 1.2, .1), r, r, ramp)
        if gem:
            f.dot(*map(round, p(-down - 1.2, -.2)), HEX[gem][5])

    def edge(corners, ramp="steel", t0=.26, part="head"):
        c = p(corners[0][0])
        f.poly(part, [p(s, v) for s, v in corners], ramp,
               lambda X, Y: t0 + .040 * ((X - c[0]) * -uy + (Y - c[1]) * ux) + .02 * ((X - c[0]) * ux + (Y - c[1]) * uy)
               + .12 * ((X - Y * .4) % 5 < 1.1))

    if kind in ("sword", "greatsword", "blade", "hungry", "speaking"):
        long = {"sword": 22, "greatsword": 26, "blade": 25}.get(kind, 24) * (n if n == 1 else .84)
        w = {"sword": 1.8, "greatsword": 2.4, "blade": 2.1}.get(kind, 1.9)
        ramp = {"hungry": "red", "speaking": "bone"}.get(kind, "steel")
        metal = {"hungry": "iron", "speaking": "steel", "sword": "gold"}.get(kind, "gold")
        f.blade(*p(5.4, .2), *p(5.4 + long, .2), w, 5 + (kind == "blade"), ramp, waist=.14 if kind == "hungry" else 0)
        f.stroke([p(7, .1), p(4 + long * .72, .1)], -.22, .35, "blade")
        if kind == "blade":                                      # the mended breaks still glow
            for s in (.24, .47, .68):
                f.dot(*map(round, p(5.4 + long * s, -1)), HEX["gold"][5])
                f.dot(*map(round, p(6 + long * s, 0)), HEX["gold"][7])
                f.dot(*map(round, p(6.6 + long * s, 1)), HEX["red"][6])
        if kind == "speaking":
            for s in (.2, .36, .52, .68):
                f.dot(*map(round, p(5.4 + long * s, 0)), HEX["teal"][5])
        if kind == "hungry":
            f.dot(*map(round, p(4, 0)), HEX["gold"][6])
        bar(4.2, {"sword": 4.4, "greatsword": 5.8, "blade": 5.4}.get(kind, 4.8), metal, -1. if kind == "sword" else 1.4)
        hilt(5 if kind != "greatsword" else 7, metal, {"hungry": "gold", "speaking": "teal"}.get(kind, "red"))
    elif kind == "shortsword":
        f.blade(*p(4.6, .2), *p(4.6 + 14 * n, .2), 2, 5, "steel")
        f.stroke([p(6, .1), p(4.6 + 9 * n, .1)], -.22, .35, "blade")
        bar(3.8, 3.4, "gold", 0, .9)
        hilt(4)
    elif kind == "longsword":
        f.blade(*p(5.4, .2), *p(5.4 + 25 * n, .2), 1.7, 5, "steel")
        f.stroke([p(7, .1), p(5.4 + 17 * n, .1)], -.22, .35, "blade")
        bar(4.2, 5.4, "iron", 0)
        hilt(8, "iron", None)
    elif kind == "falchion":
        edge([(5, -1.4), (5, 1.6), (13 * n, 2.4), (20 * n, 4), (24 * n, 3.4), (27 * n, .4), (24 * n, -1.6)])
        f.stroke([p(6, 1.4), p(13 * n, 2.2), p(20 * n, 3.8), p(24 * n, 3.2)], .45, .5, "head")
        bar(4.2, 3.6, "iron", -1)
        hilt(5, "iron", None)
    elif kind == "estoc":
        f.blade(*p(5, .1), *p(5 + (8.5 if KIT.strike else 24.5), .1), 1.15, 9, "steel")
        bar(4.2, 4.4, "iron", 0, .8)
        f.limb("hilt", [q(2, 0, .8), q(-6, 0, .8)], "black")
        f.lump("pommel", *p(-7.2, .1), 1.6, 1.6, "steel")
    elif kind == "dagger":
        f.blade(*p(2.6), *p(14), 1.3, 5)
        bar(2.4, 2.3, "gold", 0, .8)
        f.lump("pommel", *p(-3.6), 1.2, 1.2, "gold")
    elif kind == "spear":
        haft(20 if n == 1 else 6, 28)
        t = 19 if n == 1 else 5
        length = 8.6 if KIT.strike and not f.striking else 11.6
        f.blade(*p(t), *p(t + length), 2.1, 7.5)
        f.limb("sock", [q(t + .6, 0, 1.1), q(t - 2.4, 0, 1)], "gold", bias=0)
        for s in (15, 13) if n == 1 else (1.6,):
            for k, v in enumerate((-1, 0, 1)):
                f.dot(*map(round, p(s, v)), HEX["red"][3 + k])
    elif kind == "pike":
        haft(27 if n == 1 else 12, 28, .8)
        t = 24 if n == 1 else 8
        f.limb("sock", [q(t - 7, 0, 1), q(t, 0, 1)], "iron", bias=.1)
        f.blade(*p(t), *p(t + 5.6), 1.3, 3)
    elif kind == "javelin":
        haft(12 if n == 1 else 4, 13, .6)
        t = 12 if n == 1 else 4
        f.limb("sock", [q(t, 0, .6), q(t + 7, 0, .5)], "iron", bias=.14)
        f.blade(*p(t + 6), *p(t + (9.5 if KIT.strike else 11)), 1.5, 3)
        for s in (4, -4):
            f.stroke([p(s, -1), p(s, 1)], .2, .5, "haft")
    elif kind == "staff":
        haft(26 if n == 1 else 15, 28 if n == 1 else 18, .95)
        for t in ((23, 26.4), (-24.6, -27.6)) if n == 1 else ((11, 13), (-14, -18)):
            f.limb("sock", [q(t[0], 0, 1.15), q(t[1], 0, 1.15)], "iron", bias=.12)
    elif kind == "halberd":
        t = 0 if n == 1 else -9
        haft(24 + t, 28)
        f.blade(*p(24 + t), *p(31 + t), 1.2, 4)
        edge([(24.4 + t, 0), (25.6 + t, 3), (26.4 + t, 7), (21.4 + t, 9), (15 + t, 7), (16.6 + t, 3), (17.4 + t, 0)])
        f.stroke([p(26 + t, 7), p(21.4 + t, 8.6), p(15.6 + t, 7)], .5, .55, "head")
        f.limb("hook", [q(21 + t, -1, 1.1), q(21.6 + t, -4, .8), q(19 + t, -6.6, .3)], "steel", bias=.05)
        f.limb("sock", [q(24.4 + t, 0, 1.2), q(16.4 + t, 0, 1.2)], "iron", bias=.12)
    elif kind == "warhammer":
        haft(17 if n == 1 else 15, 9, .85)
        t = 15 if n == 1 else 13
        f.limb("head", [q(t, .6, 1.3), q(t, 4, 1.5)], "iron", bias=.12)
        f.limb("cap", [q(t - 1.4, 5, 1), q(t + 1.4, 5, 1)], "steel", (), bias=.05, line=1)
        f.limb("beak", [q(t, -.6, 1.3), q(t - .4, -3.6, .9), q(t - 2.4, -6.6, .3)], "steel", bias=.0)
        f.limb("spike", [q(t + 1.4, 0, .9), q(t + 4.6, 0, .3)], "steel", bias=.1)
    elif kind == "flail":
        haft(12, 8, .85)
        f.limb("sock", [q(10, 0, 1.2), q(12.6, 0, 1.2)], "iron", bias=.12)
        # At rest the ball hangs beside the haft; in a blow it flies out.
        links = [p(13 + 2 * k, -.2 * k) for k in range(1, 5)] if KIT.strike else [(x + 1.6, y - 13), (x + 3.4, y - 11.6), (x + 4.4, y - 9.6), (x + 4.8, y - 7.6)]
        for lx, ly in links:
            f.lump("chain", lx, ly, .9, .9, "iron", bias=.1)
        bx, by = p(24, -.8) if KIT.strike else (x + 5, y - 4)
        f.lump("ball", bx, by, 3, 3, "iron", bias=.12)
        for k in range(6):
            a = k * math.pi / 3
            f.limb("spike", [(bx + 2.4 * math.cos(a), by + 2.4 * math.sin(a), .7), (bx + 4.4 * math.cos(a), by + 4.4 * math.sin(a), .25)], "steel", ("spike",), bias=.05)
    elif kind in ("crossbow", "heavybow", "handbow"):
        size = {"handbow": .62, "crossbow": 1, "heavybow": 1.25}[kind]
        back = {"handbow": 4, "crossbow": 11, "heavybow": 12}[kind]
        # Rest the larger bows further back across the fist when loosed.
        nose = 12 if kind == "heavybow" else 13 * size
        if KIT.strike:
            nose = min(nose, 8.4)
        w = {"handbow": 1.1, "crossbow": 1.5, "heavybow": 2}[kind]
        f.limb("stock", [q(-back, 1.6, w * 1.3), q(-back + 5, .4, w), q(nose, -.6, w * .8)], "leather", bias=.08)
        # The bow lies across the nose, seen a little from above.
        f.limb("bow", [q(nose - 4 * size, -9 * size, .5), q(nose - .6, -5 * size, 1), q(nose + .4, -.6, 1.3 * size), q(nose - .6, 4 * size, 1), q(nose - 4 * size, 8 * size, .5)], "steel", bias=.02)
        nut = nose - 4 * size if not KIT.strike else nose - 9 * size
        for v in (-9, 8):
            f.limb("string", [q(nose - 4 * size, v * size, .3), q(nut, -.8, .3)], "bone", bias=.2)
        f.limb("groove", [q(nut, -1.4, .4), q(nose + 1, -1.4, .4)], "bone", bias=.1)
        if KIT.strike:
            f.blade(*p(nose + 1, -1.4), *p(nose + 5, -1.4), 1.2, 3)
        if kind != "handbow":
            f.limb("sock", [q(nose + 1.4, -2.4, .5), q(nose + 4, -1.8, .5), q(nose + 4, .8, .5), q(nose + 1.4, 1.4, .5)], "iron", bias=.2)
        if kind == "heavybow":
            f.limb("cap", [q(-7, 3.6, 1.4), q(-7, -1.4, 1.4)], "iron", (), bias=.12, line=1)
            f.limb("grip", [q(-7, 3.6, .7), q(-10, 6, .7)], "steel", bias=.05)
    elif kind == "sling":
        if KIT.strike:
            tip = p(17, 0)
            f.limb("cord", [(x, y, .5), (*tip, .5)], "leather", bias=.2)
            f.limb("cord", [(x, y, .5), (*p(16, 3), .5)], "leather", bias=.1)
            f.lump("cup", *p(17.4, 1.4), 2.2, 1.8, "leather", bias=.05)
            f.lump("stone", *p(18.4, 1.2), 1.5, 1.5, "bone", bias=.0)
        else:
            f.limb("cord", [(x - .6, y, .5), (x - 1.6, y + 14, .5)], "leather", bias=.2)
            f.limb("cord", [(x + .8, y, .5), (x + 2, y + 14, .5)], "leather", bias=.1)
            f.lump("cup", x + .2, y + 15, 2.6, 2, "leather", bias=.05)
            f.lump("stone", x + .2, y + 14.4, 1.5, 1.4, "bone", bias=.0)
    elif kind == "pole":
        haft(27 if n == 1 else 15, 28, .8)
        t = 27 if n == 1 else 10
        f.limb("sock", [q(t, 0, 1.1), q(t - 3, 0, 1.1)], "iron", bias=.1)
        f.blade(*p(t), *p(t + 3.4), .9, 3)
        for s in (8, 14, 20):
            f.stroke([p(s, -1), p(s, 1)], .3, .5, "haft")
    elif kind == "axe":
        haft(17 if n == 1 else 16, 10)
        edge([(11.4, 0), (11.6, 2.4), (8.4, 6), (12, 7.4), (16.4, 7.2), (19.4, 5.2), (16.8, 2.6), (16.6, 0)])
        f.stroke([p(8.8, 6), p(12, 7.2), p(16.4, 7), p(19, 5.2)], .5, .5, "head")
        f.limb("sock", [q(11.6, -.2, 1.3), q(16.4, -.2, 1.3)], "iron", bias=.12)
    elif kind == "greataxe":
        haft(24 if n == 1 else 20, 28)
        t = 0 if n == 1 else -8
        edge([(24 + t, -1), (24.6 + t, 2.5), (28.6 + t, 7.5), (25 + t, 9.6), (21 + t, 10), (15.6 + t, 8.6), (13.4 + t, 5.8), (17.5 + t, 5), (19.4 + t, 2.4), (19.6 + t, -1)])
        f.stroke([p(28 + t, 7.6), p(24.6 + t, 9.4), p(21 + t, 9.6), p(16 + t, 8.4), p(14 + t, 6)], .5, .55, "head")
        f.limb("sock", [q(24.4 + t, 0, 1.3), q(19.4 + t, 0, 1.3)], "gold", bias=0)
    elif kind == "mace":
        haft(12, 8, .85)
        f.lump("head", *p(14.6), 3.2, 3.2, "iron", bias=.14)
        for v in (-3, -1.1, 1.1, 3):
            f.limb("head", [q(11.6, v * .7, .8), q(14.6, v * 1.25, .9), q(17.8, v * .7, .7)], "steel", ("head",), bias=.0, line=1)
        f.limb("spike", [q(17.8, 0, 1), q(20.4, 0, .3)], "steel", bias=.1)
    elif kind == "maul":
        t = 0 if n == 1 else -7
        haft(24 + t, 26, .85)
        f.limb("head", [q(22 + t, -4.6, 3), q(22 + t, 5.4, 3.1)], "iron", bias=.10)
        for v in (-5.6, 6.4):
            f.limb("cap", [q(19.2 + t, v, 1.1), q(24.8 + t, v, 1.1)], "steel", (), bias=.05, line=1)
        f.limb("cap", [q(18.8 + t, .3, 1.2), q(25.2 + t, .3, 1.2)], "gold", (), bias=-.02, line=1)
    elif kind == "pick":
        t = 0 if n == 1 else -7
        haft(24 + t, 24 if KIT.strike and not f.striking else 26, .85)
        f.limb("head", [q(18.6 + t, -10, .3), q(22 + t, -6, 1.1), q(24 + t, 0, 1.6), q(22 + t, 6.4, 1.2), q(18.2 + t, 11, .3)], "steel", bias=.0)
        f.limb("cap", [q(21.6 + t, 0, 1.5), q(25.2 + t, 0, 1.5)], "iron", (), bias=.14, line=1)
    elif kind == "shovel":
        t = 0 if n == 1 else -9
        haft(18 + t, 20, .85)
        edge([(17 + t, -3.6), (27 + t, -3.2), (30 + t, 0), (27 + t, 3.2), (17 + t, 3.6)], t0=.42)
        f.stroke([p(17 + t), p(24 + t)], -.3, .6, "head")
        f.stroke([p(26.6 + t, -3), p(29.4 + t, 0), p(26.6 + t, 3)], .3, .5, "head")
        f.limb("sock", [q(17.4 + t, 0, 1.2), q(13.6 + t, 0, 1.)], "iron", bias=.14)
        f.limb("grip", [q(-21 * n, -2.6, 1), q(-21 * n, 2.6, 1)], "leather", bias=.1)
    elif kind == "crowbar":
        f.limb("haft", [q(-9, .6, .5), q(-7, 0, 1), q(13, 0, 1), q(16.4, .6, 1.1), q(17.4, 3, 1), q(15.4, 5, .5)], "iron", bias=.16)
        f.stroke([p(-6, -.4), p(13, -.4)], .24, .35, "haft")
    elif kind in ("bow", "hornbow", "longbow"):
        # How tall it stands against the plain bow, and what it is made of.
        g = {"hornbow": .68, "longbow": 1.07 if KIT.strike else 1.24}.get(kind, 1)
        ramp = "fur" if kind == "hornbow" else "leather"
        if KIT.strike:                                           # drawn, an arrow on the string
            f.limb("string", [(x - 5, y - 17 * g, .35), (x - 9, y, .35)], "bone", bias=.25)
            f.limb("string", [(x - 9, y, .35), (x - 5, y + 17 * g, .35)], "bone", bias=.25)
            f.limb("bow", [(x - 6, y - 18 * g, .6), (x - 1.4, y - 14 * g, 1.1), (x + 1.6, y - 6 * g, 1.35), (x, y, 1.3), (x + 1.6, y + 6 * g, 1.35), (x - 1.4, y + 14 * g, 1.1), (x - 6, y + 18 * g, .6)], ramp, bias=.16)
            f.limb("arrow", [(x - 9, y - .6, .5), (x + 10, y - .6, .5)], "bone", bias=.0)
            f.blade(x + 9.4, y - .6, x + 14, y - .6, 1.3, 4)
        else:
            f.limb("string", [(x - 3.6, y - 20 * g, .35), (x - 3.6, y + 21 * g, .35)], "bone", bias=.10)
            f.limb("bow", [(x - 4.6, y - 21.6 * g, .5), (x - 1.8, y - 18 * g, 1.1), (x + 2.2, y - 8 * g, 1.35), (x, y, 1.3), (x + 2.2, y + 9 * g, 1.35), (x - 1.8, y + 19 * g, 1.1), (x - 4.6, y + 22.6 * g, .5)], ramp, bias=.14)
        if kind == "hornbow":                                    # the tips turn forward again
            for d in (-1, 1):
                tx, ty = (x - 6, y + 18 * g * d) if KIT.strike else (x - 4.6, y + (22 * g) * d)
                f.limb("tip", [(tx, ty, .8), (tx + 2.4, ty + 2.6 * d, .5)], "gold", bias=.0)
        for d in (-3.6, 3.6):
            f.stroke([(x - 1, y + d), (x + 2.6, y + d)], .35, .5, "bow")
    elif kind == "torch":
        haft(9, 8, .95)
        f.limb("wad", [q(7.4, 0, 1.6), q(10.4, 0, 2.1)], "fur", bias=.05)
        fx, fy = p(11)
        f.art(round(fx) - 5, round(fy) - 11, FIRE, FIRES, "fire", True)
    elif kind in ("lamp", "lamp_unlit"):
        lantern(f, x + .2, y + 3, lit=kind == "lamp")
    else:
        raise ValueError(kind)


def lantern(f, x, y, lit=True):
    """An oil lamp hung on its ring."""
    f.limb("ring", [(x - 1.6, y + 1.6, .5), (x, y - .4, .5), (x + 1.6, y + 1.6, .5)], "iron", bias=.2)
    # A cold pane with a diagonal reflection when the wick is out.
    pane = "kRSYSRk\nkSYWYSk\nkSWWWSk\nkRYWYRk" if lit else "k23532k\nk25321k\nk33212k\nk22122k"
    f.art(round(x) - 3, round(y) + 2, f"""
..bcd..
.bccde.
kkkkkkk
{pane}
kkkkkkk
.bbccd.
""", {**keys("steel"), **FIRES, **GOLD, "k": HEX["iron"][1]}, "lamp")


def barbarian():
    f = Fig(3)
    # The mane, blown back.
    for k, (y, L, w) in enumerate(((23, 17, 1.8), (20.5, 20, 2), (17.5, 23, 2.1), (14.5, 22, 2.1), (12, 20, 2), (9.6, 17, 1.9))):
        x = 32 - k * .2
        f.lock("mane", [(x, y - 5.5 + k * .4, w), (x - L * .33, y - 5 + k * .3, w * 1.1), (x - L * .68, y - 2.2, w * .8), (x - L, y + .6 - (k % 2), .25)],
               "hair", bias=.02 + .015 * k, shine=.4)
    leg(f, "farleg", (35.6, 38), (43, 46), (45.6, 56), "skin", .98)
    leg(f, "leg", (26.6, 38), (19.8, 46.4), (15.8, 56), "skin", 1.1)
    for p, x, y in (("farboot", 45.8, 58), ("boot", 15.8, 58)):
        shoe(f, p, x, y, "leather", 0, 6)
        f.fur(p, [(x - .6, y - 8, 2.7), (x - .1, y - 3, 2.3)], ang=1.65, spread=.35, length=3.4, w=.8, bias=.30)
        f.stroke([(x - 3, y - 7), (x + 2.6, y - 5.4)], -.35, .4, p)
        f.stroke([(x + 2.6, y - 5.4), (x - 2.8, y - 3)], -.3, .4, p)
    chest(f, "skin", w=1.05)
    wear(f)
    # Loincloth over a pelt.
    f.fur("pelt", [(24.4, 37.4, 2.2), (31, 39, 2.6), (37.4, 37.4, 2)], ang=1.57, spread=.35, length=4.6, w=.9, bias=.12)
    f.cloth("loin", [(28.4, 37), (27.6, 44), (28.6, 52)], [(35, 37), (36, 44), (33, 52.5)], "red", 2.2, .1, bias=.06, ragged=.12)
    belt(f, [(24.6, 35.2, 1.5), (31, 36.9, 1.7), (37.6, 35.2, 1.5)], studs=((26, 35), (28, 36), (36, 36)))
    f.art(30, 34, """
.bcd.
bcdee
bakde
abcdd
.abc.
""", {**GOLD, "k": HEX["red"][5]})
    # Teeth on a cord.
    for x, y in ((24, 20), (26, 22), (28, 23), (30, 24), (33, 24), (35, 23), (37, 21)):
        f.dot(x, y, HEX["leather"][1])
        f.dot(x, y + 1, HEX["bone"][7 if x > 27 else 5])
    neck(f, "skin", w=1.05)
    fore(f, (40, 21), (47, 25.6), (45.2, 31), "skin", .98, cuff="leather", r=2.3)
    if KIT.own:
        held(f, "greataxe")
    closed(f, "skin")
    arm(f, "arm", (20.4, 21.4), (14.6, 29), (17.4, 37), "skin", 1.18)
    bracer(f, "bracer", (15.3, 32), (16.9, 36.4), "leather", 2.7, ("arm",))
    for x, y in ((15, 33), (17, 32), (17, 35), (15, 35)):
        f.dot(x, y, HEX["gold"][4 if x < 17 else 6])
    hang(f, 18.6, 39.4, "skin")
    # Head: heavy brow in shadow, light down the nose and cheek.
    f.art(28, 4, """
...hhhhHHh..
..hHHHJJHHh.
.hHHhhHHJJHh
.hhacccdeed.
hhhh2344556.
hhhh1122312.
hhhH2kk34kk.
hhhh2w145w16
.hhh23345566
.hhh1234455.
hhhh.21kk12.
.hh..123455.
hh....2344..
""", {**keys("skin"), **HAIR, **GOLD, "w": "9fb4c4"}, "head")
    for x, y in ((27, 13), (28, 15), (27, 16)):
        f.dot(x, y, HAIR["h"])
    crown(f, 34, 8.6)
    return f


def warrior():
    """A spear fighter in bronze, bare chested behind a great shield."""
    f = Fig(5)
    f.cloth("cape", [(23, 18), (13, 30), (8, 44), (4, 57)], [(34, 18), (31, 32), (28, 46), (24, 58)], "red", 4.2, .2, bias=-.05, sway=.5)
    leg(f, "farleg", (35.2, 38), (40.6, 47), (40.4, 56), "tan", .93)
    leg(f, "leg", (27, 38), (23.4, 47.5), (20, 56), "tan", 1.0)
    for p, x, y, b in (("farboot", 40.6, 58, .02), ("boot", 20, 58, -.04)):
        shoe(f, p, x, y, "leather", 0, 6)
        f.limb(p + "g", [(x + (0.2 if x > 30 else 1.9), y - 11, 2.6), (x + (.3 if x > 30 else .9), y - 7, 3), (x, y - 2.6, 2.1)], "gold", bias=b - .06)
        f.stroke([(x + (.8 if x > 30 else 2), y - 11), (x + .5, y - 3)], .22, .4, p + "g")
        f.stroke([(x - 2.5, y - 9.4), (x + 3.4, y - 9.4)], -.3, .35, p + "g")
    chest(f, "tan", w=.98)
    wear(f)
    # Strips of hide with bronze ends.
    for k in range(6):
        x = 24.6 + 2.5 * k
        f.limb("strips", [(x, 37, 1.25), (x - 1 + .45 * k, 42, 1.3), (x - 1.6 + .75 * k, 46.4, 1.2)], "black", (), bias=.14 + .03 * k, line=2)
        f.dot(round(x - 1.6 + .75 * k), 47, HEX["gold"][3 + k // 2])
    belt(f, [(24.8, 35.4, 1.5), (31, 37, 1.7), (37.4, 35.4, 1.5)], "gold", bias=-.04)
    f.dot(31, 37, HEX["red"][5]); f.dot(32, 37, HEX["red"][6]); f.dot(32, 36, HEX["gold"][7])
    f.limb("strap", [(25.5, 19.5, 1.1), (31, 26.5, 1.2), (36.6, 34, 1.1)], "leather", ("body",), bias=.10)
    for x, y in ((27, 22), (30, 25), (33, 29), (35, 32)):
        f.dot(x, y, HEX["gold"][5])
    neck(f, "tan", 32.8, 31.6, .95)
    fore(f, (39.6, 21), (46.6, 25.6), (45.2, 31), "tan", .9, cuff="gold", cbias=-.1)
    if KIT.own:
        held(f, "spear")
    closed(f, "tan")
    arm(f, "arm", (20.6, 21.4), (15, 28.6), (14, 35), "tan", 1.05)
    # Bronze on the shield shoulder, three plates.
    for k, (x, y, w) in enumerate(((17.2, 26.4, 3.3), (18.6, 23.4, 4.1), (20.8, 20.2, 4.4))):
        f.limb("plates", [(x - 2.2, y + 1.6, w * .62), (x, y, w * .8), (x + 2.6, y - .3, w * .62)], "gold", (), bias=-.04, line=2)
    if KIT.own:
        shield(f)
    else:
        bracer(f, "wrap", (14.6, 31), (14.1, 34.6), "gold", 2.4, ("arm",), bias=-.1)
        hang(f, 14.2, 37.4, "tan")
    f.art(26, 1, """
.....rRRSS...
...rrRRRRSS..
..rrqqqqRRSS.
.rrqabbbcqRS.
.rqabbccddcq.
rrqabbcddddc.
rrabbbccdeed.
rrabbkkkkkdk.
rrabb23k3kdk4
rqaabk133kde5
rqaabbk23kd4.
rqqabbk112k..
.rq.abkhhhh..
.rq..akhkhh..
..r...hhhhh..
.......hhh...
""", {**keys("tan"), **GOLD, "k": "0e080d", "r": HEX["red"][2], "R": HEX["red"][4], "S": HEX["red"][6],
      "q": HEX["gold"][1], "h": "1d1216"}, "head")
    crown(f, 33.4, 9, 1.05)
    return f


def iron_arm(f):
    fore(f, (41, 22), (47.4, 26.6), (45.4, 31), "iron", 1.0, bias=.04)
    if KIT.own:
        held(f, "sword")
    closed(f, "iron")


def knight():
    """Black iron and wolf fur under a horned helm."""
    f = Fig(7)
    f.cloth("cape", [(20, 20), (11, 30), (6, 46), (3, 60)], [(38, 20), (34, 36), (32, 50), (30, 60)], "black", 4.4, .1, bias=.04, ragged=.06, sway=.4)
    for p, hip, knee, foot, b in (("farleg", (36, 39), (42.6, 47), (43.4, 56), -.05), ("leg", (26.4, 39), (21.8, 47), (18, 56), -.02)):
        leg(f, p, hip, knee, foot, "iron", 1.05, b)
        shoe(f, p + "f", foot[0], 58, "iron", b, 7)
        f.stroke([(foot[0] + 2, 57.4), (foot[0] + 2.6, 60)], -.3, .35, p + "f")
        f.stroke([(foot[0] + 4, 58), (foot[0] + 4.6, 60)], -.3, .35, p + "f")
        x, y = knee
        f.limb(p + "s", [(x - .1, y + 3, 3.4), ((x + foot[0]) / 2 - .5, y + 6, 3.2), (foot[0], 55.4, 2.3)], "iron", bias=b + .05)
        f.stroke([(x + 1, y + 3), (foot[0] + .8, 55)], .24, .4, p + "s")
        f.lump(p + "k", x + .4, y, 3.3, 2.7, "iron", bias=b + .10)
        f.stroke([(x - 2.4, y + .4), (x + 3.4, y + .2)], -.25, .35, p + "k")
    f.limb("body", [(30.6, 20, 8), (31, 25, 8.6), (31, 31, 6.9), (31, 38, 7.6)], "iron", bias=-.02, gain=.8)
    for y in range(28, 44):                                      # rings of mail
        for x in range(22, 41):
            if (x + 2 * (y % 2)) % 4 == 0:
                f.shade(x + .2, y, .62, .62, -.34, 0, "body")
            if (x + 2 * (y % 2)) % 4 == 1:
                f.shade(x + .2, y - .2, .62, .62, .20, 0, "body")
    f.limb("plate", [(24.6, 24.8, 3.7), (31, 26.2, 4.2), (37.6, 24.6, 3.6)], "iron", bias=.03)
    f.stroke([(31.8, 22), (31.8, 30)], .3, .4, "plate")
    f.stroke([(31, 22), (31, 30)], -.25, .4, "plate")
    f.stroke([(24, 28), (31, 30), (38.6, 27.6)], -.25, .4, "plate")
    wear(f)
    f.cloth("tabard", [(27, 38), (25.4, 46), (26, 55)], [(36.8, 38), (38, 46), (35, 55)], "red", 2.6, .15, bias=.05, ragged=.12)
    belt(f, [(23.4, 36, 1.8), (31, 38, 2), (39, 36, 1.8)], studs=((25, 37), (27, 38), (36, 38), (38, 37)))
    f.art(29, 35, """
.bcdd.
bcddee
bkcdke
bckkde
.bcdd.
..kd..
""", {**GOLD, "k": "1f0d0c"})
    if not KIT.strike:
        iron_arm(f)
    arm(f, "arm", (19.6, 23), (14, 30), (17.6, 37.6), "iron", 1.2)
    f.lump("elbow", 13.8, 30, 2.9, 2.7, "iron", bias=.10)
    f.limb("gaunt", [(15.4, 33.4, 3.4), (17.4, 37.6, 2.4)], "iron", bias=.06)
    f.stroke([(13, 35), (18, 33)], -.3, .35, "gaunt")
    hang(f, 18.8, 40, "iron", bias=.05)
    f.fur("collar", [(16, 25, 3.6), (20, 20.6, 4.4), (27, 19.8, 3.4), (36, 20, 3.8), (42, 23, 3)], "fur", ang=1.65, spread=.45, length=5, w=1.0, bias=.16)
    if KIT.strike:
        iron_arm(f)
    # Horns, then the helm.
    f.limb("horn", [(26.8, 9.6, 1.9), (22, 8.4, 1.7), (19.2, 5, 1.2), (19.4, 1.4, .4)], "bone", (), bias=-.05)
    f.limb("horn", [(35.0, 9.4, 1.9), (38.4, 7.6, 1.6), (39.6, 4.4, 1.1), (38.4, 1.2, .4)], "bone", (), bias=.08)
    for a, b in (((24.4, 7), (24.2, 11)), ((21.4, 6), (23, 9.4)), ((36.6, 6.6), (37.2, 10.4)), ((39.6, 7), (38, 4.8))):
        f.stroke([a, b], -.3, .3, "horn")
    f.art(25, 3, """
....24555...
..12345666..
.1123455677.
.1123455667.
111234556677
aabbbccdddee
112k3455k667
11kkkk6kkkk7
11krrk6krrk6
112kk36kk456
1112k46k3566
.112k35k356.
.112k3kk356.
.1112k4k35..
..1123k345..
...11kk34...
""", {**keys("iron"), **GOLD, "k": "08060a", "r": "f2763a"}, "head")
    for x in (26, 29, 32, 35):
        f.dot(x, 8, HEX["gold"][6 if x > 30 else 4])
    crown(f, 31, 9.4)
    return f


def silk_arm(f):
    sleeve(f, (39.6, 22.4), "violet", "pale", bias=.08)
    closed(f, "pale", bias=.02)
    thrown(f)


def sorcerer():
    """A spiked iron crown over a mountain of black fur."""
    f = Fig(9)
    f.cloth("robe", [(24, 24), (19, 42), (15, 60)], [(41, 24), (44, 42), (49, 60)], "violet", 6.2, .15, bias=.02, hem="gold", sway=.3)
    f.cloth("front", [(29.4, 30), (28, 45), (26.6, 60)], [(35.6, 30), (37, 45), (38.4, 60)], "red", 2.3, .1, bias=.06, hem="gold")
    for y in (42, 47, 52):
        f.art(31, y, ".c.\ncde\n.d.", GOLD)
    f.limb("body", [(31, 22, 7), (31.4, 30, 5.6), (31.4, 36, 5.6)], "violet", bias=.0)
    f.stroke([(31.8, 22), (31.8, 35)], -.35, .5, "body")
    wear(f, ((31, 21, 6.8), (31.2, 26, 7.4), (31.4, 31, 6), (31.4, 35.4, 6)))
    belt(f, [(25, 35, 1.5), (31.4, 36.8, 1.7), (38, 35, 1.5)], "gold", bias=-.06)
    for x in (27, 29, 35, 37):
        f.dot(x, 36, HEX["gold"][1])
    f.art(30, 34, "bcdd\nbrRe\ncRSe\nbcde", {**GOLD, "r": HEX["red"][3], "R": HEX["red"][5], "S": HEX["red"][7]})
    f.fur("cloak", [(19.6, 25, 5.4), (14.4, 35, 6), (11.4, 46, 5.8), (10, 54, 4.6)], "black", ang=1.72, spread=.3, length=6.4, w=1.15, bias=.13)
    f.fur("cloakf", [(42, 25, 3), (47.4, 38, 2.2), (50.6, 52, 2.8)], "black", ang=1.4, spread=.3, length=6, w=1.0, bias=.14)
    if burning():
        f.cloth("sleeve", [(40, 22), (42.4, 31), (43.6, 40)], [(44.6, 23.6), (48.6, 29.4), (50, 38.5)], "violet", 2, .2, bias=.08, hem="gold")
        f.limb("wrist", [(46, 31.4, 1.8), (48.4, 29.4, 1.6)], "pale", (), bias=.02)
        f.limb("cuff", [(45.2, 32.6, 2.2), (47, 31, 2)], "gold", bias=-.05)
        f.art(46, 23, """
..4.5.6..
..4.5.6.6
.34.55667
.34455666
4.344556.
44344556.
.4334455.
..33344..
""", keys("pale"), "hand")
        f.art(46, 8, FIRE, FIRES, "fire", True)
    else:
        if not KIT.strike:
            silk_arm(f)
    f.fur("collar", [(16.4, 26, 4.2), (20.4, 21, 5), (27, 19.8, 3.4), (36, 19.8, 3.6), (41, 22, 4), (44, 26, 2.4)], "black", ang=1.65, spread=.5,
          length=5.4, w=1.1, bias=.22)
    if KIT.strike:
        silk_arm(f)
    for x, y, c in ((26, 22, 3), (27, 24, 3), (28, 25, 4), (29, 26, 4), (30, 27, 5), (33, 27, 5), (34, 26, 5), (35, 25, 6), (36, 24, 6), (37, 22, 6)):
        f.dot(x, y, HEX["gold"][c])
    f.art(30, 27, ".dd.\ndRSe\ncrRd\n.cd.", {**GOLD, "r": HEX["red"][3], "R": HEX["red"][5], "S": HEX["red"][7]})
    f.limb("neck", [(32.6, 14, 2.4), (31.8, 20, 3)], "pale", (), bias=-.5)
    f.art(24, 1, """
.a..a..c..d..e.
.a..b..c..d..e.
.a.ab.cc..d.de.
.aaab.bcdcd.de.
.aabbbcrSdddde.
.aabbccRrdddee.
.aaaabbccddeed.
.kk1223344445..
.kkk11223k32k..
.kkk2kkk4kkk4..
.kkk2kRk5kRk5..
.kkk1123455664.
..kkh22344566..
..kkhh1hhh3h2..
..kkkhhkk1hh3..
...kkkhhhhhh...
...kkkkhhhh....
....kkkhhh.....
......khh......
........h......
""", {**keys("pale"), "a": HEX["gold"][1], "b": HEX["gold"][2], "c": HEX["gold"][3], "d": HEX["gold"][5], "e": HEX["gold"][7],
      "r": HEX["red"][3], "S": HEX["red"][7], "R": "e8512e", "k": "0b0910", "h": "1b1219"}, "head")
    crown(f, 31.6, 12)
    return f


def mage():
    """A fire witch, black hair loose to the waist."""
    f = Fig(11)
    f.cloth("train", [(27, 34), (18, 46), (6, 60)], [(36, 34), (37, 46), (30, 60)], "violet", 5, .3, bias=-.06, hem="steel", sway=.4)
    for k in range(7):
        x = 30 - k * .7
        L = 12 + k * 2.6
        f.lock("mane", [(x, 5 + k * 1.1, 2), (x - 5 - k * .6, 9 + k * 2.2, 2.3), (x - 8.6 - k * .55, 17 + k * 2.6, 2), (x - 10 - k * 1.2, 24 + k * 2.4, 1.3), (x - 12.5 - k * .9, 28 + k * 2.2, .25)],
               "hair", bias=.05 - .008 * k, shine=.3)
    f.cloth("gown", [(29, 35), (27.6, 47), (24, 60)], [(36.6, 35), (43, 46), (49, 60)], "violet", 3.6, .1, bias=.02, hem="steel")
    # One bare leg out of the slit.
    f.limb("leg", [(35, 38, 3.9), (38.4, 43.5, 3.4), (40.2, 47.6, 2.35), (39.9, 51.2, 2.4), (40, 57, 1.3)], "pale", (), gain=.88)
    f.swell("leg", 38, 43, 4.4, 2, 1.0, .08)
    f.swell("leg", 40.4, 47.6, 1.5, 1.4, 0, .1)
    f.stroke([(38.8, 49.4), (41.6, 49.4)], -.15, .35, "leg")
    f.limb("shoe", [(39.8, 57.6, 1.6), (42, 59, 1.4), (45.4, 60, .8)], "leather", bias=.05)
    for a, b in ((52, 53.4), (55, 56.4), (56.6, 55.2), (53.6, 52.2)):
        f.stroke([(38, a), (42, b)], -.5, .32, "leg")
    f.cloth("panel", [(28.4, 37), (27, 48), (24.4, 60)], [(34, 37), (35.6, 48), (34, 60)], "violet", 2.4, .2, bias=.10, hem="steel")
    # Body: narrow ribs, waist, full hips.
    f.limb("body", [(31, 19, 4.6), (31.2, 23, 5.2), (31.2, 28.6, 3.6), (31.4, 32, 4), (31.6, 36, 5.6)], "pale", (), gain=.85)
    f.limb("dress", [(31.2, 24.6, 5.3), (31.2, 29, 3.75), (31.4, 32, 4.15), (31.6, 36.4, 5.7)], "black", ("body",), bias=.06)
    f.lump("dress", 28.6, 23.8, 2.9, 2.6, "black", joins=("body", "dress"), bias=.08)
    f.lump("dress", 34, 23.8, 2.7, 2.6, "black", joins=("body", "dress"), bias=.16)
    f.stroke([(31.3, 22), (31.4, 35)], -.35, .4, "dress")
    for y in (27, 29, 31, 33):
        f.dot(31, y, HEX["steel"][4]); f.dot(32, y, HEX["steel"][5])
    f.stroke([(27.6, 19.8), (30.6, 21)], -.18, .35, "body")
    wear(f, ((31, 20.4, 5.2), (31.2, 24, 6), (31.2, 28.8, 4.5), (31.4, 32, 4.8), (31.5, 35, 5.9)))
    belt(f, [(26.6, 35, 1), (31.6, 37, 1.2), (37, 35, 1)], "steel", bias=.0)
    f.art(31, 36, "de\nRS\nce\n.d", {"c": HEX["steel"][4], "d": HEX["steel"][5], "e": HEX["steel"][7], "R": HEX["red"][4], "S": HEX["red"][6]})
    if burning():
        f.limb("far", [(36, 20.6, 2.3), (39.6, 24.4, 1.95), (42.4, 27.4, 1.6), (45.4, 26.2, 1.55), (48, 24.4, 1.1)], "pale", (), bias=.03)
        f.limb("ring", [(38.8, 22.8, 2), (40, 24.2, 2)], "steel", ("far",), bias=.0)
        f.limb("ring2", [(45, 26.6, 1.6), (46.4, 25.8, 1.5)], "steel", ("far",), bias=.05)
        f.art(46, 19, """
....5.6.
.4.55.67
.445566.
..344556
..34456.
...345..
""", keys("pale"), "hand")
        f.art(45, 4, FIRE, FIRES, "fire", True)
    else:
        x, y = fist_at()
        bent = ((40.6, 21.6), (x - 1.4, y + .3)) if KIT.strike else ((43.4, 26.4), (x + .6, y - 2))
        f.limb("far", [(36, 20.6, 2.3), (*bent[0], 1.9), (*bent[1], 1.4)], "pale", (), bias=.03)
        a, b = (36, 20.6), bent[0]
        f.limb("ring", [(a[0] + (b[0] - a[0]) * .5, a[1] + (b[1] - a[1]) * .5, 2), (a[0] + (b[0] - a[0]) * .75, a[1] + (b[1] - a[1]) * .75, 2)], "steel", ("far",))
        grip(f, x, y, "pale", bias=.02)
        thrown(f)
    f.limb("arm", [(26, 20.8, 2.7), (22.6, 25.6, 2.2), (20.2, 29.6, 1.75), (22, 33.4, 1.75), (24.6, 36.6, 1.15)], "pale", (), bias=.03)
    f.swell("arm", 25.8, 20.8, 2.7, 2.7, 0, .06)
    f.limb("ring3", [(23.8, 23.8, 2.4), (22.8, 25.4, 2.3)], "steel", ("arm",), bias=-.04)
    f.limb("ring4", [(21.4, 32.4, 1.9), (22.6, 34.4, 1.7)], "steel", ("arm",), bias=.0)
    f.lump("fingers", 25.4, 37.6, 1.7, 1.5, "pale", .6, bias=.04)
    f.limb("neck", [(32.2, 13, 1.75), (31.4, 18.4, 2.3)], "pale", ("body",), bias=-.10)
    f.shade(32.6, 14.4, 2.6, 1.6, -.3, 0, "neck")
    f.art(26, 3, """
....hhHHHh..
..hhHHJJHHh.
.hhHHHJJJHHh
.hhHhhhhhHHh
hhHhh234556h
hhHh223R566.
hhhh1kk34kk.
hhhh2kt35kt.
.hhh2345566.
.hhh2234565.
.hHhh13rR5..
..hhh12455..
.hhh..123...
.hh.........
hhh.........
""", {**keys("pale"), **HAIR, "R": HEX["red"][5], "r": HEX["red"][4], "t": "7fd0c0"}, "head")
    f.art(27, 17, """
s..........
sS.......T.
.sSS...STT.
..sSSTTTT..
....STR....
.....R.....
""", {"s": HEX["steel"][3], "S": HEX["steel"][4], "T": HEX["steel"][6], "R": HEX["red"][5]})
    crown(f, 33, 8.6, .95)
    return f


def thief():
    """Low and forward, all knees and elbows, a knife in each hand."""
    f = Fig(13)
    f.cloth("cloak", [(25, 22), (13, 31), (6, 44), (1, 55)], [(34, 24), (28, 40), (22, 50), (12, 60)], "black", 5, .25, bias=.06, ragged=.12, sway=.5)
    f.limb("farleg", [(31, 42, 4.4), (37, 44.4, 4.3), (42.4, 47, 2.9), (42.2, 51, 2.8), (42.4, 57, 1.7)], "leather", (), gain=.85)
    f.swell("farleg", 37.4, 44, 5, 2.6, .4, .08)
    f.stroke([(33, 46.4), (40, 48.6)], -.22, .5, "farleg")
    shoe(f, "farboot", 42.6, 58, "black", .08, 6)
    f.limb("fartop", [(42.4, 51, 2.9), (42.4, 55, 2.4)], "black", (), bias=.10)
    f.limb("leg", [(25.4, 43, 4.9), (20.6, 46.4, 4.7), (16.6, 49.4, 3.2), (14, 53, 3), (12, 57, 1.8)], "leather", (), gain=.85, bias=-.03)
    f.swell("leg", 21.6, 45, 5, 2.6, -.6, .02)
    f.stroke([(24, 48.6), (18.4, 50.6)], -.2, .5, "leg")
    shoe(f, "boot", 11.8, 58, "black", .05, 6.4)
    f.limb("top", [(14.8, 51.8, 3.1), (12.6, 56, 2.4)], "black", (), bias=.06)
    f.limb("body", [(33, 25, 5.6), (31.6, 30, 6.1), (28.6, 37, 4.9), (27.4, 41, 5.2)], "leather", (), gain=.8, bias=.06)
    f.swell("body", 34.4, 27.4, 4.4, 3.4, -.3, .05)
    f.swell("body", 28.4, 28.4, 3.6, 4, .3, -.05)
    f.stroke([(32.6, 24), (29.4, 40)], -.35, .5, "body")
    for k in range(5):
        x, y = 32.2 - k * .7, 27.6 + k * 2.4
        f.stroke([(x - 1.8, y - .4), (x + 2, y + .5)], .28, .35, "body")
    for a, b in (((25, 33), (34.6, 35)), ((26, 29), (30, 30))):
        f.stroke([a, b], -.18, .4, "body")
    wear(f, ((32.6, 25, 6.4), (31.6, 30, 6.9), (29, 36, 5.8), (27.6, 40, 5.8)))
    f.cloth("sash", [(23, 41), (20.6, 47), (21.6, 54)], [(28, 42.4), (27, 48), (25.4, 55)], "red", 1.8, .1, bias=.04, ragged=.2)
    belt(f, [(22.8, 40, 1.4), (27.6, 42.2, 1.5), (32.8, 41.4, 1.4)], "red", bias=.02)
    f.art(27, 40, "cd\nbe\ncd", GOLD)
    f.lump("pouch", 32.6, 44, 2.2, 2.4, "leather", bias=.06)
    f.stroke([(30.6, 43.2), (34.8, 43.2)], -.3, .35, "pouch")
    if KIT.strike:
        fore(f, (37, 26), None, None, "tan", .78)
    else:
        arm(f, "far", (37.6, 26), (41.4, 31.6), (43.4, 32.2), "tan", .74, bias=.03)
        f.limb("wrapf", [(41.2, 31.6, 1.9), (43, 32.1, 1.8)], "black", ("far",), bias=.12)
    if KIT.own:
        held(f, "dagger")
    closed(f, "tan", bias=.04)
    arm(f, "arm", (26.4, 26.4), (17.4, 31.6), (17.8, 38.4), "tan", .92)
    f.limb("wrap", [(16.6, 33.6, 2.5), (17.6, 37.6, 2.0)], "black", ("arm",), bias=.10)
    for y in (34.6, 36.6):
        f.stroke([(14.6, y), (20, y + .5)], -.3, .3, "wrap")
    if KIT.own:
        f.blade(20, 41.4, 29.6, 48.6, 1.2, 5)
        f.limb("guard", [(20.8, 39.8, .75), (18.6, 43, .75)], "gold")
    f.lump("fist2", 18.4, 40.4, 2.2, 2.2, "tan", bias=.02)
    f.stroke([(18, 40), (20.4, 40.6)], -.3, .3, "fist2")
    f.art(25, 10, """
......2345.....
....12345566...
...1233455566..
..112334455566.
.11223333234556
.11223kkkkk345.
.1123kkkkkkk4..
.112kkkkkkkk4..
.112kk1w13w1k..
.112kk22334565.
.1122krrRRSSS..
..112krrRRRSS..
..1122krrRRS...
...11223rRR....
..1112234455...
.112223344456..
.11223334445...
""", {**keys("black"), "k": "0b080c", "r": HEX["red"][2], "R": HEX["red"][4], "S": HEX["red"][5], "w": "f3dcb0"}, "head")
    T = keys("tan")
    for x, y, c in ((32, 16, 3), (33, 16, 4), (34, 16, 5), (35, 16, 5), (31, 19, 3), (32, 19, 3), (33, 19, 4), (34, 19, 5), (35, 19, 6), (36, 19, 6), (37, 19, 6), (38, 19, 5),
                    (33, 18, 3), (36, 18, 5)):
        f.dot(x, y, T[str(c)])
    crown(f, 32.4, 16.6, 1.12)
    return f


def radnar():
    """The old teacher in red: broad once, a staff, a copper beard."""
    f = Fig(15)
    f.cloth("robe", [(23, 24), (18, 42), (12, 60)], [(40, 24), (43, 42), (47, 60)], "red", 6.4, .1, bias=.02, hem="gold", sway=.4)
    f.cloth("front", [(29, 36), (28.4, 48), (27, 60)], [(35.4, 36), (36, 48), (36.4, 60)], "leather", 2.2, .1, bias=.02, hem="gold")
    f.limb("body", [(31, 22, 7.6), (31, 29, 6.8), (31, 36, 7)], "red", (), bias=-.02, gain=.85)
    f.stroke([(26, 24), (30.6, 34)], -.28, .5, "body")
    f.stroke([(37, 24), (32.6, 34)], -.28, .5, "body")
    f.stroke([(24.6, 28), (28, 35)], -.2, .5, "body")
    belt(f, [(23.8, 35, 1.5), (31, 37.2, 1.7), (38.6, 35, 1.5)], bias=.06, studs=((26, 36), (28, 37), (36, 37)))
    f.art(30, 35, "bcdd\nbtTe\ncTUe\nbcde", {**GOLD, "t": HEX["teal"][3], "T": HEX["teal"][5], "U": HEX["teal"][7]})
    f.lump("bag", 25, 41, 2.8, 3.3, "leather", bias=.05)
    f.stroke([(22.6, 39.8), (27.6, 39.8)], -.35, .4, "bag")
    f.dot(25, 41, HEX["gold"][5])
    sleeve(f, (39, 23), "red", "skin", bias=.06)
    if KIT.strike:                                               # the staff levelled
        x, y = fist_at()
        f.limb("staff", [(x - 14, y + 7, .8), (x, y, .85), (x + 9, y - 4, .9)], "leather", bias=.12)
        f.limb("staff", [(x + 9, y - 4, .9), (x + 10, y - 8, .7), (x + 13, y - 9, .4)], "leather", ("staff",), bias=.06)
        f.limb("staff", [(x + 9, y - 4, .9), (x + 13, y - 3, .7), (x + 14.6, y - 5.4, .4)], "leather", ("staff",), bias=.16)
        f.art(round(x) + 10, round(y) - 8, ".34.\n3567\n2467\n.35.", keys("teal"), "stone", True)
    else:
        f.limb("staff", [(44, 12, .9), (44.6, 30, .8), (44, 61, .8)], "leather", bias=.12)
        f.limb("staff", [(44, 12, .9), (41, 8.4, .8), (41.2, 4, .7), (44, 2, .5)], "leather", ("staff",), bias=.06)
        f.limb("staff", [(44, 12, .9), (47.6, 9, .8), (48.2, 5.4, .6), (46.8, 3, .4)], "leather", ("staff",), bias=.18)
        f.art(43, 5, ".34.\n3567\n2467\n.35.", keys("teal"), "stone", True)
    closed(f, "skin", bias=-.02)
    f.cloth("sleeve", [(17, 22), (12.4, 33), (12.6, 45)], [(25, 23), (22.6, 33), (23.4, 42)], "red", 3, .2, bias=.05, hem="gold")
    f.limb("wrist", [(20, 38, 1.8), (23, 40, 1.7)], "skin", (), bias=-.05)
    f.lump("hand", 24, 40.6, 2.2, 1.9, "skin", .3, bias=.03)
    f.stroke([(24, 40), (26, 40.4)], -.3, .3, "hand")
    f.fur("collar", [(17, 26, 3), (21, 21.6, 3.6), (27, 21, 3), (36, 21, 3.2), (41, 23.6, 2.8)], "fur", ang=1.65, spread=.45, length=4.6, w=.95, bias=.14)
    f.art(24, 2, """
....23445......
..123345566....
.12333445566...
.122333445566..
1122332223456..
112231pqqrs456.
11231hpquvw45..
11232hkkpkk44..
11232hqgkqgw4..
11222hqstutw3..
.1232hprtuvww..
.122hhJhtsstk..
1122hHJJhkkhJ..
1122hHhJJJjJj..
.112hhJJhJJjJ..
.112hHhJJhJjj..
..112hHJhJJjJ..
..112hhHJhJjj..
...112.hHJJj...
.......hHJjJ...
........hJj....
.........J.....
""", {**keys("red"), "h": HEX["auburn"][2], "H": HEX["auburn"][3], "J": HEX["auburn"][4], "j": HEX["auburn"][6], "k": "16090d", "g": "8fd8c0",
      **dict(zip("pqrstuvw", (HEX["skin"][k] for k in (2, 3, 4, 4, 5, 5, 6, 6))))}, "head")
    return f


def barrow_lord():
    """A dead king, tall and hollow, in what is left of his mail."""
    f = Fig(17)
    f.cloth("cape", [(20, 18), (9, 30), (4, 45), (1, 58)], [(37, 18), (34, 36), (31, 50), (26, 61)], "red", 5.6, .1, bias=-.06, ragged=.16, sway=.5)
    for p, a, b, bi in (("farleg", 35.4, 42.6, .02), ("leg", 27, 20.6, -.06)):
        f.limb(p, [(a, 38, 2.2), ((a + b) / 2 + .4, 43, 1.4), (b + .6, 47.4, 1.6), (b, 57, 1.3)], "bone", (), bias=bi)
        f.lump(p, b + .8, 47.4, 2.3, 2.1, "bone", bias=bi + .06)
        f.stroke([(b - 1, 48.6), (b + 2.6, 48.6)], -.3, .35, p)
        f.limb(p + "g", [(b + .6, 50.6, 2.7), (b + .1, 56, 2.1)], "iron", (), bias=bi + .08)
        f.stroke([(b + 1.4, 50), (b + .8, 56)], .28, .4, p + "g")
        shoe(f, p + "b", b, 58, "iron", bi + .05, 6.4)
        f.stroke([(b + 2.4, 57), (b + 2.8, 60)], -.3, .35, p + "b")
    f.limb("body", [(31, 20, 7), (31, 26, 7), (31, 32, 3.8), (31, 37, 5.4)], "black", (), bias=-.28)
    f.limb("spine", [(31.4, 26, 1.1), (31.2, 37, 1.2)], "bone", ("body",), bias=-.05)
    for y in (31, 33, 35):
        f.stroke([(29.6, y), (33, y)], -.4, .35, "spine")
    for k, w in enumerate((6.4, 6.9, 6.6, 5.6, 4.2)):
        y = 20.4 + 2.35 * k
        f.limb("ribs", [(31.4 - w, y + .4, .62), (31.4 - w * .55, y + 1.7, .72), (31.2, y + 1.1, .6)], "bone", ("body", "ribs", "spine"), bias=-.06, line=1)
        f.limb("ribs", [(31.6, y + 1.1, .6), (31.4 + w * .55, y + 1.7, .72), (31.4 + w, y + .4, .62)], "bone", ("body", "ribs", "spine"), bias=.12, line=1)
    f.limb("ribs", [(31.5, 19, .95), (31.5, 30, .85)], "bone", ("body", "ribs"), bias=.06, line=1)
    f.limb("ribs", [(24, 18.8, .8), (31.4, 19.8, .9), (39, 18.6, .8)], "bone", ("body", "ribs"), bias=.04, line=2)
    f.cloth("mail", [(25, 37), (22.4, 43), (22.4, 50)], [(37.4, 37), (40.4, 43), (39.4, 50)], "iron", 6, 0, deep=.2, bias=.04, ragged=.25)
    for y in range(38, 50):
        for x in range(23, 40):
            if (x + y) % 2 == 0:
                f.shade(x, y, .6, .6, -.22, 0, "mail")
    f.cloth("rag", [(28.4, 38), (27, 47), (28, 57)], [(35, 38), (36, 46), (33, 57)], "red", 2.2, .1, bias=.04, ragged=.28)
    belt(f, [(24.6, 36, 1.5), (31, 37.8, 1.7), (37.8, 36, 1.5)], "gold", bias=-.06)
    f.art(30, 35, ".cdd.\nbcdee\nbRSde\nbckde\n.cde.", {**GOLD, "k": "1f0d0c", "R": HEX["red"][4], "S": HEX["red"][6]})
    f.limb("far", [(40, 21, 1.7), (43.8, 24, 1.1), (47, 26.6, 1.3), (46.4, 29, 1.1), (45, 31.4, 1.1)], "bone", (), bias=.10)
    f.limb("cuff", [(46.9, 27.6, 2), (45.8, 30, 1.8)], "gold", ("far",), bias=-.04)
    f.blade(44.5, 26, 44.5, 1.2, 2.3, 6, waist=.12)
    f.stroke([(44.3, 25), (44.3, 7)], -.3, .35, "blade")
    for y in (10, 14, 18, 22):
        f.dot(44, y, HEX["teal"][5])
    f.limb("guard", [(38.8, 24.8, .8), (41, 27.2, 1.1), (44.5, 28, 1.5), (48, 27.2, 1.1), (50.2, 24.8, .8)], "gold")
    f.limb("hilt", [(44.4, 30, .9), (44.4, 37, .9)], "leather")
    f.lump("pommel", 44.5, 38.4, 1.8, 1.8, "gold")
    f.art(42, 30, "45.67\n34567\n1.1.1\n45667\n1.1.1\n.4566", keys("bone"), "fist")
    f.limb("arm", [(20, 22, 2), (16.6, 26, 1.2), (14.4, 30, 1.6), (15.6, 34, 1.1), (18, 39.4, 1.1)], "bone", (), bias=.02)
    f.lump("arm", 14.6, 30, 1.9, 1.9, "bone", bias=.06)
    f.limb("cuff2", [(15.2, 33, 2.2), (17, 37.6, 1.9)], "gold", ("arm",), bias=-.08)
    f.stroke([(13.4, 34.4), (18.6, 33.2)], -.3, .3, "cuff2")
    f.art(16, 39, "3454..\n.34554\n3.34.5\n3.4.5.\n.3.4.5\n.3..4.", keys("bone"), "hand")
    # Shoulder iron, spiked.
    for x0, y0, x1, y1 in ((15.4, 21, 12.6, 15.4), (19, 18, 17.6, 11.6), (42.6, 20, 46.8, 15.4)):
        f.limb("spike", [(x0, y0, 1.3), (x1, y1, .25)], "iron", (), bias=.12)
    f.limb("pauld", [(15.6, 26, 2.4), (17.6, 22.6, 3.6), (22, 20.2, 3.4), (26, 20, 2.2)], "iron", (), bias=.05)
    f.stroke([(14, 24.4), (18.4, 26), (24, 23.4)], -.3, .4, "pauld")
    f.stroke([(15.6, 21.4), (21, 18.2)], .25, .45, "pauld")
    f.limb("pauldf", [(36.6, 19.8, 1.9), (40, 20.4, 3), (43, 23.4, 2.2)], "iron", (), bias=.05)
    f.stroke([(38, 22.6), (42, 25.4)], -.3, .4, "pauldf")
    f.limb("neck", [(32, 15, 1.2), (31.6, 19.4, 1.3)], "bone", (), bias=-.12)
    f.art(24, 0, """
...............
.a...b..d...e..
.a...bc.d...ee.
.ab..bcdd..dde.
.aab.bcdde.dee.
.aabbbcRSdddee.
.aabbbcrRdddee.
.aaabbccdddeed.
..122345566677.
..123445566777.
..12kkk35kkk6..
..1kkRk4kkRk7..
..1kkSk5kkSk6..
..12kk345kk67..
...12344k4566..
....1234k456...
....2k4k5k6k...
....1141515....
....1k3k4k5....
.....123456....
""", {**keys("bone"), **GOLD, "k": "0c070b", "R": "e8512e", "S": "ffc45a", "r": HEX["red"][3]}, "head")
    return f


def ranger():
    """A hunter of the high moor: wolf's head for a hood, bow in hand."""
    f = Fig(21)
    f.fur("cloak", [(22, 22, 4.4), (17, 31, 4.6), (14, 40, 4.4), (12.6, 47, 3)], "fur", ang=1.75, spread=.3, length=6, w=1.1, bias=.10)
    # arrows over the shoulder
    for k, (x, y) in enumerate(((13.4, 9.6), (16, 8), (18.8, 7.4))):
        f.limb("shaft", [(x + 7, y + 14, .5), (x, y, .5)], "bone", (), bias=.0, line=1)
        f.limb("fletch", [(x + 1.6, y + 3.6, 1.1), (x, y, .9)], "red", (), bias=.06 + .05 * k, line=1)
    f.limb("quiver", [(19, 19, 2.9), (23.4, 29, 2.6)], "leather", (), bias=-.04)
    leg(f, "farleg", (35, 38), (40.8, 47), (41, 56), "moss", .86, .03)
    leg(f, "leg", (27.4, 38), (22.6, 47), (18.6, 56), "moss", .92)
    for p, x, y, dx in (("farboot", 41.2, 58, .4), ("boot", 18.6, 58, 2.2)):
        shoe(f, p, x, y, "leather", .02, 6.4)
        f.limb(p, [(x + dx, y - 10.6, 3), (x + dx * .6, y - 6, 2.9), (x, y - 2, 2.1)], "leather", (p,), bias=.02)
        f.limb(p + "t", [(x + dx - 2.6, y - 11, 1.1), (x + dx + 2.8, y - 11.2, 1.1)], "fur", (), bias=.12)
        for k in (8, 5.6, 3.2):
            f.stroke([(x - 2, y - k), (x + 3, y - k + .8)], -.3, .35, p)
    # a hunter's coat, green, laced, to the thigh
    f.limb("body", [(30.6, 20, 6.4), (31, 24, 7.4), (31.2, 29.6, 5.6), (31.2, 34, 5.2), (31, 37, 5.8)], "moss", (), bias=.02, gain=.9)
    f.swell("body", 27.4, 23.6, 4, 3.6, .1, .04)
    f.swell("body", 35.2, 23.6, 3.6, 3.6, -.1, .08)
    f.stroke([(31.8, 20), (31.8, 36)], -.40, .45, "body")
    for y in (22, 25, 28, 31):
        f.dot(31, y, HEX["leather"][6]); f.dot(33, y + 1, HEX["leather"][5])
    f.cloth("skirt", [(25.4, 36), (23.4, 41), (22.6, 46.4)], [(37, 36), (39.6, 41), (40, 45.6)], "moss", 4.2, .1, bias=.04, hem="leather")
    wear(f)
    belt(f, [(25, 35.4, 1.4), (31, 37, 1.6), (37.2, 35.4, 1.4)], studs=((27, 36), (35, 36)))
    f.art(30, 35, ".cd.\nbkke\nckkd\n.de.", {**GOLD, "k": "1f0d0c"})
    f.limb("knife", [(25.6, 37.6, 1.4), (22.8, 45, 1.2), (22, 47, .5)], "leather", (), bias=.14)
    f.limb("knife", [(25.8, 37, .9), (26.6, 33.6, .9)], "bone", (), bias=.05)
    f.limb("strap", [(24.4, 19.6, 1), (31, 27.4, 1.1), (36.6, 34, 1)], "leather", ("body",), bias=.16)
    fore(f, (39, 21.4), (46, 25.8), (45.2, 31), "moss", .82, cuff="leather", r=2.3, bias=.06, cbias=.12)
    if KIT.own:
        held(f, "bow")
    closed(f, "skin")
    arm(f, "arm", (21.6, 22), (16.4, 29.4), (18.4, 36.4), "moss", .92)
    bracer(f, "bracer", (16.6, 31), (18.1, 36), "leather", 2.5, ("arm",), bias=.08)
    for y in (32, 34):
        f.dot(16, y, HEX["leather"][6]); f.dot(18, y, HEX["leather"][6])
    hang(f, 19.2, 38.6, "skin")
    f.fur("collar", [(21, 22.4, 3), (25, 20.4, 3.2), (31, 20.2, 2.4), (37, 20.8, 2.6)], "fur", ang=1.6, spread=.4, length=4.6, w=1., bias=.18)
    # The wolf: ears, brow and snout over a lean shaded face, a red braid.
    f.lock("mane", [(29, 13, 1.6), (26.6, 19, 1.8), (27.6, 26, 1.5), (26.8, 31, .5)], "auburn", bias=.12)
    for y in (18, 21, 24, 27):
        f.stroke([(25, y), (29, y + 1)], -.35, .35, "mane")
    f.art(24, 1, """
..12.....24.....
..123...2345....
..1233.334565...
.1123334455665..
.112334455566776
1122334455k66777
1122334444556kk.
1122333aabbccd..
112233a1244556..
11223aa11223k2..
.1123a22k34kk3..
.1123a23w45w45..
..123a223455566.
..112a.1234555..
...12a.1231kk1..
....1...123445..
.........1234...
""", {**keys("fur"), "a": HEX["auburn"][2], "b": HEX["auburn"][4], "c": HEX["auburn"][5], "d": HEX["auburn"][6], "k": "0f0a0d", "w": "b9d0b0"}, "head")
    S = keys("skin")
    for j, row in enumerate(("..1244556", ".11223k2.", "22k34kk3.", "23w45w45.", "223455566", ".1234555.", ".1231kk1.", "..123445.", "...1234..")):
        for i, ch in enumerate(row):
            if ch in S:
                f.dot(30 + i, 9 + j, S[ch], "head")
    crown(f, 33, 8.4)
    return f


def wanderer():
    """Nobody yet: a grey hood, a pack, a road staff and one torn hem."""
    f = Fig(23)
    f.lump("pack", 17.6, 29, 6.6, 8, "leather", .1, bias=-.02)
    f.limb("roll", [(12.4, 20.6, 2.7), (17, 19.4, 2.9), (22, 19.6, 2.7)], "moss", (), bias=.04)
    f.lump("rollend", 12.2, 20.8, 1.7, 2.5, "moss", bias=.1)
    f.stroke([(12, 26), (22, 27)], -.32, .5, "pack"); f.stroke([(16, 22), (16.6, 36)], .22, .5, "pack")
    f.dot(16, 28, HEX["gold"][5])
    leg(f, "farleg", (34.6, 38), (39.6, 47), (40, 56), "leather", .84, .02)
    leg(f, "leg", (27.4, 38), (22.8, 47), (18.6, 56), "leather", .9, -.02)
    for p, x, y, dx in (("farboot", 40.2, 58, .2), ("boot", 18.6, 58, 2)):
        shoe(f, p, x, y, "black", .06, 6)
        f.limb(p + "w", [(x + dx, y - 9, 2.6), (x, y - 2.4, 2)], "bone", (), bias=-.16, gain=.7)
        for k in (8.6, 6.4, 4.2):
            f.stroke([(x - 2, y - k), (x + 3.4, y - k + 1.2)], -.34, .35, p + "w")
    f.limb("body", [(30.6, 20, 6.4), (31, 25, 7), (31, 31, 5.9), (31, 37, 6.2)], "bone", (), bias=-.14, gain=.72)
    f.stroke([(31.6, 24), (31.2, 36)], -.35, .5, "body")
    for y in (27, 30, 33):
        f.stroke([(29.8, y), (33.2, y + 1)], -.3, .35, "body")
    f.cloth("tunic", [(25, 36), (22.6, 43), (21.6, 49)], [(37.4, 36), (40.2, 42), (40, 48)], "bone", 4.4, .1, deep=.26, bias=-.12, ragged=.2)
    wear(f)
    belt(f, [(25, 35.4, 1.3), (31, 37, 1.5), (37.4, 35.4, 1.3)], bias=.02)
    f.limb("rope", [(30.4, 37, .8), (29.4, 42, .7), (30, 46, .5)], "fur", (), bias=.2)
    f.lump("purse", 35.4, 40, 2.1, 2.5, "leather", bias=.12)
    fore(f, (39, 21.6), (45.8, 26), (45.2, 31), "bone", .84, cuff="leather", r=2.1, bias=-.12, cbias=.05)
    if KIT.own:
        held(f, "pole")
    closed(f, "skin")
    # The cloak, thrown back over the near shoulder.
    f.cloth("cape", [(20, 20), (14.6, 30), (10, 42), (6.6, 54)], [(29, 20.6), (25.6, 30), (23.4, 41), (21.6, 52)], "steel", 3.6, .2, deep=.26, bias=-.10, ragged=.16, sway=.4)
    f.limb("mantle", [(19.4, 24, 3.2), (24, 20.4, 3.6), (31, 21.2, 3), (38.4, 22.4, 2.9)], "steel", (), bias=-.06, gain=.75)
    f.stroke([(18, 27), (24, 23.6), (31, 24.2), (39.6, 25)], -.3, .5, "mantle")
    f.art(30, 22, ".de.\ncRSe\n.bd.", {**GOLD, "R": HEX["teal"][4], "S": HEX["teal"][6]})
    arm(f, "arm", (20.6, 24.6), (16.6, 31), (19.6, 37), "bone", .82, bias=-.14)
    f.limb("wrap", [(17.4, 32.8, 2.4), (19.2, 36.4, 1.9)], "leather", ("arm",), bias=.04)
    hang(f, 20.2, 39, "skin")
    f.art(24, 2, """
.......234.....
.....2234455...
....122344556..
...11223445566.
..1122334455566
..112233kkkkk56
.112233kkkkkkk5
.11223kkk1122k5
.11223kk123455.
.11223kk2kk4kk.
.11223k22w34w4.
.111223k223455.
..11223k123344.
..111223k1h12h.
...11223khhhh..
...111223khh...
....1112233....
""", {**{str(i): c for i, c in enumerate(HEX["steel"])}, "k": "0c0a10", "h": "1d1216", "w": "d8c9a4"}, "head")
    S = keys("skin")
    for j, row in enumerate(("..1122", ".12345", "2..4..", "22.34.", "223455", "123344")):
        for i, ch in enumerate(row):
            if ch in S:
                f.dot(32 + i, 9 + j, S[ch], "head")
    crown(f, 33, 9.4, 1.05)
    return f


def necromancer():
    """Shaven, chalked and gaunt, with a dead man's ribs for a collar."""
    f = Fig(25)
    f.cloth("robe", [(24, 24), (19.4, 42), (13, 60)], [(39.6, 24), (43, 42), (47.4, 60)], "black", 6.2, .2, deep=.28, bias=-.04, ragged=.10, sway=.5)
    f.cloth("lining", [(30, 38), (28.6, 48), (26, 60)], [(34.6, 38), (36.4, 48), (37.6, 59)], "teal", 2.4, .1, bias=.02, ragged=.12)
    f.limb("body", [(31, 21, 6), (31.2, 27, 5.9), (31.2, 33, 4.6), (31.2, 37, 5.2)], "pale", (), bias=-.12, gain=.72)
    for k in range(4):                                           # a starved chest
        y = 26 + 2.1 * k
        f.stroke([(26.4, y), (30, y + 1.2)], -.26, .4, "body")
        f.stroke([(32.6, y + 1.2), (36, y)], -.26, .4, "body")
    f.stroke([(31.4, 20), (31.4, 35)], -.3, .4, "body")
    for x, y in ((28, 24), (29, 29), (34, 24), (33, 30)):        # painted signs
        f.dot(x, y, HEX["teal"][5]); f.dot(x + 1, y + 1, HEX["teal"][4])
    wear(f, ((31, 21, 6.6), (31.2, 26, 6.8), (31.2, 31, 5.4), (31.2, 36, 5.6)))
    f.cloth("robeb", [(24, 22), (22.6, 32), (22.4, 42)], [(29, 22), (28, 32), (28.6, 41)], "black", 1.6, .2, bias=.02)
    f.cloth("robec", [(34.6, 22), (34.2, 32), (34, 41)], [(40, 22), (39.6, 32), (40, 42)], "black", 1.6, .3, bias=.10)
    belt(f, [(24.6, 35.6, 1.2), (31.2, 37.2, 1.4), (38, 35.6, 1.2)], "bone", bias=-.06)
    f.art(29, 35, ".3456.\n345667\n3k4k66\n234565\n.1k1k.\n.3454.", {**keys("bone"), "k": "0c070b"})
    for x, y0 in ((26, 38), (37, 38)):                           # finger bones on strings
        for k in range(4):
            f.dot(x, y0 + 2 * k, HEX["bone"][6 - k // 2]); f.dot(x, y0 + 1 + 2 * k, HEX["bone"][3])
    sleeve(f, (39, 22.6), "black", "pale", "teal", bias=.08)
    if KIT.own:
        if KIT.strike:
            x, y = fist_at()
            f.art(round(x) - 1, round(y) - 12, FIRE, GHOST, "fire", True)
        else:                                                    # a staff with a skull that sees
            f.limb("staff", [(44.4, 13, .8), (43.8, 30, .85), (44.2, 61, .7)], "fur", bias=.05)
            f.limb("staff", [(41, 13.6, .5), (44.2, 15, .9), (47.6, 13.2, .5)], "bone", ("staff",), bias=.0)
            f.art(40, 4, """
..3456...
.345667..
34566777.
3456677k.
34kk6kk6.
34gG5gG6.
.34k566..
..34556..
..3k4k5..
""", {**keys("bone"), "k": "0c070b", "g": "4eaaa0", "G": "c4f4e0"}, "skullstaff")
    closed(f, "pale", bias=-.04)
    f.cloth("sleeven", [(18, 22), (13.4, 33), (11.6, 47)], [(26, 23), (22.4, 33), (22, 44)], "black", 3, .2, bias=-.02, hem="teal", ragged=.08)
    f.limb("wrist", [(19.6, 38, 1.5), (21.8, 41, 1.3)], "pale", (), bias=-.12)
    f.art(20, 41, "3454.\n34554\n3.4.5\n3.4.5\n..4..", keys("pale"), "hand")
    # The collar: ribs and shoulder blades, points up.
    f.fur("collar", [(18, 24.6, 2.8), (23, 21.2, 3), (29, 20.6, 2)], "black", ang=1.7, spread=.4, length=4.6, w=1, bias=.14)
    for x0, y0, x1, y1, b in ((19, 24, 14, 15.6, -.10), (21.6, 22, 18.6, 11.6, -.06), (24.6, 21, 23, 11.4, -.02), (38, 21.4, 41, 12.6, .10), (40.8, 23.4, 46, 16.4, .08)):
        f.limb("rib", [(x0, y0, 1.2), ((x0 + x1) / 2 - .6, (y0 + y1) / 2, 1.1), (x1 + .8, y1, .3)], "bone", (), bias=b, line=2)
    f.limb("yoke", [(19, 24, 1.2), (25, 22.4, 1.3), (31.4, 24.4, 1.2), (37, 22.4, 1.2), (41, 23.4, 1.1)], "bone", (), bias=.0)
    f.limb("neck", [(32.2, 14, 2), (31.6, 20.4, 2.5)], "pale", ("body",), bias=-.18)
    f.art(27, 2, """
...23455...
..2345666..
.234566677.
.1234566677
1123455566.
112344kk55k
122kkkk4kkk
12kkgGk5gGk
.12kkk345k.
.1122234556
..1k2234kk.
..1kk23455.
..11kk1kk2.
...1123345.
....12334..
.....1k3...
.....kk....
""", {**keys("pale"), "k": "17101a", "g": "4eaaa0", "G": "c4f4e0"}, "head")
    for y in (3, 4, 5, 6):
        f.dot(33, y, HEX["teal"][4 if y < 5 else 3])
    crown(f, 32.6, 9.4, .95)
    return f


def gravedigger():
    """Built like a cart horse, with a hat, an apron and a shovel."""
    f = Fig(27)
    leg(f, "farleg", (35.6, 40), (39.6, 48), (40, 56), "leather", .98, -.02)
    leg(f, "leg", (26.4, 40), (22, 48), (19, 56), "leather", 1.06, -.06)
    for p, x, y in (("farboot", 40.4, 57.6), ("boot", 19, 57.6)):
        shoe(f, p, x, y, "black", .08, 6.6)
        f.limb(p, [(x + .6, y - 6.6, 3.5), (x, y - 2, 2.7)], "black", (p,), bias=.05)
        f.stroke([(x - 3, y - 6), (x + 4, y - 6)], .2, .5, p)
        f.dot(x - 1, y - 2, HEX["fur"][3]); f.dot(x + 3, y + 1, HEX["fur"][4])
    f.limb("body", [(29.4, 21, 8), (30, 26, 9.4), (30.6, 32, 8.8), (30.8, 38, 8.2)], "steel", (), bias=-.16, gain=.72)
    f.swell("body", 24, 24, 4.6, 4.6, .2, -.10)
    wear(f, ((29.6, 21, 8.3), (30, 26, 9.8), (30.6, 32, 9.2), (30.8, 37, 8.6)))
    f.cloth("apron", [(26, 25), (24.6, 38), (24.2, 52)], [(37, 25), (39.6, 38), (39, 51)], "leather", 2.6, .25, deep=.20, bias=.04, ragged=.06, slope=.3)
    f.stroke([(26.6, 26), (36.6, 26)], .28, .5, "apron")
    f.limb("strap", [(26.6, 26, .9), (25.6, 20, .9)], "leather", (), bias=.05)
    f.limb("strap", [(36.6, 26, .9), (36, 20, .9)], "leather", (), bias=.15)
    for x, y in ((29, 42), (34, 46), (31, 49), (27, 47)):        # clay
        f.shade(x, y, 2, 1.4, -.24, .3, "apron")
    belt(f, [(22.4, 37, 1.4), (30.6, 39, 1.6), (39, 37, 1.4)], bias=-.08)
    f.art(30, 37, "bcd\nckd\nbde", {**GOLD, "k": "1f0d0c"})
    if KIT.own:
        lantern(f, 24, 38)
    f.limb("coil", [(35.6, 40, .9), (37.4, 44, .9), (35.4, 46.6, .9), (33.8, 43.6, .9), (35.6, 40, .9)], "fur", (), bias=.22, line=1)
    fore(f, (39.6, 23), (47, 27), (45.4, 31.4), "skin", .98, bias=.03)
    if not KIT.strike:
        f.limb("rolled", [(39.4, 22.6, 4.3), (43.8, 25, 3.5)], "steel", ("body",), bias=-.10, gain=.75)
    else:
        f.limb("rolled", [(38.6, 22.6, 4.2), (41.6, 22, 3.3)], "steel", ("body",), bias=-.10, gain=.75)
    if KIT.own:
        held(f, "shovel")
    closed(f, "skin")
    arm(f, "arm", (18.8, 24), (13.8, 32), (17, 39.4), "skin", 1.18)
    f.limb("rolledn", [(19.4, 23.6, 5), (15.6, 29.4, 4)], "steel", (), bias=-.16, gain=.72)
    f.stroke([(12, 29.4), (19, 32)], .2, .6, "rolledn")
    f.limb("rag", [(15.6, 36, 2.6), (16.6, 38, 2.4)], "red", ("arm",), bias=-.04)
    hang(f, 18, 41.6, "skin")
    f.limb("scarf", [(24.6, 20, 2.6), (30.6, 21.4, 2.6), (37, 19.6, 2.2)], "red", (), bias=-.02)
    f.stroke([(24, 21), (30.6, 23), (37, 20.6)], -.3, .4, "scarf")
    f.art(21, 2, """
........23445......
.......1233455.....
......112334455....
......112334455....
......112233445....
......rrRRRSSSS....
...11122233445566..
.1111222233344455666
.kkkkkkkkkkkkkkkkkk.
......1kkkkkkkkk...
......k1k23kk34k...
......kk2w34w455...
......hk123455566..
......hhH1345565...
......hhHHJkkJH....
......hhHHJJJHJJ...
.......hHHJHJJJ....
.......hhHJHJHJ....
........hHHJHJ.....
.........hHHJ......
""", {**keys("black"), "r": HEX["red"][1], "R": HEX["red"][3], "S": HEX["red"][4], "k": "0c0a0e", "w": "e6d2a4",
      "h": HEX["fur"][3], "H": HEX["fur"][5], "J": HEX["fur"][7]}, "head")
    S = keys("skin", k="1a0c10", w="e8dcb8")
    for j, row in enumerate((".22233445", ".1kk34kk4", ".22w45w55", "..2345566")):
        for i, ch in enumerate(row):
            if ch in S:
                f.dot(28 + i, 12 + j, S[ch], "head")
    crown(f, 32, 9.6, 1.1)
    return f


ALL = dict(ranger=ranger, wanderer=wanderer, necromancer=necromancer, gravedigger=gravedigger, barbarian=barbarian, warrior=warrior, knight=knight, sorcerer=sorcerer, mage=mage, thief=thief,
           radnar=radnar, barrow_lord=barrow_lord)
