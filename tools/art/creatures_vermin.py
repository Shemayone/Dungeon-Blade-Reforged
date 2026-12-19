"""Vermin of the barrow: rats, beetles, spiders, mould and urn swarms.

Small creatures are drawn as fill-only parts, outlined one by one and then
laid on a 32x32 canvas back to front, so overlapping bodies keep their own
dark outline. Every frame is a full 32x32 text grid with the last row empty
(the 1px floor margin).
"""

from __future__ import annotations

W = H = 32
FLOOR = H - 2  # lowest row a creature may stand on


# --------------------------------------------------------------- helpers

def _rows(art: str) -> list[str]:
    rows = [r.strip() for r in art.strip("\n").splitlines()]
    rows = [r for r in rows if r]
    width = max(len(r) for r in rows)
    return [r.ljust(width, ".") for r in rows]


def outlined(art: str, ink: str = "k", soft: str = "z") -> list[str]:
    """Pads a fill-only part by one pixel and rings it with `ink`.

    Pixels in `soft` (faint glows) do not get an outline of their own."""
    rows = ["." + r + "." for r in _rows(art)]
    w = len(rows[0])
    rows = ["." * w] + rows + ["." * w]
    out = [list(r) for r in rows]
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch != ".":
                continue
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nx, ny = x + dx, y + dy
                if 0 <= ny < len(rows) and 0 <= nx < w and rows[ny][nx] not in "." + soft:
                    out[y][x] = ink
                    break
    return ["".join(r) for r in out]


def recolor(art, mapping: dict[str, str]):
    rows = _rows(art) if isinstance(art, str) else art
    return ["".join(mapping.get(c, c) for c in r) for r in rows]


def mirror(art):
    rows = _rows(art) if isinstance(art, str) else art
    return [r[::-1] for r in rows]


class Canvas:
    def __init__(self):
        self.px = [["."] * W for _ in range(H)]

    @property
    def rows(self) -> list[str]:
        return ["".join(r) for r in self.px]

    def put(self, art, x: int = 0, y: int | None = None, bottom: int | None = None) -> "Canvas":
        """Stamps `art` with its top-left at (x, y), or its last row on
        `bottom`. `.` leaves the canvas alone, `_` erases."""
        rows = art.rows if isinstance(art, Canvas) else (_rows(art) if isinstance(art, str) else art)
        if y is None:
            y = (FLOOR if bottom is None else bottom) - len(rows) + 1
        for j, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch == ".":
                    continue
                X, Y = x + i, y + j
                if 0 <= X < W and 0 <= Y < H - 1:
                    self.px[Y][X] = "." if ch == "_" else ch
        return self

    def dots(self, points, ch: str) -> "Canvas":
        for X, Y in points:
            if 0 <= X < W and 0 <= Y < H - 1:
                self.px[Y][X] = ch
        return self

    def line(self, pts, ch: str) -> "Canvas":
        """A polyline through `pts` (Bresenham between each pair)."""
        for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
            dx, dy = abs(x1 - x0), -abs(y1 - y0)
            sx, sy = (1 if x1 > x0 else -1), (1 if y1 > y0 else -1)
            err = dx + dy
            while True:
                self.dots([(x0, y0)], ch)
                if (x0, y0) == (x1, y1):
                    break
                e2 = 2 * err
                if e2 >= dy:
                    err += dy
                    x0 += sx
                if e2 <= dx:
                    err += dx
                    y0 += sy
        return self

    def outline(self, ink: str = "k", soft: str = "z") -> "Canvas":
        """Rings everything drawn so far with `ink`, in place."""
        src = self.rows
        for y in range(H - 1):
            for x in range(W):
                if src[y][x] != ".":
                    continue
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < W and 0 <= ny < H - 1 and src[ny][nx] not in "." + soft:
                        self.px[y][x] = ink
                        break
        return self

    def recolor(self, mapping: dict[str, str]) -> "Canvas":
        self.px = [[mapping.get(c, c) for c in r] for r in self.px]
        return self

    def text(self) -> str:
        return "\n" + "\n".join(self.rows) + "\n"


# ------------------------------------------------------------------ rats
# Template keys: @ dark fur, % fur, ^ light fur, * eye, + pink skin,
# - tail (not outlined), w tooth.

RAT = """
...........@+....
.......%%%%%++...
.....%%^^^^%%*%..
....%^^^^^%%%%%%+
....%%%%%%%%%@@..
..-@%%%%%%%@@....
.-..@@@@@@@@.....
-...+.+...+.+....
"""

RAT_LUNGE = """
............@+....
........%%%%%++...
......%%^^^^%%*%%.
....%%^^^^^%%%%%%+
....%%%%%%%%%%@ww.
..-@%%%%%%%%%@w...
.-..@@@@@@@@@.....
-..+..+.....+..+..
"""

RAT_DEAD = RAT.replace("*", "@")

GREY = {"@": "5", "%": "6", "^": "7", "*": "p", "+": "d", "-": "f", "w": "J"}
BROWN = {"@": "l", "%": "m", "^": "n", "*": "R", "+": "d", "-": "f", "w": "J"}
DUN = {"@": "w", "%": "W", "^": "L", "*": "R", "+": "d", "-": "f", "w": "J"}
IRON = {"@": "1", "%": "2", "^": "3", "*": "R", "+": "f", "-": "f", "w": "J"}


def _part(art, pal, flip=False):
    rows = recolor(outlined(art, soft="-"), pal)
    return mirror(rows) if flip else rows


def _rat_pack(frame: str = "idle") -> str:
    c = Canvas()
    if frame == "dead":
        c.put(_part(RAT_DEAD, IRON, flip=True)[::-1], 13, bottom=22)
        c.put(_part(RAT_DEAD, DUN, flip=True), 0, bottom=24)
        c.put(_part(RAT_DEAD, GREY, flip=True), 13, bottom=28)
        c.put(_part(RAT_DEAD, BROWN)[::-1], 1, bottom=30)
        return c.text()
    sway = {"idle": (0, 0, 0, 0), "idle2": (1, -1, 0, 1), "attack": (0, 1, 3, 4)}[frame]
    lunge = RAT_LUNGE if frame == "attack" else RAT
    # Back row: one rat turned the other way, one gnawing at something.
    c.put(_part(RAT, DUN, flip=True), 1 - sway[0], bottom=19)
    c.put(_part(RAT, IRON), 14 + sway[1], bottom=21)
    # Front row, facing right.
    c.put(_part(lunge, GREY), -2 + sway[2], bottom=26)
    c.put(_part(lunge, BROWN), 11 + sway[3], bottom=30)
    return c.text()


RAT_PACK = {f: _rat_pack(f) for f in ("idle", "idle2", "attack", "dead")}


# ---------------------------------------------------------- grave beetle
# Glossy black-green carrion beetle with ridged wing cases, seen from the
# side and a little above. Antenna clubs are a dull orange.

BEETLE_BODY = """
........000000000.........
.....000qqQQQQqqq000......
...00qQQhhQQQqqqqqq000....
..0qQhhQQqqqqqqqqqq0000...
.0qQhQqq00000000000qqq00..
.0QQqq00qqqqqqqqqq000000..
0qQq000000000000000qqq000.
0qq00qqqqqqqqqqqq0000000..
0q0000000000000000000000..
.00000000000000000000qq0..
..q000000000000000qqq0....
....qqqqqqqqqqqqqq........
"""

# Shortened through the middle so the whole beetle fits the tile.
BEETLE_BODY = "\n".join(r[:11] + r[14:] for r in _rows(BEETLE_BODY))

BEETLE_SHIELD = """
...0000..
.00qQQq0.
0qQhQqq00
0qQqq0000
0qq000000
.0000000.
"""

BEETLE_HEAD = """
.000..
0qQq0.
0q00p0
000000
.000..
"""

BEETLE_LEGS_NEAR = [
    [(7, 25), (5, 27), (2, 29)],
    [(12, 25), (12, 27), (10, 29)],
    [(17, 25), (19, 27), (20, 29)],
]
BEETLE_LEGS_FAR = [
    [(9, 24), (8, 26), (6, 28)],
    [(14, 24), (15, 26), (14, 28)],
    [(20, 24), (23, 26), (25, 28)],
]


def _beetle(frame: str = "idle") -> str:
    c = Canvas()
    dx = 0
    leg = 1 if frame == "idle2" else 0
    for pts in BEETLE_LEGS_FAR:
        c.line([(x + dx + (leg if i == 2 else 0), y) for i, (x, y) in enumerate(pts)], "K")
    for pts in BEETLE_LEGS_NEAR:
        c.line([(x + dx - (leg if i == 2 else 0), y) for i, (x, y) in enumerate(pts)], "k")
    lift = 1 if frame == "attack" else 0
    c.put(outlined(BEETLE_BODY), 0 + dx, bottom=27 - lift)
    hx, hy = 18 + dx, 17 - lift
    c.put(outlined(BEETLE_SHIELD), hx, y=hy)
    if frame == "attack":
        # Head thrust out, mandibles spread wide.
        c.put(outlined(BEETLE_HEAD), hx + 6, y=hy + 2)
        c.dots([(hx + 12, hy + 2), (hx + 13, hy + 3), (hx + 12, hy + 7), (hx + 13, hy + 6)], "k")
        c.dots([(hx + 13, hy + 2), (hx + 13, hy + 7)], "I")
        ant = [(hx + 10, hy + 1), (hx + 11, hy), (hx + 12, hy - 1)]
    else:
        c.put(outlined(BEETLE_HEAD), hx + 5, y=hy + 3)
        c.dots([(hx + 11, hy + 5), (hx + 12, hy + 6), (hx + 11, hy + 7)], "k")
        c.dots([(hx + 12, hy + 5)], "I")
        ant = [(hx + 9, hy + 3), (hx + 10, hy + 2), (hx + 11, hy + 1 - leg)]
    c.dots(ant, "k")
    c.dots([(ant[-1][0] + 1, ant[-1][1]), (ant[-1][0] + 1, ant[-1][1] - 1)], "o")
    return c.text()


def _beetle_dead() -> str:
    """The beetle rolled onto its back, legs in the air."""
    rows = Canvas().put(_beetle("idle")).rows[:-1]
    rows = [r for r in rows[::-1]]
    used = [i for i, r in enumerate(rows) if r.strip(".")]
    rows = rows[used[0]:used[-1] + 1]
    return Canvas().put(rows, 0, bottom=30).recolor({"Q": "q", "h": "Q", "p": "Y"}).text()


GRAVE_BEETLE = {f: _beetle(f) for f in ("idle", "idle2", "attack")}
GRAVE_BEETLE["dead"] = _beetle_dead()


# ---------------------------------------------------------- crypt spider
# A big pale tomb spider: bone-white body with a faint skull on its back,
# a cluster of red eyes, and long jointed legs that arch over the floor.

SPIDER_ABDOMEN = """
....IIIIIII....
..IIJJiIIIiIi..
.IJJJiIIIiIiii.
IIJJIiIIIiIiiii
IJJIIiIIIiIiiii
IIIIIiIIIiIiiie
IIIIiIIIiIiiiie
.IIIiIIIiIiiie.
.iiIiIIiIiiiee.
..iiiiiiiiee...
....eeeeeee....
"""

SPIDER_HEAD = """
...IIII...
.IIJJIIi..
IJJIIIRiR.
IIIIIIiRik
iIIIIiiiik
.iiiiiee..
"""

# Legs: (shoulder, knee, foot). Near legs are drawn over the body, the far
# legs (a darker shade) peek out behind it.
SPIDER_NEAR = [
    [(21, 19), (27, 11), (31, 28)],
    [(20, 20), (24, 14), (26, 30)],
    [(18, 20), (12, 22), (9, 30)],
    [(17, 20), (6, 22), (2, 29)],
]
SPIDER_REAR = [
    [(21, 18), (24, 6), (29, 2)],
    [(20, 19), (27, 9), (31, 13)],
    [(18, 21), (12, 23), (9, 30)],
    [(17, 21), (6, 23), (2, 29)],
]


def _spider(frame: str = "idle") -> str:
    c = Canvas()
    rear = frame == "attack"
    near = SPIDER_REAR if rear else SPIDER_NEAR
    twitch = 1 if frame == "idle2" else 0
    far = Canvas()
    for i, leg in enumerate(near):
        k = -1 if i < 2 else 1
        far.line([(x + k, y - 2 + (twitch if j == 1 else 0)) for j, (x, y) in enumerate(leg)], "e")
    far.outline()
    c.put(far)
    ay = 10 + (2 if rear else 0)
    body = Canvas().put(SPIDER_ABDOMEN, 2, y=ay + twitch).outline()
    c.put(body)
    legs = Canvas()
    for i, leg in enumerate(near):
        legs.line([(x, y - (twitch if (j == 1 and i % 2 == 0) else 0))
                   for j, (x, y) in enumerate(leg)], "I")
    legs.outline()
    c.put(legs)
    hy = ay + (0 if rear else 5)
    c.put(Canvas().put(SPIDER_HEAD, 16 + (1 if rear else 0), y=hy).outline())
    # Fangs under the eyes.
    fx, fy = 23 + (1 if rear else 0), hy + 6
    c.dots([(fx, fy), (fx + 1, fy), (fx + 1, fy + 1)], "k")
    c.dots([(fx, fy + 1)], "J")
    if rear:
        c.dots([(fx + 2, fy + 1), (fx + 1, fy + 2)], "J")
    return c.text()


SPIDER_DEAD_LEGS = [
    [(21, 23), (26, 16), (24, 20)],
    [(20, 23), (21, 14), (18, 17)],
    [(18, 23), (14, 14), (12, 18)],
    [(17, 23), (9, 16), (8, 21)],
]


def _spider_dead() -> str:
    """Rolled onto its back, legs curled up over the belly."""
    c = Canvas()
    for leg in SPIDER_DEAD_LEGS:
        c.put(Canvas().line([(x + 1, y - 1) for x, y in leg], "e").outline())
    c.put(Canvas().put(_rows(SPIDER_ABDOMEN)[::-1], 2, bottom=29).outline())
    legs = Canvas()
    for leg in SPIDER_DEAD_LEGS:
        legs.line(leg, "I")
    c.put(legs.outline())
    c.put(Canvas().put(_rows(SPIDER_HEAD)[::-1], 16, bottom=29).outline())
    return c.recolor({"I": "i", "J": "I", "i": "e", "e": "i", "R": "Y"}).text()


CRYPT_SPIDER = {f: _spider(f) for f in ("idle", "idle2", "attack")}
CRYPT_SPIDER["dead"] = _spider_dead()


# ------------------------------------------------------------ grave mold
# A patch of sickly bright mould creeping over the flagstones. Pale stalks
# carry round spore heads; disturbed, the heads split and spray spores.

MOLD_PATCH = """
.......jjjj.......jjjj........
...jjjjgggjjjj..jjjgghjjjj....
.jjjggghhgggjjjjjgggggggjjjjj.
jjjgggggjjjgggjjjjjjggjjjjjqjj
.qqjjjjjqqqjjjjjqqjjjjjjjqqq..
"""

# Loose threads and flecks around the rim (not outlined).
MOLD_FLECKS = [(0, 26), (2, 25), (31, 28), (29, 25), (16, 24), (8, 30), (22, 30),
               (5, 30), (26, 30), (12, 24)]

HEAD_BIG = """
.hg.
hHgg
gggj
.jj.
"""

HEAD_SMALL = """
Hg
gj
"""

HEAD_OPEN = """
g..g
jgHj
.jj.
"""

HEAD_DRY = """
.lm.
lmml
.ll.
"""

HEAD_DRY_SMALL = """
ml
ll
"""

# (stalk x, stalk height, big head?)
SPORANGIA = [(5, 4, True), (9, 2, False), (13, 6, True), (17, 3, False),
             (21, 5, True), (26, 2, False)]
MOLD_TOP = 26  # surface row the stalks stand on


def _mold(frame: str = "idle") -> str:
    import random

    rnd = random.Random({"idle": 1, "idle2": 2, "attack": 3, "dead": 4}[frame])
    c = Canvas()
    dead = frame == "dead"
    patch = Canvas().put(MOLD_PATCH, 1, bottom=30).outline(ink="q")
    patch.dots(MOLD_FLECKS, "j")
    if dead:
        patch.recolor({"j": "l", "g": "m", "h": "n", "q": "w"})
    c.put(patch)
    heads = []
    for i, (x, h, big) in enumerate(SPORANGIA):
        if dead:
            h = max(1, h - 2)
        bob = 1 if (frame == "idle2" and i % 2) else 0
        top = MOLD_TOP - h + bob
        c.line([(x, MOLD_TOP), (x, top)], "w" if dead else "e")
        if dead:
            art = HEAD_DRY if big else HEAD_DRY_SMALL
        elif frame == "attack" and big:
            art = HEAD_OPEN
        else:
            art = HEAD_BIG if big else HEAD_SMALL
        rows = _rows(art)
        hx, hy = x - (len(rows[0]) - 1) // 2, top - len(rows) + 1
        c.put(Canvas().put(rows, hx, y=hy).outline(ink="w" if dead else "k"))
        heads.append((x, hy, big))
    if dead:
        c.dots([(7, 29), (19, 28), (24, 29)], "K")
        return c.text()
    # Spores
    for x, hy, big in heads:
        if frame == "attack":
            if not big:
                continue
            for _ in range(22):
                dy = rnd.randint(1, 17)
                sx = round(x + rnd.gauss(0, 0.6 + dy * 0.28))
                c.dots([(sx, hy - dy)], rnd.choice("ggghhHj"))
        else:
            rise = 2 if frame == "idle" else 6
            for _ in range(2 if big else 1):
                dy = rnd.randint(1, rise + 2) + (rise - 2)
                c.dots([(x + rnd.randint(-2, 2), hy - dy)], rnd.choice("ghH"))
    return c.text()


GRAVE_MOLD = {f: _mold(f) for f in ("idle", "idle2", "attack", "dead")}


# ------------------------------------------------------------- urn swarm
# A cracked organ jar spilling a cloud of ghostly dust-moths: pale motes
# with dark specks of tiny bodies among them.

URN = """
...0000000...
..TsssssssT..
...tTTTTTt...
..TTssTTTTt..
.TssssssTTTt.
TssJsssTTTTtt
TsJssssTTTTtt
TooooooooOott
TsssssTTTTTtt
.TssTTTTTttt.
.TTTTTTTttt..
..tTTTTttt...
"""

URN_LID = """
...kk...
..ksTk..
.kTsTTk.
ktsssTtk
.kkkkkk.
"""

def _cloud(c: Canvas, seed: int, centre, radii, motes: int, moths: int,
           specks: int, gush) -> None:
    """A billowing cloud of pale motes, dark specks (the insects' bodies) and
    a few moths with pale wings, fed by a gush rising from the jar mouth."""
    import random

    rnd = random.Random(seed)
    cx, cy = centre
    rx, ry = radii
    # The gush: a ragged column from the mouth up into the cloud.
    (gx0, gy0), (gx1, gy1) = gush
    for i in range(14):
        t = i / 13
        x = gx0 + (gx1 - gx0) * t + rnd.choice((-1, 0, 0, 1))
        y = gy0 + (gy1 - gy0) * t
        c.dots([(round(x), round(y))], "X" if rnd.random() < 0.6 else "x")
    # A faint body to the cloud, ragged at the rim.
    for y in range(round(cy - ry), round(cy + ry) + 1):
        for x in range(round(cx - rx), round(cx + rx) + 1):
            d = ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2
            if d < 0.55 or (d < 1.0 and rnd.random() < 0.45):
                c.dots([(x, y)], "z")
    for _ in range(motes):
        dx, dy = rnd.gauss(0, 0.5), rnd.gauss(0, 0.5)
        d = (dx * dx + dy * dy) ** 0.5
        x, y = round(cx + dx * rx * 1.4), round(cy + dy * ry * 1.4)
        roll = d + rnd.random() * 0.45
        ch = "y" if roll < 0.3 else "X" if roll < 0.6 else "x" if roll < 0.9 else "z"
        c.dots([(x, y)], ch)
    for _ in range(specks):
        x, y = round(cx + rnd.gauss(0, rx * 0.6)), round(cy + rnd.gauss(0, ry * 0.6))
        c.dots([(x, y)], "k")
    for _ in range(moths):
        x, y = round(cx + rnd.gauss(0, rx * 0.55)), round(cy + rnd.gauss(0, ry * 0.55))
        up = rnd.random() < 0.5
        c.dots([(x - 1, y - up), (x + 1, y - up)], "y" if rnd.random() < 0.4 else "X")
        c.dots([(x, y)], "k")


SWARM = {
    #         seed  centre     radii      motes moths specks  gush
    "idle":   (3, (18, 9), (8, 4.5), 80, 4, 8, ((8, 17), (11, 10))),
    "idle2":  (11, (17, 8), (8, 5), 80, 4, 8, ((8, 17), (10, 9))),
    "attack": (7, (22, 12), (9, 5.5), 120, 6, 12, ((8, 17), (14, 11))),
}


SWARM_DEAD = """
..........................
....i..e...7..e....i......
..e..eIie.e.i8.e.7..i.....
.7..ieIiiIeeiie.i.e...8...
...i.eiei.Ie.e..ie.i..e...
.....e..i...e....i........
"""

SHARDS = """
...k.kk.k................
..kTkTsk.kk.......kk.....
.kTsTsssTTtk.kk..kTsk.kk.
.kTssssTTTtk.kTk.kTtkkTk.
..kTTTTTttk..kk...kk..kk.
...kkkkkkk...............
"""


def _urn(frame: str = "idle") -> str:
    c = Canvas()
    if frame == "dead":
        c.put(SWARM_DEAD, 3, bottom=28)
        c.put(SHARDS, 4, bottom=30)
        return c.text()
    urn = Canvas().put(URN, 2, bottom=29).outline()
    # A crack down the jar's right side and a chip broken off its lip.
    urn.dots([(10, 21), (11, 22), (10, 23), (11, 24), (12, 25), (11, 26)], "k")
    urn.dots([(10, 18), (11, 18)], "_")
    c.put(urn)
    c.put(URN_LID, 17, bottom=30)
    _cloud(c, *SWARM[frame])
    # A bright gush where the swarm pours from the jar's mouth.
    c.dots([(7, 17), (8, 16), (9, 15), (8, 14)], "X")
    c.dots([(8, 17), (8, 15)], "y")
    return c.text()


URN_SWARM = {f: _urn(f) for f in ("idle", "idle2", "attack", "dead")}


CREATURES = {
    "rat_pack": RAT_PACK,
    "grave_beetle": GRAVE_BEETLE,
    "crypt_spider": CRYPT_SPIDER,
    "grave_mold": GRAVE_MOLD,
    "urn_swarm": URN_SWARM,
}
