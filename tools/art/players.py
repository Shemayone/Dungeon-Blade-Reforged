"""Player sprites, one sheet per starting background (data/backgrounds.ron).

Same layout as Petr's player sheets (`spr_pc_sorcer_d` / `_a`): six 32x32
idle frames, facing right in `<slug>_d.png` and mirrored in `<slug>_a.png`.
`<slug>_act.png` adds two frames facing right: 0 strike, 1 dead.
`<slug>_portrait.png` is an 80x80 card for the character creation screen.

Every figure is one body drawn with stand-in keys, coloured per background,
with its own head and the kit it starts with drawn on top:
  ( )  cloak or sleeves, light and dark     [ ]  garment, light and dark
  { }  trousers, light and dark             < >  boots, dark and light
  @ $  hair, light and dark
"""

from PIL import Image

from creatures_hired import pole, slant
from creatures_living import FLICKER, bob, fallen, patch, recolor, rows, txt
from pixel import Sprite, strip

HOOD = """
.............kkkkkk
............k((((((k
...........k((((((((k
...........k(())kkDDDk
...........k()kDDkDDk
...........k()kdDDDDDk
...........k())kddDDk
..........kk(())kddkk
"""

HAIR = """
.............kkkkk
............k@@@@@k
...........k@@@@@@@k
...........k@$$$@@Dk
...........k$$DDDkDk
...........k$kdDDDDDk
............kddddDDk
..........kk((kddkk
"""

HELM = """
.............kkkkkk
............k344443k
...........k34444443k
...........k33333333k
...........k232kDkDDk
...........k22kdD3DDDk
...........k22kddDDk
..........kk#2#kddkk
"""

BODY = """
.........k(((kk[[[[k(k
........k((()k][[[[]k(k
........k(()k[][[[[][k(k
........k()k][]]][[[]kdDk
........k()k][][[[[[]kddk
........k()kdk]]nOn]]k.k
........k()kddk[[[[[k
........k(k.kk][[[[]k
........kk...k]]]]]]k
"""

LEGS = """
.............k{{kk{{k
.............k{{k.k{{k
.............k{}k.k{}k
.............k<>k.k<>k
.............k<>k.k<>k
.............k<<>k.k<<>k
.............kkkkk.kkkkk
"""

ROBE = """
............k]][[[[[k
............k]][[[[[[k
...........k]]][[[[[[k
...........k]]][[[[[[[k
...........k]]][[[[[[[k
...........k<<>kkk<<>k
...........kkkkk.kkkkk
"""


def _bar(t, pts, key):
    """Draws iron along `pts`, outlining any empty pixel beside it."""
    r = [list(x) for x in rows(t)]
    for x, y in pts:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if 0 <= nx < 32 and 0 <= ny < 31 and r[ny][nx] == ".":
                r[ny][nx] = "k"
    for x, y in pts:
        r[y][x] = key
    return txt("".join(x) for x in r)


def figure(head, colours, legs=LEGS):
    t = (head.strip("\n") + "\n" + BODY.strip("\n") + "\n" + legs.strip("\n"))
    return t.translate(str.maketrans(colours))


# ------------------------------------------------------------------ thief
# Charcoal hood and cloak, leather jerkin, a dagger held low.
_THIEF = figure(HOOD, {"(": "6", ")": "5", "[": "m", "]": "l", "{": "5",
                       "}": "6", "<": "l", ">": "m"})
THIEF = patch(_THIEF, 22, 20, """
k3k
k4k
k3k
.k
""")


# ----------------------------------------------------------------- ranger
# Green hood, leather coat, a hunting bow and a quiver of grey-goose arrows.
_RANGER = figure(HOOD, {"(": "Q", ")": "q", "[": "n", "]": "m", "{": "W",
                        "}": "w", "<": "l", ">": "m"})
RANGER = patch(patch(_RANGER, 9, 12, """
E.R
kRkE
.kmk
"""), 22, 8, """
.kk...
.kWk..
.FkWk.
.F.kWk
.F.kWk
.F.kLk
.F..kLk
.F..kLk
.F..kLk
.F..kWk
.....Wk
.....Wk
.F..kLk
.F..kLk
.F..kLk
.F.kLk
.F.kWk
.F.kWk
.FkWk.
.kWk..
.kk...
""")

# ---------------------------------------------------------------- warrior
# Bare head, rust cloak, leather coat, spear upright and a round shield.
_WARRIOR = figure(HAIR, {"@": "W", "$": "w", "(": "T", ")": "t", "[": "~",
                         "]": "m", "{": "6", "}": "5", "<": "l", ">": "m"})
WARRIOR = patch(patch(patch(pole(_WARRIOR, 23, 6, 29), 23, 1, """
.k.
k4k
k43k
k3k
.k2k
"""), 21, 18, """
kdDk
kddk
"""), 5, 15, """
..kkkk..
.kWLLWk.
kWLWWLWk
kLW22WLk
kLW23WLk
kWLWWLWk
.kWLLWk.
..kkkk..
""")

# ----------------------------------------------------------------- knight
# Nasal helm, mail from coif to knees, red cloak, kite shield, sword up.
_KNIGHT = figure(HELM, {"(": "R", ")": "r", "[": "#", "]": "2", "{": "2",
                        "}": "1", "<": "1", ">": "2"})
KNIGHT = patch(patch(patch(_KNIGHT, 20, 4, """
...k
..k4k
..k43k
..k43k
..k43k
..k43k
..k43k
..k43k
..k43k
..k43k
..k43k
kkk43kkk
kOOOOOOk
.kkkwkk
"""), 21, 18, """
kdDk
kddk
"""), 5, 14, """
kkkkkkk
kRRGRRk
kRRGRrk
kGGGGGk
kRRGRrk
.kRGrk.
.kRGrk.
..kGk..
..kkk..
""")

# -------------------------------------------------------------- barbarian
# Long copper hair, bare chest, fur mantle and kilt, a great axe.
_BARB = figure(HAIR, {"@": "C", "$": "c", "(": "W", ")": "w", "[": "D",
                      "]": "d", "{": "m", "}": "l", "<": "e", ">": "E"})
_BARB = patch(_BARB, 10, 14, """
kCck
kcck
.kck
.kk.
""")
BARBARIAN = patch(patch(pole(_BARB, 23, 5, 29), 26, 3, """
kkk.
k34k
k344k
k344k
k344k
k34k
kkk.
"""), 21, 18, """
kdDk
kddk
""")

# ------------------------------------------------------------------- mage
# Blue hood and cloak over a pale robe; an oil lamp lights the way.
_MAGE = figure(HOOD, {"(": "B", ")": "b", "[": "E", "]": "e", "<": "l",
                      ">": "m"}, ROBE)
MAGE = patch(patch(_MAGE, 24, 14, """
.k...
kHk..
kAak.
kOOOk
.kok.
..k..
"""), 13, 21, """
kPk
kMk
""")

# --------------------------------------------------------------- sorcerer
# Blood-red cowl, dark robe, a sash, and sorcery cupped in one hand.
_SORC = figure(HOOD, {"(": "r", ")": "Y", "[": "u", "]": "0", "<": "l",
                      ">": "m", "n": "R", "O": "p"}, ROBE)
SORCERER = patch(_SORC, 22, 14, """
..k..
.kVk.
kVZVk
.kUk.
""")

# ------------------------------------------------------------ gravedigger
# Flat cap, linen shirt, leather apron, a pickaxe over the shoulder.
_DIG = figure(HAIR, {"@": "m", "$": "l", "(": "W", ")": "w", "[": "=",
                     "]": "e", "{": "T", "}": "t", "<": "l", ">": "m"})
_DIG = patch(_DIG, 12, 8, """
.kkkkkkkk
k@@@@@@@@k
""".translate(str.maketrans({"@": "l"})))
GRAVEDIGGER = _bar(_bar(slant(_DIG, 23, 17, 7),
                         [(26, 7), (27, 8), (28, 9), (29, 10), (30, 11)], "4"),
                    [(25, 7), (26, 8), (27, 9), (28, 10), (29, 11), (30, 12), (31, 13)], "3")

# slug: (figure, figure without its kit for the dead frame, box of a
# flame or glow that flickers through the idle frames)
FIGURES = {
    "thief": (THIEF, _THIEF, None),
    "ranger": (RANGER, _RANGER, None),
    "warrior": (WARRIOR, _WARRIOR, None),
    "knight": (KNIGHT, _KNIGHT, None),
    "barbarian": (BARBARIAN, _BARB, None),
    "mage": (MAGE, _MAGE, (24, 14, 28, 17)),
    "sorcerer": (SORCERER, _SORC, (22, 14, 26, 17)),
    "gravedigger": (GRAVEDIGGER, _DIG, None),
}

WAIST = 22  # rows above this breathe and lean
GLOW = {"V": "Z", "Z": "V", "U": "V"}


def _lean(t, dx):
    """Strike: everything above the waist moves `dx` to the right. A figure
    whose kit reaches the right edge first steps back to make room."""
    r = rows(t)
    right = max(len(x.rstrip(".")) for x in r[:WAIST]) - 1
    back = max(0, right + dx - 31)
    r = [x[back:] + "." * back for x in r]
    return txt(("." * dx + x)[:32] if y < WAIST else x for y, x in enumerate(r))


def idle(slug):
    """The six idle frames: two still, two breathing in, two still. A lamp
    flame or a glow flickers on every other frame."""
    t, _, box = FIGURES[slug]
    out = []
    for n in range(6):
        f = bob(t, WAIST) if n in (2, 3) else t
        if box and n % 2:
            x0, y0, x1, y1 = box
            dy = 1 if n in (2, 3) else 0
            f = recolor(f, x0, y0 + dy, x1, y1 + dy, {**FLICKER, **GLOW})
        out.append(f)
    return out


def act(slug):
    t, bare, _ = FIGURES[slug]
    return [_lean(t, 2), fallen(bare)]


def frames(name):
    return idle(name.lower()) + act(name.lower())


# Backdrop of each portrait card: the colour of the background's cloak,
# deep in shadow, fading up to the dark.
BACKDROP = {
    "thief": "5", "ranger": "q", "warrior": "t", "knight": "r",
    "barbarian": "w", "mage": "b", "sorcerer": "Y", "gravedigger": "l",
}


def portrait(slug):
    """An 80x80 card: a stone frame around the figure's head and shoulders
    at three times size, on a backdrop lit from below."""
    from pixel import PALETTE

    size, inner = 80, 72
    card = Image.new("RGBA", (size, size), PALETTE["k"])
    lo, hi = PALETTE[BACKDROP[slug]], PALETTE["0"]
    px = card.load()
    for y in range(4, 4 + inner):
        # Ordered dither between the deep colour (bottom) and the dark (top).
        level = (y - 4) * 5 // inner
        for x in range(4, 4 + inner):
            on = (x + y) % 2 == 0 if level == 2 else level > 2
            if level in (1, 3):
                on = level == 3 or (x % 2 == 0 and y % 2 == 0)
                on = (x + 2 * y) % 4 != 0 if level == 3 else on
            px[x, y] = lo if on else hi
    # Stone frame: light top-left, dark bottom-right, black edge.
    for i in (1, 2, 3):
        for x in range(i, size - i):
            px[x, i] = PALETTE["7" if i < 3 else "8"]
            px[x, size - 1 - i] = PALETTE["5" if i < 3 else "6"]
        for y in range(i, size - i):
            px[i, y] = PALETTE["7" if i < 3 else "8"]
            px[size - 1 - i, y] = PALETTE["5" if i < 3 else "6"]
    fig = Sprite.parse(FIGURES[slug][0]).image.crop((6, 5, 30, 29))
    fig = fig.resize((inner, inner), Image.NEAREST)
    card.alpha_composite(fig, (4, 4))
    # Re-draw the frame's inner edge over anything the figure crosses.
    for x in range(3, size - 3):
        px[x, 3] = PALETTE["8"]
        px[x, size - 4] = PALETTE["6"]
    for y in range(3, size - 3):
        px[3, y] = PALETTE["8"]
        px[size - 4, y] = PALETTE["6"]
    return card


def build():
    out = {}
    for slug in FIGURES:
        right = [Sprite.parse(t) for t in idle(slug)]
        out[f"player/{slug}_d.png"] = strip(right)
        out[f"player/{slug}_a.png"] = strip([f.flip_x() for f in right])
        out[f"player/{slug}_act.png"] = strip([Sprite.parse(t) for t in act(slug)])
        out[f"player/{slug}_portrait.png"] = portrait(slug)
    return out
