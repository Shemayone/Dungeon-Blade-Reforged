"""What a looter wears and holds, drawn over the bare figure.

Every looter in `players.py` also comes bare: no weapon, no shield, a
clenched fist. These sheets lie over it, frame for frame (six idle frames
facing right, the same mirrored, and a strike frame with an empty second
frame to match the `_act` strip):

    player/armour_<leather|mail>_*    over the body
    player/helm_<cap|coif>_*          over the head
    player/held_<kind>_*              in the forward fist
    player/off_<shield|torch|lamp|lamp_unlit>_*  in the near hand

The figure breathes in on frames 2 and 3 (one pixel up) and leans in to
strike (three pixels on, two down), as players.py has it.
"""

from pixel import strip
from players import AXE, BOW, FIST, HOOD, JERKIN, PICK, SHIELD, Figure


def pose(n):
    """Offsets of frame n (6 is the strike): x, y, striking."""
    attack = n == 6
    return (3 if attack else 0), (2 if attack else -int(n in (2, 3))), attack


def fill(mask, pattern):
    """The mask's shape, each pixel inked by pattern(i, j, edge)."""
    rows = mask.strip("\n").splitlines()
    out = []
    for j, row in enumerate(rows):
        row = row.strip()
        line = []
        for i, c in enumerate(row):
            if c == ".":
                line.append(".")
                continue
            def solid(a, b):
                return 0 <= b < len(rows) and 0 <= a < len(rows[b].strip()) \
                    and rows[b].strip()[a] != "."
            edge = not all(solid(i + di, j + dj) for di, dj in
                           ((1, 0), (-1, 0), (0, 1), (0, -1)))
            line.append("k" if c == "k" else pattern(i, j, edge))
        out.append("".join(line))
    return "\n".join(out)


def mail(i, j, edge):
    if edge:
        return "1"
    return "2131"[(i + 2 * (j % 2)) % 4] if j % 2 else "3212"[(i + j) % 4]


def leather(i, j, edge):
    if edge:
        return "w"
    if j % 4 == 1 and i % 4 == 2:
        return "O"
    return "l" if (i + j // 2) % 5 == 0 else ("L" if j < 3 else "W")


ARMOUR = {
    "mail": fill(JERKIN, mail),
    "leather": fill(JERKIN, leather),
}
COIF = fill(HOOD, mail)
CAP = """
...wWWWWw
..wWlLLlWw
.wWlLLLLlWw
wWlWOWWOWlWw
wwwwwwwwwwww
"""


def sheet(draw):
    """Six idle frames, mirrored, and the strike with an empty frame."""
    frames = []
    for n in range(7):
        f = Figure("")
        draw(f.stamp, *pose(n), n)
        frames.append(f.sprite())
    blank = Figure("").sprite()
    idle = frames[:6]
    return {
        "d": strip(idle),
        "a": strip([s.flip_x() for s in idle]),
        "act": strip([frames[6], blank]),
    }


# ---- what is held in the forward fist ----------------------------------

def blade(length, wide):
    edge = ".44321\n" if wide else ".4432\n"
    return "...4\n..43\n..432\n" + edge * length


def haft(n):
    return "wLw\n" * n


SMALL_AXE = """
..12
.1234
.23444
.1234
..12
"""
MACE = """
..2.2..
.23332.
2344432
.23332.
..2.2..
"""
MAUL = """
.1222221.
123444321
123444321
123444321
.1222221.
"""
SPADE = """
1222221
1233321
1233321
.12321.
..121..
"""
HORN_BOW = """
ok
.nmk
..nnk
...nmk
....nmk
.....nm
.....kD
......nm
......nm
......lR
......lR
......lR
......nm
......nm
.....kD
.....nm
....nmk
...nmk
..nnk
.nmk
ok
"""
# Level in the fist, nose to the right, the bow across it.
CROSSBOWS = {
    "handbow": """
........23
........E34
.......E..3
lWWLLEEEEE34
.wWwwwwwww3
.w.....E..3
........E34
........23
""",
    "crossbow": """
...............23
..............E.34
.............E...34
............E.....34
..........EE......34
lWLLWLLLLEELLLLLLLL34222
wWWwWWWWWEEWWWWWWWW34..2
.ww.....1.EE......34222
............E.....34
.............E...34
..............E.34
...............23
""",
    "heavybow": """
..................234
................EE.234
..............EE....234
............EE.......234
..........EE.........234
lWLLWL222LEELLLLLLLLL2342222
lWWWWW343WEEWWWWWWWWW234...2
wwwwww222wEEwwwwwwwww2342222
......1.1..EE........234
...LLL......EE.......234
..............EE....234
................EE.234
..................234
""",
}
FLAME = """
..X..
.XYX.
XYJYX
.XYX.
..X..
"""
LAMP = """
..2..
.2.2.
.232.
21G12
1GJG1
21G12
.111.
"""


# Cold glass takes a single reflection from the sky.
LAMP_UNLIT = LAMP.replace("1GJG1", "1a3B1").replace("G", "B")


def flame(put, x, y, flicker):
    put(x, y - int(flicker), FLAME.translate(str.maketrans("XYJ", "RpP" if flicker else "pPJ")))


def held(kind):
    def draw(put, x, y, attack, n):
        flicker = n % 2
        if not attack:
            if kind == "sword":
                put(42, y + 4, blade(20, True) + "GoOGOOOG\n" + "..wWw\n" * 5 + "..OGo")
            elif kind == "greatsword":
                put(42, y + 3, blade(21, True) + "GoOGOOOG\n" + "..wWw\n" * 7 + "..OGo")
            elif kind == "dagger":
                put(41, y + 27, "..G\n..W\n..W\n..w\n..w\n..w\n..w\nGOOGOOG\n..232\n..234\n"
                    "..234\n..234\n...34\n...34\n....4")
            elif kind == "spear":
                put(43, y + 12, haft(36))
                put(42, y + 3, "..4\n..4\n.43\n.432\n.432\n44321\n44321\n.321\n.321\n.OGO")
            elif kind == "pole":
                put(43, y + 6, haft(40))
                put(43, y + 3, ".2.\n.3.\n121")
            elif kind == "axe":
                put(43, y + 18, haft(20))
                put(45, y + 17, SMALL_AXE)
            elif kind == "greataxe":
                put(43, y + 12, haft(36))
                put(40, y + 7, AXE)
            elif kind == "mace":
                put(43, y + 18, haft(18))
                put(41, y + 13, MACE)
            elif kind == "maul":
                put(43, y + 12, haft(34))
                put(40, y + 7, MAUL)
            elif kind == "pick":
                put(43, y + 12, haft(36))
                put(35, y + 3, PICK)
                put(43, y + 7, haft(6))
            elif kind == "shovel":
                put(43, y + 6, haft(36))
                put(41, y + 42, SPADE)
            elif kind == "crowbar":
                put(44, y + 14, "122\n2..\n" + "21\n" * 22 + "12")
            elif kind == "bow":
                put(37, y + 14, BOW)
            elif kind == "shortsword":
                put(42, y + 14, blade(9, True) + "GoOGOOOG\n" + "..wWw\n" * 4 + "..OGo")
            elif kind == "longsword":
                put(42, y + 3, blade(20, True) + "12221221\n" + "..wWw\n" * 8 + "..232")
            elif kind == "falchion":
                put(41, y + 8, "...44\n..2344\n..23344\n" + "..12344\n" * 6 + "...1234\n" * 6
                    + "...123\n" * 3 + ".1222221\n" + "...wWw\n" * 5 + "...232")
            elif kind == "estoc":
                put(43, y + 3, ".4\n" * 5 + "24\n" * 18 + "12")
                put(41, y + 26, "1222221\n" + "..KkK\n" * 7 + "..232")
            elif kind == "pike":
                put(43, y + 13, haft(38))
                put(43, y + 3, ".4\n243\n243\n232\n" + "121\n" * 6)
            elif kind == "javelin":
                put(43, y + 18, haft(25))
                put(43, y + 6, ".4\n343\n343\n232\n" + ".2\n" * 8)
            elif kind == "staff":
                put(43, y + 5, "132\n" * 3 + haft(38) + "132\n" * 3)
            elif kind == "halberd":
                put(43, y + 13, haft(36))
                put(38, y + 3, "......4\n.....243\n.....243\n.....232.34\n2....12123344\n"
                    "332..1212333444\n.133212123333444\n...112121233344\n.....1212.2334\n.....121...23\n.....121\n")
            elif kind == "warhammer":
                put(43, y + 18, haft(18))
                put(39, y + 12, ".....3\n.....3\n2...242\n33222422kk\n.123242344\n..12242344\n....1212kk\n")
            elif kind == "flail":
                put(43, y + 18, haft(18))
                put(43, y + 15, "121\n232\n.1.1\n....3\n.....1\n.....3")
                put(46, y + 20, MACE)
            elif kind == "hornbow":
                put(37, y + 19, HORN_BOW)
            elif kind == "longbow":
                put(37, y + 14, BOW)
                put(38, y + 8, "nl.\n.nl\n.wnl\n..wn\n..wn\n..wn")
                put(38, y + 46, "..wn\n..wn\n..wn\n.wnl\n.nl\nnl")
            elif kind in ("crossbow", "heavybow", "handbow"):
                put(*{"handbow": (40, y + 27), "crossbow": (34, y + 25), "heavybow": (32, y + 24)}[kind],
                    CROSSBOWS[kind])
            elif kind == "sling":
                put(43, y + 34, "m.n\n" * 9 + "n5n\n667\nmnm")
            elif kind == "torch":
                put(43, y + 20, haft(12))
                flame(put, 42, y + 15, flicker)
            elif kind in ("lamp", "lamp_unlit"):
                put(43, y + 34, "w\nw")
                put(41, y + 36, LAMP if kind == "lamp" else LAMP_UNLIT)
        else:
            if kind in ("sword", "greatsword", "dagger"):
                reach = {"dagger": 3, "sword": 6, "greatsword": 8}[kind]
                put(43, y + 18, "......G\n......O\n......O44" + "3" * reach + "\n"
                    "OwwwwwG2" + "2" * (reach + 2) + "3\n......O" + "3" * (reach + 2) + "\n......O\n......o")
            elif kind in ("spear", "pole"):
                tip = "44333" if kind == "spear" else "2"
                put(38, y + 21, "..................43\n"
                    "LLLLLLLLLLLLLLLLLL" + tip + "\nwwwwwwwwwwwwwwwwww" + "2" * len(tip) + "\n")
            elif kind in ("shortsword", "longsword", "falchion", "estoc"):
                reach = {"shortsword": 3, "longsword": 7, "falchion": 4, "estoc": 7}[kind]
                if kind == "estoc":
                    put(43, y + 20, "......1\n......2\nKkKkKk2" + "3" * (reach + 4) + "4\n......2\n......1")
                elif kind == "falchion":
                    put(43, y + 18, "......1\n......2...." + "3" * reach + "\nOwwwww2222222" + "2" * reach
                        + "3\n......2333333" + "3" * reach + "4\n......2.4444" + "4" * reach + "\n......1.....44444")
                else:
                    put(43, y + 18, "......G\n......O\n......O44" + "3" * reach + "\n"
                        "OwwwwwG2" + "2" * (reach + 2) + "3\n......O" + "3" * (reach + 2) + "\n......O\n......o")
            elif kind in ("pike", "javelin", "staff"):
                tip = {"pike": "222244", "javelin": "22244", "staff": "332"}[kind]
                back = {"pike": 20, "javelin": 12, "staff": 18}[kind]
                put(56 - back, y + 22, "L" * back + tip + "\n" + "w" * back + "1" * (len(tip) - 1))
            elif kind == "hornbow":
                put(41, y + 11, HORN_BOW)
                put(30, y + 21, "FI..........................3\n"
                    ".IILLLLLLLLLLLLLLLLLLLLLLL44332\nFI..........................3")
            elif kind in ("crossbow", "heavybow", "handbow"):
                put(*{"handbow": (43, y + 17), "crossbow": (38, y + 16), "heavybow": (34, y + 15)}[kind],
                    CROSSBOWS[kind])
            elif kind == "sling":
                put(45, y + 9, "............66\n...........6776\n..........nm66m\n........nn..m\n......nn...m\n"
                    "....nn....m\n...n....mm\n..n...mm\n.n..mm\nn.mm\nnm")
            elif kind in ("bow", "longbow"):
                if kind == "longbow":
                    put(42, y, "nl.\n.nl\n.wnl\n..wn\n..wn\n..wn")
                    put(42, y + 38, "..wn\n..wn\n..wn\n.wnl\n.nl\nnl")
                put(41, y + 6, BOW)
                put(30, y + 21, "FI..........................3\n"
                    ".IILLLLLLLLLLLLLLLLLLLLLLL44332\nFI..........................3")
            elif kind == "torch":
                put(44, y + 22, "LLLLLLLLLL\nwwwwwwwwww")
                flame(put, 53, y + 19, flicker)
            elif kind in ("lamp", "lamp_unlit"):
                # The ring meets the knuckles. The glass hangs below them.
                put(45, y + 25, LAMP if kind == "lamp" else LAMP_UNLIT)
            else:
                put(36, y + 22, "L" * 21 + "\n" + "w" * 21)
                if kind == "greataxe":
                    put(50, y + 13, """
                344444444444
                .3333333333
                .1233333321
                ..12222221
                ...122221
                ....1221
                ....1221
                ....1231
                ...223332
                ...13OGO2
                ...13OOO2
                ....1221
                ....1221
                ...122221
                ..12222221
                .1233333321
                334444444444
            """)
                elif kind == "pick":
                    put(53, y + 13, "1\n22\n.32\n.132\n..132\n..132\n..132\n..1332\n..1332\n"
                        "..1322\n..132\n..132\n.132\n.132\n.32\n32\n2")
                elif kind == "halberd":
                    put(48, y + 14, ".....2\n....23\n....3\n...13\n...12\n...12\n..1222\n2211122222344\n..122221\n"
                        "..2333\n.233333\n23333333\n.44444444\n..44444")
                elif kind == "warhammer":
                    put(54, y + 15, "..2\n..32\n..32\n..23\n.1221\n.2222344\n.2442344\n.1221\n.k22k\n.3333\n.4444")
                elif kind == "flail":
                    put(56, y + 20, "3")
                    put(57, y + 17, "1\n3\n1")
                    put(55, y + 12, MACE)
                elif kind == "axe":
                    put(55, y + 17, ".1234\n123444\n12344\n.123")
                elif kind == "mace":
                    put(55, y + 20, MACE)
                elif kind == "maul":
                    put(53, y + 18, MAUL)
                elif kind == "shovel":
                    put(56, y + 19, "1\n12\n1232\n12332\n12332\n1232\n12\n1")
                elif kind == "crowbar":
                    put(56, y + 19, ".1\n2.\n2\n2\n.12")
        put(44 if attack else 41, y + (20 if attack else 30), FIST)
    return draw


HELD = ("sword", "greatsword", "dagger", "spear", "pole", "axe", "greataxe", "mace",
        "maul", "pick", "shovel", "crowbar", "bow", "torch", "lamp", "lamp_unlit", "shortsword", "longsword", "falchion",
        "estoc", "pike", "halberd", "javelin", "warhammer", "flail", "staff", "hornbow", "longbow",
        "handbow", "crossbow", "heavybow", "sling")


# ---- the near hand ------------------------------------------------------

def off(kind):
    def draw(put, x, y, attack, n):
        if kind == "shield":
            put(9 + x, y + 23, SHIELD)
        elif kind == "torch":
            put(13 + x, y + 26, haft(12))
            flame(put, 12 + x, y + 21, n % 2)
        elif kind in ("lamp", "lamp_unlit"):
            put(14 + x, y + 40, "w\nw")
            put(12 + x, y + 42, LAMP if kind == "lamp" else LAMP_UNLIT)
    return draw


def build():
    out = {}

    def keep(name, sheets):
        for side, image in sheets.items():
            out[f"player/{name}_{side}.png"] = image

    for kind, art in ARMOUR.items():
        keep(f"armour_{kind}", sheet(lambda put, x, y, a, n, art=art: put(19 + x, y + 16, art)))
    keep("helm_coif", sheet(lambda put, x, y, a, n: put(x + 22, y + 5, COIF)))
    keep("helm_cap", sheet(lambda put, x, y, a, n: put(x + 25, y + 3, CAP)))
    for kind in HELD:
        keep(f"held_{kind}", sheet(held(kind)))
    for kind in ("shield", "torch", "lamp", "lamp_unlit"):
        keep(f"off_{kind}", sheet(off(kind)))
    return out
