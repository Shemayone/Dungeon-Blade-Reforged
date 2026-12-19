"""Bosses, drawn on a 64x64 frame (two tiles across).

The lich-dragon: the final tomb's master, a dragon that cheated death by
sealing its life in a phylactery and kept its own bones as a body. Facing
right, it lies coiled on its hoard: skeletal wings with rotten, torn
membrane raised behind it, a ribcage open over the green phylactery, a
horned and crowned skull with cold green eyes.

Frames, as creatures.py expects: idle, idle2 (wings shift, the phylactery
pulses, embers rise), attack (head drawn back, jaws wide, green flame),
dead (the bones collapsed over the hoard, the phylactery cracked).

The figure is put together from parts, back to front, on a 64-wide grid:
text parts in the shared palette, plus bones and membranes drawn as lines
and polygons. Each part gets its own dark outline before it goes down, so
overlapping bones stay readable (the method of creatures_dead.py).
"""

from __future__ import annotations

import math
import random

from PIL import Image, ImageDraw

W = 64
H = 64
GLOW = set("xXyzgh")     # glow and flame pixels are not ringed with ink


# ------------------------------------------------------------------ grid

def canvas() -> list[list[str]]:
    return [["."] * W for _ in range(H)]


def _rows(text: str) -> list[str]:
    rows = [r.strip() for r in text.strip("\n").splitlines()]
    return [r for r in rows if r]


def text_part(text: str, x: int, y: int) -> dict:
    """Text rows as a part at (x, y); `.` is see-through, `_` clears."""
    out = {}
    for j, r in enumerate(_rows(text)):
        for i, c in enumerate(r):
            if c != ".":
                out[(x + i, y + j)] = c
    return out


def stamp(g, part: dict, outline: bool = True, ink: str = "k", glow_ink: bool = False) -> None:
    """Lays a part on the grid, first ringing it with ink."""
    if outline:
        solid = {p for p, c in part.items() if c != "_" and (glow_ink or c not in GLOW)}
        for (px, py) in solid:
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nx, ny = px + dx, py + dy
                if (nx, ny) not in part and 0 <= nx < W and 0 <= ny < H:
                    g[ny][nx] = ink
    for (x, y), c in part.items():
        if 0 <= x < W and 0 <= y < H:
            g[y][x] = "." if c == "_" else c


def layer(g, text: str, x: int, y: int, outline: bool = True) -> None:
    stamp(g, text_part(text, x, y), outline)


def _mask(fn) -> set:
    m = Image.new("L", (W, H), 0)
    fn(ImageDraw.Draw(m))
    px = m.load()
    return {(x, y) for y in range(H) for x in range(W) if px[x, y]}


def poly(points) -> set:
    return _mask(lambda d: d.polygon(points, fill=255))


def thick(points, width: int) -> set:
    return _mask(lambda d: d.line(points, fill=255, width=width, joint="curve"))


def bone(points, width: int = 2, light: str = "J", mid: str = "I", dark: str = "i") -> dict:
    """A long bone along a polyline: lit along its upper edge, shaded
    along its lower edge, knobbed at the joints."""
    m = thick(points, width)
    out = {}
    for (x, y) in m:
        up = (x, y - 1) not in m
        down = (x, y + 1) not in m
        out[(x, y)] = light if up and not down else dark if down and not up else mid
    for (x, y) in points[1:-1]:
        for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)):
            out[(round(x) + dx, round(y) + dy)] = light if dy < 0 or dx < 0 else mid
    return out


def render(g) -> str:
    return "\n".join("".join(r) for r in g)


# ------------------------------------------------------------------ the hoard

def hoard_part(seed: int = 3, top: int = 49) -> dict:
    """A heap of coin and plate, gems and grave goods."""
    rng = random.Random(seed)
    m = set()
    for x in range(1, 63):
        t = (x - 33) / 31
        h = round(top + (61 - top) * t * t + (1 if x % 5 == 0 else 0))
        for y in range(h, 62):
            m.add((x, y))
    out = {}
    for (x, y) in m:
        out[(x, y)] = "O"
    for (x, y) in sorted(m):
        r = rng.random()
        if r < .16:
            # a coin catching the light: a bright pixel over a dark one
            out[(x, y)] = "G"
            if (x, y + 1) in m:
                out[(x, y + 1)] = "o"
        elif r < .28:
            out[(x, y)] = "o"
    for (x, y) in m:
        if (x, y - 1) not in m:
            out[(x, y)] = "G" if x % 3 else "O"
        if y >= 60:
            out[(x, y)] = "o"
    return out


HOARD_GOODS = (
    # goblet
    (""".GGG.
        GOOOG
        .GOG.
        ..O..
        .GOO.""", 56, 51),
    # a sword's hilt sticking out of the coins
    ("""..O..
        .O3O.
        OGGOO
        ..2..
        ..3..""", 48, 49),
    # a red gem and a blue one
    (".R.\nRpR\n.r.", 26, 56),
    (".B.\nBvB\n.b.", 44, 57),
    # a crown dropped on the heap
    ("O.G.O\nOGOGO\nOOOOO", 55, 56),
    # a human skull: the last thief
    (".JJJ.\nJJJJI\nJNJNI\n.JIi.", 34, 57),
)


# ------------------------------------------------------------------ the wings

def wing_part(shoulder, elbow, wrist, tips, body_pt, seed: int, far: bool = False) -> dict:
    """A skeletal wing: arm bones to the wrist, fingers fanned from it,
    rotten membrane between them with a scalloped, torn trailing edge."""
    rng = random.Random(seed)
    mem_c, mem_d, mem_l = ("0", "N", "u") if far else ("u", "0", "U")
    bone_l, bone_m, bone_d = ("I", "i", "K") if far else ("J", "I", "i")
    # membrane: wrist -> each tip, sagging arcs between tips, back to the body
    pts = [wrist]
    chain = list(tips) + [body_pt]
    for a, b in zip(chain, chain[1:]):
        pts.append(a)
        # sag towards the wrist between two fingers
        mx, my = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
        vx, vy = wrist[0] - mx, wrist[1] - my
        n = math.hypot(vx, vy) or 1
        sag = .22 * math.hypot(b[0] - a[0], b[1] - a[1])
        pts.append((mx + vx / n * sag, my + vy / n * sag))
    pts += [body_pt, shoulder, elbow]
    mem = poly(pts)
    # tears: rents running out from the bones to the trailing edge, and
    # bites out of the edge itself
    holes = set()
    for (tx, ty) in tips[1:] + [body_pt]:
        if rng.random() < .75:
            # a slit from part way along the finger towards its tip
            f = rng.uniform(.45, .65)
            sx = wrist[0] + (tx - wrist[0]) * f + rng.uniform(-3, 3)
            sy = wrist[1] + (ty - wrist[1]) * f + rng.uniform(-3, 3)
            ex = sx + (tx - wrist[0]) * .18 + 2
            ey = sy + (ty - wrist[1]) * .18 + 2
            holes |= thick([(sx, sy), ((sx + ex) / 2 + 1, (sy + ey) / 2), (ex, ey)], 2)
    edge = {(x, y) for (x, y) in mem
            if any((x + dx, y + dy) not in mem for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))}
    for (x, y) in sorted(edge):
        if rng.random() < .22:
            holes |= {(x, y), (x, y - 1), (x + 1, y - 1)}
    mem -= holes
    out = {}
    for (x, y) in mem:
        out[(x, y)] = mem_c
    for (x, y) in mem:
        if (x, y + 1) not in mem:
            out[(x, y)] = mem_d
    # tattered strips hanging from the torn edge
    for _ in range(4):
        x, y = rng.choice(sorted(edge & mem)) if edge & mem else (0, 0)
        for k in range(1, rng.randint(2, 4)):
            if (x, y + k) not in out:
                out[(x, y + k)] = mem_d
    # bones over the membrane: arm, then fingers; the membrane catches a
    # little light just under each bone
    bones = {}
    bones.update(bone([shoulder, elbow, wrist], 2, bone_l, bone_m, bone_d))
    for t in tips:
        bones.update(bone([wrist, t], 1, bone_l, bone_m, bone_d))
        bones[t] = bone_l
    for (x, y) in bones:
        if (x, y + 1) in out and (x, y + 1) not in bones:
            out[(x, y + 1)] = mem_l
    out.update(bones)
    # the wrist claw
    wx, wy = wrist
    out[(wx, wy - 1)] = bone_l
    out[(wx + 1, wy - 2)] = bone_m
    out[(wx + 2, wy - 2)] = "k"
    return out


# ------------------------------------------------------------------ the skull

SKULL = """
......................
...iIJJJJJJJJJI.......
..iIJJJJJJJJJJJJJJI...
.iJIiiiiIJJJJJJJJJJJI.
iIJ0hhh0iIJJJJJJJJJJJJ
iIJ0hyhhJJJIJJJJJJJ0JJ
iIJJ0h0JJJJJJJJJJJJJJi
.iIJJJ0JIIIIIIIIIIIIi.
..iJI00iJkJkJkJkJkJk..
..iII00iJ.J.J.J.J.....
...iIIiIkJkJkJkJkJk...
....iiIIIIIIIIIIIIi...
....i.iiiiiiiiiii.....
"""

# Jaws wide: the lower jaw dropped and swung back, flame in the throat.
SKULL_OPEN = """
......................
...iIJJJJJJJJJI.......
..iIJJJJJJJJJJJJJJI...
.iJIiiiiIJJJJJJJJJJJI.
iIJ0hhh0iIJJJJJJJJJJJJ
iIJ0hyhhJJJIJJJJJJJ0JJ
iIJJ0h0JJJJJJJJJJJJJJi
.iIJJJ0JIIIIIIIIIIIIi.
..iJI00iJkJkJkJkJkJk..
..iII00iJ.J.J.J.J.J...
...iIIi...............
...iIIi...............
...iIIIJ.J.J..........
....iIIkJkJkJkJ.......
....iiIIIIIIIIIIi.....
......iiiiiiiiii......
"""

# A crown of short spikes standing along the brow.
CROWN = """
...I...I...I...
..iJ..iJ..iJ...
.iJJIiJJIiJJI..
"""


def skull_part(x: int, y: int, open_jaw: bool = False, eye: str = "h", core: str = "y") -> dict:
    out = {}
    out.update(text_part(CROWN, x + 1, y - 3))
    sk = text_part(SKULL_OPEN if open_jaw else SKULL, x, y)
    out.update(sk)
    # eye colour (cold green glow, bright core)
    for p, c in out.items():
        if c == "h":
            out[p] = eye
        elif c == "y":
            out[p] = core
    return out


# ------------------------------------------------------------------ body

def neck_part(points) -> dict:
    """A chain of vertebrae from the shoulders to the skull, each with a
    spine standing off its back."""
    out = {}
    for i, (x, y) in enumerate(points):
        out.update(text_part(".JI.\nJIIi\nIIii\n.ii.", x - 1, y - 1))
        if i % 1 == 0:
            out[(x - 2, y - 1)] = "I"
            out[(x - 3, y - 2)] = "i"
    return out


def spine_part(points) -> dict:
    out = bone(points, 3)
    for i, (x, y) in enumerate(points[:-1]):
        nx, ny = points[i + 1]
        steps = max(abs(nx - x), abs(ny - y))
        for s in range(0, steps, 3):
            px = round(x + (nx - x) * s / steps)
            py = round(y + (ny - y) * s / steps)
            out[(px, py - 2)] = "J"
            out[(px, py - 3)] = "I"
            out[(px - 1, py - 4)] = "i"
            out[(px, py + 1)] = "k"
    return out


def ribcage_part(cx: int, cy: int, glow: int = 0, rx: float = 12.5, ry: float = 6.5,
                 ribs: int = 7) -> dict:
    """The open ribcage: a dark cavity lit green from the phylactery that
    hangs in it, with ribs curving down over it. `glow` 0/1 for the
    pulse, -1 when the phylactery is cracked and the light gone."""
    out = {}
    cav = {(x, y) for y in range(cy - 8, cy + 9) for x in range(cx - 14, cx + 15)
           if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 < 1}
    for (x, y) in cav:
        if glow < 0:
            out[(x, y)] = "0"
            continue
        d = math.hypot((x - cx) / rx, (y - cy) / ry)
        lim = (.38, .62, .85) if glow == 0 else (.48, .74, .95)
        out[(x, y)] = ("h" if d < lim[0] * .5 else "Q" if d < lim[0] else
                       "q" if d < lim[1] else "q" if d < lim[2] and (x + y) % 2 else "0")
    # ribs: from the spine above, down and back over the cavity
    top = cy - round(ry) - 1
    for i in range(ribs):
        x0 = cx - rx + 2 + i * (2 * rx - 3) / (ribs - 1)
        # a rib is longest at the middle of the cage
        frac = 1 - abs(i - (ribs - 1) / 2) / ((ribs - 1) / 2 + .5)
        length = round(ry * 2 * (.55 + .45 * frac))
        for k in range(length + 1):
            x = round(x0 - math.sin(k / max(1, length) * 1.4) * 2.5)
            y = top + k
            out[(x, y)] = "J" if k < length * .35 else "I"
            if (x + 1, y) in cav:
                out[(x + 1, y)] = "i" if glow < 0 else "k"
        # rib tips curl forward at the sternum
        out[(round(x0 - math.sin(1.4) * 2.5) + 1, top + length)] = "i"
    # the phylactery: a small horned reliquary of green glass, caged in bronze
    ph = {
        0: """.O.O.
              OhyhO
              hyyyh
              Ohyho
              .ooo.""",
        1: """.G.G.
              GyyyG
              yyyyy
              Gyyyo
              .oOo.""",
        -1: """.O...
               okhqO
               qqkqq
               Oqkqo
               .ooo.""",
    }[glow]
    out.update(text_part(ph, cx - 2, cy - 2))
    return out


def leg_part(hip, knee, ankle, foot_x: int, foot_y: int, far: bool = False) -> dict:
    l, m, d = ("I", "i", "K") if far else ("J", "I", "i")
    out = bone([hip, knee, ankle], 2, l, m, d)
    # a splayed foot with black talons
    out.update(text_part(f"{l}{m}{l}{m}{l}{m}{l}\nk{d}k{d}k{d}k" if not far else
                         f"{m}{d}{m}{d}{m}\nk{d}k{d}k", foot_x, foot_y))
    return out


def tail_part(points) -> dict:
    out = {}
    for i, (x, y) in enumerate(points):
        size = 3 if i < len(points) // 2 else 2
        seg = ".JI\nJIi\nIi." if size == 3 else "JI\nIi"
        out.update(text_part(seg, x - 1, y - 1))
        if i % 2 == 0:
            out[(x, y - 2)] = "I"
    # a barbed tip
    x, y = points[-1]
    out.update(text_part("J..\nIJ.\niIJk\n.ik.", x - 4, y - 1))
    return out


# ------------------------------------------------------------------ frames

NEAR_WING = dict(shoulder=(34, 35), elbow=(22, 23), wrist=(27, 5),
                 tips=[(6, 4), (1, 16), (3, 28), (11, 36)], body_pt=(19, 38))
NEAR_WING_UP = dict(shoulder=(34, 35), elbow=(21, 21), wrist=(26, 3),
                    tips=[(5, 1), (0, 13), (2, 25), (10, 34)], body_pt=(19, 38))
SPINE = [(10, 45), (18, 40), (28, 37), (38, 36), (42, 35)]
NECK = [(42, 33), (45, 29), (47, 25), (48, 21), (48, 17)]
NECK_BACK = [(42, 33), (44, 30), (44, 26), (42, 23), (40, 20)]
TAIL = [(8, 45), (5, 47), (3, 51), (3, 55), (6, 58), (10, 60), (15, 60), (20, 60), (25, 60)]


HORN = """
.J.........
.JI........
JIi........
JIi........
JIIi.......
.JIIi......
.JJIIi.....
..JJIIii...
...JJJIIii.
.....JJIIIi
"""


def horns_part(x: int, y: int) -> dict:
    """Two great horns sweeping back from the crown and hooking upward,
    the far one in shadow behind the near."""
    out = {}
    far = HORN.replace("J", "1").replace("I", "i").replace("i", "K").replace("1", "I")
    out.update(text_part(far, x - 4, y - 10))
    near = text_part(HORN, x - 8, y - 7)
    out.update(near)
    return out


def _lich_dragon(beat: int = 0, attack: bool = False) -> str:
    g = canvas()
    up = beat or attack
    stamp(g, wing_part(seed=1, **(NEAR_WING_UP if up else NEAR_WING)))
    # the far legs, in shadow
    stamp(g, leg_part((41, 41), (45, 47), (46, 53), 45, 53, far=True))
    stamp(g, hoard_part(top=48))
    for t, x, y in HOARD_GOODS:
        layer(g, t, x, y)
    # tail curled round the front of the heap, its barb forward
    stamp(g, tail_part(TAIL))
    # body: ribcage, spine, hip and shoulder blade
    stamp(g, ribcage_part(26, 45, glow=1 if up else 0))
    stamp(g, spine_part(SPINE))
    layer(g, ".JJJ.\nJJIIi\nJIIIi\n.iii.", 9, 42)          # the hip
    layer(g, "..JJJ.\n.JJIIi\nJJIIIi\n.iiii.", 36, 35)    # the shoulder blade
    # the near legs
    stamp(g, leg_part((13, 45), (20, 50), (17, 55), 14, 55))
    stamp(g, leg_part((39, 39), (37, 47), (42, 54), 40, 54))
    # neck and head
    if attack:
        # the head drawn back on a coiled neck, jaws wide, spewing green
        # fire that runs out past the edge of the frame
        stamp(g, neck_part(NECK_BACK))
        stamp(g, horns_part(40, 14))
        stamp(g, skull_part(36, 12, open_jaw=True, eye="g", core="y"))
        flame = """
        ...........q.....
        ......q...QQ..q..
        ...q..QQ.QhhQ.QQ.
        ..qQQQhhQhgghQhhQ
        .qQhhhggghgyyghgg
        qQhgggyyygyyyyyyy
        Qhgyyyyyyyyyyyyyy
        qQhgggyyygyyyyyyy
        .qQhhhggghgyyghgg
        ..qQQQhhQhgghQhhQ
        ...q..QQ.QhhQ.QQ.
        ......q...QQ..q..
        ...........q.....
        """
        stamp(g, text_part(flame, 50, 17), outline=False)
        # fire still curling in the open mouth
        for (x, y, c) in ((44, 22, "h"), (45, 23, "g"), (46, 22, "g"), (47, 24, "h"),
                          (43, 24, "Q")):
            g[y][x] = c
    else:
        stamp(g, neck_part(NECK))
        stamp(g, horns_part(46, 10))
        stamp(g, skull_part(42, 8, eye="h" if beat == 0 else "g"))
        if beat:
            for (x, y, c) in ((44, 5, "h"), (46, 2, "g"), (26, 33, "h"), (23, 30, "g"),
                              (29, 29, "h")):
                g[y][x] = c
        else:
            for (x, y, c) in ((45, 4, "g"), (27, 32, "h")):
                g[y][x] = c
    # coins spilled over the front claws
    layer(g, "G.O\nOGo", 42, 59)
    layer(g, ".G\nGO", 16, 60)
    return render(g)


def _lich_dragon_dead() -> str:
    g = canvas()
    stamp(g, hoard_part(top=50))
    for t, x, y in HOARD_GOODS:
        layer(g, t, x, y + 1)
    # one wing still half raised, broken, its rags hanging
    stamp(g, wing_part(shoulder=(26, 50), elbow=(20, 42), wrist=(24, 32),
                       tips=[(12, 34), (8, 42), (10, 49)], body_pt=(16, 51), seed=7))
    # the spine slumped along the heap
    stamp(g, spine_part([(4, 55), (12, 52), (24, 50), (36, 51)]))
    # ribs fallen open like the staves of a broken barrel
    for i, x in enumerate((15, 19, 23, 27, 31)):
        lean = (-2, -1, 0, 1, 2)[i]
        stamp(g, bone([(x, 52), (x + lean, 55), (x + lean * 2 + 1, 58)], 1))
    # the cracked phylactery in among them, its light all but gone
    layer(g, "..O.O..\n.oQhQo.\noQhkhQo\nQhkQqhQ\n.oQkQo.\n..ooo..", 20, 53)
    for (x, y, c) in ((28, 57, "Q"), (18, 58, "h"), (29, 59, "h"), (17, 56, "Q")):
        g[y][x] = c
    # the far wing: a broken finger bone sticking up from the pile
    stamp(g, bone([(33, 51), (36, 43), (38, 38)], 1, "I", "i", "K"))
    layer(g, "0u\n0u\n.0\n.0", 38, 41)
    # the neck run out along the coins and the skull at rest, eyes dark,
    # jaw dropped
    stamp(g, neck_part([(37, 51), (40, 52), (43, 52)]))
    stamp(g, horns_part(45, 45))
    stamp(g, skull_part(41, 43, open_jaw=True, eye="0", core="0"))
    # loose bones
    layer(g, "JIIIJ\n.iii.", 2, 59)
    layer(g, "IJJJI", 33, 60)
    # a last thread of green smoke going up from the broken phylactery
    for (x, y, c) in ((23, 52, "q"), (24, 50, "Q"), (23, 48, "q"), (24, 46, "q"), (23, 44, "z")):
        g[y][x] = c
    return render(g)


CREATURES = {
    "lich_dragon": {
        "idle": _lich_dragon(),
        "idle2": _lich_dragon(beat=1),
        "attack": _lich_dragon(attack=True),
        "dead": _lich_dragon_dead(),
        "size": 64,
    },
}
