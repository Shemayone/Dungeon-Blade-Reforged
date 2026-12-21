"""Pillar, throne and loose flagstone, drawn over the floor tile.

structures/pillar.png      plain frames: intact, broken (a tile, never highlighted)
structures/throne.png      (plain, highlighted): empty
structures/flagstone.png   (plain, highlighted) pairs: in place, lifted
structures/vault_seal.png  (plain, highlighted) pairs: shut with an altar cut on it,
                           shut with a closed eye, standing open, shut with three
                           rings, shut and plain
structures/mosaic.png      (plain, highlighted) pairs: its line unfollowed, followed
structures/grave.png       (plain, highlighted): stones heaped over a looter, one
                           set upright at the head
structures/bronze_ear.png  (plain, highlighted): a bronze ear set in a wall, a bowl
                           cut under it
structures/reliquary.png   (plain, highlighted) pairs: shut, open
structures/scales.png      (plain, highlighted) pairs: hanging uneven, level
structures/keepers_seal.png (plain, highlighted) pairs: half set in the mouth, set
                           hard with its closed eye facing out
structures/deep_seal.png   (plain, highlighted) pairs: a black slab over the stair
                           down, cut with a coiled wyrm and a red ring; the same
                           slab split and pushed back off the stair
structures/marked_pillar.png (plain, highlighted) pairs: a pillar of the Wyrm's hall
                           with a red cut ringed round its shaft; the stump left
                           when it is broken
structures/chains.png      (plain, highlighted) pairs: a ring bolted in the rock with
                           two chains hanging from it; the chains struck through
                           and lying on the floor
structures/rite_anchor.png (plain, highlighted) pairs: an iron spike in the floor
                           bound in red cord, a ring of old blood round it; the
                           spike snapped and the cord burnt black
structures/diggers_tip.png (plain, highlighted): a stake driven into the turf with
                           a weathered board nailed across it, chalked over in
                           white scrawl, a chalk arrow under the words
structures/ceiling_prop.png (plain, highlighted) pairs: a black timber post wedged
                           under a cracked lintel; the same post leaning, its
                           wedges knocked half out
structures/slab.png        (plain, highlighted) pairs: a dressed slab dropped into a
                           doorway; the slab hauled up into its slot in the lintel
structures/phylactery.png  (plain, highlighted) pairs: a black jar sealed with lead in
                           a hollow under a lifted flag; the jar broken to shards
"""

from __future__ import annotations

from PIL import Image

from pixel import Sprite, states, strip

PILLAR = """
................................
................................
.........kkkkkkkkkkkkkk
........k88888888888877k
........k77777777777766k
.........kkkkkkkkkkkkkk
..........k8877776665k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k6666666555k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k6666666555k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k8777776665k
.........kkkkkkkkkkkkkk
........k88888888888877k
.......k8777777777777666k
.......k6666666666666555k
........kkkkkkkkkkkkkkkk
"""

PILLAR_BROKEN = """
................................
................................
................................
................................
................................
................................
................................
................................
................................
................................
................................
................................
................................
................................
..............kk...kk
..........kkkk7kkkk6k
..........k8777k7665k
..........k8777776665k
..........k6666666555k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k8777776665k
..........k8777776665k
.........kkkkkkkkkkkkkk...kkk
........k88888888888877k.k776k
.......k8777777777777666kk6665k
.......k6666666666666555k.kkkk
........kkkkkkkkkkkkkkkk
"""

THRONE = """
................................
...........kkkkkkkkkk
..........k8888888887k
..........k8kkkkkkkk7k
..........k8k5RRRRrk7k
..........k8k5RrRRrk7k
..........k8k5RRRRrk7k
..........k8k5RRRRrk7k
..........k8k5RRRrrk7k
.......kkkk8k5RRRRrk7kkkk
......k8887k5RRRRrrk78777k
......k7777kkkkkkkkkk66666k
......k7665k8888888887k665k
......k7665k7777777777k665k
......k7665k7777777777k665k
......k6555kkkkkkkkkkkk555k
......k6555k7777777777k555k
......k6555k6666666666k555k
......kkkkkkkkkkkkkkkkkkkkk
.....k88888888888888888888k
.....k77777777777777777777k
.....k66666666666666666666k
....kkkkkkkkkkkkkkkkkkkkkkkk
...k8888888888888888888888887k
...k6666666666666666666666665k
...kkkkkkkkkkkkkkkkkkkkkkkkkkk
"""

# One flagstone, a finger higher than its neighbours, with a dark seam.
FLAGSTONE = """
................................
................................
................................
................................
................................
................................
................................
.........kkkkkkkkkkkkkkk
.........k88888888888887
.........k87777777777776k
.........k87777767777776k
.........k87777776777776k
.........k87777777777776k
.........k87777777767776k
.........k87767777776776k
.........k87776777777776k
.........k87777777777776k
.........k87777777777776k
.........k87777777777776k
.........k66666666666665k
.........kkkkkkkkkkkkkkkk
..........kkkkkkkkkkkkkkk
"""

# The stone levered up and leant at the back of its hollow.
FLAGSTONE_LIFTED = """
................................
................................
................................
................................
.........kkkkkkkkkkkkkkkk
.........k88888888888887k
.........k77777777777776k
.........k66666666666665k
.........kkkkkkkkkkkkkkkk
.........k00000000000000k
.........k0NNNNNNNNNNNN0k
.........k0NNNNNNNNNNNN0k
.........k0NNNNNNNNNNNN0k
.........k0NNNNNNNNNNNN0k
.........k0NNNNNNNNNNNN0k
.........k0NNNNNNNNNNNN0k
.........k0NNNNNNNNNNNN0k
.........k0NNNNNNNNNNNN0k
.........k0NNNNNNNNNNNN0k
.........k00000000000000k
.........kkkkkkkkkkkkkkkk
"""


GRAVE = """
................................
................................
................................
................................
................................
......kkkkk
.....k88877k
.....k87776k
.....k87776k
.....k8kkk6k
.....k87776k
.....k87766k
.....k77665k
.....k76665k...kkk....kkk
.....k76655k.kk877kkkk776kk
....kk66555kk8777666k87766kkk
...k87kkkkkk87776665k7766k876k
..k8776k877k7766655k87665k7665k
..k7665k7766kkkkkkk8777666kkkk
...kkkk76655k8777k77666555k87k
.....kkkkkkk77666kkkkkkkkk7665k
...........kkkkkk.........kkkk
................................
"""


def _grid() -> list[list[str]]:
    return [["."] * 32 for _ in range(32)]


def _text(grid: list[list[str]]) -> str:
    return "\n" + "\n".join("".join(row) for row in grid) + "\n"


def _box(grid, x0, y0, x1, y1, fill, edge="k"):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            rim = x in (x0, x1) or y in (y0, y1)
            grid[y][x] = edge if rim else fill


def _vault_seal(mark: str) -> str:
    """A door of one stone that fills the doorway, with something cut on it."""
    g = _grid()
    _box(g, 3, 2, 28, 30, "7")
    # Light from above on the top course and the left edge; shade below.
    for x in range(4, 28):
        g[3][x] = "8"
        g[29][x] = "6"
    for y in range(3, 30):
        g[y][4] = "8"
        g[y][27] = "6"
    # The seam of the frame it sits in.
    for y in range(5, 28):
        g[y][6] = "6"
        g[y][25] = "6"
    for x in range(6, 26):
        g[5][x] = "6"
        g[27][x] = "6"
    if mark == "altar":
        # An altar with three gifts in a row.
        for x in range(10, 22):
            g[19][x] = "5"
            g[20][x] = "5"
        for x in (11, 12, 19, 20):
            for y in range(21, 25):
                g[y][x] = "5"
        for x in (11, 15, 19):
            g[16][x] = "5"
            g[17][x] = "5"
            g[17][x + 1] = "5"
            g[18][x] = "5"
            g[18][x + 1] = "5"
    elif mark == "rings":
        # Three rings round a boss, each with its signs as notches.
        for (x0, y0, x1, y1) in ((8, 8, 23, 23), (11, 11, 20, 20), (14, 14, 17, 17)):
            for x in range(x0 + 1, x1):
                g[y0][x] = "5"
                g[y1][x] = "5"
            for y in range(y0 + 1, y1):
                g[y][x0] = "5"
                g[y][x1] = "5"
        for x, y in ((12, 9), (19, 9), (9, 15), (22, 16), (12, 22), (18, 22), (15, 12), (16, 19)):
            g[y][x] = "8"
        g[15][15] = g[15][16] = g[16][15] = g[16][16] = "8"
    elif mark == "plain":
        # Nothing cut on it: it was made to pass for wall.
        for y in (11, 19):
            for x in range(7, 25):
                g[y][x] = "6"
        for x, y0 in ((12, 6), (19, 12), (10, 20), (17, 20)):
            for y in range(y0, min(y0 + 7, 27)):
                g[y][x] = "6"
    else:
        # A closed eye: a lid curving down, with lashes under it.
        lid = [(9, 15), (10, 16), (11, 17), (12, 17), (13, 18), (14, 18), (15, 18), (16, 18),
               (17, 18), (18, 18), (19, 17), (20, 17), (21, 16), (22, 15)]
        for x, y in lid:
            g[y][x] = "5"
            g[y - 1][x] = "8"
        for x in (11, 14, 17, 20):
            g[20][x] = "5"
            g[21][x] = "5"
    return _text(g)


def _vault_open() -> str:
    """The same door swung in: the stone edge-on at one side of the way through."""
    g = _grid()
    _box(g, 3, 2, 8, 30, "6")
    for y in range(3, 30):
        g[y][4] = "8"
        g[y][5] = "7"
    for y in range(3, 30):
        for x in range(9, 13):
            g[y][x] = "0"
    return _text(g)


def _mosaic(followed: bool) -> str:
    """A floor of small stones in knots and waves, with one straight line."""
    g = _grid()
    tones = "eEiIe"
    for y in range(2, 30):
        for x in range(2, 30):
            if x % 3 == 1 or y % 3 == 1:
                g[y][x] = "K"
                continue
            # Waves: the tone runs in bands that bend with x.
            band = (y // 3 + (x // 3) * (x // 3) // 4) % len(tones)
            g[y][x] = tones[band]
    # The line that does not belong: straight, corner to corner.
    for n in range(2, 30):
        for x in (n, n + 1):
            if 2 <= x < 30 and g[n][x] != "K":
                g[n][x] = "O" if followed else "5"
    return _text(g)


def _ellipse(grid, cx, cy, rx, ry, fill):
    for y in range(32):
        for x in range(32):
            if ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1.0:
                grid[y][x] = fill


def _outline(grid):
    """Inks every transparent pixel that touches a drawn one."""
    out = [row[:] for row in grid]
    for y in range(32):
        for x in range(32):
            if grid[y][x] != ".":
                continue
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nx, ny = x + dx, y + dy
                if 0 <= nx < 32 and 0 <= ny < 32 and grid[ny][nx] not in ".k":
                    out[y][x] = "k"
                    break
    return out


def _bronze_ear() -> str:
    """A bronze ear as tall as the tile on a stone face, green where no hand
    has worn it, and a shallow bowl cut in the stone below."""
    g = _grid()
    _box(g, 1, 1, 30, 30, "6")
    for y in range(2, 30):
        for x in range(2, 30):
            if (x * 7 + y * 3) % 11 == 0:
                g[y][x] = "5"
    # The outer rim: a tall oval, cut away at the lower front for the lobe.
    _ellipse(g, 15.5, 11.5, 8.5, 10.0, "%")
    _ellipse(g, 15.0, 11.0, 7.5, 9.0, "&")
    _ellipse(g, 14.0, 10.0, 4.5, 5.5, "*")
    # The hollow and the fold inside it.
    _ellipse(g, 16.0, 12.0, 4.0, 5.0, "%")
    _ellipse(g, 17.0, 12.5, 2.0, 3.0, "k")
    for y in range(5, 12):
        g[y][11] = "*"
    # The lobe, and verdigris in the folds.
    _ellipse(g, 13.0, 20.0, 3.0, 2.5, "&")
    for x, y in ((9, 6), (10, 5), (20, 18), (21, 17), (8, 14), (12, 21), (22, 8)):
        g[y][x] = "Q"
    for x, y in ((9, 7), (21, 16), (8, 15)):
        g[y][x] = "h"
    # The bowl in the stone under it.
    _ellipse(g, 15.5, 26.0, 8.0, 2.5, "5")
    _ellipse(g, 15.5, 25.6, 6.5, 1.6, "k")
    return _text(g)


def _reliquary(open_: bool) -> str:
    """A box of black wood bound in bronze, with a face on its lid."""
    g = _grid()
    _box(g, 5, 15, 26, 27, "w")
    for x in range(6, 26):
        g[18][x] = "&"
        g[24][x] = "&"
    for y in range(16, 27):
        g[y][9] = "&"
        g[y][22] = "&"
    for x in range(6, 26):
        g[26][x] = "K"
    if open_:
        # The lid stands up behind, its inside dark; the box shows its
        # hollow.
        _box(g, 5, 4, 26, 14, "W")
        for x in range(6, 26):
            g[5][x] = "&"
            g[13][x] = "w"
        for y in range(16, 20):
            for x in range(6, 26):
                if x not in (9, 22):
                    g[y][x] = "0" if y > 16 else "K"
    else:
        # The lid, a little wider, and the face with a finger to its lips.
        _box(g, 4, 11, 27, 15, "W")
        for x in range(5, 27):
            g[12][x] = "L"
        _ellipse(g, 15.5, 21.0, 2.5, 2.6, "*")
        g[20][14] = g[20][17] = "%"
        for y in range(19, 24):
            g[y][16] = "%"
    return _text(g)


def _scales(level: bool) -> str:
    """A bronze beam on a stone post: a pan on chains at one end, a cut
    weight at the other. Uneven, the pan hangs high; level, both match."""
    g = _grid()
    # Post and foot.
    _box(g, 14, 10, 17, 27, "7")
    for y in range(11, 27):
        g[y][15] = "8"
    _box(g, 10, 27, 21, 30, "6")
    for x in range(11, 21):
        g[28][x] = "7"
    # The beam: level, or tipped with the weight end down.
    for x in range(3, 29):
        if level:
            y = 9
        else:
            y = 6 + (x - 3) * 6 // 25
        g[y][x] = "&"
        g[y + 1][x] = "%"
    g[9][15] = g[9][16] = "*"
    left = 10 if level else 7
    right = 10 if level else 12
    # Chains to the pan on the left.
    for y in range(left + 1, left + 9):
        g[y][4] = "2"
        g[y][10] = "2"
    for x in range(2, 13):
        g[left + 9][x] = "&"
        g[left + 10][x] = "%"
    g[left + 9][2] = g[left + 9][12] = "*"
    # The weight on the right, its marks cut in.
    _box(g, 24, right + 2, 28, right + 7, "&")
    g[right + 3][25] = g[right + 3][27] = "%"
    g[right + 5][26] = "%"
    for y in range(right + 1, right + 3):
        g[y][26] = "2"
    return _text(g)


def _keepers_seal(set_: bool) -> str:
    """A Sealkeepers' round stone in a mound's mouth, cut with a closed eye.
    Half set, it leans in a ring of turned earth."""
    g = _grid()
    # Turned earth round the mouth.
    _ellipse(g, 16, 22, 14, 7, "w" if set_ else "l")
    cy = 15 if set_ else 17
    _ellipse(g, 16, cy, 11, 11, "6")
    _ellipse(g, 14, cy - 2, 8, 8, "7")
    _ellipse(g, 13, cy - 4, 4, 3, "8")
    # The closed eye: a lid's curve and its lashes.
    for x in range(9, 24):
        dy = int(((x - 16) / 7.5) ** 2 * 3)
        g[cy + 1 - (3 - dy)][x] = "1"
    for x in (11, 14, 18, 21):
        g[cy + 2 - (3 - int(((x - 16) / 7.5) ** 2 * 3))][x] = "1"
    if not set_:
        # Not yet home: a gap of dark on one side.
        for y in range(cy - 6, cy + 8):
            g[y][27] = "k"
            g[y][26] = "5"
    return _text(_outline(g))


def _deep_seal(broken: bool) -> str:
    """The slab over the stair to the deep: black stone, a coiled wyrm cut
    in it and a ring of old red. Broken, it lies in two halves off the dark
    of the stair."""
    g = _grid()
    # The stair under it: dark steps going down.
    for i, y in enumerate(range(6, 27, 4)):
        _box(g, 6 + i, y, 25 - i, y + 3, "0" if i % 2 else "5")
    if broken:
        # Two halves shoved apart, each tipped on the steps' edge.
        _box(g, 1, 4, 11, 27, "1")
        _box(g, 20, 5, 30, 28, "1")
        for y in range(6, 26):
            g[y][11] = "k"
            g[y + 1][20] = "k"
        for y in (9, 15, 21):
            g[y][4] = "r"
            g[y][26] = "r"
        return _text(_outline(g))
    _box(g, 3, 4, 28, 27, "1")
    _box(g, 4, 5, 27, 26, "0", edge="5")
    # A ring of old red round the cut.
    for t in range(0, 360, 6):
        import math

        x = int(round(16 + 10 * math.cos(math.radians(t))))
        y = int(round(15.5 + 9 * math.sin(math.radians(t))))
        g[y][x] = "r"
    # The wyrm, coiled: a body in a spiral with a head at its heart.
    for t in range(0, 600, 12):
        import math

        rad = 7.5 - t / 100
        x = int(round(16 + rad * math.cos(math.radians(t))))
        y = int(round(15.5 + rad * 0.9 * math.sin(math.radians(t))))
        g[y][x] = "6"
    g[15][16] = "p"
    g[15][17] = "p"
    return _text(_outline(g))


def _marked_pillar(broken: bool) -> str:
    """A pillar of the hall with the keepers' red cut ringed round it; or
    the stump of it, rubble at its foot."""
    rows = [list(r.ljust(32, ".")) for r in (PILLAR_BROKEN if broken else PILLAR).strip("\n").split("\n")]
    marks = (17, 18, 19) if broken else (12, 13, 19, 20)
    for y in marks:
        for x in range(11, 21):
            if rows[y][x] in "5678":
                rows[y][x] = "r"
    if broken:
        # Stones of it lying about.
        for x, y in ((4, 27), (5, 27), (25, 25), (26, 25), (27, 28)):
            rows[y][x] = "6"
    return _text(rows)


def _rite_anchor(broken: bool) -> str:
    """An iron spike driven into the floor and bound in red cord, in a
    ring of old blood; broken, the spike is snapped and the cord black."""
    import math

    g = _grid()
    for t in range(0, 360, 8):
        x = int(round(16 + 11 * math.cos(math.radians(t))))
        y = int(round(20 + 6 * math.sin(math.radians(t))))
        g[y][x] = "k" if broken else "r"
    top = 14 if broken else 5
    _box(g, 14, top, 17, 22, "5", edge="k")
    for y in range(top + 1, 22):
        g[y][15] = "6"
    if broken:
        # The snapped head lies beside it.
        _box(g, 20, 17, 25, 19, "5", edge="k")
    cord = "k" if broken else "r"
    for y in range(top + 3, 21, 3):
        for x in range(14, 18):
            g[y][x] = cord
    return _text(_outline(g))


def _chains(struck: bool) -> str:
    """A ring bolted in the rock with two chains hanging from it to the
    floor; struck, the chains lie broken on the floor."""
    g = _grid()
    for t in range(0, 360, 30):
        import math

        x = int(round(16 + 2.5 * math.cos(math.radians(t))))
        y = int(round(4 + 2.5 * math.sin(math.radians(t))))
        g[y][x] = "6"
    g[4][16] = "k"
    if struck:
        for i, x in enumerate(range(6, 13)):
            g[27 + (i % 2)][x] = "6" if i % 2 else "5"
        for i, x in enumerate(range(19, 27)):
            g[26 + (i % 2)][x] = "6" if i % 2 else "5"
        g[7][15] = "5"
        g[8][15] = "6"
        return _text(_outline(g))
    for i, y in enumerate(range(7, 26)):
        g[y][13 - i // 6] = "6" if i % 2 else "5"
        g[y][18 + i // 6] = "6" if i % 2 else "5"
    return _text(_outline(g))


def _diggers_tip() -> str:
    """A stake in the turf, a board nailed across it, chalked over."""
    g = _grid()
    # The stake, from under the board to the ground, its tip driven in.
    for y in range(17, 29):
        g[y][15] = "W"
        g[y][16] = "w"
    g[29][15] = "w"
    # A tuft of turf where it goes in.
    for x, y in ((12, 28), (13, 27), (18, 28), (19, 27), (14, 29), (17, 29)):
        g[y][x] = "Q"
    # The board, a little crooked: one end a pixel higher.
    for x in range(6, 26):
        top = 6 if x < 16 else 7
        for y in range(top, top + 11):
            g[y][x] = "m" if (y + x) % 7 else "l"
        g[top][x] = "n"
        g[top + 10][x] = "l"
    # Nails.
    g[8][8] = "6"
    g[9][23] = "6"
    # Chalk: three scrawled lines and an arrow.
    for x in range(8, 22, 1):
        if x % 4 != 3:
            g[9][x] = "F"
    for x in range(9, 24):
        if x % 5 != 0:
            g[11][x] = "F"
    for x in range(8, 18):
        if x % 3 != 2:
            g[13][x] = "E"
    for x in range(18, 23):
        g[14][x] = "F"
    g[13][22] = "F"
    g[15][22] = "F"
    g[12][21] = "E"
    g[16][21] = "E"
    return _text(_outline(g))


def _ceiling_prop(leaning: bool) -> str:
    """A post wedged under a cracked lintel; leaning once worked at."""
    g = _grid()
    # The lintel across the top, and the crack through it.
    _box(g, 1, 1, 30, 5, "7")
    for x in range(2, 30):
        g[2][x] = "8"
        g[4][x] = "6"
    for y, x in ((1, 15), (2, 15), (2, 16), (3, 16), (4, 15), (5, 15)):
        g[y][x] = "k"
    # The post, three lengths that shift right as it leans.
    for n, y0 in enumerate((6, 13, 20)):
        dx = n * 2 if leaning else 0
        for y in range(y0, y0 + 7):
            for x in range(13 + dx, 19 + dx):
                g[y][x] = "W"
            g[y][13 + dx] = "L"
            g[y][18 + dx] = "w"
        g[y0][13 + dx] = g[y0][18 + dx] = "k"
    # Wedges at the foot, and the floor it stands on.
    foot = 4 if leaning else 0
    for x in range(10 + foot, 22 + foot):
        g[27][x] = "w"
    g[26][10 + foot] = g[26][21 + foot] = "w"
    for x in range(8, 25):
        g[28][x] = "6"
    if leaning:
        # Grit coming down from the crack.
        for x, y in ((14, 8), (16, 11), (15, 15), (17, 19), (14, 23)):
            g[y][x] = "8"
    return _text(_outline(g))


def _slab(up: bool) -> str:
    """A dressed slab dropped into a doorway; or drawn up into the lintel."""
    g = _grid()
    if up:
        _box(g, 1, 0, 30, 5, "7")
        for x in range(2, 30):
            g[1][x] = "8"
            g[4][x] = "6"
        for x in range(1, 31):
            g[6][x] = "5"
        return _text(g)
    _box(g, 1, 0, 30, 31, "7")
    for x in range(2, 30):
        g[1][x] = "8"
        g[2][x] = "8"
        g[28][x] = "6"
        g[29][x] = "6"
        g[30][x] = "5"
    for y in range(1, 31):
        g[y][2] = "8"
        g[y][29] = "6"
    # Tool marks across its face.
    for x0, y, w in ((5, 9, 10), (15, 14, 11), (7, 20, 9), (17, 24, 8)):
        for x in range(x0, x0 + w):
            g[y][x] = "6"
    # The iron ring it was lowered by.
    _box(g, 13, 3, 18, 7, "1", "1")
    g[5][15] = g[5][16] = "7"
    g[4][15] = g[4][16] = "2"
    return _text(g)


def _phylactery(broken: bool) -> str:
    """A black jar in a hollow under a lifted flag; or its shards."""
    g = _grid()
    # The flag that lay over the hollow, leaning at its top edge.
    _box(g, 2, 2, 29, 6, "7")
    for x in range(3, 29):
        g[3][x] = "8"
    # The hollow.
    _box(g, 4, 7, 27, 28, "5", "k")
    for x in range(5, 27):
        g[8][x] = "N"
    if broken:
        for x0, y0, w, h in ((8, 16, 5, 3), (15, 14, 4, 5), (20, 18, 5, 3), (12, 22, 6, 2)):
            for y in range(y0, y0 + h):
                for x in range(x0, x0 + w):
                    g[y][x] = "u"
            for x in range(x0, x0 + w):
                g[y0][x] = "U"
        # The stain where what was in it ran out.
        for x in range(9, 23):
            g[25][x] = "Y"
        return _text(g)
    # Belly, shoulder, neck and the lead seal.
    _ellipse(g, 15.5, 20.0, 6.5, 6.5, "N")
    _ellipse(g, 13.5, 18.0, 1.6, 3.2, "1")
    for y in range(11, 15):
        for x in range(13, 19):
            g[y][x] = "N"
    for x in range(12, 20):
        g[10][x] = "3"
        g[11][x] = "2"
    # A gleam down its side, and the cold off it.
    for y in range(16, 23):
        g[y][21] = "u"
    for x, y in ((22, 11), (23, 9), (9, 12), (8, 10)):
        g[y][x] = "z"
    return _text(_outline(g))


def _outline_rows(text: str) -> list[list[str]]:
    rows = [list(r) for r in text.strip("\n").split("\n")]
    return _outline(rows)


def _tile(text: str) -> Sprite:
    s = Sprite.parse(text)
    return s.on_canvas(32, 32, 0, 0)


def build() -> dict[str, Image.Image]:
    pillar = [_tile(PILLAR).with_shadow(2, 1), _tile(PILLAR_BROKEN).with_shadow(2, 1)]
    t = _tile(THRONE)
    throne = [t.with_shadow(2, 1), states([t])[1].with_shadow(2, 1)]
    flag = states([_tile(FLAGSTONE), _tile(FLAGSTONE_LIFTED)])
    return {
        "structures/pillar.png": strip(pillar),
        "structures/throne.png": strip(throne),
        "structures/flagstone.png": strip(flag),
        "structures/vault_seal.png": strip(
            states(
                [
                    _tile(_vault_seal("altar")),
                    _tile(_vault_seal("eye")),
                    _tile(_vault_open()),
                    _tile(_vault_seal("rings")),
                    _tile(_vault_seal("plain")),
                ]
            )
        ),
        "structures/grave.png": strip(states([_tile(GRAVE)])),
        "structures/bronze_ear.png": strip(states([_tile(_bronze_ear())])),
        "structures/reliquary.png": strip(
            states([_tile(_text(_outline_rows(_reliquary(False)))), _tile(_text(_outline_rows(_reliquary(True))))])
        ),
        "structures/scales.png": strip(
            states([_tile(_text(_outline_rows(_scales(False)))), _tile(_text(_outline_rows(_scales(True))))])
        ),
        "structures/mosaic.png": strip(states([_tile(_mosaic(False)), _tile(_mosaic(True))])),
        "structures/keepers_seal.png": strip(
            states([_tile(_keepers_seal(False)), _tile(_keepers_seal(True))])
        ),
        "structures/deep_seal.png": strip(
            states([_tile(_deep_seal(False)), _tile(_deep_seal(True))])
        ),
        "structures/marked_pillar.png": strip(
            states([_tile(_marked_pillar(False)).with_shadow(2, 1), _tile(_marked_pillar(True)).with_shadow(2, 1)])
        ),
        "structures/chains.png": strip(states([_tile(_chains(False)), _tile(_chains(True))])),
        "structures/rite_anchor.png": strip(
            states([_tile(_rite_anchor(False)), _tile(_rite_anchor(True))])
        ),
        "structures/diggers_tip.png": strip(states([_tile(_diggers_tip()).with_shadow(2, 1)])),
        "structures/ceiling_prop.png": strip(
            states([_tile(_ceiling_prop(False)), _tile(_ceiling_prop(True))])
        ),
        "structures/slab.png": strip(states([_tile(_slab(False)), _tile(_slab(True))])),
        "structures/phylactery.png": strip(
            states([_tile(_phylactery(False)), _tile(_phylactery(True))])
        ),
    }
