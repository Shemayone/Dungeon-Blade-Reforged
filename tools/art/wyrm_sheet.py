"""The Pale Wyrm at the size it stands in its hall: three tiles, 96 pixels.

It is white as a drowned thing, hide shrunk on bone, with a cold fire where
its heart should be and a crown somebody gave it (as on its portrait,
wyrm_portrait.py). Frames: idle, the breath drawn, the strike, and what is
left of it. The sheet of its sleep has two beats of one breath.

    cd tools/art && ONLY=wyrm_sheet python3 build.py --extra
"""

from __future__ import annotations

import math

from PIL import Image

from flesh import Flesh, curve, rgb

SIZE = 96
INK = "#120e18"
HIDE = ("#2b2333", "#453a4c", "#665a69", "#8d818c", "#b5aaab", "#d9d0c6", "#f4eedd")
BELLY = ("#453a4c", "#665a69", "#94867f", "#bfae97", "#e0d2b4", "#f6ecd0")
FAR = ("#1d1826", "#2b2333", "#3a3041", "#4d4253", "#665a69")
BONE = ("#3f3338", "#6b5a55", "#9a8874", "#cbb996", "#ece0be", "#fbf5dd")
HORN = ("#1d1826", "#2f2637", "#463a4a", "#6b5c68", "#9a8a8c")
RAG = ("#210f1c", "#351426", "#4e1c31", "#6b2840", "#86384c")
GOLD = ("#6d4318", "#b27a22", "#e3b43c", "#fbe486")
FIRE = ("#0d3442", "#17667a", "#2fa5b6", "#7fe0e0", "#d9fff6")
GEM = "#c94f6b"


def place(at, turn, face=1):
    """From the head's own measure (x along the snout, y down) to the
    frame. `face` is -1 for a head that looks to the left."""
    c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    return lambda x, y, *r: (at[0] + face * (x * c - y * s), at[1] + x * s + y * c, *r)


def wrinkle(s, u):
    """Folds of loose hide, slack across the body: 1 in a fold."""
    return 1.0 if math.sin(s * 1.25 + 2.2 * math.sin(u * 3.0 + s * 0.21)) > 0.74 else 0.0


def hide(scutes=0.45, step=4.0, bias=0.0, glow=None):
    """Hide shrunk on what is under it: plates across the belly, and a row
    of scales along the back that catch the light."""
    def skin(s, u, tone):
        tone += bias
        if u > scutes:
            i = min(5, max(0, int((tone + 0.22) * 6)))
            if s % step >= 1.1:
                return rgb(BELLY[i])
            return rgb(FIRE[glow]) if glow is not None and u < 0.8 else rgb(BELLY[max(0, i - 2)])
        return tone - 0.15 * wrinkle(s, u)
    return skin


def spines(f, points, first, last, gap, height, side=-1, ramp=BONE):
    """The ridge down its back, tallest in the middle of the run. Drawn
    before the body, so that only the points of it stand clear."""
    line, wide, along = curve(points)
    s = first
    while s < min(last, along[-1]):
        i = int(abs(along - s).argmin())
        dx, dy = line[min(len(line) - 1, i + 6)] - line[max(0, i - 6)]
        n = math.hypot(dx, dy) or 1
        dx, dy = dx / n, dy / n
        nx, ny = (dy, -dx) if side < 0 else (-dy, dx)
        t = (s - first) / max(1, last - first)
        h = height * (0.6 + 0.4 * math.sin(math.pi * t))
        x, y = line[i][0] + nx * (wide[i] - 2), line[i][1] + ny * (wide[i] - 2)
        # Each leans away from the head. A tail runs away from it, so there
        # (`side` 1) that is forward along the line.
        back = -0.7 * side
        tip = (x + nx * (h + 2) - dx * h * back, y + ny * (h + 2) - dy * h * back)
        f.shape("spine", [(x - dx * 2.2, y - dy * 2.2), (x + dx * 2.2, y + dy * 2.2), tip], ramp,
                lambda px, py: 0.35 + 0.11 * math.hypot(px - x, py - y), joins=("spine",))
        s += gap


def claw(f, x, y, far=False):
    """A foot on the floor: three long toes, each with a hooked nail."""
    skin, nail = (FAR, FAR[2:]) if far else (HIDE, BONE[1:])
    for dx, r in ((-3.5, 1.9), (5.5, 1.9), (1, 2.2)):
        tip = (x + dx + 2.5, y - 1.2)
        f.tube("nail", [(*tip, 1.3), (tip[0] + 2.6, tip[1] - 0.2, 1.1), (tip[0] + 4.6, tip[1] + 2.4, 0.4)], nail, bias=0.12)
        f.tube("foot", [(x + dx * 0.3, y - 4, r), (x + dx * 0.8 + 0.6, y - 3.2, r), (*tip, r - 0.3)], skin,
               joins=("leg", "foot"))


def wing(f, root, elbow, wrist, tips, far=False, seed=0, folded=False):
    """A lattice of bare bone with the rags of a sail in it. A folded one
    has nothing stretched between the last finger and the shoulder."""
    rag = RAG[:3] if far else RAG
    spar = FAR if far else BONE
    fan = [*tips] if folded else [*tips, (root[0] - 4, root[1] + 2)]
    for n, (a, b) in enumerate(zip(fan, fan[1:])):
        reach = (0.74, 0.62, 0.84, 0.7, 0.62)[(n + seed) % 5]
        pts = [wrist]
        teeth = 7
        for i in range(teeth + 1):
            t = i / teeth
            deep = reach + (0.2 if i in (0, teeth) else 0.0) - (0.15 if (i * 7 + n * 3 + seed) % 3 == 0 else 0.0)
            sag = 1 - 0.18 * math.sin(math.pi * t)
            ex, ey = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
            pts.append((wrist[0] + (ex - wrist[0]) * deep * sag, wrist[1] + (ey - wrist[1]) * deep * sag))

        def tone(x, y, a=a, b=b):
            ang = math.atan2(y - wrist[1], x - wrist[0])
            p, q = (math.atan2(e[1] - wrist[1], e[0] - wrist[0]) for e in (a, b))
            t = (ang - q) / (p - q) if abs(p - q) > 1e-6 else 0.5
            fold = 0.16 if int(t * 9) % 3 == 0 else 0.0
            return 0.3 + 0.5 * t - fold
        f.shape("rag", pts, rag, tone, joins=("rag",), outline=not far)
    for tip in tips:
        mx, my = (wrist[0] + tip[0]) / 2, (wrist[1] + tip[1]) / 2
        bow = 0.1
        mid = (mx - (tip[1] - wrist[1]) * bow, my + (tip[0] - wrist[0]) * bow, 1.2)
        f.tube("spar", [(*wrist, 1.6), mid, (*tip, 0.5)], spar, joins=("spar",))
    f.tube("spar", [(*root, 3.2), (*elbow, 2.0), (elbow[0] + (wrist[0] - elbow[0]) * .5, elbow[1] + (wrist[1] - elbow[1]) * .5, 1.5), (*wrist, 2.4)],
           spar, joins=("spar", "body"))
    f.tube("spar", [(*wrist, 1.8), (wrist[0] + 2.5, wrist[1] - 3, 1.2), (wrist[0] + 6, wrist[1] - 4, 0.5)], spar, joins=("spar",))


def breast(heart, heat, tear):
    """The barrel of the body: ribs under the hide, and over the heart no
    hide at all, so that the cold fire shows between them. `tear` is the
    run of it that is open, along and across."""
    first, last, high, low = tear

    def skin(s, u, tone):
        rib = (s + 2.4 * u * u) % 6
        ragged = 0.09 * math.sin(s * 2.3) + 0.06 * math.sin(s * 5.1)
        edge = min((s - first) / 6, (last - s) / 6, 1.0)
        if edge > 0 and high * edge + ragged < u < low * edge + ragged:
            if rib < 2.6:
                return rgb(BONE[min(5, max(1, int((tone + 0.1 - 0.08 * rib) * 6)))])
            if rib < 3.5:
                return rgb(FIRE[0])
            away = math.hypot(s - heart, u * 11) / 13
            return rgb(FIRE[min(4, max(0, int((1.15 - away) * 4.6 * heat)))])
        tone -= 0.06
        if 6 < s < 44 and -0.86 < u < 0.74:
            if rib < 2.0:
                return tone + 0.07
            if rib > 4.4:
                return tone - 0.24
        return hide(0.74)(s, u, tone)
    return skin


def head(f, at, turn=0.0, gape=9.0, eye="lit", crown=True, heat=0.75, face=1):
    """`eye` is lit, shut or out, `gape` is how far the jaw has dropped, in
    degrees, and `heat` how much of the fire shows in the throat."""
    p = place(at, turn, face)
    jaw = place(p(4, 5)[:2], turn + gape, face)
    f.tube("horn", [p(7, -6, 2.4), p(0, -13, 2.1), p(-8, -17, 1.4), p(-15, -17, 0.5)], FAR)
    # What is lit from the throat, between the jaws.
    open_ = 31 if gape < 20 else 21
    f.shape("maw", [p(4, 3)[:2], p(open_, 5)[:2], jaw(open_ - 4, 1)[:2], jaw(2, 2)[:2]], FIRE,
            lambda x, y: heat * (1.15 - math.hypot(x - p(9, 5)[0], y - p(9, 5)[1]) / 24), outline=gape < 20)
    f.tube("jaw", [jaw(-3, -1, 4.4), jaw(5, 3.4, 3.2), jaw(13, 3.8, 2.3), jaw(22, 3.4, 2.0), jaw(28, 2.0, 1.5)], HIDE,
           bias=-0.1)
    for x, long in ((10, 2), (14, 2), (18, 3), (22, 2), (26, 4)):
        for k in range(long):
            f.put(*jaw(x + 0.2 * k, 1.6 - k)[:2], rgb(BONE[min(5, 3 + k)]), "tooth")
    # Skull and snout in one, with a dip before the nose.
    f.tube("skull", [p(-3, 1, 5.8), p(5, -2, 7.4), p(12, -1.4, 6.2), p(18, 1.0, 4.4), p(26, 1.6, 4.0), p(32.5, 2.4, 3.3)],
           HIDE, joins=("neck",), bias=0.0)
    # The cheek fallen in under its bone.
    f.shape("skull", [p(1, 3.0)[:2], p(13, 3.4)[:2], p(16, 5.2)[:2], p(8, 5.8)[:2], p(2, 5.6)[:2]], HIDE, lambda x, y: 0.1,
            outline=False)
    f.tube("bone", [p(1, 1.6, 0.9), p(8, 2.6, 1.0), p(14, 3.0, 0.9)], BONE[2:], joins=("skull", "ink", "neck"), bias=0.15)
    # The bone of the nose, worn through the hide, and the horn on it.
    f.tube("bone", [p(15, -2.6, 1.2), p(20, -1.6, 1.2), p(27, -1.4, 1.2), p(32, -0.2, 1.0)], BONE[2:],
           joins=("skull", "ink", "bone"), bias=0.12)
    f.shape("bone", [p(27, -1.6)[:2], p(31.5, -1.2)[:2], p(29, -5.4)[:2]], BONE, lambda x, y: 0.75, joins=("bone",))
    for i, (x, long) in enumerate(((13, 2), (16, 4), (19, 2), (22, 3), (25, 2), (28, 5), (31, 3))):
        for k in range(long):
            q = p(x - 0.25 * k, 5.4 + k)
            f.put(q[0], q[1], rgb(BONE[5 if k < long - 1 else 3]), "tooth")
            if k < long - 2:
                f.put(q[0] + 1, q[1], rgb(BONE[3]), "tooth")
    for dx in (0, 1):
        f.put(p(30.5 + dx, 1.2)[0], p(30.5 + dx, 1.2)[1], rgb(INK))
    # The socket, the light in it, and a brow that hangs over it.
    socket = [(-4, -1), (-3, -1), (-2, -1), (-1, -1), (0, -1), (1, -1), (-4, 0), (-3, 0), (-2, 0), (-1, 0), (0, 0),
              (1, 0), (2, 0), (3, 0), (-3, 1), (-2, 1), (-1, 1), (0, 1), (1, 1), (2, 1), (3, 1), (-2, 2), (-1, 2), (0, 2),
              (1, 2)]
    if eye != "shut":
        for dx, dy in socket:
            f.put(*p(12 + dx, -1.4 + dy)[:2], rgb(INK), "eye")
    for dx in range(-6, 6):
        f.put(*p(12 + dx, -3.2 + 0.25 * dx)[:2], rgb(BONE[4]), "brow")
        f.put(*p(12 + dx, -4.2 + 0.25 * dx)[:2], rgb(BONE[5 if dx > -3 else 4]), "brow")
    if eye == "shut":
        for dx in range(-4, 4):
            f.put(*p(12 + dx, 0.8 - 0.09 * (dx + 0.5) ** 2)[:2], rgb(INK), "eye")
    if eye == "lit":
        for dx, dy, c in ((-1, 0, 3), (0, 0, 4), (1, 0, 4), (0, 1, 4), (1, 1, 3), (-2, 0, 2), (2, 1, 2), (-1, 1, 2)):
            f.put(*p(12 + dx, -1.4 + dy)[:2], rgb(FIRE[c]), "eye")
    # Spines at the corner of the jaw.
    for x, y, dx, dy in ((0, 7, -9, 5), (-2, 3.4, -10, 1)):
        f.shape("frill", [p(x, y - 1.5)[:2], p(x + 1, y + 1.5)[:2], p(x + dx, y + dy)[:2]], HORN,
                lambda px, py: 0.75 if py < p(x, y)[1] else 0.5, joins=("skull",))
    if crown:
        crown_on(f, p)
    # The near horn grows up through the crown.
    f.tube("horn", [p(1, -6, 2.8), p(-6, -12, 2.6), p(-15, -15.5, 1.8), p(-24, -14, 0.5)], HORN,
           skin=lambda s, u, t: t - 0.2 if s % 3.5 < 1 else t + 0.06)


def crown_on(f, p):
    """A band and four points, three of them clear of the near horn."""
    band = [p(-3, -5)[:2], p(11, -7.6)[:2], p(11, -4.8)[:2], p(-2, -2.2)[:2]]
    for x in (-3, 1.6, 6.2, 10.4):
        y = -5 - (x + 3) * 0.186
        f.shape("crown", [p(x - 1.8, y + 1)[:2], p(x + 1.8, y + 0.6)[:2], p(x - 0.2, y - 5.4)[:2]], GOLD,
                lambda px, py: 0.62, joins=("crown",))
        q = p(x - 0.2, y - 4.8)
        f.put(q[0], q[1], rgb(GOLD[3]), "crown")
    f.shape("crown", band, GOLD, lambda px, py: 0.5 if (px + py) % 5 else 0.85, joins=("crown",))
    q = p(4, -5)
    f.put(q[0], q[1], rgb(GEM), "crown")
    f.put(q[0], q[1] - 1, rgb(GEM), "crown")


def tail_skin(s, u, tone):
    """Rings of scale, closer together toward the tip."""
    return tone - 0.1 if s % 5 < 1 and -0.8 < u < 0.8 else tone


def standing(pose: int) -> Flesh:
    """On its feet: at rest, with its breath drawn, or striking."""
    f = Flesh(SIZE, INK)
    b = 1 if pose == 1 else 0
    strike = pose == 2
    up = 4 if strike else b
    fan = 5 if strike else 0
    wing(f, (48, 50), (48, 29 - b), (36, 6 - b), ((16 - fan, 5 - b), (13 - fan, 22 - up), (22, 40 - up), (35, 46)), far=True,
         seed=2)
    tail = [(26, 66, 8), (13, 70, 6.6), (7, 79, 5.2), (13, 87, 4.4), (30, 88.5, 3.6), (52, 88.5, 2.4), (70, 89, 1.0)]
    spines(f, tail, 5, 18, 7, 6, side=1)
    f.tube("body", tail, HIDE, skin=tail_skin, bias=-0.05)
    # The far legs.
    f.tube("leg", [(40, 66, 6), (46, 76, 4), (40, 83, 2.8), (43, 87, 2.4)], FAR)
    claw(f, 44, 89, far=True)
    f.tube("leg", [(62, 58, 6), (75, 63, 4), (75, 76, 3.0), (77, 85, 2.6)], FAR)
    claw(f, 79, 88, far=True)
    wing(f, (42, 51), (32, 35 - up), (23, 11 - up), ((2, 15 - up - fan), (1, 34 - up - fan), (7 - fan, 52 - up), (20 - fan, 62 - up)))
    body = [(24, 67, 8), (35, 61 - b, 9.5), (48, 58 - b, 13.5 + b * 0.6), (60, 51 - b, 11)]
    if strike:
        neck = [(57, 52, 10), (70, 47, 8.2), (73, 37, 7), (65, 29, 6.2), (57, 28, 5.8)]
    else:
        neck = [(57, 52 - b, 10), (69, 46 - b, 7.8), (73, 35 - b, 6.4), (66, 26 - b, 5.6), (58, 20 - b, 5.6)]
    spines(f, body, 3, 40, 7, 7)
    spines(f, neck, 8, 60, 7, 6)
    f.tube("body", body, HIDE, joins=("body",), skin=breast(26, 1.0 if b or strike else 0.85, (12, 41, -0.5, 0.64)), bias=-0.07)
    f.tube("neck", neck, HIDE, joins=("body",), skin=hide(0.3, bias=-0.14, glow=3 if strike else 2 if b else 1))
    # The near legs.
    f.tube("leg", [(26, 68, 8.4), (35, 77, 5.2), (25, 83, 3.4), (28, 87, 2.8)], HIDE, joins=("body",), bias=-0.06)
    claw(f, 30, 90)
    f.tube("leg", [(61, 60, 6.4), (67, 71, 4.4), (60, 80, 3.2), (62, 86, 2.8)], HIDE, joins=("body", "neck"), bias=-0.06)
    claw(f, 64, 90)
    if strike:
        head(f, (56, 27), 2, gape=32, heat=1.1)
        breath(f, [(74, 40, 4.5), (81, 45, 5), (87, 56, 6.5), (88, 70, 7), (84, 82, 4)])
    else:
        head(f, (58, 20 - b), 4)
    return f


def breath(f, path):
    """The air of a thousand shut tombs, coming out of it in a gout: three
    bands of cold light with a torn edge, thinning as it falls."""
    line, wide, along = curve(path)
    for y in range(SIZE):
        for x in range(SIZE):
            off = [math.hypot(x - a, y - b) for a, b in line[::4]]
            i = min(range(len(off)), key=off.__getitem__)
            s, r = along[::4][i], wide[::4][i]
            side = 1 if (x - line[::4][i][0]) + (y - line[::4][i][1]) * 0.3 > 0 else -1
            edge = r * (0.86 + 0.24 * math.sin(s * 0.75 + side * 1.4) + 0.12 * math.sin(s * 1.9 * side))
            u, t = off[i] / edge, s / along[-1]
            if u < 1 and not (t > 0.55 and math.sin(s * 1.35 + side * u * 5) > 1.5 - t):
                f.put(x, y, rgb(FIRE[max(1, min(4, int(4.9 - 2.6 * u - 2.2 * t)))]), "breath")


def fallen() -> Flesh:
    """What is left: the hide slack, the fire out, the crown beside it."""
    f = Flesh(SIZE, INK)
    wing(f, (44, 74), (36, 64), (23, 62), ((3, 65), (1, 77), (7, 88), (19, 91)))
    tail = [(26, 80, 7.5), (13, 82, 6), (7, 87, 4.4), (16, 90, 3.6), (34, 90, 2.6)]
    f.tube("body", tail, HIDE, skin=tail_skin, bias=-0.12)
    body = [(24, 81, 8), (35, 77, 9), (47, 76, 12), (59, 79, 9)]
    neck = [(56, 77, 9), (63, 77, 6.8), (68, 80, 5.6), (62, 81, 5.4)]
    spines(f, body, 3, 40, 7, 6)
    f.tube("body", body, HIDE, joins=("body",), skin=breast(25, 0.0, (10, 41, -0.6, 0.7)), bias=-0.12)
    f.tube("leg", [(27, 82, 7), (37, 84, 4.4), (30, 89, 2.8)], HIDE, joins=("body",), bias=-0.12)
    claw(f, 34, 91)
    f.tube("neck", neck, HIDE, joins=("body",), skin=hide(0.4, bias=-0.16))
    head(f, (58, 79), 4, gape=4, eye="out", crown=False, heat=0.0)
    f.tube("leg", [(50, 84, 5), (57, 87, 3.4), (50, 90, 2.4)], HIDE, joins=("body",), bias=-0.12)
    claw(f, 48, 91)
    crown_on(f, place((44, 92), -14))
    return f


def asleep(beat: int) -> Flesh:
    """Curled up with its chin on its tail and a wing drawn over it. The
    fire is banked, and brightens as it breathes in."""
    f = Flesh(SIZE, INK)
    b = 1 if beat else 0
    body = [(20, 74, 9), (30, 65 - b, 12), (47, 60 - b, 14.5 + b * 0.5), (63, 64 - b, 12), (74, 72, 9)]
    spines(f, body, 14, 60, 6.5, 5)
    f.tube("body", body, HIDE, skin=breast(44, 0.75 if b else 0.5, (30, 60, -0.45, 0.7)), bias=-0.08)
    neck = [(71, 70, 9.4), (81, 70, 7.4), (85, 78, 6.2), (78, 83, 5.6), (70, 82, 5.4)]
    spines(f, neck, 4, 30, 7, 6)
    f.tube("neck", neck, HIDE, joins=("body",), skin=tail_skin, bias=-0.1)
    # The near wing folded down along its side.
    wing(f, (52, 52 - b), (40, 40 - b), (18, 50 - b), ((5, 64), (11, 76), (23, 79), (35, 76)), folded=True)
    f.tube("leg", [(22, 76, 7.5), (31, 80, 5), (22, 85, 3)], HIDE, joins=("body",), bias=-0.08)
    tail = [(15, 76, 7), (6, 82, 5.6), (10, 89, 4.8), (28, 91, 4.2), (50, 91, 3.6), (72, 91, 2.8), (88, 90, 1.6), (93, 85, 0.6)]
    f.tube("body", tail, HIDE, joins=("body",), skin=tail_skin, bias=-0.05)
    head(f, (69, 80), 2, gape=0, eye="shut", heat=0.0, face=-1)
    return f


def build() -> dict[str, Image.Image]:
    def strip(frames):
        out = Image.new("RGBA", (SIZE * len(frames), SIZE))
        for i, frame in enumerate(frames):
            out.paste(frame.image(), (SIZE * i, 0))
        return out
    return {
        "creatures/lich_dragon.png": strip([standing(0), standing(1), standing(2), fallen()]),
        "creatures/lich_dragon_asleep.png": strip([asleep(0), asleep(1)]),
    }
