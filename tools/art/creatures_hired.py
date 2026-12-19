"""Hired help from the camp's hiring post: torchbearer, porter, digger,
lore reader and man-at-arms. They walk and fight beside the looter, so
frame 2 is a real strike. Same four-frame layout as every creature."""

from creatures_living import FLICKER, bob, fallen, keep, lean, lift, patch, clear, recolor, rows, txt

def _put(t, cells):
    r = [list(x) for x in rows(t)]
    for (x, y), ch in cells.items():
        r[y][x] = ch
    return txt("".join(x) for x in r)


def pole(t, x, y0, y1, wood="W"):
    """A straight upright haft with an outline, cols x..x+2, rows y0..y1."""
    cells = {}
    for y in range(y0, y1 + 1):
        cells.update({(x, y): "k", (x + 1, y): wood, (x + 2, y): "k"})
    cells.update({(x + 1, y0 - 1): "k", (x + 1, y1 + 1): "k"})
    return _put(t, cells)


def slant(t, x0, y0, n, wood="W"):
    """A haft rising to the right from (x0, y0), n steps long."""
    r = [list(x) for x in rows(t)]
    pts = [(x0 + i, y0 - i) for i in range(n)]
    for x, y in pts:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if 0 <= nx < 32 and 0 <= ny < 31 and r[ny][nx] == "." and (nx, ny) not in pts:
                r[ny][nx] = "k"
    for x, y in pts:
        r[y][x] = wood
    return txt("".join(x) for x in r)


# ------------------------------------------------------------ torchbearer
# A young lad in a blue tunic, torch held high, a satchel at the hip.
TORCHBEARER = """
......................kk
.....................kHAk
....................kAHHAk
.....................kaAk
.............kkkkk....kWk
............kwwwwwk...kWk
...........kwwWWWwwk..kWk
...........kwDDDDDwk..kWk
...........kwDkDDkDk.kdDk
...........kdDDDDDDk.kddk
............kdDDDdk..kBk
.............kkddkk.kBBk
...........kkBBBBBBkBBk
..........kBBBBBBBBBBk
.........kBBkbBBBBBkk
.........kBkkbBBBBBk
.........kBk.kbBBBBk
.........kdk.kllOllk
.........kdkmmkBBBBk
..........kmnnmBBBBk
..........kmmmmbBBBk
.............kBBkBBk
.............keekeek
.............keekeek
.............keekeek
.............klmkklmk
............kllmkllmk
............kkkkkkkkk
"""

# Swings the torch down and forward like a club.
TORCHBEARER_ATTACK = patch(clear(TORCHBEARER, 19, 0, 31, 15), 19, 9, """
..........kk
.........kAHk
.......kkkHAk
.....kkWWkaAk
...kkWWkkkkk
.kkdDkk
kBBdkk
kBBk
""")

# ----------------------------------------------------------------- porter
# A broad-backed carrier under a tall pack and bedroll, with a cudgel.
PORTER = """
..kkkkkkkk
.kRrRrRrRrk
.kWRRRRRRRWk
.kWkkkkkkkWkkkkk
.kWmmmmmmmWkwwwwk
.kWlllllllWwwWWwk
.kWmmmOmmmWwDDDDk
.kWmmmmmmmWkDkDDk
.kWmmmmmmmWdDDDDDk
.kWlmmmmmlWkdDDDk
.kWlmmmmmlWkkddkk
.kWmmmmmmmWkQQQQk.....kk
.kWlmmmmmlWQQQQQQk...kWWk
.kWmm2mmmmWQQqQQQQk.kWLk
.kWmmmmmmmWkQqQQQQkkWLk
.kWllllllkWkQqQQQkdkWk
..kkkkkkkkkkllOllkddk
..........kQQQQQkkk
..........kQQkQQk
..........keekeek
..........keekeek
..........keekeek
..........klmkklmk
.........kllmkllmk
.........kkkkkkkkk
"""

PORTER_ATTACK = patch(clear(PORTER, 19, 16, 31, 22), 18, 10, """
.......kk
......kWWk
.....kWLk
....kWLk
...kWLk
..kWLk
.kdDk
kddk
""")

# ------------------------------------------------------------------ digger
# Mud to the knees, a felt cap, the spade over one shoulder.
DIGGER = """
.....................kk
....................k12k
...................k1232k
...................k1232k
..............kkkk.k1232k
............kkTTTTkk1232k
...........kTTTTTTTTk11k
...........kkkkkkkkkkWk
...........kwDDDDDkkWk
...........kwDkDDkDkWk
...........kdDDDDDkWk
............kdDDdkkWk
............kkddkkWk
..........kkeEEEEkWk
.........keEEEEEEdDk
.........kEkeEEEEkdk
.........kEkkeEEEEk
.........kdk.kllllk
.........kdk.kmmmmk
..........k..kmmmmk
.............kmmkmmk
.............kmmkmmk
.............kttktTk
.............kTtkTtk
.............kllkkllk
............kllmkllmk
............kkkkkkkkk
"""

DIGGER_ATTACK = patch(clear(clear(DIGGER, 20, 4, 31, 17), 19, 4, 19, 10), 18, 15, """
.kdDk
..kWWk
...kWWk
....kWWk
.....kk1k
......k123k
......k1232k
.......k122k
........kkk
""")

# ------------------------------------------------------------- lore reader
# An ink-stained reader of tablets in an ochre robe, lantern and staff.
LORE_READER = """
..............kkkk
.............kooook
............koOOOOOok
............kkDDDDDkk
.............kDkDDkk
.............kDDDDDk
.............kd333dk
.............kk333kk
............kkoOOOOokk
...........koOOOOOOOOk
..........koOkoOOOOOOk
..........kOk.koOOOOOk
..........kdkPPkoOOOOk
...........kkPMPkoOOOk
............kPPPkoOOOk
............kkkkkoOOOk
..............koOOOOOk
..............koOOOOOk
.............koOOOOOOk
.............koOOOOOOOk
............koOOOOOOOOk
............kooooooooook
............kkkkkkkkkkkk
.
"""
LORE_READER = patch(pole(LORE_READER, 22, 5, 29), 21, 14, """
kdDk
kddk
""")

# Jabs the staff forward, both hands on it.
LORE_READER_ATTACK = slant(clear(LORE_READER, 22, 4, 31, 30), 18, 25, 13)
LORE_READER_ATTACK = patch(LORE_READER_ATTACK, 21, 16, """
kdDk
kddk
""")

# ------------------------------------------------------------ man-at-arms
# A paid sword: kettle helm, mail, a round shield and a spear.
MAN_AT_ARMS = """
..............kkkkk
............kk22222kk
...........k233333332k
............kkDDDDDkk
.............kDkDDkk
.............kdDDDDk
..........kkkkddddkkk
.........kWWWk#####k
........kWLWLWk#####k
........kWWOWWk#####k
........kWLWLWk#####k
.........kWWWk######k
..........kkkkllOllkk
.............k######k
.............k##k###k
.............keekeek
.............keekeek
.............keekeek
.............klmkklmk
............kllmkllmk
............kkkkkkkkk
.
"""
MAN_AT_ARMS = pole(MAN_AT_ARMS, 22, 7, 29)
MAN_AT_ARMS = patch(MAN_AT_ARMS, 21, 2, """
..k
.k4k
.k3k
k232k
.k2k
""")
MAN_AT_ARMS = patch(MAN_AT_ARMS, 20, 16, """
kddk
kdDk
""")

# Thrusts the spear level, past the shield.
MAN_AT_ARMS_ATTACK = patch(clear(MAN_AT_ARMS, 21, 0, 31, 30), 17, 15, """
...........k
kkkkkkkkkkk34k
WWWWWWWWWWW2334
kkkkkkkkkkk32k
...........k
""")
MAN_AT_ARMS_ATTACK = patch(MAN_AT_ARMS_ATTACK, 19, 15, """
kddk
kdDk
kddk
""")


def _dead(t, x0, y0, x1, y1):
    """Fallen with the held tool or weapon taken out first."""
    return fallen(clear(t, x0, y0, x1, y1))


CREATURES = {
    "torchbearer": {
        "idle": TORCHBEARER,
        "idle2": recolor(bob(TORCHBEARER, 21), 19, 0, 27, 6, FLICKER),
        "attack": recolor(TORCHBEARER_ATTACK, 19, 0, 31, 12, FLICKER),
        "dead": _dead(clear(TORCHBEARER, 19, 0, 31, 15), 0, 0, 0, 0),
    },
    "porter": {
        "idle": PORTER,
        "idle2": bob(PORTER, 19),
        "attack": PORTER_ATTACK,
        "dead": _dead(PORTER, 19, 16, 31, 23),
    },
    "digger": {
        "idle": DIGGER,
        "idle2": bob(DIGGER, 21),
        "attack": DIGGER_ATTACK,
        "dead": _dead(DIGGER, 19, 0, 31, 13),
    },
    "lore_reader": {
        "idle": LORE_READER,
        "idle2": keep(bob(LORE_READER, 21), LORE_READER, 22, 31),
        "attack": LORE_READER_ATTACK,
        "dead": _dead(LORE_READER, 22, 0, 31, 30),
    },
    "man_at_arms": {
        "idle": MAN_AT_ARMS,
        "idle2": keep(bob(MAN_AT_ARMS, 20), MAN_AT_ARMS, 21, 31),
        "attack": MAN_AT_ARMS_ATTACK,
        "dead": _dead(MAN_AT_ARMS, 21, 0, 31, 30),
    },
}

CREATURES = {slug: {k: txt(rows(v)) for k, v in e.items()} for slug, e in CREATURES.items()}
