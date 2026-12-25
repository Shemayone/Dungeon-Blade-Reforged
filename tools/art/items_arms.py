"""The second lot of weapons: horn bow, crossbows, more swords, pole arms
and hafted iron, with bolts and sling stones. 16 px per cell.

The long bow, the great sword and the sling are in items_extra.py."""


def rows(*parts) -> str:
    """Rows of a sprite, each as (row, times) or a row by itself."""
    out = []
    for part in parts:
        row, times = part if isinstance(part, tuple) else (part, 1)
        out += [row] * times
    return "\n".join(out) + "\n"


SHORT_SWORD = rows(
    ".......4",
    "......343",
    "......343",
    ".....23432",
    (".....12432", 13),
    ".....12332",
    "...koOOGOOok",
    "...kkoooookk",
    "......lml", "......nmn", "......lml", "......nmn", "......lml",
    ".....kOGOk", ".....kooOk", "......kkk")

LONG_SWORD = rows(
    ".......4",
    ("......343", 2),
    (".....12432", 34),
    ".....12232",
    "..kk.12232.kk",
    ".kGOkkkkkkkOGk",
    ".kOOOOOGOOOOOk",
    "..kkkkoooookkk",
    ("......lml", 2), "......nmn",
    ("......lml", 2), "......nmn",
    ("......lml", 2), "......nmn",
    ("......lml", 2),
    ".....k232k", "....k23432k", "....k12332k", ".....k112k", "......kkk")

FALCHION = rows(
    "....44",
    "...3443",
    "...23443",
    "...234443",
    "...1233443",
    "....2333443",
    ("....1233343", 3),
    "....1233342",
    ("....1233342", 5),
    (".....123342", 6),
    (".....12342", 7),
    (".....1232", 3),
    "...k22222222k",
    "...k11111112k",
    ("......LWw", 2), "......wLW", ("......LWw", 2), "......wLW", ("......LWw", 2),
    ".....k2332", ".....k1222k", "......kkkk")

ESTOC = rows(
    ".......4",
    (".......4", 5),
    ("......24", 12),
    ("......243", 22),
    (".....1243", 3),
    ("......22", 1),
    "...k22k22k22k",
    "..k2332332332k",
    "...kk222222kk",
    ("......KkK", 1), ("......5K5", 1),
    ("......KkK", 1), ("......5K5", 1),
    ("......KkK", 1), ("......5K5", 1),
    ("......KkK", 1), ("......5K5", 1),
    "......232", ".....23432", ".....12332", "......111")

PIKE = rows(
    ".......4",
    ".......4",
    "......243",
    "......243",
    ".....12432",
    ".....12432",
    "......232",
    "......121",
    ("......121", 5),
    ("......k2k", 1),
    ("......wLW", 14), "......wWW",
    ("......wLW", 14), "......wWW",
    ("......wLW", 13),
    "......121", "......121", ".......2")

JAVELIN = rows(
    ".......4",
    "......343",
    ".....23432",
    ".....12332",
    "......232",
    ("......12", 9),
    ".....k232k",
    ("......LW", 11),
    ("......RE", 1), ("......nm", 6), ("......RE", 1),
    ("......LW", 9),
    "......12", ".......1")

QUARTERSTAFF = rows(
    "......222",
    ("......132", 4),
    "......111",
    ("......wLW", 11), "......wWW",
    ("......wLW", 7),
    ("......lnm", 9),
    ("......wLW", 8), "......wWW",
    ("......wLW", 10),
    "......111",
    ("......132", 4),
    "......222")

WAR_HAMMER = rows(
    ".......2",
    "......343",
    "......242",
    "2.....242.....",
    "322...242kkkk",
    "13332224222344k",
    ".11222242223344",
    "...1111422233342",
    "......242.12332",
    "......242.k111k",
    "......1L1",
    ("......1L1", 9),
    "......111",
    ("......wLW", 14),
    ("......lnm", 7),
    "......wLW", ".....k232k", "......121")

FLAIL = rows(
    "..........2",
    "........4.3.4",
    "........123432",
    ".......12344432",
    "......3123444323",
    ".......12334432",
    "........122332",
    "........4.1.4",
    "..........3",
    ".........1",
    ".........3",
    "........1",
    "........3",
    ".......1",
    ".......3",
    "......k2k",
    ".....k232k",
    ".....k121k",
    ("......wLW", 13),
    "......121",
    ("......wLW", 3),
    ("......lnm", 8),
    "......wLW", ".....k232k", "......kkk")

HALBERD = rows(
    "...............4",
    ("...............4", 4),
    ("..............243", 5),
    "..............1232.......4",
    "..............1232......344",
    "..............1232....23344",
    "..............1232..2333344",
    "....2.........123222333334",
    "...322........1232233333344",
    "..13332.......1232233333344",
    "..123332222222122223333334",
    "...12333333333222223333334",
    ".....111222222122223333334",
    "..........1111123223333334",
    "..............1232233333344",
    "..............1232.23333344",
    "..............1232...233334",
    "..............1232.....23344",
    "..............1232.......344",
    "..............1221.........4",
    ".............k1221k",
    ("..............1LW1", 7),
    ("..............wLW", 12), "..............wWW",
    ("..............wLW", 13),
    "..............121", "..............121", "...............1")

HORN_BOW = """
..kk
.kGOk
..kOmk
...knmk.E
....knmkE
.....knmE
.....EkmmE
.....E.knmk
.....E..kEDk
.....E..kDEk
.....E...knmk
.....E...knmk
.....E...kmlk
.....E..klRlk
.....E..kRRlk
.....E..kRRlk
.....E..klRlk
.....E...kmlk
.....E...knmk
.....E...knmk
.....E..kDEk
.....E..kEDk
.....E.knmk
.....EkmmE
.....knmE
....knmkE
...knmk.E
..kOmk
.kGOk
..kk
"""


def crossbow(w: int, h: int, span: int, bow_y: int, thick: int, stock: int,
             stirrup: bool, crank: bool) -> str:
    """A crossbow seen from above, pointing up. `span` is half the width
    of the bow, `thick` how many pixels deep it is and `stock` how many
    wide the wood is."""
    grid = [["."] * w for _ in range(h)]

    def put(x, y, key):
        if 0 <= x < w and 0 <= y < h:
            grid[y][x] = key

    mid = w // 2
    left = mid - stock // 2
    # The wood, light down the middle where the groove is.
    for y in range(bow_y - 1, h - 1):
        wide = stock + (2 if y > h * 3 // 4 else 0)
        x0 = mid - wide // 2
        for i in range(wide):
            put(x0 + i, y, "w" if i == 0 else "l" if i == wide - 1 else "W" if i != wide // 2 else "L")
        put(x0 - 1, y, "k")
        put(x0 + wide, y, "k")
    for x in range(left - 2, left + stock + 2):
        put(x, h - 1, "k")
    # The string, from the tips back to the nut.
    nut = bow_y + (h - bow_y) // 3
    drop = max(3, span // 3)
    for i in range(span):
        y = bow_y + drop + round((nut - bow_y - drop) * (1 - i / span))
        for x in (mid - i, mid + i):
            put(x, y, "E")
    # The bow, bent back toward the stock.
    for i in range(span + 1):
        y = bow_y + round(drop * (i / span) ** 2)
        for x in (mid - i, mid + i):
            put(x, y - 1, "k")
            for t in range(thick):
                put(x, y + t, "4321"[min(3, t + (1 if thick < 3 else 0))])
            put(x, y + thick, "k")
    # What binds it on.
    for y in range(bow_y - 1, bow_y + thick + 2):
        for i in range(stock + 2):
            put(left - 1 + i, y, "n" if (i + y) % 3 else "m")
    # Nut and trigger plate.
    for x in range(left, left + stock):
        put(x, nut, "2")
        put(x, nut + 1, "4")
        put(x, nut + 2, "1")
    if stirrup:
        for x in range(mid - 3, mid + 4):
            put(x, bow_y - 6, "2")
        for y in range(bow_y - 5, bow_y - 1):
            put(mid - 4, y, "3")
            put(mid + 4, y, "1")
    if crank:
        at = h - 9
        for y in range(at, at + 5):
            for x in range(left - 3, left + stock + 3):
                put(x, y, "1" if y in (at, at + 4) else "3" if (x + y) % 3 else "2")
        for x in range(left + stock + 3, left + stock + 9):
            put(x, at + 2, "2")
        for x in range(left - 9, left - 3):
            put(x, at + 2, "2")
        for y in range(at + 2, at + 7):
            put(left + stock + 9, y, "L")
        for y in range(at - 2, at + 3):
            put(left - 10, y, "L")
    return "\n".join("".join(r) for r in grid) + "\n"


HAND_CROSSBOW = crossbow(32, 32, 12, 5, 2, 4, False, False)
CROSSBOW = crossbow(32, 48, 14, 10, 3, 5, True, False)
HEAVY_CROSSBOW = crossbow(48, 48, 21, 10, 4, 7, True, True)

BOLTS = """
.4...4....4
434.434..434
121.121..121
.L...L....L
.L...L....L
.W...W....W
.L..RRRR..L
.WRRr..rRRW
.L...L....L
.L...L....L
.W...W....W
mLn.mLn..mLn
mLn.mLn..mLn
mWn.mWn..mWn
.k...k....k
"""

SLING_STONES = """
....5665
...678876
...678887
...567776
.....555.5665
..5665..678876
.678876.678887
.678887.567776
.567776..5555
..5555.5665
......678876
......678887
......567776
.......5555
"""

ARMS = {
    "horn_bow": (HORN_BOW, ("same",), (1, 2)),
    "hand_crossbow": (HAND_CROSSBOW, ("same",), (2, 2)),
    "crossbow": (CROSSBOW, ("own", crossbow(26, 30, 11, 6, 2, 4, True, False)), (2, 3)),
    "heavy_crossbow": (HEAVY_CROSSBOW, ("own", crossbow(30, 31, 13, 7, 3, 5, True, False)), (3, 3)),
    "short_sword": (SHORT_SWORD, ("diag", 7, 19), (1, 2)),
    "long_sword": (LONG_SWORD, ("diag", 7, 27), (1, 4)),
    "falchion": (FALCHION, ("diag", 7, 23), (1, 3)),
    "estoc": (ESTOC, ("diag", 7, 27), (1, 4)),
    "pike": (PIKE, ("diag", 7, 28), (1, 4)),
    "halberd": (HALBERD, ("diag", 15, 24), (2, 4)),
    "javelin": (JAVELIN, ("diag", 7, 25), (1, 3)),
    "war_hammer": (WAR_HAMMER, ("diag", 7, 22), (1, 3)),
    "flail": (FLAIL, ("diag", 7, 22), (1, 3)),
    "quarterstaff": (QUARTERSTAFF, ("diag", 7, 28), (1, 4)),
    "bolts": (BOLTS, ("same",), (1, 1)),
    "sling_stones": (SLING_STONES, ("same",), (1, 1)),
}
