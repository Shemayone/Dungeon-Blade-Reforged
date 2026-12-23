"""Items from the design document's Items and economy tab. 16 px per cell."""

from items_loot import GEM
from items_weapons import BOW, SPEAR


def _lengthen(text: str, row: str, extra: int) -> str:
    """Repeats one shaft row `extra` more times where it first appears."""
    lines = text.strip("\n").splitlines()
    i = lines.index(row)
    return "\n".join(lines[:i] + [row] * extra + lines[i:]) + "\n"


LONG_SPEAR = _lengthen(SPEAR, "......wLW", 16)
LONG_BOW = _lengthen(_lengthen(BOW, "............LWE", 8), "...........LWE", 4)

GREAT_SWORD = """
................................
...............4
..............343
..............343
.............24432
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
............1244321
...........112443211
...........112443211
.............12321
....kk..............kk
...kOOkkkkkkkkkkkkkkOOk
...kGOOOOOOOGOOOOOOOOOk
...kOOkoooooooooooookOOk
....kk......kwk.....kk
.............lml
.............lml
.............lml
.............lml
.............lml
.............lml
.............lml
.............lml
.............lml
.............lml
.............lml
.............lml
.............lml
.............lml
.............wLw
............oOGOo
............oOGOo
.............ooo
"""

SLING = """
................
................
.......nm
.......nm
.......m.n
......m...n
......n...m
.....m.....n
.....n.....m
....m.......n
....n.......m
...kkkk...kkkk
..kn~~~~kk~~~nk
..km~~~~~~~~~mk
...km~~~~~~~mk
....kkmmmmmkk
......kkkkk
.......n
.......m
.......n
.......m
......kmk
......kkk
"""

MEDIUM_SHIELD = """
................................................
................................................
................kkkkkkkkkkkkkkkk
.............kkkWWWWLWWWWWWWWLWWkkk
...........kkWWWWWWWWwWWWWWWWWWWWWkk
..........kWWWLWWWWWWwWWWWWLWWWWWWWWk
.........kWWWWWWWWWWWwWWWWWWWWWWWLWWWk
........kWWWWWWWLWWWWwWWWWWWWWWWWWWWWWk
.......kWLWWWWWWWWWWWwWWWWWWLWWWWWWWWWWk
.......kWWWWWWWWWWWWWwWWWWWWWWWWWWWLWWWk
......kWWWWWWWWLWWWWWwWWWWWWWWWWWWWWWWWWk
......kWWWWWWWWWWWWWWwWWWWWLWWWWWWWWWWWWk
.....kWWWWLWWWWWWWWWWwWWWWWWWWWWWWLWWWWWWk
.....kWWWWWWWWWWWWWWWwWWWWWWWWWWWWWWWWWWWk
.....kWWWWWWWWWWWW2222222WWWWWWWWWWWWWWWWk
.....kWWWWWWWWWWW233333332WWWWWWWLWWWWWWWk
.....kWWLWWWWWWW2334444332WWWWWWWWWWWWWWWk
.....kWWWWWWWWWW2344444432WWWWWWWWWWWWWWWk
.....kWWWWWWWWWW2344444432WWWWWWWWWWWWWWWk
.....kWWWWWWWWWW2334444332WWWWWWWWWWWWWWWk
.....kWWWWWWWWWWW233333332WWWWWWWWWLWWWWWk
.....kWWWWWWWLWWWW2222222WWWWWWWWWWWWWWWWk
.....kWWWWWWWWWWWWWWWwWWWWWWWWWWWWWWWWWWWk
.....kWWWWWWWWWWWWWWWwWWWWWWWLWWWWWWWWWWWk
......kWWWWWWWWWWWWWWwWWWWWWWWWWWWWWWWWWk
......kWWWLWWWWWWWWWWwWWWWWWWWWWWWWLWWWWk
.......kWWWWWWWWWWWWWwWWWWWWWWWWWWWWWWWk
.......kWWWWWWWWLWWWWwWWWWWWWWWWWWWWWWWk
........kWWWWWWWWWWWWwWWWWWWLWWWWWWWWWk
.........kWWWWWWWWWWWwWWWWWWWWWWWWWWWk
..........kWWWWLWWWWWwWWWWWWWWWWWLWWk
...........kkWWWWWWWWwWWWWWWWWWWWWkk
.............kkkWWWWWwWWWWWLWWWkkk
................kkkkkkkkkkkkkkkk
"""

MEDIUM_SHIELD_GROUND = """
......kkkkkkkk
....kkWWWLWWWWkk
...kWWWWWwWWWWLWk
..kWLWWWWwWWWWWWWk
..kWWWWW2222WWWWWk
.kWWWWW233332WWLWWk
.kWWLWW234432WWWWWk
.kWWWWW234432WWWWWk
.kWWWWW233332WWWWWk
..kWWWWW2222WWWLWk
..kWWWWWWwWWWWWWWk
...kWLWWWwWWWWWWk
....kkWWWwWWWWkk
......kkkkkkkk
"""

LARGE_SHIELD = """
................................................................
................................................................
................................................................
.....kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk
....k111111111111111111111111111111111111111111111111111111k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RpRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRpR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRR2222222RRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRR233333332RRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRR23344444332RRRRRRRRRRRRRRRRRRR1k
....k1rrrrrrrrrrrrrrrrrrrrrrr23444444432rrrrrrrrrrrrrrrrrrr1k
....k1EEEEEEEEEEEEEEEEEEEEEEE23444444432EEEEEEEEEEEEEEEEEEE1k
....k1rrrrrrrrrrrrrrrrrrrrrrr23444444432rrrrrrrrrrrrrrrrrrr1k
....k1RRRRRRRRRRRRRRRRRRRRRRR23344444332RRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRR233333332RRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRR2222222RRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k1RpRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRpR1k
....k1RRRRRRRRRRRRRRRRRRRRRRRRRRwkwRRRRRRRRRRRRRRRRRRRRRRRR1k
....k111111111111111111111111111111111111111111111111111111k
.....kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk
"""

# The large shield stands taller than wide when it lies on the floor.
LARGE_SHIELD_GROUND = """
...kkkkkkkkkkkkkk
...k111111111111k
...k1RRRRwkRRRR1k
...k1RRRRwkRRRR1k
...k1RRRRwkRRRR1k
...k1RRR2222RRR1k
...k1rr234432rr1k
...k1EE234432EE1k
...k1rr234432rr1k
...k1RRR2222RRR1k
...k1RRRRwkRRRR1k
...k1RRRRwkRRRR1k
...k1RRRRwkRRRR1k
...k1RRRRwkRRRR1k
...k111111111111k
...kkkkkkkkkkkkkk
"""

GRAPNEL = """
................
................
....2.......2
...12.......21
...1.2..3..2.1
...1.2.343.2.1
....1.22422.1
.....1123211
.......121
.......121
.......121
.......121
.......121
......k232k
......k2k2k
.......kk
.......mn
.......nm
.......mn
......nm
.....mn
.....nm
......mn
.......nm
.......mn
......nm
......mn
.......m
"""

PROBING_POLE = """
................
.......2
......121
......o2o
......wLW
""" + "......wLW\n" * 50 + """......lml
......lml
......wLW
......wLW
......oOo
"""

PLANK = """
................
....kkkkkkkk
....kWLLWWWk
""" + ("....kWLWWWWk\n" * 3 + "....kWWLWWWk\n" * 3 + "....kWWWWwWk\n" + "....kWLWWWWk\n" * 2 + "....k2WWWW2k\n") * 4 + """....kWLWWWWk
....kkkkkkkk
"""

BLOCK_AND_TACKLE = """
................................
................................
.............kkkkkk
............k2O33Ok
............k23443k
.............k22k
............kmmmmk
...........kWLLLWWk
..........kWLkkkkLWk
..........kWLk2kkLWk
..........kWLkkkkLWk
..........kWWLLLLWWk
...........kWWWWWWk
............kmn.mnk
............kn...mk
............km...nk
............kn...mk
............km...nk
............kn...mk
............km...nk
...........kWLLLWWk
..........kWLkkkkLWk
..........kWLk2kkLWk
..........kWLkkkkLWk
..........kWWLLLLWWk
...........kWWWWWWk
.............k22k
.............k23k
............k2k.3k
............k3k.2k
.............k32k
"""

HAND_MIRROR = """
................
................
.....kkkkk
....kOvvXOk
...kOvXXvvOk
...kOXvvvvOk
...kOvvvvbOk
...kOvvvbbOk
....kOvbbOk
.....kkOkk
......kOk
......kok
......kOk
......kok
......kOk
.......k
"""

FLINT_AND_STEEL = """
................
................
................
................
...k111111k
..k12333321k
..k2k....k2k
..k2k....k3k
..k12k..k21k
...kkk..kkk
.........H
........kH.
.......k66k
......k6786k
......k6776k
.......kkkk
"""

CAGED_FINCH = """
................
................
.......kk
......k22k
......k..k
....kkkkkkkk
...kOOOOOOOOk
...kO.O..O.Ok
...kO.O..O.Ok
...kO.OkkO.Ok
...kO.kGGkKOk
...kO.kGGGkOk
...kOkGGkGGkk
...kOkkGGkkOk
...kO.KkkO.Ok
...kO.O..O.Ok
...kOWWWWWWOk
...kOOOOOOOOk
...kO.O..O.Ok
...kO.O..O.Ok
...kOOOOOOOOk
....kkkkkkkk
"""

CANDLE = """
................
................
.......H
......HAH
......aAa
.......k
......kFk
.....kFFEk
.....kFEEk
.....kFEEk
.....kFEEk
.....kFEEk
....kkFEEkk
...k3333332k
....k22222k
.....kkkkk
"""

BEDROLL = """
................................
................................
................................
................................
................................
................................
.....kkkkkkkkkkkkkkkkkkkkkk
....kQQQQkhQQQQQQQQkhQQQQQk
...kQhhQQkhQQhhQQQQkhQhhQQQk
...kQQQQQkmQQQQQQQQkmQQQQQqk
..kkkkkkkkmkkkkkkkkkmkkkkkkqk
..kEeEeEEklEeEeEEeEklEeEeEkqk
..keEEeEekmeEEeEeEekmeEEeEkqk
..kEeEeEEklEeEeEEeEklEeEeEkqk
..kkkkkkkkmkkkkkkkkkmkkkkkkqk
...kQQQQQkmQQQQQQQQkmQQQQQqk
...kQQhhQklQQQQhhQQklQQQhqk
....kqqqqkmqqqqqqqqkmqqqqk
.....kkkkkkkkkkkkkkkkkkkk
"""

# A grey-green cloak rolled round what is left of a woman, tied with cord.
# Her comb is pushed through the knot.
BRIDE_BONES = """
................................
................................
......kkkkkkkkkkkkkkkkkkkkk
.....keSSSSkLkSSSeeSSkLkSSSSk
....kSeeSSSkLkSSSSSSSkLkSSeeSk
...kSSSSSSSklkSSSSSSSklkSSSSS9k
..kEkSSS99SklkS99SSSSklkSS99S9k
..kEEkSSSSSklkkkkkSSSklkSSSSS9k
..kEIkSS999kLkGJGJk99klk99SS99k
..kIik99SSSklkOGOGkSSkLkSS9999k
...kk999999klkGkGkG99klk99999k
....k999999kLkkkkkk99klk9999k
.....kkkkkkkkkkkkkkkkkkkkkkk
................................
"""

BRIDE_BONES_GROUND = """
..kkkkkkkkkkkkkkkk
.keSSkLkSSeSkLkSSk
kEkSSklkSSSSklkSS9k
kEIkSklkGJGkklkS99k
kIik9klkGkGkklk999k
.kk99klk9999klk99k
...kkkkkkkkkkkkkk
"""

BEDROLL_GROUND = """
..kkkkkkkkkkkkkkkk
.kQQQkhQQQQQkhQQQQk
kQhQQklQQhQQklQhQQk
kkkkkkmkkkkkkmkkkkk
kEeEEklEeEeEklEeEkk
kkkkkkmkkkkkkmkkkkk
kQQQQkmQQQQQkmQQQqk
.kqqqklqqqqqklqqqk
..kkkkkkkkkkkkkkk
"""

FLASK_OF_SPIRITS = """
................
................
.......kk
......kLWk
......kmmk
......k33k
.....k2342k
....k~~~~~~k
....k~AAAA~k
....k~AHAA~k
....k~AAAa~k
....k~Aaaa~k
....k~~~~~~k
....k~~~~~~k
.....kkkkkk
"""

SMOKE_POT = """
................
.....7.....
....787..6
...787..676
....7..676
.....8.67
......8A
.....kkHk
....kTTTTk
...kTsTTTTk
..kTsTTTTTTk
..kTsKKKKTtk
..kTTTTTTTtk
...kTTTTTtk
....kkkkkk
"""

GHOST_SALT = """
................
................
......kkkk
.....kmnnmk
......kmmk
....kkXyyXkk
...kxXyZyXXxk
...kXyZyyyXxk
...kXyyyZyXxk
...kxXyyyXXxk
....kxXXXXxk
.....kkkkkk
"""

VELLUM_AND_INK = """
................
.............E
............EF
...........EF
..........EF
..kkkkkkkkFk
.kPPPPPPPPF.k
.kPKKPKKKMPk
.kPPPPPPKMPk
.kPKKKPPPMPk..
.kPPPPPPPPPk.kkk
.kkkkkkkkkkkk1N1k
.............k1N1k
............k1111k
.............kkkk
"""

BURIAL_CLOTH = """
................................
................................
................................
................................
....kkkkkkkkkkkkkkkkkkkkkkkk
....kOFOFOFOFOFOFOFOFOFOFOFk
....kFFFFFFFFFFFFFFFFFFFFFFk
....kOFEEEEEEEEEEEEEEEEEEFOk
....kFFEFFFFFFFFFFFFFFFFEFFk
....kOFEFFFFFFFFFFFFFFFFEFOk
....kFFEFFFFFRRFFFFFFFFFEFFk
....kOFEFFFFRRRRFFFFFFFFEFOk
....kFFEFFFFFRRFFFFFFFFFEFFk
....kOFEFFFFFFFFFFFFFFFFEFOk
....kFFEEEEEEEEEEEEEEEEEEFFk
....kkkkkkkkkkkkkkkkkkkkkkkk
....kFFEEEEEEEEEEEEEEEEEEFFk
....kOFEFFFFFFFFFFFFFFFFEFOk
....kFFEFFFFFFFFFFFFFFFFEFFk
....kOFEEEEEEEEEEEEEEEEEEFOk
....kFFFFFFFFFFFFFFFFFFFFFFk
....kOFOFOFOFOFOFOFOFOFOFOFk
....kkkkkkkkkkkkkkkkkkkkkkkk
"""

BURIAL_CLOTH_GROUND = """
..kkkkkkkkkkkkkkkk
..kOFOFOFOFOFOFOFk
..kFEEEEEEEEEEEEFk
..kFEFFFFRRFFFFEFk
..kFEFFFRRRRFFFEFk
..kFEEEEEEEEEEEEFk
..kkkkkkkkkkkkkkkk
..kFEEEEEEEEEEEEFk
..kOFOFOFOFOFOFOFk
..kkkkkkkkkkkkkkkk
"""

INCENSE_BLOCK = """
................
......8.....
.....878..8
......87.878
.......8..8.
........88
.......8
....kkkkkkkk
...kttTTttttk
..kttTtTTttkk
..kkkkkkkkkttk
..kttTtTTtktkk
..ktTTttTTkkk
..kkkkkkkkkk
"""

CARVED_PANEL = """
................................
................................
...kkkkkkkkkkkkkkkkkkkkkkkkk
...kLLLLLLLLLLLLLLLLLLLLLLLk
...kLwwwwwwwwwwwwwwwwwwwwwLk
...kLwWWWWWWWWWWWWWWWWWWWwLk
...kLwWWWWWWWLLLWWWWWWWWWwLk
...kLwWWWWWWLWWWLWWWWWWWWwLk
...kLwWWWWWWLWWWLWWWWWWWWwLk
...kLwWWWWWWWLLLWWWWWWWWWwLk
...kLwWWWWWLLLLLLLWWWWWWWwLk
...kLwWWWWLWLLLLLWLWWWWWWwLk
...kLwWWWLWWLLLLLWWLWWWWWwLk
...kLwWWWWWWLLLLLWWWWWWWWwLk
...kLwWWWWWWLWWWLWWWWWWWWwLk
...kLwWWWWWWLWWWLWWWWWWWWwLk
...kLwWWWWWLLWWWLLWWWWWWWwLk
...kLwWWWWWWWWWWWWWWWWWWWwLk
...kLwwwwwwwwwwwwwwwwwwwwwLk
...kLLLLLLLLLLLLLLLLLLLLLLLk
...kLwwwwwwwwwwwwwwwwwwwwwLk
...kLwWLWWWWWWWWWWWWWWLWWwLk
...kLwWWLWWWWWLWWWWWWLWWWwLk
...kLwWWWLWWWWLWWWWWLWWWWwLk
...kLwWWWWLWWLLLWWWLWWWWWwLk
...kLwWWWWWLWWLWWWLWWWWWWwLk
...kLwWWWWWWLWLWWLWWWWWWWwLk
...kLwWWWWWWWLLLLWWWWWWWWwLk
...kLwWWWWWWWLLLLWWWWWWWWwLk
...kLwWWWWWWLWLWWLWWWWWWWwLk
...kLwWWWWWLWWLWWWLWWWWWWwLk
...kLwWWWWLWWLLLWWWLWWWWWwLk
...kLwWWWLWWWWLWWWWWLWWWWwLk
...kLwWWLWWWWWLWWWWWWLWWWwLk
...kLwWLWWWWWWWWWWWWWWLWWwLk
...kLwwwwwwwwwwwwwwwwwwwwwLk
...kLLLLLLLLLLLLLLLLLLLLLLLk
...kLwwwwwwwwwwwwwwwwwwwwwLk
...kLwWWWWWWWWWWWWWWWWWWWwLk
...kLwWWLLWWLLWWLLWWLLWWWwLk
...kLwWLWWLLWWLLWWLLWWLWWwLk
...kLwWWLLWWLLWWLLWWLLWWWwLk
...kLwWWWWWWWWWWWWWWWWWWWwLk
...kLwWWWWWLLLLLLLLLWWWWWwLk
...kLwWWWWLWOWWWWWOWLWWWWwLk
...kLwWWWLWWWWWWWWWWWLWWWwLk
...kLwWWWLWWWLLLLLWWWLWWWwLk
...kLwWWWLWWWWWWWWWWWLWWWwLk
...kLwWWWWLWWWWWWWWWLWWWWwLk
...kLwWWWWWLLLLLLLLLWWWWWwLk
...kLwWWWWWWWWWWWWWWWWWWWwLk
...kLwWWLLWWLLWWLLWWLLWWWwLk
...kLwWLWWLLWWLLWWLLWWLWWwLk
...kLwWWLLWWLLWWLLWWLLWWWwLk
...kLwWWWWWWWWWWWWWWWWWWWwLk
...kLwwwwwwwwwwwwwwwwwwwwwLk
...kLLLLLLLLLLLLLLLLLLLLLLLk
...kkkkkkkkkkkkkkkkkkkkkkkkk
"""

CARVED_PANEL_GROUND = """
.....kkkkkkkkkkkkk
.....kLLLLLLLLLLLk
.....kLwWWLLWWWwLk
.....kLwWLWWLWWwLk
.....kLwWWLLWWWwLk
.....kLwWLLLLWWwLk
.....kLwWWLLWWWwLk
.....kLwWLWWLWWwLk
.....kLLLLLLLLLLLk
.....kLwLWWWWLWwLk
.....kLwWLWWLWWwLk
.....kLwWWLLWWWwLk
.....kLwWLWWLWWwLk
.....kLwLWWWWLWwLk
.....kLLLLLLLLLLLk
.....kLwWLLLLWWwLk
.....kLwLWOWOLWwLk
.....kLwWLLLLWWwLk
.....kLLLLLLLLLLLk
.....kkkkkkkkkkkkk
"""

PEARL = """
................
................
................
................
................
......kkkk
.....kJZJIk
....kJZJJIik
....kJJJJIik
....kIJJIiik
.....kiiiik
......kkkk
"""


def _gem(mapping: dict[str, str]) -> str:
    return "".join(mapping.get(ch, ch) for ch in GEM)


JET = _gem({"v": "6", "B": "5", "b": "0"})
GARNET = _gem({"v": "R", "B": "r", "b": "Y"})
AMETHYST = _gem({"v": "V", "B": "U", "b": "u"})
SAPPHIRE = _gem({"v": "v", "B": "B", "b": "b"})
RUBY = _gem({"v": "p", "B": "R", "b": "r"})

# What brews and poisons are made of, and what comes of them.

BOG_HERBS = """
................
................
....h...h..h
...hQh.hQhhQh
...hQhhQQhQQh
....QhQQhQQh
....qQQhQQq
.....qQQQq
......qQq
......EFE
......qQq
.....q.q.q
....q..q..q
"""

SPIDER_GLAND = """
................
................
................
.......kk
......kUUk
.....kUVVUk
....kUVVhVUk
....kUVhhVUk
....kuUVVUUk
....kuUUUUuk
.....kuuuuk
......kkkk
.......g
......g
"""

GRAVE_MOLD = """
................
................
................
....kkkkkkkk
...kEFFFFFFEk
...kEFFggFFEk
...kEFgHgjFEk
...kEFgjggFEk
...kEFFgjFFEk
...kEEEEEEEEk
....kkkkkkkk
"""

SALT = """
................
................
......kkkk
.....kZJJZk
......kEEk
.....kEFFEk
....kEFFFFEk
....kEFJJFEk
....kEFFFFek
....kEEFFeek
.....kkkkkk
"""

WAX = """
................
................
................
................
.....kkkkkkk
....kHHHHHAk
...kHHHHHAAk
...kPPPPPPMk
...kPPPPPMMk
...kMMMMMMMk
....kkkkkkk
"""

WOUNDWORT = """
................
................
......qqq
.....qQQQq.qq
...qqQhhQQqQQq
..qQQhQQhQQhQQq
..qQhQQhQQhQQhq
..qQQhQQhQQhQQq
...qLLLLLLLLLq
...qQhQQhQQhQq
....qQhQQhQQq
.....qQQhQQq
......qqqqq
"""

VERVAIN = """
................
...V...F...V
..VUV.VUV.VUV
...U.V.U.V.U
...q.U.q.U.q
....qq.q.qq
..h..qqqqq..h
...h.qQqQq.h
....hqQqQqh
......LLL
......LEL
.....qQqQq
.....q.q.q
....q..q..q
"""

MONKSHOOD = """
................
................
.........BvB
........bBBBb
.........bqb
.........qQ
......kkkqqk
.....kKwwwwKk
....kKwWWwwwKk
....kwWLWwwwKk
....kKwWwwwKk
.....kKwwwKk
......kKwKk
.....k.kKk.k
........kk
.........k
"""

PINE_RESIN = """
................
................
................
......kkkk
....kkAAAOkk
...kAAHHAAOOk
..kAAHHAAAOOok
.QkAHHAAAAOOok
..QAAAAAAOOoqk
..kQAAAAOOoqok
..koQOOOOoqook
...kooQooqookQ
....kkooqokkQ
.....Qkkkk.Q
"""

WOUND_SALVE = """
................
................
................
....kkkkkkkk
...kHPPPPPPMk
...kPPhQQhPMk
...kkkkkkkkkk
..ksTTTTTTTTtk
..kTsTTTTTTttk
..kTsTTTTTTttk
..kTTsTTTTtttk
...kTTTTTtttk
....kkkkkkkk
"""

CALMING_DRAUGHT = """
................
.......kk
......kmmk
......kwwk
......kXyk
.....kXyXXk
....kXyXXXxk
....kGHGGGOk
....kHGGhGOk
....kGGhGGOk
....kGGqGOOk
....kGGGOOok
.....kOOook
......kkkk
"""

SMALL_POT = """
................
................
................
.....kkkkkk
.....kKKKKk
......kTtk
.....kTTTtk
....kTsTTTtk
....kTsTTTtk
....kTTTTttk
.....kTTttk
......kkkk
"""

BRIGHT_OIL = """
................
................
.......kk
......kLWk
......k33k
.....k3443k
....kHHHHHHk
....kHZHHHAk
....kHHHHAAk
....kHHAAAAk
....kAAAAAok
.....kkkkkk
"""

WEAK_VENOM = """
................
................
................
.......kk
......kmmk
......k33k
......k4hk
......khQk
......khQk
......kQqk
.......kk
"""

STRONG_VENOM = """
................
................
................
.......kk
......kRRk
......k33k
......k4Vk
......kVUk
......kVUk
......kUuk
.......kk
"""

SLEEP_DUST = """
................
................
................
......v..v
.....kkkkk
......kLk
.....kbBbk
....kbBvBbk
....kbBBBbk
....kbbBbbk
.....kkkkk
"""

CROSSBOW_WORKS = """
................................
................................
................................
.............kkkkkk
.............kWWLLk
.............kW44Lk
...........kkkW4LLkkk
.........kk44mmmmmm44kk
........k3422llllll2243k
.......k322kkkW2LLkkk223k
......k32kk..kW2wLk..kk23k
.....k32k....kW2LLk....k23k
....k32k.....kW2LLk.....k23k
...k32k......kW2LLk......k23k
....2OO......kW2LLk......OO2
....k..O.....kW2wLk.....O..k
........OOO..kW2LLk..OOO
...........O.kW2LLk.O
............OkWWLLkO
.............kooook
.............k2222k
.............kWWLLk
.............kWWLLkk
.............kWWLLk2k
.............kWWLLk22k
.............kWWwLkkk
.............kWWLLk
.............kWWLLk
.............kkkkkk
................................
................................
................................
"""

BLACK_JAR = """
................
................
.....kkkkkk
....k6776k6k
....kkkkkkkk
.....k5005k
....k500005k
...k50000005k
...k50000005k
...k500u0005k
...k50uVu005k
...k500u0005k
...k50000005k
...k50000005k
...k50000005k
...k50000000k
...k00000000k
....k000000k
....k000000k
.....kkkkkk
"""

SEAL_STONE = """
................
................
................
.....kkkkkk
....k667766k
...k67788776k
..k6778887766k
..k6777777766k
..k1166666116k
..k6111111166k
..k6666666665k
...k66666655k
....k655555k
.....kkkkkk
"""

FOLDED_LETTER = """
................
................
................
..kkkkkkkkkkkk
..kPPPPPPPPPMk
..kPMPPPPPPMPk
..kPPMPPPPMPPk
..kPPPMrrMPPPk
..kPPPrRprPPPk
..kPPPrRRrPPPk
..kPPMMrrMMPPk
..kPMPPPPPPMPk
..kMPPPPPPPPMk
..kkkkkkkkkkkk
"""

PARTED_ROPE = """
................
................
................
....mmmmm
..mmnnnnnmm
.mnlmmmmmlnm
mnlmn...nmlnm
mnmn.....nmnm
mnmn.....nmnm
mnlmn...nmlnm
.mnlmmmmmlnm
..mmnnnnnmm.l
....mmmmmnmn.l
.........mnm
..........m.l
...........l.
.......mmmm
.....mmnnnnm
....mnlmmmlnm
...mnmn...nmnm
...mnmn...nmnm
....mnlmmmlnm
.....mmnnnnm.l
.......mmmmnm.l
"""

EXTRA = {
    "long_spear": (LONG_SPEAR, ("diag", 7, 28), (1, 5)),
    "great_sword": (GREAT_SWORD, ("diag", 15, 27), (2, 4)),
    "long_bow": (LONG_BOW, ("diag", 12, 27), (1, 4)),
    "sling": (SLING, ("same",), (1, 2)),
    "medium_shield": (MEDIUM_SHIELD, ("own", MEDIUM_SHIELD_GROUND), (3, 3)),
    "large_shield": (LARGE_SHIELD, ("own", LARGE_SHIELD_GROUND), (4, 3)),
    "grapnel": (GRAPNEL, ("same",), (1, 2)),
    "crossbow_mechanism": (CROSSBOW_WORKS, ("same",), (2, 2)),
    "probing_pole": (PROBING_POLE, ("diag", 7, 28), (1, 4)),
    "plank": (PLANK, ("diag", 8, 24), (1, 3)),
    "block_and_tackle": (BLOCK_AND_TACKLE, ("same",), (2, 2)),
    "hand_mirror": (HAND_MIRROR, ("same",)),
    "flint_and_steel": (FLINT_AND_STEEL, ("same",)),
    "caged_finch": (CAGED_FINCH, ("same",), (1, 2)),
    "candle": (CANDLE, ("same",)),
    "bedroll": (BEDROLL, ("own", BEDROLL_GROUND), (2, 2)),
    "rolled_cloak": (BRIDE_BONES, ("own", BRIDE_BONES_GROUND), (2, 1)),
    "flask_of_spirits": (FLASK_OF_SPIRITS, ("same",)),
    "smoke_pot": (SMOKE_POT, ("same",)),
    "ghost_salt": (GHOST_SALT, ("same",)),
    "vellum_and_ink": (VELLUM_AND_INK, ("same",)),
    "burial_cloth": (BURIAL_CLOTH, ("own", BURIAL_CLOTH_GROUND), (2, 2)),
    "incense_block": (INCENSE_BLOCK, ("same",)),
    "carved_panel": (CARVED_PANEL, ("own", CARVED_PANEL_GROUND), (2, 4)),
    "jet": (JET, ("same",)),
    "garnet": (GARNET, ("same",)),
    "pearl": (PEARL, ("same",)),
    "amethyst": (AMETHYST, ("same",)),
    "sapphire": (SAPPHIRE, ("same",)),
    "ruby": (RUBY, ("same",)),
    "bog_herbs": (BOG_HERBS, ("same",)),
    "spider_gland": (SPIDER_GLAND, ("same",)),
    "grave_mold": (GRAVE_MOLD, ("same",)),
    "salt": (SALT, ("same",)),
    "wax": (WAX, ("same",)),
    "small_pot": (SMALL_POT, ("same",)),
    "woundwort": (WOUNDWORT, ("same",)),
    "vervain": (VERVAIN, ("same",)),
    "monkshood": (MONKSHOOD, ("same",)),
    "pine_resin": (PINE_RESIN, ("same",)),
    "wound_salve": (WOUND_SALVE, ("same",)),
    "calming_draught": (CALMING_DRAUGHT, ("same",)),
    "bright_oil": (BRIGHT_OIL, ("same",)),
    "weak_venom": (WEAK_VENOM, ("same",)),
    "strong_venom": (STRONG_VENOM, ("same",)),
    "sleep_dust": (SLEEP_DUST, ("same",)),
    "black_jar": (BLACK_JAR, ("same",), (1, 2)),
    "seal_stone": (SEAL_STONE, ("same",), (1, 1)),
    "folded_letter": (FOLDED_LETTER, ("same",), (1, 1)),
    "parted_rope": (PARTED_ROPE, ("same",), (1, 2)),
}
