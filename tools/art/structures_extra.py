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
        "structures/mosaic.png": strip(states([_tile(_mosaic(False)), _tile(_mosaic(True))])),
    }
