"""Pillar, throne and loose flagstone, drawn over the floor tile.

structures/pillar.png      plain frames: intact, broken (a tile, never highlighted)
structures/throne.png      (plain, highlighted): empty
structures/flagstone.png   (plain, highlighted) pairs: in place, lifted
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
    }
