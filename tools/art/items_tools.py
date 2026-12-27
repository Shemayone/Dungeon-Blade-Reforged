"""Tools, light, supplies and brews. 16 pixels per grid cell."""

HANDAXE = """
................
................
................
.........1
........134
.....o.1234
....oWo2344
....wLW1344
....wLW.234
....wLW..13
....wLW...1
....wLW
....wLW
....wLW
....wLW
....wLW
....lml
....lml
....lml
....lml
....wLW
....wLW
....oOo
.....o
"""

PICKAXE = """
................
................
.1............1
.12..........21
..12........231
..1232.....2341
...12332o23441
....1234o3441
.....1o2442o
......wL3Ww
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......lml
......lml
......lml
......lml
......lml
......lml
......wLW
......wLW
......wLW
......oOo
.......o
"""

SHOVEL = """
................
................
......kkk
.....kLWLk
.....kLLWk
......lml
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......wLW
......oOo
....1o222o1
...123444321
...123444321
...123444321
...123444321
...123444321
...123444321
...123444321
...123444321
...123444321
...123444321
...123444321
....1234321
....1234321
.....12321
......121
"""

SCROLL = """
................
................
................
.LwL........LwL
.lPMPPPPPPPPPMl.
.LPMPKKPKPKKPML
.lPMPPPPPPPPPMl
.LPMPKKKPKKPPML
.lPMPPPPPPPPPMl
.LPMPKPKKKPKPML
.lPMPPPPPPPPPMl
.LPMPPPPPPPPrMl
.lPMPPPPPPPrRrL
.LwL......rRr
...........r
"""

# Brass corner plates, a clasp and a ribbon marker. Keep the seal on
# each binding legible in silhouette as well as by dye.
def spellbook(dye, seal):
    cover = """
.kkkkkkkkkkkkkk
kOGOkBBvvvvvOGGk
kGObkbbbbbbbbOGk
kOBbkBOOOOOOBbOk
kvBbkBobbbboBbbk
kBBbkBbbbbbbbBbk
kBBbkBbbbbbbbBbk
kbbbkBbbbbbbbBbk
koGokBbbbbbbbBok
kOookBbbbbbbbOGk
kbbbkBbbbbbbbBok
kBBbkBbbbbbbbBbk
kBBbkBbbbbbbbBbk
kvBbkBobbbboBbbk
kOBbkBOOOOOOBbOk
kGObkbbbbbbbbOGk
kOookbbbbbbbOOOk
kbkkkkkkkkkkkkkk
kkIJJJJJJRRJIIk
kkMMPMPMPRRMPMk
.kbbbbbbbRRbbbk
..kkkkkkkRRkkkk
.........RR
.........R
"""
    rows = [list(row) for row in cover.strip().translate(str.maketrans("bBv", dye)).splitlines()]
    for y, line in enumerate(seal.strip().splitlines(), 5):
        for x, pixel in enumerate(line, 6):
            if pixel != ".":
                rows[y][x] = pixel
    return "\n".join("".join(row) for row in rows), ("same",), (1, 2)


ARCANE_BOOK = spellbook("bBv", """
...G...
.v.O.v.
..vGv..
GOJGJOG
..vGv..
.v.O.v.
...G...
""")
BLOOD_BOOK = spellbook("YrR", """
...G...
..GpG..
..GpG..
.GJppG.
.GppRG.
.GpRrG.
..GGG..
""")
NECROMANCY_BOOK = spellbook("0qQ", """
..III..
.IJJJJ.
IJJJJJI
IkkikkI
IhIkIhI
..IJI..
..iIi..
""")

SPELL_SCROLL = """
.....G........G
....kOk......kOk
..kkJFFFFFJJJIMk
.kMIIPPPPPPPIMkk
.kPIKUKKKPKPIMk
.kPIPPPPUPPPIMk
.kPIKUKPPKKPIMk
.kPIPPPPPPPPIKk
.kPIKKPPuuuuIMk
.kPIPPuUVVVUuMk
kkIIIIuVUGUVuIk
kGOMPPuUVVVUuOk
.kOkkkkUuuUukk
.......U..uU
......u....U
"""

OIL_LAMP = """
................
................
................
................
.........H
........HAH
........aAa
........ka
....OOOOOOO
..oOGGOOOOOOk
.oOGOOOOOOOOOk
oOOOOOOOOOOOOk
.oOOOOOOOOOOok
..ooooooooook
....oOOOOo
...oooooooo
"""

OIL_FLASK = """
................
................
.......ww
.......LW
......kmmk
......k33k
.....k3443k
....k234432k
....k2344332k
...k23443332k
...k23333331k
...k2nnnnnn1k
...k2nnnnnn1k
...k23333321k
....k122221k
.....kkkkkk
"""

ROPE = """
................
................
................
.....mmmmmm
...mmnnnnnnmm
..mnlmmmmmmlnm
.mnlmnnnnnnmlnm
.mnmnlmmmmlnmnm
mnmnlm....mlnmnm
mnmnm......mnmnm
mnmnm......mnmnm
mnmnlm....mlnmnm
.mnmnlmmmmlnmnm
.mnlmnnnnnnmlnm
..mnlmmmmmmlnm
...mmnnnnnnmm
.....mmmmmmnm
..........mnm
...........mnm
............mnm
.............mn
.............ml
..............m
"""

CROWBAR = """
................
................
.........11
........1221
.......1232
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......121
.......1211
.......12321
........1231
..........1
"""

CHALK = """
................
................
................
................
................
................
..........FE
........FFFEe
......FFFFEe
....FFFFFEe
...FFFFEEe
...EEEEee
....eee
................
................
................
"""

ALARM_LINE = """
................
................
................
....EEEEEEE
...EeeeeeeeE
..Ee.EEEEE.eE
..Ee.EeeeE.eE
..Ee.Ee.eE.eE
..Ee.EeeeE.eE
..Ee.EEEEE.eE
...EeeeeeeeE..G
....EEEEEEE..OGO
...........E.oOo
..........E...o
.........E
"""

SPIKES = """
................
................
.............1
...........123
.....1....123
....123..123
...123..123.1
..123..123.123
..23..123.123
.....123.123
....123.123
....23.123
......123
......23
................
"""

ARROWS = """
................
.......E.E.E
.......EEEEE
......E.EeE.E
......EEeEeEE
.......eEeEe
.......LLLLL
.......lmmml
......lnnnnnl
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
......lnmmmml
.......lllll
"""

KEY = """
................
................
................
................
....kooook
...kOGGGOOk
...kOo..oOk
...kOo..oOkoooooooook
...kOGGGOOOOOGOOOOOOk
....kooookooooooOoOok
..............ko.ko
"""

RATIONS = """
................
................
................
...kkkkkkkkkk
..kEFFEEEFFEEk
..kEEEeEEEeEEk
..kmmmmmmmmmmk
..kEEEeEEEEeEk
..kEFFEEEFFEEk
..kkkkkkkkkkkk
....kTTTsTk
...kTsTTTTTk
...kTTTTsTTk
....kkkkkkk
"""

WATERSKIN = """
................
................
......kk
......wL
.....kmmk
....kmnnmk
...kmnnnnmk
..kmnnnnnnmk
..kmnnnnnnmk
..kmnnnnnnmk
..kmnnnnnmmk
..kmmnnnnmmk
...kmmmmmmk
....kkkkkk
"""

# The keeper ties a yellow cord round a skin of beer.
BEER_SKIN = """
................
................
......kk
......wL
.....kGGOk
....kmnnGOk
...kmnnnnOGk
..kmnnnnnGkOk
..kmnnnnnnmk
..kmnnnnnnmk
..kmnnnnnmmk
..kmmnnnnmmk
...kmmmmmmk
....kkkkkk
"""

# The same skin with a strip of red cloth tied to the neck, dark where
# the blood has come through the seam.
BLOOD_SKIN = """
................
................
......kk
......wL
.....kRRrk
....kmnnRRk
...kmnnnrRrk
..kmnnnnnkRk
..kmnnnnnnmk
..kmnnrnnnmk
..kmnrrrnmmk
..kmmrrrmmmk
...kmrrmmmk
....kkkkkk
"""

# Slack and crusted, the stopper hanging on its string.
FOUL_SKIN = """
................
................
.......kk
......krrk
.....krIIrk
....kmnIImk
...kmnnnnmwk
..kmmnnnnnmk
..kmknnnkmmk
..kmmkknkmmk
...kmmmmmmk
....kkkkkk
"""

# The silver goblet it is once it has been emptied, with the blood
# standing a hair above the rim and one run of it down the side.
BURIAL_CUP = """
................
................
.....kkkkkk
...kkRRRRRRkk
..kRRppRRRRRRk
..krRRRRRRRRrk
...k4rrrrrr4k
...k2333R332k
...k2334R332k
...k2333r332k
....k233R32k
....k233332k
.....k2332k
......k32k
......k32k
......k32k
......k32k
......k32k
.....k2332k
....k233332k
....kkkkkkkk
"""

BURIAL_CUP_GROUND = """
...kkkkkk...
.kkRRRRRRkk.
kRRppRRRRRRk
krRRRRRRRRrk
.k4rrrrrr4k.
.k2333R332k.
.k2334R332k.
..k233r32k..
..k233332k..
...k2332k...
....k32k....
....k32k....
....k32k....
...k2332k...
..k233332k..
..kkkkkkkk..
"""

MUG_BODY = """
.k13433221kkkkk.
.kLLWLWLWwkLLWwk
.kLsWLWLWwk..kWk
.kLLWLWLWwk..kWk
.kLLWLWLWwk..kWk
.kLLWLWLWwk.LWwk
.k13433221kWWwk.
.kWLwWwWwwkkkk..
..kkkkkkkk......
................
"""

WOODEN_MUG = """
................
.....kkk........
...kkZZFkkk.....
..kFZZFZZFFk....
.kZFFFEFFFek....
.kFEGGEEOok.....
""" + MUG_BODY

EMPTY_MUG = """
................
................
................
...kkkkkkk......
..kLLWwwWWk.....
.kWwkkkkkWk.....
""" + MUG_BODY

HEALING_DRAUGHT = """
................
................
.......kk
......kmmk
......k33k
......k34k
.....k3443k
....k344443k
....kRpppRRk
....kRppRRRk
....kRRRRRrk
....kRRRRrrk
.....krrrrk
......kkkk
"""

ANTIDOTE = """
................
................
......kkk
.....krRRk
.....krRRk
......kkk
......k3k
......k4k
.....k343k
.....kQhQk
.....kQhQk
.....kQhQk
.....kQQqk
.....kQQqk
.....kqqqk
......kkk
"""

FIRE_POT = """
................
................
.......PA
......PMH
......kak
.....kTTTk
....kTssTTk
...kTsTTTTTk
...kTsTTTTTk
...kTTTTTTtk
...kTTTTTttk
....kTTTttk
.....kkkkk
"""

LOCKPICKS = """
................
................
................
.........3
........343.3
.......343.34
......343.343
.....343.343
....33..343
...2...343
..mmk.333
..nmmk3
...nmmk
....nm
"""

SACK = """
................
................
................
................
................
.......mmm
......mnl
.......mm
.....mmmmm
....mnnnnnm
...mnnnnnnnm
..mnnnnnnnnnm
..mnnnnnnnnnm
..mnnnnnnnnlm
..mnnnnnnnllm
...mlnnnnllm
....mmmmmmm
"""

PACK = """
................................
................................
................................
.........kkkkkkkkkkkkkk
........kmmmmmmmmmmmmmmk
.......kmnnnnnnnnnnnnnnmk
.......kmnnnnnnnnnnnnnnmk
.......kmmmmmmmmmmmmmmmmk
.......kllllloOlllllllllk
.......kmnnnnoOnnnnnnnnmk
......kkmnnnnnnnnnnnnnnmkk
.....kmkmnnnnnnnnnnnnnnmkmk
.....kmkmnnnnnnnnnnnnnnmkmk
.....kmkmnnnnnnnnnnnnnnmkmk
.....kmkmnnnnnnnnnnnnnnmkmk
.....kmkmnnnnnnnnnnnnnnmkmk
.....kmkmnnnnnnnnnnnnnnmkmk
.....kmkmnnnnnnnnnnnnnnmkmk
.....kmkmnnnnnnnnnnnnnnmkmk
.....kmkmnnnnnnnnnnnnnnmkmk
.....kmkmmmmmmmmmmmmmmmmkmk
......kkllllllllllllllllkk
.......kllllllllllllllllk
........kkkkkkkkkkkkkkkk
"""

PACK_GROUND = """
.....kkkkkkkkkk
....kmnnnnnnnnmk
....kmmmmmmmmmmk
....klllloOllllk
...kkmnnnoOnnnmkk
..kmkmnnnnnnnnmkmk
..kmkmnnnnnnnnmkmk
..kmkmnnnnnnnnmkmk
..kmkmnnnnnnnnmkmk
..kmkmnnnnnnnnmkmk
..kmkmmmmmmmmmmkmk
...kkllllllllllkk
....kkkkkkkkkkkk
"""

BANDAGE = """
................
................
................
................
.......kkkkk
.....kkFFFFEk
....kFFEEEEFEk
...kFEeeeeeEFEk
...kFEe.k.eEFEk
...kFEeeeeeEFEk
...kEFEEEEEFEek
....keEFFFEEkFFk
.....kkkkkkk.kEFk
..............kk
"""

TOOLS = {
    "handaxe": (HANDAXE, ("diag", 5, 17)),
    "pickaxe": (PICKAXE, ("diag", 7, 22)),
    "shovel": (SHOVEL, ("diag", 7, 24)),
    "scroll": (SCROLL, ("same",)),
    "arcane_spellbook": ARCANE_BOOK,
    "blood_spellbook": BLOOD_BOOK,
    "necromancy_spellbook": NECROMANCY_BOOK,
    "spell_scroll": (SPELL_SCROLL, ("same",)),
    "oil_lamp": (OIL_LAMP, ("same",)),
    "oil_lamp_unlit": (OIL_LAMP.translate(str.maketrans("HAa", "...")), ("same",)),
    "oil_flask": (OIL_FLASK, ("same",)),
    "rope": (ROPE, ("same",), (1, 2)),
    "crowbar": (CROWBAR, ("diag", 8, 22)),
    "chalk": (CHALK, ("same",)),
    "alarm_line": (ALARM_LINE, ("same",)),
    "spikes": (SPIKES, ("same",)),
    "arrows": (ARROWS, ("diag", 9, 18), (1, 2)),
    "key": (KEY, ("same",), (2, 1)),
    "rations": (RATIONS, ("same",)),
    "waterskin": (WATERSKIN, ("same",)),
    "beer_skin": (BEER_SKIN, ("same",)),
    "burial_cup": (BURIAL_CUP, ("own", BURIAL_CUP_GROUND), (1, 2)),
    "skin_of_blood": (BLOOD_SKIN, ("same",)),
    "foul_skin": (FOUL_SKIN, ("same",)),
    "wooden_mug": (WOODEN_MUG, ("same",)),
    "empty_mug": (EMPTY_MUG, ("same",)),
    "healing_draught": (HEALING_DRAUGHT, ("same",)),
    "antidote": (ANTIDOTE, ("same",)),
    "fire_pot": (FIRE_POT, ("same",)),
    "lockpicks": (LOCKPICKS, ("same",)),
    "bandage": (BANDAGE, ("same",)),
    "sack": (SACK, ("same",)),
    "pack": (PACK, ("own", PACK_GROUND), (2, 2)),
}
