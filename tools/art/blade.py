"""The Dungeon Blade: a third of it, the sword as it is each time it is
made again, what of it shows in a looter's fist, and the face in the steel
once somebody is in there. Hild at the forge is the sheet of the smith at
her counter.

The three swords share one cut. Hild's shows where the pieces met, in three
dark seams. The one that was fed is black with a red channel, and its guard
has turned into thorns. The one that talks is pale and has writing down it.
"""

from PIL import Image

import camp_guests
from gear import FIST, held, sheet
from pixel import diagonal, fit, ground_frames, strip
from pixel import Sprite

# ---- in the pack and on the ground --------------------------------------

SEAMED = """
.......4
......343
......343
.....13432
.....13432
.....13432
.....13432
.....13432
.....1K432
.....134K2
.....2232K
.....13432
.....13432
.....13432
.....13432
.....13432
.....13432
.....K3432
.....1K4K2
.....22322
.....13432
.....13432
.....13432
.....13432
.....13432
.....13432
.....134K2
.....1K432
.....2K2K2
.....13432
....1134321
....1134321
.....11211
2k.........k2
.2332222222332
.1221111111221
.....wLw
.....lml
.....wLw
.....lml
.....wLw
.....lml
.....wLw
....13231
....23432
....13231
.....121
"""
HUNGRY = """
.......3
......K1
......KR1
.....KkR1
.....KkR13
.....KkR1
....3KkR1
.....KkR1
.....KkR1
.....KkR13
.....KkR1
.....KkR1
....3KkR1
.....KkR1
.....KkR1
.....KkR13
.....KkR1
.....KkR1
....3KkR1
.....KkR1
.....KkR1
.....KkR13
.....KkR1
.....KkR1
....3KkR1
.....KkR1
.....KkR1
.....KkRR13
....KKkR11
...KKkkRR11
..1.KkRRK..1
.1..KRppR...1
.1KKKRppRKKK1
..11KKRRKK11
.3...KKK...3
.....rKr
.....KrK
.....rKr
.....KrK
.....rKr
.....KrK
.....rKr
....1KRK1
....KRpRK
....1KRK1
.....3K3
"""

SPEAKING = """
.......J
......848
......848
.....78487
.....78487
.....7Q487
.....78487
.....784h7
.....78487
.....7Q487
.....7h487
.....78487
.....784Q7
.....78487
.....7h487
.....78487
.....784Q7
.....784h7
.....78487
.....7Q487
.....78487
.....784h7
.....78487
.....7Q487
.....78487
.....784Q7
.....7h487
.....78487
.....784h7
....7784877
....7784877
.....77877
.q...8Q8...q
.Qq.88Q88.qQ
..QhQ8h8QhQ
...qQQhQQq
.....FeF
.....eFe
.....FeF
.....eFe
.....FeF
.....eFe
.....FeF
.....8Q8
....8QhQ8
.....8Q8
......8
"""

# A third of it: the point is gone and so is the hilt.
PIECE = """
.........4..
...2.4..43..
...14344432.
....1343432.
....134343..
...1343432..
...134K432..
...13K3432..
..1343432...
..134343K...
..1343432...
.134K432....
.13K3432....
..1.343.....
.....3......
"""

SWORDS = {
    "dungeon_blade": SEAMED,
    "hungry_blade": HUNGRY,
    "speaking_blade": SPEAKING,
}

# ---- in the fist --------------------------------------------------------

# How the plain sword of gear.py is re-inked for each of them.
FISTS = {
    "blade": str.maketrans("432GOo", "33243" + "2"),
    "hungry": str.maketrans("4321GOoWw", "2Rr1p21rK"),
    "speaking": str.maketrans("432GOoWw", "J43jhQFI"),
}


def in_fist(kind):
    dye = FISTS[kind]

    def draw(put, x, y, attack, n):
        held("sword")(lambda i, j, art: put(i, j, art if art is FIST else art.translate(dye)),
                      x, y, attack, n)
        if kind == "blade" and not attack:
            for seam in (11, 17, 22):
                put(43, y + seam, "121")
    return draw


# ---- the face in the steel ----------------------------------------------

def _in_the_steel():
    """Radnar's own likeness, as a polished blade gives it back: no colour
    but the metal's and the green of the letters, narrowed, and cut by the
    fuller and the edges of the sword."""
    face = camp_guests.portrait(0).convert("RGBA")
    ramp = [(20, 28, 33), (40, 56, 62), (74, 98, 101), (117, 145, 143),
            (166, 190, 182), (214, 229, 215), (246, 250, 236)]
    out = Image.new("RGBA", (96, 96))
    src, dst = face.load(), out.load()
    left, right = 14, 81
    for y in range(96):
        # The blade narrows to its point above the picture.
        lean = max(0, 10 - y) // 2
        for x in range(left + lean, right - lean + 1):
            # The two bevels bend what they reflect a little apart.
            sx = x + (1 if x < 48 else -1) * (1 if abs(x - 47.5) > 18 else 0)
            r, g, b, a = src[sx, y]
            light = (r * 3 + g * 5 + b * 2) // 10 if a else 12 + (y // 12)
            step = min(6, light * 8 // 256)
            if abs(x - 47.5) < 2 and step < 5:
                step = max(0, step - 1)
            if x in (left + lean, right - lean):
                step = 6
            elif x in (left + lean + 1, right - lean - 1):
                step = 4
            elif x in (left + lean + 2, right - lean - 2):
                step = 1
            # Every stroke of the whetstone shows on what is dark.
            if not a and (x * 2 + y) % 11 == 0:
                step = min(6, step + 1)
            dst[x, y] = (*ramp[step], 255)
    # His eyes keep their colour, and so do the letters beside him.
    for cx in (40, 60):
        for dx, dy, col in ((-1, 0, (255, 255, 240)), (0, 0, (120, 214, 160)),
                            (0, 1, (88, 176, 128)), (-1, 1, (120, 214, 160))):
            dst[cx + dx, 41 + dy] = (*col, 255)
    letters = ("1.1\n111\n1..\n1..", ".1.\n1.1\n.1.\n.1.", "1..\n11.\n1.1\n1..", "111\n.1.\n.11\n.1.",
               "1.1\n.1.\n1.1\n1.1", ".11\n1..\n.1.\n11.")
    for side, x in enumerate((18, 75)):
        for i in range(8):
            art = letters[(i * 5 + side * 2) % len(letters)].split("\n")
            for j, row in enumerate(art):
                for k, on in enumerate(row):
                    if on == "1":
                        dst[x + k, 12 + i * 10 + j] = (112, 190, 142, 255)
    return out


def build():
    out = {"portraits/speaking_blade.png": _in_the_steel()}
    for slug, art in SWORDS.items():
        inv = fit(Sprite.parse(art), 16, 48)
        out[f"items/{slug}_inv.png"] = inv.image
        out[f"items/{slug}.png"] = strip(ground_frames(diagonal(inv, 7, 23)))
    inv = fit(Sprite.parse(PIECE), 16, 16)
    out["items/piece_of_a_blade_inv.png"] = inv.image
    out["items/piece_of_a_blade.png"] = strip(ground_frames(fit(inv, 32, 32)))
    for kind in FISTS:
        for side, image in sheet(in_fist(kind)).items():
            out[f"player/held_{kind}_{side}.png"] = image
    return out
