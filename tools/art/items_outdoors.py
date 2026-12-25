"""What is lived on in the open country: wood, berries, fish and the rod to
catch them with. 16 px per cell."""

FIREWOOD = """
................
................
..kkk...........
.kmLLkk.....kk..
.kLFEnmkk..kwwk.
.kmEnLmmmkkwWwk.
..kkmmWmmmmWwk..
....kkkmmWmmkk..
..kkkkkkkkmmmmk.
.kInEkWWWWkkkmk.
.kEFnmmmWWWWWkk.
.kInEmWWmmmWWWwk
..kkkkmmWWWmmwwk
.....kkkkkmWWwk.
..kkkkkkkkkkkkk.
.kLnmmkWWWWmmmk.
.kFEnmmWWWWWWWwk
.kLnLmmmmWWmmwwk
..kkkkkWWWWWWwk.
.kmnmkkkkkkkkkk.
.kEFnmWWWWWmmk..
.kmnLmmmWWWWWwk.
..kkkkWWWmmmwwk.
......kkkkkkkk..
.......kEEk.....
........kk......
................
................
................
................
................
................
"""

BERRIES = """
................
.......kk.......
......kQhk......
....kkkQkkk.....
...kqQQkQQhk....
..kQhkbbkkQqk...
..kkbbBbbkrRk...
.kbBbbvbbkRpRk..
.kbvbbbbbkRRrk..
.kbbbkkrrkkkk...
..kkkrRRRkbbk...
.kRRkRpRrkbBbk..
.kRprkRRkkbvbk..
..krrkkkk.kbbk..
...kk......kk...
................
"""

MUSHROOMS = """
................
.....kkkkk......
...kkTTTssk.....
..kTTTTsssTk....
.kTtTTTTTsTTk...
.kttTTTTTTTTk...
..kkkkFEkkkkk...
.....kFEk.kttkk.
.....kFEkkTTsTtk
....kJFEkTTTsTTk
....kJFEEkkFkkk.
....kJFEEkkFEk..
....kFFEekJFEk..
.....kkkkkFEek..
..........kkk...
................
"""

RAW_FISH = """
................
......kkk.......
.....k122k......
....k12332k.....
....k1kZ332k....
....k1k3443k....
...k123344332k..
...k12344R432k..
...kk1234432kk..
...k1123R4321k..
...k1223443k1k..
....k12344332k..
....k12R34432k..
....k12334432k..
....k1223R432k..
....k12234432k..
....k12334432k..
.....k1233432k..
.....k12R4432k..
.....k1223432k..
.....k122343k...
......k12332k...
......k12332k...
.......k1232k...
.......k1232k...
........k122k...
.......k1k232k..
......k12k2332k.
.....k123kk2332k
.....kkkk..kkkkk
................
................
"""

ROAST_FISH = """
................
......kkk.......
.....kwWWk......
....kwWLLWk.....
....kwkFLLWk....
....kwWLsnLk....
...kwWLnnLLWWk..
...kwWkLnkLLWk..
...kkwWLksLWkk..
...kwwkLnLLWwk..
...kwWLknLLkwk..
....kwWLkLLWWk..
....kwkLnkLLWk..
....kwWLnnkLWk..
....kwWkLnLLWk..
....kwWLksLLWk..
....kwkLnkLLWk..
.....kwWLnkLWk..
.....kwWkLLLWk..
.....kwWLkLLWk..
.....kwWLnkLk...
......kwWLLWk...
......kwkLLWk...
.......kwLLWk...
.......kwWLWk...
........kwWWk...
.......kwkWLWk..
......kwWkWLLWk.
.....kwWLkkWLLWk
.....kkkk..kkkkk
................
................
"""

SMOKED_MEAT = """
................
..kkkkkkkkkkkk..
.kEFEkEEFEkEEEk.
..kkkkkkkkkkkk..
..kTtk.kTtk.kk..
..kRTtkkTTtkTtk.
.kTTtkkTRTtkTtk.
.kTRTtkTTtkkRTk.
.kTTTtkTRTtkTTtk
..kTTtkTTTtkTRtk
..kRTtkkTTtkTTtk
..kTTtk.kTRk.kTk
...kTRk.kTtk.kkk
...ktTk..kk.....
....kk..........
................
"""

HONEYCOMB = """
................
.....kkkkk......
...kkFWFWGkk....
..kFGkFGkFGkk...
..kGFWFGFWFGFk..
.kFWFGkFGkFWGk..
.kGkFWFGFWFkGFk.
.kFGFkFWFGFWFGk.
.kEFGFGFkFGFkkk.
..kEGkEGFWGkTTk.
..kkEGFGEGkTttk.
.kTTkkkEGktTkk..
.ktTtTTkkTTk....
..kkttTtTkk.....
....kkkkk.......
................
"""

ROD = "\n".join(
    "." * max(0, 9 - y // 12) + ("kLk" if y % 9 else "kGk") + "." * (16 - max(0, 9 - y // 12) - 3)
    if y < 58 else "................"
    for y in range(2, 66))


def _rod():
    """A pole across the cells with the line hanging from its tip."""
    rows = [list(r) for r in ROD.split("\n")]
    for y in range(3, 44):
        x = 13 if y < 38 else 13 - (y - 38) // 3
        if rows[y][x] == ".":
            rows[y][x] = "e"
    for y, row in ((30, "kRk"), (31, "kFk"), (32, "kFk")):
        for n, c in enumerate(row):
            rows[y][12 + n] = c
    for x, y in ((13, 44), (13, 45), (12, 46), (11, 45)):
        rows[y][x] = "3"
    return "\n".join("".join(r) for r in rows)


def _stake():
    """A pole of ash with the bark on and a point hewn at the top."""
    rows = [["."] * 16 for _ in range(64)]
    for y in range(2, 62):
        wide = min(4, (y - 1) // 3) if y < 14 else 4
        for x in range(8 - wide, 8 + wide):
            k = (x - (8 - wide)) / max(2 * wide - 1, 1)
            hewn = y < 16 - (x % 3)
            if hewn:                          # pale where the adze has been
                rows[y][x] = "L" if k < .3 else "F" if k < .55 else "E" if k < .8 else "n"
            else:
                rows[y][x] = "m" if k < .15 else "W" if k < .5 else "w" if k < .75 else "m"
                if (y * 5 + x * 11) % 17 == 0:
                    rows[y][x] = "m"
    for cy in (27, 44):                       # knots
        for x, y in ((7, cy), (8, cy), (6, cy + 1), (9, cy + 1), (7, cy + 2), (8, cy + 2)):
            rows[y][x] = "m"
        rows[cy + 1][7] = "k"
    return "\n".join("".join(r) for r in outlined(rows))


def outlined(rows):
    out = [r[:] for r in rows]
    for y in range(len(rows)):
        for x in range(16):
            if rows[y][x] == ".":
                near = [(x + a, y + b) for a, b in ((0, 1), (1, 0), (0, -1), (-1, 0))]
                if any(0 <= i < 16 and 0 <= j < len(rows) and rows[j][i] != "." for i, j in near):
                    out[y][x] = "k"
    return out


OUTDOORS = {
    "stake": (_stake(), ("diag", 7, 20), (1, 4)),
    "firewood": (FIREWOOD, ("same",), (1, 2)),
    "berries": (BERRIES, ("same",)),
    "mushrooms": (MUSHROOMS, ("same",)),
    "raw_fish": (RAW_FISH, ("same",), (1, 2)),
    "roast_fish": (ROAST_FISH, ("same",), (1, 2)),
    "smoked_meat": (SMOKED_MEAT, ("same",)),
    "honeycomb": (HONEYCOMB, ("same",)),
    "rod_and_line": (_rod(), ("diag", 7, 20), (1, 4)),
}
