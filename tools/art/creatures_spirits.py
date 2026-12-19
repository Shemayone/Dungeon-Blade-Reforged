"""Restless spirits: the whisperer, the mourning shade and the wraith.

Spirits float a little above the floor and are drawn partly in the
semi-transparent glow keys (x, X, y, z), so their edges thin out over the
flagstones. Every frame is drawn by hand on a 32x32 canvas (see the helpers
in creatures_vermin) rather than derived from the idle pose.
"""

from __future__ import annotations

from creatures_vermin import W, Canvas, _rows

# ------------------------------------------------------------- whisperer
# A small cold-blue wisp with a vague, lopsided face, its tail curling away
# behind it. It looks harmless; it follows, and it whispers.

WISP = """
.....zzzzz.....
...zzxxxxxzz...
..zxxXXXXXXxz..
.zxXXXyyyXXXxz.
.xXXXyyyyyXXXx.
zxXXXyyxyyxXXxz
zxXXXyybyybXXx.
zxXXXXyyyyXXXx.
.xXXXXXyxXXXxz.
.zxXXXXybXXXx..
..zxXXXXXXXxz..
...zxXXXXXxz...
...zxXXXXxz....
..zzxXXXxz.....
.zz.zxXxz......
.z..zxxz.......
z..zxz.........
..zz...........
.z.............
"""

WISP_SWAY = """
.....zzzzz.....
...zzxxxxxzz...
..zxxXXXXXXxz..
.zxXXXXyXXXXxz.
.xXXXXyyyXXXXx.
zxXXXyyxyyxXXxz
zxXXXyybyybXXx.
zxXXXXyyyyXXXx.
.xXXXXXyxXXXxz.
.zxXXXXybXXXx..
..zxXXXXXXXxz..
...zxXXXXXxz...
....zxXXXXxz...
.....zxXXXxzz..
......zxXxz.zz.
.....zxxz....z.
....zxz........
...zz..........
..z............
"""

WISP_LUNGE = """
.......zzzzz......
....zzxxxxxxzz....
...zxxXXXXXXXxz...
..zxXXXXyyyXXXxz..
.zxXXXXyyyyyXXXxz.
.xXXXXyyxyyyxXXXx.
zxXXXXybbyyybbXXxz
zxXXXXyxbyyyxbXXx.
zxXXXXXyyyyyyXXXx.
.xXXXXXXyxbxXXXxz.
.zxXXXXXybbbXXXx..
..zxXXXXXyxyXXxz..
...zxxXXXXXXXxz...
.zzz.zxXXXXxz.....
zz...zxXXxz.......
z...zxxxz.........
...zzz............
"""

WHISPER_ARCS = """
...x..
....x.
.x..x.
..x..x
..x..x
.x..x.
....x.
...x..
"""


def _whisperer(frame: str = "idle") -> str:
    c = Canvas()
    if frame == "idle":
        c.put(WISP, 9, y=8)
    elif frame == "idle2":
        # Drifts up a pixel and dims, as if the light were going out of it.
        body = [r.replace("yyyy", "yXyX").replace("yyy", "XyX") for r in _rows(WISP_SWAY)]
        c.put(body, 9, y=6)
    elif frame == "attack":
        c.put(WISP_LUNGE, 9, y=8)
        c.put(WHISPER_ARCS, 25, y=11)
    return c.text()


WHISPER_FADE = """
.......z........
....z.....x.....
......x.z...z...
...z...zxz......
.....zxXXxz..z..
..z.zxXyyXxz....
....zxXXXXxz.z..
.z...zxXXxz.....
...z..zzzz..z...
.....z...z......
"""


def _whisperer_dead() -> str:
    c = Canvas()
    c.put(WHISPER_FADE, 8, bottom=29)
    c.put("zzzz", 12, y=29)
    return c.text()


WHISPERER = {f: _whisperer(f) for f in ("idle", "idle2", "attack")}
WHISPERER["dead"] = _whisperer_dead()


# -------------------------------------------------------- mourning shade
# A hooded spirit bowed over its hands, weeping cold tears. Its robe frays
# into nothing at the hem. It snuffs out lights, then strikes in the dark.

SHADE = """
.......kkkkk.......
.....kk00000kk.....
....k000uuu000k....
...k000uu000000k...
...k00uu0000000kk..
..k0uu0000kkkkk00k.
..k0u0000kkkkkkk0k.
..k0u000kkkkkkkkk0k
..k0u000kkk8kk8kk0k
..k00u00kkXkkXkkk0k
..k000k0k7X877X7k0k
.k0000k0k8788788k0k
.k000000k0k8X88k00k
.k00u0000000kX00000k
.k0u000000k0000000k.
k00u00000k000000X00k
k00u00000k00000000k.
k0u000000k000000000k
k0u00000k0000000000k
k00000000k00000000k.
.k0k000k00k000k00k..
.k.k0k.k0k.k0k.k.k..
..k.k...k...k...k...
.z...z.....z...z....
"""

SHADE_REACH = """
.........kkkkk.........
.......kk00000kk.......
......k000uuu000k......
.....k000uu000000k.....
.....k00uu0000000kk....
....k0uu0000kkkkk00k...
....k0u0000kkkkkkk0k...
....k0u000kkkkkkkkk0k..
....k0u000kkVkkkVkk0k..
....k00u00kkkkkkkkk0k..
....k000u00kkkkkkk0k...
...k00000u00kkkkk0kk...
...k0000000u00000k7k.k.
..k00u000000u0000k787k8k
..k0u00000000u000k88878k
.k00u000000000kkk.k888k.
.k0u00000000000000k.kk..
k00u00000000000000k.....
k0u00000000k000000k.....
k00000000k00000000k.....
.k0k000k00k000k00k......
.k.k0k.k0k.k0k.k.k......
..k.k...k...k...k.......
.z...z.....z...z........
"""

SHADE_DEAD = """
..............z........
.....z..............z..
.........z.....z.......
..z...........z....z...
......k.k..k.k.........
...k.k0k0kk0k0k.k......
..k000000000000000k.k..
.k0u000008870000000k...
k0u00000878X800000u0k..
.kk00000000000000kkk...
...kkkkkkkkkkkkkkk.....
"""


def _shade(frame: str = "idle") -> str:
    c = Canvas()
    if frame == "dead":
        c.put(SHADE_DEAD, 4, bottom=30)
        return c.text()
    if frame == "idle":
        c.put(SHADE, 7, bottom=29)
    elif frame == "idle2":
        # Shoulders heave with a sob; the hem drifts the other way.
        rows = _rows(SHADE)
        body = rows[:19]
        hem = [".kzk000kz0k000kzk..", ".z.k0k.k0k.k0k.k.z.", "...k...k...k...k...", "..z...z.....z...z.."]
        c.put(body + hem, 7, bottom=28)
    elif frame == "attack":
        c.put(SHADE_REACH, 6, bottom=29)
        # A curl of smoke from a light it has just pinched out.
        c.dots([(30, 15), (31, 13), (30, 12), (31, 10), (30, 9)], "z")
        c.dots([(29, 14)], "K")
    return c.text()


def _shade_haze(text: str, from_row: int = 13) -> str:
    """A faint haze around the lower robe, so its edges thin into the dark."""
    c = Canvas().put(text, 0, y=0)
    halo = Canvas().put(text, 0, y=0).outline(ink="z")
    for y in range(from_row, len(c.px)):
        for x in range(W):
            if c.px[y][x] == "." and halo.px[y][x] == "z" and (x + y) % 2 == 0:
                c.px[y][x] = "z"
    return c.text()


MOURNING_SHADE = {f: _shade(f) for f in ("idle", "idle2", "attack", "dead")}
for _f in ("idle", "idle2", "attack"):
    MOURNING_SHADE[_f] = _shade_haze(MOURNING_SHADE[_f])


# ----------------------------------------------------------------- wraith
# A tall, tattered thing of rags and frost, hunched forward, with pale
# burning eyes and long ice-blue claws. It drifts through walls and armour
# alike. Built from parts: hood, cloak, rags, sleeves and claws.

WRAITH_HOOD = """
.....22.....
....2211....
...22111....
..2211111...
..21111111..
.2211NNNN11.
.211NNNNNN1.
.21NNNNNNNN1
.21NNNNNNNN1
.211NNNNNN1.
..211NNNN11.
"""

# Eye positions inside the hood (relative to its top-left).
WRAITH_EYES = [((5, 7), (6, 7)), ((8, 7), (9, 7))]


def _wraith_body(c: Canvas, x0: int, top: int, seed: int, height: int = 15) -> int:
    """The cloak: a long drape that frays into rags at the hem. Returns the
    row the rags end on."""
    import random

    rnd = random.Random(seed)

    def span(r):
        return round(x0 + 5 - r * 0.38), round(x0 + 13 + r * 0.22)

    for r in range(height):
        left, right = span(r)
        if r > height // 2:
            left += rnd.choice((0, 0, 1))
            right -= rnd.choice((0, 0, 1))
        row = "2" + "1" * (right - left - 2) + "5"
        if r > 2:
            fold = 3 + (r // 4) % 2
            row = row[:fold] + "5" + row[fold + 1:]
            fold = len(row) - 4 - (r // 5) % 2
            row = row[:fold] + "5" + row[fold + 1:]
        c.put([row], left, y=top + r)
    return top + height


def _wraith_rags(c: Canvas, x0: int, hem: int, seed: int, height: int) -> int:
    """Thin rags hanging loose from the hem (no outline), frost at the tips.
    Returns the lowest row they reach."""
    import random

    rnd = random.Random(seed)
    left, right = round(x0 + 5 - (height - 1) * 0.38), round(x0 + 13 + (height - 1) * 0.22)
    end = hem
    for x in range(left, right):
        if (x - left) % 2:
            n = rnd.choice((0, 1, 1, 2))
        else:
            n = rnd.choice((1, 3, 4, 5, 6, 7))
        lean = rnd.choice((2, 3, 9))
        for i in range(n):
            c.dots([(x - i // lean, hem + i)], "k" if i < n - 2 else "5" if i < n - 1 else "x")
        end = max(end, hem + n)
    return end


def _wraith_frost(c: Canvas, x0: int, x1: int, y: int, seed: int) -> None:
    import random

    rnd = random.Random(seed)
    for x in range(x0, x1):
        for dy in range(5):
            if rnd.random() < 0.34 - dy * 0.06:
                c.dots([(x, y + dy)], "x" if dy < 1 else "z")


def _wraith(frame: str = "idle") -> str:
    c = Canvas()
    if frame == "dead":
        return _wraith_dead()
    rise = 1 if frame == "idle2" else 0
    seed = {"idle": 5, "idle2": 9, "attack": 13}[frame]
    attack = frame == "attack"
    x0 = 5 + (2 if attack else 0)
    top = 1 - rise + (2 if attack else 0)
    hood_x = x0 + (4 if attack else 3)

    if attack:
        far = [(x0 + 6, top + 12), (x0 + 2, top + 7), (x0 + 3, top + 2)]
        near = [(x0 + 13, top + 12), (x0 + 19, top + 10), (x0 + 21, top + 4)]
    else:
        far = [(x0 + 5, top + 12), (x0 + 2, top + 17), (x0 + 1, top + 21)]
        near = [(x0 + 13, top + 12), (x0 + 18, top + 15), (x0 + 21, top + 19)]
    # Far arm, behind the cloak.
    c.put(Canvas().line(far, "5").line([(x + 1, y) for x, y in far], "1").outline())

    body = Canvas()
    cloak_h = 15 - (2 if attack else 0)
    hem = _wraith_body(body, x0, top + 9, seed, height=cloak_h)
    body.put(WRAITH_HOOD, hood_x, y=top)
    body.outline()
    c.put(body)
    hem = _wraith_rags(c, x0, hem + 1, seed, cloak_h)
    for (ax, ay), (bx, by) in WRAITH_EYES:
        c.dots([(hood_x + ax, top + ay)], "X")
        c.dots([(hood_x + bx, top + by)], "y")
        if attack:
            c.dots([(hood_x + ax, top + ay + 1), (hood_x + bx, top + by + 1)], "X")
    c.put(Canvas().line(near, "1").line([(x - 1, y) for x, y in near], "2").outline())

    # Hands and claws: long frost-blue talons.
    for hx, hy in (far[-1], near[-1]):
        d = -1 if attack else 1
        claws = [[(hx - 1, hy), (hx - 2, hy + 3 * d)], [(hx, hy), (hx, hy + 4 * d)],
                 [(hx + 1, hy), (hx + 2, hy + 3 * d)]]
        for claw in claws:
            c.line(claw, "v")
            c.dots([claw[-1]], "y")
        c.dots([(hx, hy), (hx - 1, hy), (hx + 1, hy)], "3")
    # Frost falling from the rags.
    _wraith_frost(c, x0 - 1, x0 + 19, hem, seed)
    return c.text()


WRAITH_DEAD = """
...........................
........z.....x.....z......
....x.....z......z.....z...
..z....z....x..X.....z.....
.......x...z..........x....
....z.....X..z....z........
..z....kk.k..k.k.k...z.....
.....kk22kk1kk11k1k........
...kk2111111111111kkk.kk...
..k21111NNNN1111111115kvk..
.k22111111111111115555kvyk.
..kkkkkkkkkkkkkkkkkkkkk.kk.
"""


def _wraith_dead() -> str:
    return Canvas().put(WRAITH_DEAD, 1, bottom=30).text()


WRAITH_ENTRY = {f: _wraith(f) for f in ("idle", "idle2", "attack", "dead")}


CREATURES = {
    "whisperer": WHISPERER,
    "mourning_shade": MOURNING_SHADE,
    "wraith": WRAITH_ENTRY,
}
