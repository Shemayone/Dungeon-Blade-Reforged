"""Grave goods and treasure. 16 pixels per grid cell."""

COINS = """
................
................
................
................
................
.......koook
......kOGGOOk
....kookOOOokk
...kOGGOkkkkOOk
...kOOOOOkoGGOOk
..koooookOOOOOOk
..kOGGOOOkooooook
..kOOOOOOkOGGOOOk
...kooookkOOOOOk
....kkkk..kkkkk
"""

CHALICE = """
................
................
................
...kkkkkkkkkk
..kOGGGGGGGGOk
..koOOOOOOOOok
..kOOOGOOOOOok
...kOOOROOOok
...koOOOOOOok
....kooOOook
......kOOk
......kOok
......kOOk
.....kOGOOk
....koOOOOok
....kkkkkkkk
"""

AMPHORA = """
................
................
................
................
................
.....kkkkkk
.....kTssTk
......kTTk
...kk.kTTk.kk
..kTk.kTTk.kTk
..kTk.kTTk.kTk
..kTkkTsTTkkTk
...kkTsTTTTkk
....kTsTTTTtk
...kTsTTTTTTtk
...kTsTTTTTTtk
..kTsTTTTTTTTtk
..kTsTTTTTTTTtk
..kTsTTTTTTTTtk
..kTkkkkkkkkktk
..kTkPPPPPPPPkk
..kTkkkkkkkkktk
..kTsTTTTTTTTtk
..kTsTTTTTTTTtk
..kTsTTTTTTTTtk
..kTsTTTTTTTTtk
..kTsTTTTTTTTtk
..kTsTTTTTTTTtk
...kTsTTTTTTtk
...kTsTTTTTTtk
...kTsTTTTTTtk
....kTsTTTTtk
....kTsTTTTtk
.....kTTTTtk
.....kTTTTtk
......kTTtk
......kTTtk
.......kk
"""

AMPHORA_GROUND = """
......kkkk
......kssk
.......kk
...kk.kTTk.kk
..kTk.kTTk.kTk
..kTkkTsTTkkTk
...kTsTTTTTtk
..kTsTTTTTTTtk
..kTkkkkkkkktk
..kTkPPPPPPkkk
..kTsTTTTTTTtk
..kTsTTTTTTTtk
...kTsTTTTTtk
....kTsTTTtk
.....kTTTtk
......kTk
.......k
"""

GEM = """
................
................
................
................
.....kkkkkk
....kvBBBBbk
...kvvBBBBbbk
..kvvvvBBbbbbk
..kBBBBBBBBBBk
...kBBvBBBbbk
....kBBBBbbk
.....kBBbbk
......kBbk
.......kk
"""

# A gem not yet known: a rough stone with a glint of colour in it.
ROUGH_GEM = """
................
................
................
................
.......kkkk
.....kk7887kk
....k77678877k
...k6776v88776k
...k676vBv77665k
...k6677v766655k
....k56677655k
.....kk5665kk
.......kkkk
"""

PLATE = """
................
................
................
................
....kkkkkkkk
...k22333322k
..k2344444332k
..k3422222443k
..k342.33.243k
..k342.33.243k
..k3422222433k
..k2344444332k
...k22333322k
....kkkkkkkk
"""

NECKLACE = """
................
................
...kk.......kk
..kOk.......kOk
..kOk.......kOk
..kOk.......kOk
...kOk.....kOk
...kOk.....kOk
....kOk...kOk
....kOOkkkOOk
.....kkOGOkk
......kOGOk
......kOGOk
.......kOk
........k
"""

RING = """
................
................
................
................
................
......kkkk
.....kOGGOk
....kOk..kOk
....kGk..kOk
....kOk..kok
.....kOooOk
......kkkk
"""

GEM_RING = """
................
................
................
.......kk
......kvBk
......kBbk
.....kkOOkk
....kOGkkOOk
....kGk..kOk
....kOk..kok
.....kOooOk
......kkkk
"""

GEM_NECKLACE = """
................
................
...kk.......kk
..kOk.......kOk
..kOk.......kOk
..kOk.......kOk
...kOk.....kOk
...kOk.....kOk
....kOk...kOk
....kOOkkkOOk
.....kkOOOkk
.....kOvRRpk
.....kORRRrk
......kRRrk
.......kk
"""

URN = """
................................
................................
............kkkkkkkk
...........kTssssTTk
............kkkkkkk
............kTsTTtk
...........kTsTTTTtk
.........kkTsTTTTTTtkk
.......kkTsTTTTTTTTTTtkk
......kTssTTTTTTTTTTTTTtk
.....kTsTTTTTTTTTTTTTTTTtk
.....kkkkkkkkkkkkkkkkkkkkk
.....kTPKPPKPPKPPKPPKPPTk
.....kTKPKKPKKPKKPKKPKKTk
.....kkkkkkkkkkkkkkkkkkkkk
.....kTsTTTTTTTTTTTTTTTTtk
.....kTsTTTTTTTTTTTTTTTTtk
......kTsTTTTTTTTTTTTTTtk
......kTsTTTTTTTTTTTTTTtk
.......kTsTTTTTTTTTTTTtk
........kTTTTTTTTTTTTtk
.........kkTTTTTTTTtkk
...........kkTTTTtkk
...........kTTTTTTtk
...........kkkkkkkkk
"""

URN_GROUND = """
......kkkkkk
.....kTssssTk
......kTTTtk
....kkTsTTTtkk
...kTsTTTTTTTtk
..kkkkkkkkkkkkkk
..kPKPPKPPKPPKPk
..kkkkkkkkkkkkkk
..kTsTTTTTTTTTtk
...kTsTTTTTTTtk
....kTTTTTTTtk
.....kkTTTTkk
.....kTTTTTTk
.....kkkkkkkk
"""

BOWL = """
................................
................................
................................
................................
................................
................................
................................
................................
....kkkkkkkkkkkkkkkkkkkkkkkk
...kOGGGGGGGGGGGGGGGGGGGGGGOk
...koooooooooooooooooooooooook
...kOOOOOOOOOOOOOOOOOOOOOOOOk
...kOGOOOkOOOOOOOkOOOOOOOkOOk
....kOOOkOkOOOOOkOkOOOOOkOkk
....kOOOOkOOOOOOOkOOOOOOOkOk
.....kOOOOOOOOOOOOOOOOOOOOk
......koOOOOOOOOOOOOOOOOok
........kooOOOOOOOOOOook
..........kkkkOOOOkkkk
............koOOOOok
...........kOOOOOOOOk
...........kkkkkkkkkk
"""

BOWL_GROUND = """
.kkkkkkkkkkkkkkkkk
kOGGGGGGGGGGGGGGGOk
kooooooooooooooooook
kOOOOkOOOOOkOOOOOOk
.kOOkOkOOOkOkOOOOk
..koOOOOOOOOOOOok
....kkkOOOOOkkk
.....kOOOOOOOk
.....kkkkkkkkk
"""

GOBLET = """
................
................
................
....kkkkkkkk
...k44444444k
...k23333332k
...k23343332k
...k23333332k
....k233332k
....k233332k
.....k2332k
......k32k
......k32k
......k32k
......k32k
......k32k
......k32k
......k32k
.....k2332k
....k233332k
....kkkkkkkk
"""

DRINKING_HORN = """
................
................
...kkkkkk
..kOGGGGOk
..kJJJJJJk
..kIJJJJIk
..kIJJJJIk
..kIIJJJIk
..kOOOOOOk
...kIJJJIk
...kIJJJIk
...kIIJJIk
...kIIJIk
...kOOOOk
....kIJIk
....kIJIk
....kIIk
....kIIk
.....kIk
.....kIk
.....kOk
......kk
"""

TORC = """
................
................
................
.....kkkkkk
...kkOGGGGOkk
..kOGkkkkkkOOk
.kOGk......kOOk
.kGOk......kOok
.kOOk......kOok
.kOOk......kook
..kOOkk..kkook
...kOGk..kook
...kkGkk.kkok
...kGGGk.kOOk
....kkk...kk
"""

BROOCH = """
................
................
................
.....kkkkkk
....kOGGGGOk
...kOkkkkkkOk
..kOk.....kOk
..kGk.....kOk
..kGk..3..kOk
..kOk.3...kOk
..kOk3....kok
...kOk...kok
....k3oooook
....3kkkkkk
...3
"""

ARM_RING = """
................
................
................
....kkkkkkkk
...kCCCCCCCCk
..kCkkkkkkkkCk
..kck......kck
..kCk......kCk
..kck......kck
..kCk......kCk
..kck......kck
..kCkkkkkkkkCk
...kccccccccck
....kkkkkkkk
"""

AMBER = """
................
................
................
................
.......kkk
.....kkAHAkk
....kAAHAAAak
....kAAAAAaak
...kAAAkAAAaak
...kaAAAAAAaak
....kaaAAAaak
.....kkaaakk
.......kkk
"""

FIGURINE = """
................
................
.......kk
......kTsk
......kTTk
.......kk
.....kTssTk
....kTkTTkTk
....kTkTTkTk
.....kkTTkk
......kTTk
......kTTk
.....kTkkTk
.....kTk.kTk
.....kkk.kkk
"""

BURIAL_MASK = """
................................
................................
..........kkkkkkkkkkkk
........kkOGGGGGGGGGGOkk
.......kOGGGGGGGGGGGGGGOk
......kOGGOOOOOOOOOOOOGGOk
......kOGOOOOOOOOOOOOOOGOk
.....kOGOOOOOOOOOOOOOOOOGOk
.....kOGOkkkkkOOOOkkkkkOGOk
.....kOGkNNNNNkOOkNNNNNkGOk
.....kOOOkkkkkOOOOkkkkkOOOk
.....kOOOOOOOOOGOOOOOOOOOok
.....kOOOOOOOOOGOOOOOOOOOok
.....kOOOOOOOOOGOOOOOOOOOok
.....kOOOOOOOOOGGOOOOOOOOok
.....kOOOOOOOOkOOkOOOOOOOok
......kOOOOOOOOOOOOOOOOOok
......kOOOOOkkkkkkkkOOOOok
......kOOOOOOooooooOOOOOok
.......kOOOOOOOOOOOOOOOok
........kooOOOOOOOOOOook
..........kkooooooookk
............kkkkkkkk
"""

BURIAL_MASK_GROUND = """
.....kkkkkkkk
...kkOGGGGGGOkk
..kOGOOOOOOOOGOk
..kOGkkkOOkkkGOk
..kOkNNNkkNNNkOk
..kOOkkkOOkkkOOk
..kOOOOOGOOOOOok
..kOOOOOGGOOOOok
...kOOOkkkkOOok
...kOOOOooOOOok
....kooOOOOook
......kkkkkk
"""

ORGAN_JAR = """
................
................
.....kkkkkk
....kIJJJJIk
....kkkkkkkk
.....kTssTk
....kTsTTTTk
...kTsTTTTTTk
...kTsTTTTTTk
...kTsKTTKTTk
...kTsTKKTTTk
...kTsKTTKTTk
...kTsTTTTTTk
...kTsTTTTTTk
...kTsTTTTTTk
...kTsTTTTTtk
...kTTTTTTTtk
....kTTTTTtk
....kTTTTTtk
.....kkkkkk
"""

SEALED_TESTAMENT = """
................
................
................
...kkkkkkkkkk
..ksssssssssTk
..ksTKTTKKTTTk
..ksTTTTTTTTTk
..ksKKTKTTKKTk
..ksTTTTTTTTTk
..ksTKKTTRRrTk
..ksTTTTRpRRrk
..ksTKTTRRRRrk
..kTTTTTTrrrTk
...kkkkkkkkkk
"""

BONE_WAND = """
................
................
............kk
...........kVUk
..........kUUuk
.........kJIuk
........kJIk
.......kJIk
......kJIk
.....kJIk
....kJIk
...kJIk
..kIIk
..kik
...k
"""

CURSED_AMULET = """
................
...kk.......kk
..k2k.......k2k
..k2k.......k2k
...k2k.....k2k
...k2k.....k2k
....k2k...k2k
.....kk212kk
.....k23332k
....k2uUUu32k
....k3uVUUu3k
....k2uUUuu2k
.....k23332k
......kkkkk
"""

LOOT = {
    "coins": (COINS, ("same",)),
    "chalice": (CHALICE, ("same",)),
    "amphora": (AMPHORA, ("own", AMPHORA_GROUND), (1, 3)),
    "gem": (ROUGH_GEM, ("same",)),
    "plate": (PLATE, ("same",)),
    "necklace": (NECKLACE, ("same",)),
    "ring": (RING, ("same",)),
    "ring_with_a_gem": (GEM_RING, ("same",)),
    "necklace_with_a_gem": (GEM_NECKLACE, ("same",)),
    "urn": (URN, ("own", URN_GROUND), (2, 2)),
    "bowl": (BOWL, ("own", BOWL_GROUND), (2, 2)),
    "goblet": (GOBLET, ("same",), (1, 2)),
    "drinking_horn": (DRINKING_HORN, ("same",), (1, 2)),
    "torc": (TORC, ("same",)),
    "brooch": (BROOCH, ("same",)),
    "arm_ring": (ARM_RING, ("same",)),
    "amber": (AMBER, ("same",)),
    "grave_figurine": (FIGURINE, ("same",)),
    "burial_mask": (BURIAL_MASK, ("own", BURIAL_MASK_GROUND), (2, 2)),
    "organ_jar": (ORGAN_JAR, ("same",), (1, 2)),
    "sealed_testament": (SEALED_TESTAMENT, ("same",)),
    "bone_wand": (BONE_WAND, ("same",)),
    "cursed_amulet": (CURSED_AMULET, ("same",)),
}

# Items with a make (copper, bronze, silver, gold): the metal each is drawn
# in above. build.py writes `<slug>_<make>.png` and `<slug>_<make>_inv.png`
# for all four makes by swapping that metal's shades. Copper pottery (the
# bowl) is fired clay instead.
MAKES = {
    "coins": "gold", "chalice": "gold", "plate": "silver", "necklace": "gold",
    "ring": "gold", "ring_with_a_gem": "gold", "necklace_with_a_gem": "gold",
    "torc": "gold", "brooch": "gold", "arm_ring": "copper", "goblet": "silver",
    "drinking_horn": "gold", "grave_figurine": "clay", "burial_mask": "gold",
    "bowl": "gold",
}
CLAY_FOR_COPPER = {"bowl"}

# Shades of each metal, dark to light.
METALS = {
    "gold": "oOG", "silver": "234", "copper": "cCs", "bronze": "%&*", "clay": "tTs",
}
