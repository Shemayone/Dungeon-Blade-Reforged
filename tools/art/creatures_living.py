"""Living foes of the barrows: robbers, cultists, the blood sorceress and
her thralls, and the captive princess.

Each figure is drawn on a full 32x32 grid (rows are padded on top), facing
right. The helpers below derive the extra frames by hand-picked cuts and
patches so that held weapons, torches and candles move with the hands.
"""

W = 32


def rows(t):
    r = [x.strip() for x in t.strip("\n").splitlines()]
    for x in r:
        assert len(x) <= W, (len(x), x)
    r = [x.ljust(W, ".") for x in r]
    while len(r) < 31:
        r.insert(0, "." * W)
    if len(r) < 32:
        r.append("." * W)
    assert len(r) == 32 and set(r[-1]) == {"."}, "needs a blank floor row"
    return r


def txt(r):
    return "\n".join(r)


def patch(t, x, y, block):
    """Draws `block` over `t` at (x, y); `.` keeps, `_` clears."""
    r = [list(s) for s in rows(t)]
    for j, line in enumerate(block.strip("\n").splitlines()):
        for i, ch in enumerate(line.strip()):
            if ch != ".":
                r[y + j][x + i] = "." if ch == "_" else ch
    return txt("".join(s) for s in r)


def clear(t, x0, y0, x1, y1):
    """Clears the box from (x0, y0) to (x1, y1), inclusive."""
    r = [list(s) for s in rows(t)]
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            r[y][x] = "."
    return txt("".join(s) for s in r)


def bob(t, cut):
    """Second idle beat: everything above row `cut` drops a pixel."""
    r = rows(t)
    return txt(["." * W] + r[:cut] + r[cut + 1:])


def _sh(s, dx):
    if dx > 0:
        assert s[W - dx:] == "." * dx, f"shift clips: {s}"
        return "." * dx + s[:W - dx]
    if dx < 0:
        assert s[:-dx] == "." * -dx, f"shift clips: {s}"
        return s[-dx:] + "." * -dx
    return s


def lean(t, cut, top, bottom=0):
    """Attack lean: rows above `cut` move `top` pixels, the rest `bottom`."""
    return txt(_sh(s, top if y < cut else bottom) for y, s in enumerate(rows(t)))


def recolor(t, x0, y0, x1, y1, mapping):
    """Swaps palette keys inside a box (for flame flicker)."""
    r = [list(s) for s in rows(t)]
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            r[y][x] = mapping.get(r[y][x], r[y][x])
    return txt("".join(s) for s in r)


FLICKER = {"a": "A", "A": "H", "H": "A"}


def keep(t, orig, x0, x1):
    """Copies columns x0..x1 back from `orig`: props planted on the ground
    (a shovel, a staff) stay put while the body breathes."""
    a, b = rows(t), rows(orig)
    return txt(s[:x0] + o[x0:x1 + 1] + s[x1 + 1:] for s, o in zip(a, b))


# The dead lose their highlights: each light key drops one shade.
DARK = str.maketrans({
    "D": "d", "F": "E", "J": "I", "n": "m", "P": "M", "4": "3", "8": "7",
    "G": "O", "C": "c", "p": "R", "V": "U", "h": "Q", "v": "B", "H": "A",
    "s": "T", "L": "W",
})


def fallen(t, x=None, floor=2):
    """Dead frame: the figure (weapons removed first) laid on its side,
    head to the left, a shade darker, `floor` pixels above the bottom."""
    r = rows(t)
    ys = [y for y, s in enumerate(r) if s.strip(".")]
    xs = [i for i in range(W) if any(s[i] != "." for s in r)]
    crop = [s[xs[0]:xs[-1] + 1] for s in r[ys[0]:ys[-1] + 1]]
    h, w = len(crop), len(crop[0])
    rot = ["".join(crop[i][w - 1 - j] for i in range(h)).translate(DARK) for j in range(w)]
    x0 = (W - h) // 2 if x is None else x
    y0 = W - w - floor
    out = [["."] * W for _ in range(W)]
    for j, s in enumerate(rot):
        for i, ch in enumerate(s):
            if ch != ".":
                out[y0 + j][x0 + i] = ch
    return txt("".join(s) for s in out)


def lift(t, x0, y0, x1, y1, dy, dx=0):
    """Moves everything inside a box up by `dy` (and right by `dx`)."""
    r = [list(s) for s in rows(t)]
    box = [[r[y][x] for x in range(x0, x1 + 1)] for y in range(y0, y1 + 1)]
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            r[y][x] = "."
    for j, line in enumerate(box):
        for i, ch in enumerate(line):
            if ch != ".":
                r[y0 + j - dy][x0 + i + dx] = ch
    return txt("".join(s) for s in r)


# ---------------------------------------------------------------- scavenger
# A lone, ragged barrow-robber: burlap sack on his back, a short knife.

SCAVENGER = """
...............kkkkk
.........kk...kwWwWwk
........kllk.kwWwwwWwk
.......kkWWkkkwwwwDDDk
......kMPPMMkkwwwDDkDk
.....kMPPMMMMkwwdDDDDDk
....kMPPMMMMMWkkfdffdk
....kMPMMMMMMWkkkfffkk
....kMMMMMMMWWkmlmmmmnk
....kMMMMMMWMWklmmmmmnnk
....kWMMMMMMWWklmm~mmmnk
....kWMMMMMWWWklm~mmmknnk
.....kWWMMMWWkkllmmm~kdDkkkkk
......kkkkkkk.klmm~mmkddW3344k
..............kllmmmmmkkkkkkk
..............kklmm~mnk
..............kmkkmmkmk
...............keeEkeEk
...............keeEkeEk
...............keeEkeEk
...............keeEkeEk
...............kfdDkdDk
...............kfdDkdDk
...............keeEkkeeEk
...............kkkkkkkkkk
"""

# Stab: the knife arm shoots out straight from the shoulder.
SCAVENGER_ATTACK = """
...............kkkkk
.........kk...kwWwWwk
........kllk.kwWwwwWwk
.......kkWWkkkwwwwDDDk
......kMPPMMkkwwwDDkDk
.....kMPPMMMMkwwdDDDDDk
....kMPPMMMMMWkkfdffdk
....kMPMMMMMMWkkkfffkk
....kMMMMMMMWWkmlmmmmnk
....kMMMMMMWMWklmmmmmnnkkkkk
....kWMMMMMMWWklmm~mmmnnndDkkkkk
....kWMMMMMWWWklm~mmmkkkkddW334k
.....kWWMMMWWkkllmmm~k...kkkkkkk
......kkkkkkk.klmm~mmk
..............kllmmmmmk
..............kklmm~mnk
..............kmkkmmkmk
..............keeEk.keEk
.............keeEk...keEk
.............keeEk...keEk
............keeEk.....keEk
............kfdDk.....kdDk
...........kfdDk.......kdDk
...........keeEEk......keeEk
...........kkkkkk......kkkkk
"""


# ------------------------------------------------------------------- looter
# One of a rival looter gang: dark green hood, leather over mail, a hand-axe,
# and the gang's torch held high.

LOOTER = """
......kk
.....kHAk
....kaHAak
....kAHHAk.................kk
.....kaAak....kkkkk......kk22k
......kWk....kQQQQQk....kWk342k
......kwk...kQQQQQQQk...kWk2432k
......kWk..kQQqqfDDDk...kWkk242k
......kwk..kQQqfdkDDk...kWk.kk2k
......kWk..kQqqfdddDDk..kWk...kk
.....kdDk..kQqqkfddDk...kWk
.....kddk.kkQQqqkffkk...kWk
......kmkkQQ#3#3#3#qQkk.kWk
......kmkQqk3#3#3#3kQQk.kWk
......kmkqk~~#3#3#~~kQQkkWk
......kmmkk~~~#3#~~~kkmmkWk
.......kmmk~~~~#~~~~k.kmmWk
.......kkkk~~~~~~~~~k..kdDk
..........klllOOllllk..kddk
..........k#3#3#3#3#k...kWk
..........k3#3k3#3#3k...kwk
...........k66kk665k....kkk
...........k65k.k65k
...........k65k.k65k
...........k65k.k65k
...........klmk.klmk
...........klmk.klmk
...........kllmk.kllmk
...........kkkkk.kkkkk
"""

# Overhand chop: the axe arm comes up and forward, blade over the target.
LOOTER_ATTACK = patch(clear(clear(LOOTER, 23, 0, 31, 23), 21, 17, 22, 19), 17, 6, """
.........kk.
........k34k
.......kk343k
......kWk2342k
.....kWk.k232k
....kWk...kkk
...kdDk
..kddk
.kmmk
kmmk
mmk
mk
k
""")
LOOTER_ATTACK = lean(LOOTER_ATTACK, 23, 1, 0)


# ------------------------------------------------------------ tomb cultist
# A robed soldier of the tomb cult: hood, a votive candle and a curved
# ritual knife. Its minor sorcery shows as a violet glow when it strikes.

TOMB_CULTIST = """
..............kk
.............kuUk
............ku0uUk
...........ku00uUUk
...........k0u0kkDdk
...........k0u0kdkDk
...........k0uufdDDDk
...........k00ukffdk
..........kk0uu0kkkk
.........k0uuuUJUuu0k
........k0uuuuJuuuu0k
....kk..k0ukuuuuukuu0k
...kHAk.k0ukuuuuukkuuk
...kAak.k0ukuuuuuk.kuuk
....kk..k0ukuuuuuk.kuuk..kk
...kFEk.k0ukuuuuuk.kdDkkk34k
...kFEkkdDkkeeeeek.kddkJk3k
...kFEkkddkuu0Uuuk..kkkIkk
...kFEkkkk0uu0Uuuuk...kk
...kkkk..k0uu0Uuuuk
........k0uu0uUuuuuk
........k0uu0uUuuuuk
.......k0uuu0uUuuuuuk
.......k0uu0uuUuuuuuk
.......k0uu0uuUuuuuuk
......k0uuu0uuuUuuuuuk
......k00uu00uuUuuuuuk
......kkkkkkKkkkKkkkkk
"""

# Knife hand thrust forward wreathed in violet sorcery.
TOMB_CULTIST_ATTACK = patch(clear(TOMB_CULTIST, 19, 14, 31, 21), 18, 11, """
.......V...V.
....V.zUz....
.kk..zUVUz.V.
kuukkUVkkkkkk
kuuukdDkJk344k
.kkkkddkIk33k.
....kkUVkkkkk
...V..zUz..V.
.......V.....
""")


# ------------------------------------------------------------- blood-bound
# Thrall of the blood sorceress: corpse-pale, bare-armed, a red thread tied
# at each wrist, a notched blade, eyes gone red.

BLOOD_BOUND = """
...........kkkkk
..........kKKKKKk
.........kKDDDDDDk
.........kKdEEFFFk
.........kddEEFRFk
.........kdddEFFFFk
..........kddEkfEk
...........kddEEk
.........kkkldElkkk
........kEFklKlKlkEk
.......kEEFkKlKlKkFEk
.......kEEkkKlKlKkkFEk
.......kEEk.kKlKlk.kEEk
.......kddk.krRrrk.kdEk
.......kddk.kKlKlk.kdEk
.......kRRk.kKKKKk.kRRk
.......kEFk.kKlKlk.kEFkkkkkkkkk
.......kdEk.kKKKKk.kdEWk344k43k
........kk..kKKkKKk.kkkk32222k
...........kKKkkKKk...kkkkkkk
...........kKlk.kKlk
...........kKlk.kKlk
...........kKlk.kKlk
...........kdEk.kdEk
...........kdEk.kdEk
...........klmk.klmk
...........kllmk.kllmk
...........kkkkk.kkkkk
"""

# Rising cut: the arm swings up and the notched blade points to the sky.
BLOOD_BOUND_ATTACK = patch(clear(BLOOD_BOUND, 18, 0, 31, 22), 17, 3, """
..........kkk
.........k34k
........k342k
.......k3k2k
......k342k
.....k32kk
....kWkk
...kEFk
..kRRk
.kEEk
kFEk
kkk
k
""")


# ------------------------------------------------------- blood sorceress
# Royal-blooded, seeking eternal life: dark red gown, pale skin, a gold
# circlet with a garnet, a bead of blood hovering at her fingertips.

BLOOD_SORCERESS = """
............kOGOk
...........kKRpRKk
..........kKKKKKKKk
.........kKKKKdDDFk
.........kKKKdDkDDk
.........kKKKddDDDFk
.........kKKKKdDRDk
........kKKKKKkdDk
........kKKKkYrDDrYkk
.......kKKKkYrrRRrrYrk
.......kKKkYrrrRRrrkrRk
.......kKKkYrrrRRrrkkrRk
......kKKKkYrrOOOrrk.krRk
......kKKkYYrrrRrrrk.kDFk
......kKkkYYrrrRrrrk..kDk..kpk
......kk.kYYrrrRrrrrk..k..kpRpk
........kYYrrrrRrrrrk.....kRk
........kYYrrrrRrrrrk......k
.......kYYrrrrrRrrrrrk
.......kYYrrrrrRrrrrrk
......kYYrrrrrrRrrrrrrk
......kYYrrrrrrRrrrrrrk
.....kYYYrrrrrrRrrrrrrrk
.....kYYrrrrrrrRrrrrrrrk
....kYYYrrrrrrrRrrrrrrrrk
....kkkkkkkkkkkkkkkkkkkkk
"""

# The bead floats a pixel higher on the second beat.
BLOOD_SORCERESS_IDLE2 = patch(clear(bob(BLOOD_SORCERESS, 21), 25, 18, 31, 24), 26, 18, """
.kk
kpRk
kRpk
.kk
""")

# Blood magic: the arm is flung up and a spray of blood whirls from the palm.
BLOOD_SORCERESS_ATTACK = patch(clear(BLOOD_SORCERESS, 21, 8, 31, 22), 19, 5, """
......p...R..
.........p...
....R.kkk..p.
.......kpRk..
.....kkRYpRkR
....kDkkRRkp..
...kDFk.p...R.
..krRk.R..p...
.krRk...p.....
krRk..R.......
rRk...........
rk............
k.............
""")
BLOOD_SORCERESS_ATTACK = patch(BLOOD_SORCERESS_ATTACK, 19, 17, """
k
k
k
.k
.k
""")


# ------------------------------------------------------------- princess
# The captive princess of the realm: a once-fine ivory gown with gold trim,
# sleeves torn away, iron manacles and chain at her wrists.

PRINCESS = """
.............kkkkk
............kGGGGGk
...........kGGGGGGGk
...........kGOGGDDDk
..........kGOGGDDkDk
..........kGOGGdDDDDk
..........kGOOGkdDDk
..........kGOGOkkddk
.........kGOOGkkEOEkk
.........kOGOkEFFOFFEk
.........kOOkEFFFOFFFEk
.........kOkkEFkFOFFkFEk
..........kkdDkkFFOFFkDdkk
..........kdDk.kFFOFFk.kdk
...........kk2kkFFOFFkk2k
...........k3k232k2k232k
............kk2kEFOFEk2k
..............kkEFOFFEkk
..............kEeFOFFFEk
.............kEeFFOFFFEk
.............kEeFFOFFFFEk
............kEeFFFOFFFFEk
............kEeFFFOFFFFEk
...........kEeeFFFOFFFFFEk
...........kEeeFFFOFFFFFEk
...........keeeEEEOEEEEEek
...........kkkkkkkkkkkkkkk
"""

# She lifts one chained hand in appeal; the chain swings from it.
PRINCESS_ATTACK = patch(clear(PRINCESS, 21, 12, 27, 21), 20, 10, """
.....kk
....kdDk
...kkdDk
..FEk3kk
.kFEk2k.
.kFkk3k.
.kkk.2k.
...k32k.
..2k2kk.
.32kk...
.kk.....
""")



# ------------------------------------------------------------- dead frames
# Bodies with their gear knocked loose: weapons and lights lie beside them.

SCAVENGER_DEAD = patch(fallen(patch(clear(SCAVENGER, 25, 17, 31, 21), 24, 19, "k")), 19, 26, """
.kkkkkk
kWWk334k
.kkkkkk
""")
LOOTER_DEAD = fallen(patch(clear(clear(clear(LOOTER, 3, 0, 11, 11), 24, 0, 31, 16),
                             25, 17, 31, 23), 23, 17, """
.kk
kk
...
...
kkkk
"""))
LOOTER_DEAD = patch(patch(LOOTER_DEAD, 15, 2, """
...........kkk
.kkkkkkkkkk22k
kWwWwWwWwWWW2k
.kkkkkkkkkk332k
..........k3443k
...........kkkk
"""), 16, 25, """
..........kk
.kkkkkkkkkHAk
kwWwWwWwWkAHak
.kkkkkkkkkaAk
..........kk
""")
TOMB_CULTIST_DEAD = patch(fallen(clear(clear(TOMB_CULTIST, 2, 13, 6, 22), 23, 16, 31, 21)), 2, 27, """
.kkkkk...kkkk
kFEEEEkkkIk34k
.kkkkk...kkkk
""")
BLOOD_BOUND_DEAD = patch(fallen(patch(clear(BLOOD_BOUND, 23, 19, 31, 22), 22, 20, "k")), 13, 9, """
....kkkkk.kkk
.kkk3443k434k
kWWk22222222k
.kkkkkkkkkkk
""")
BLOOD_SORCERESS_DEAD = fallen(clear(BLOOD_SORCERESS, 25, 18, 31, 22))
PRINCESS_DEAD = fallen(PRINCESS)


CREATURES = {
    "scavenger": {
        "idle": SCAVENGER,
        "idle2": bob(SCAVENGER, 21),
        "attack": SCAVENGER_ATTACK,
        "dead": SCAVENGER_DEAD,
    },
    "rival_looter": {
        "idle": LOOTER,
        "idle2": recolor(bob(LOOTER, 22), 3, 0, 11, 8, FLICKER),
        "attack": LOOTER_ATTACK,
        "dead": LOOTER_DEAD,
    },
    "tomb_cultist": {
        "idle": TOMB_CULTIST,
        "idle2": recolor(bob(TOMB_CULTIST, 22), 2, 12, 7, 17, FLICKER),
        "attack": TOMB_CULTIST_ATTACK,
        "dead": TOMB_CULTIST_DEAD,
    },
    "blood_bound": {
        "idle": BLOOD_BOUND,
        "idle2": bob(BLOOD_BOUND, 22),
        "attack": BLOOD_BOUND_ATTACK,
        "dead": BLOOD_BOUND_DEAD,
    },
    "blood_sorceress": {
        "idle": BLOOD_SORCERESS,
        "idle2": BLOOD_SORCERESS_IDLE2,
        "attack": BLOOD_SORCERESS_ATTACK,
        "dead": BLOOD_SORCERESS_DEAD,
    },
    "princess": {
        "idle": PRINCESS,
        "idle2": bob(PRINCESS, 21),
        "attack": PRINCESS_ATTACK,
        "dead": PRINCESS_DEAD,
    },
}

CREATURES = {slug: {k: txt(rows(v)) for k, v in e.items()} for slug, e in CREATURES.items()}
