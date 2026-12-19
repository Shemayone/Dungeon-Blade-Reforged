"""People of the looters' camp: the fence, the smith, the outfitter, the
alehouse keeper, the old digger, the bonesetter, the hedge witch and the
hireling. They do not fight, so their "attack" frame is a small gesture
(tipping the scales, raising the hammer or lantern, a toast, ...). The dead
frame is the standard derived one.

Drawing helpers are shared with creatures_living.
"""

from creatures_living import FLICKER, bob, clear, keep, lift, patch, recolor, rows, txt


# --------------------------------------------------------------------- fence
# A shrewd trader in a wine-red coat and broad hat: brass scales in hand and
# a fat coin purse at the belt.

FENCE = """
...........kkkkk
..........kwwwwwk
..........kwOOOwk
........kkwwwwwwwkk
.......kwwwwwwwwwwwk
........kkkkdDDDkkk
..........kwdDkDDk
..........kwddDDDDk
..........kwdwwwdk
...........kkdddk
.........kknnnnnnkk...kkk
........kTnnnnnnnnTk.kdDk
........kTTtnnnnTTTkkkdDk
........kTtkTTOTTTkTTkkk
........kTtkTTTTTTkkkkOkkkkkk
........kTtkTTOTTTk.kOOOOOOOk
........kTtkTTTTTTk.kO.k.k.Ok
........kddklllllllk.kO.....Ok
........kddkTkOGkTTk.kO.....Ok
.........kkkTkGOkTTkkOOOk.kOOOk
...........kTtkkTTTkkkkk..kkkk
...........kTtTTTTTTk
...........kTtTTTTTTk
...........kkkKKkKKkk
............kKKk.kKk
............kKKk.kKk
............kllk.klk
............klllk.kllk
............kkkkk.kkkk
"""

# Weighs a coin: one glints between his raised fingers.
FENCE_ATTACK = patch(FENCE, 24, 9, """
.kk..H
kGOk.
kOok
.kk
""")


# --------------------------------------------------------------------- smith
# Burly, bald and black-bearded, bare arms, a heavy leather apron and a
# forging hammer.

SMITH = """
...........kkkkkk
..........kdDDDDDk
.........kdddDDDDk
.........kddddDkDk
.........kdddDDDDDk
.........kwdwwwDDk
.........kwwwwwwwk
..........kwwwwwk
........kkkkwwwkkkk
......kkdDDkdddkDDdkk
.....kddDDDklmlkDDDDdk
.....kddDDklmmmlkDDDddk
.....kdDDkklmmmmlkkDDdk
.....kdDDk.lmmmml.kDDdk
.....kdDDk.lmmmml.kdDdk..kkkk
.....kddDkklmmmmlkkddDk.k1222k
......kdddklmmmmlkddddkkk1223k
......kdDDklmmmmlkdDDDWWWW1222k
.......kkklmmOmmlkkddkkkk1222k
.........klmmmmmmlk.kk...kkkk
.........klmmmmmmlk
.........klmmmmmmlk
.........klmmmmmmlk
..........kllllllk
..........kKKkkKKk
..........kKKk.kKKk
..........klmk.klmk
..........klmmk.klmmk
..........kkkkk.kkkkk
"""

# Hammer up for the next blow.
SMITH_ATTACK = patch(patch(clear(SMITH, 23, 15, 31, 21), 22, 19, "k"), 18, 9, """
.kkkkkk
k122223k
k122223k
.kkWkkk
...Wk
...Wk
...Wk
...Wk
..kWk
kddWk
dDDWk
kkkk
""")


# ----------------------------------------------------------------- outfitter
# Pack trader: a stuffed rucksack with a coil of rope on top, a blue cap,
# and a shuttered lantern swinging from one hand.

OUTFITTER = """
...kkk......kkkkk
..kLWLk....kBBBBBk
.kWkkkLk..kBBvBBBBk
.kLk.kWk..kBBBBBBBk
.kWkkkLk.kwwdDDDDk
..kLWLkkkkwwddkDk
..kkkkkmmkwdddDDDDk
..kmmmmmmkkkddddk
.kmlllllmkkkkddkkk
.kmmmmmmmmkCnnnnCkk
kmmmmOmmmkCC==CCCk
kmlmmmmmmkcC==CCCk
kmlmmmmmmkcC==kCCk
kmlmmmmmmkcC==kCCk
kmlmmmmmmkcck=kdDk
.kllllllkkkkk=kddk
..kkkkkkk.k====kkk..kk
.........kWWWWWWk..kOOk
.........keeEeeeEkk1kk1k
.........keeEkeeEkk1HA1k
..........keEkeeEkk1AH1k
..........keEk.keEk1111k
..........keEk.keEkkkkk
..........klmk.klmk
..........kllmk.kllmk
..........kkkkk.kkkkk
"""

# Lifts the lantern to show the way.
OUTFITTER_ATTACK = patch(clear(clear(OUTFITTER, 14, 16, 24, 20), 19, 21, 24, 27), 14, 12, """
.....kOOk
....k1kk1k
....k1HA1k
....k1AH1k
kCCkk1111k
kCCkkdDkkk
kcckddk
kccddk
kkkkk
""")


# ---------------------------------------------------------- alehouse keeper
# Stout and red-cheeked, ginger-bearded, sleeves of blue, a great white apron
# and a foaming tankard.

ALEHOUSE_KEEPER = """
............kkkkk
...........kCCCCCk
..........kCCcDDDDk
..........kCcDDDkDk
..........kCDDDpDDDk
..........kCDDDDDDk
..........kccccccck
...........kkcccck
.........kkkbkddkbkkk
........kbbbbbkkbbbbbk
.......kbbBbkFFFFkbBBbk
.......kbBBkFFFFFFkbBBbk
......kbbBbkFFFFFFkkbBBbk
......kbbBkFFFFFFFFkkbBbk..kkkk
......kbBBkFFFFFFFFFkkdDkkkFFFFk
......kddDkFFFFFFFFFkkddDDkWkWWk
......kddkkFFFFFFFFFFkkkddkWkWWk
.......kk.kEFFFFFFFFFk..kkkWWWWk
..........kEFFFFFFFFFk....kWWWk
..........kEEFFFFFFFEk.....kkk
...........kEEEEEEEEk
...........kkbbkkbbkk
............kbbk.kbbk
............kbbk.kbbk
............klmk.klmk
............kllmk.kllmk
............kkkkk.kkkkk
"""

# Raises the tankard in a toast; the foam slops over.
ALEHOUSE_KEEPER_ATTACK = patch(clear(ALEHOUSE_KEEPER, 21, 13, 31, 23), 17, 5, """
.......F.F..
......kkkkkk
.....kFFFFFFk
.....kWWkWWWk.F
.....kWWkWWWkk
.....kWWkWWWkWk
.....kWWkWWWkWk
....kdDkWWWWkk
...kdDk.kkkk
..kbBk
.kbBk
.kbBk
.kbbk
kbbk
kkk
""")


# -------------------------------------------------------------- old digger
# A grizzled old barrow-digger, white-bearded and bent, leaning on his
# shovel; he sells rumours to anyone who stands him a drink.

OLD_DIGGER = """
.........................kk
...........kkkk.........kTTk
..........kdDDDk........kWk
.........kJdDDDDk.......kWk
.........kJddDkDk.......kWk
.........kJJdDDDDk......kWk
.........kJJJJJJk.......kWk
.........kJIJJJJJk......kWk
..........kJIJJJk.......kWk
........kkkkJIJkkk......kWk
.......k66kkkJkkk6k.....kWk
......k6665k666kk66kk...kWk
......k665k66#66kk66kk..kWk
......k66k666666k.k66kkdDk
......k65k66#666k..kk6kdDk
......kddk666666k....kkWWk
......kddkllllllk.....kWk
.......kkk666#66k.....kWk
..........k6666k......kWk
..........kmmkmmk.....kWk
..........kmmkmmk....k232k
..........kmmkmmk....k343k
..........kmmkmmk....k343k
..........kllkllk....k232k
..........klllkllk....kk
..........kkkkkkkk
"""

# Lifts the shovel and taps it down: "I've a tale for you..."
OLD_DIGGER_ATTACK = lift(OLD_DIGGER, 21, 4, 27, 29, 3, 1)
OLD_DIGGER_ATTACK = patch(OLD_DIGGER_ATTACK, 21, 15, """
kdDk
kddk
""")


# --------------------------------------------------------------- bonesetter
# Healer in a sage robe and a linen head-wrap, forearms wound with spare
# bandages, a satchel of salves on a strap.

BONESETTER = """
............kkkkk
...........kEEEEEk
..........kEEEEEEEk
..........kEEeDDDDk
..........kEEDDDkDk
..........kEeDDDDDDk
..........kEeeDDDDk
..........kEEkkfdk
.........kkkSSkkkSkk
........k9SSmSSSSSS9k
.......k9SSSkmSSSSkS9k
.......k9SSkSSmSSSkSSk
.......k9SSkSSSmSSkFFk
.......kFFFkSSSSmSkEFk
.......kEFFkSSSSkmkFFk
.......kFEFkSSSSkmmkFkkkk
.......kdDkkSSSkmmmmkdDkFk
.......kddkkSSSkmmnnmkddFEk
........kkkSSSSkmnOnmkkkkk
..........kSSSSSkmmmmk
..........kSSSSSSkkkk
..........k9SSSSS9k
..........k9SSkSS9k
..........k9SSkSS9k
..........klmk.klmk
..........kllmk.kllmk
..........kkkkk.kkkkk
"""

# Holds out a roll of clean bandage.
BONESETTER_ATTACK = patch(clear(BONESETTER, 19, 15, 31, 22), 19, 15, """
kSk
k9Sk
kSSk
kFFkkkk
kEFFkdDkkk
.kFEkddkFFk
..kkkkkkEFEk
........kkFk
..........k
""")


# --------------------------------------------------------------- hedge witch
# Wild copper hair, a green shawl hung with bone charms, a patched skirt,
# and a staff topped with a small skull and tied herbs.

HEDGE_WITCH = """
...........kk.kk.k........kk
.........kkCckCckCk......kJJk
........kCcCcCCcCcCk....kJkJk
.......kCcCCcCCdDDDk.....kJJk
.......kcCCcCCdDkDDk....khkWkhk
......kCcCcCCcdDDDDDk...kkhWhk
.......kcCcCCcddDDDk.....kWWk
......kCcCcCCckddk.......kWk
.......kckcCkkqQQqkkk....kWk
.......kk.kQqqQJQqqQQk...kWk
.........kQQqqkJkqqQQQk..kWk
........kQQqqkIJIkqqkQQk.kWk
........kQqqkkkJkkqqkQdkkkWk
........kQqqkllllllkkkddddWk
........kddkllllllllk.kkkkWk
........kddkKlllllllk....kWk
.........kkkKllllllmk....kWk
..........kKlllTTTlmk....kWk
..........kKlllTkTlmk....kWk
.........kKllllTTTllmk...kWk
.........kKlllllllllmk...kWk
.........kKlQQQlllllmk...kWk
........kKllQkQllllllmk..kWk
........kKllQQQlllllllmk.kWk
........kKKlKlllKllKllKk.kwk
........kkkkkkkkkkkkkkkk.kkk
...........klmk.kllmk
...........kkkk.kkkkk
"""

# Raises the staff; green sparks gather round the little skull.
HEDGE_WITCH_ATTACK = lift(HEDGE_WITCH, 21, 0, 31, 28, 3)
HEDGE_WITCH_ATTACK = patch(HEDGE_WITCH_ATTACK, 22, 0, """
g.....h.
...g.....
.......g
h.......
........h
""")
HEDGE_WITCH_ATTACK = patch(HEDGE_WITCH_ATTACK, 20, 13, """
kQdk
kddk
.kk
""")


# ----------------------------------------------------------------- hireling
# A young torchbearer and porter: blue tunic, a towering pack with a red
# bedroll and a cooking pot, and a torch held up ahead.

HIRELING = """
.....................kk
....................kHAk
...kkkkkkk.........kAHHAk
..kRrRrRrRk.........kaAk
.kWRRRRRRRWkkkkkk....kWk
.kWkkkkkkkWkOOOOOk...kWk
.kWmmmmmmmWOOOdDDk..kdDk
.kWlllllllWOOddkDk..kddk
.kWmmmOmmmWkOdddDDDkkBk
.kWmmmmmmmWkkdddDDkkBBk
.kWmmmmmmmWkkkdddkkBBk
.kWlmmmmmlWkBBkkkBBBk
.kWlmmmmmlWkbBBBBBBk
kk2kmmmmmkWkbBBBBkk
k212kmmmmkWkbBBBBk
k222kmmmmkWkbBBBBk
.kkkkkkkkkWklllllk
..........kkBBBBBk
..........kBBkBBk
..........keekeek
..........keekeek
..........klmklmk
..........kllmkllmk
..........kkkkkkkkk
"""

# Thrusts the torch higher to light the way.
HIRELING_ATTACK = lift(HIRELING, 19, 6, 24, 17, 3, 1)
HIRELING_ATTACK = patch(HIRELING_ATTACK, 19, 13, """
.kBBk
.kBBk
kBBk
""")


CREATURES = {
    "fence": {"idle": FENCE, "idle2": bob(FENCE, 23), "attack": FENCE_ATTACK},
    "smith": {"idle": SMITH, "idle2": bob(SMITH, 22), "attack": SMITH_ATTACK},
    "outfitter": {
        "idle": OUTFITTER,
        # The body breathes and the lantern flame flickers.
        "idle2": recolor(bob(OUTFITTER, 27), 19, 21, 24, 28, {"H": "A", "A": "H"}),
        "attack": OUTFITTER_ATTACK,
    },
    "alehouse_keeper": {
        "idle": ALEHOUSE_KEEPER,
        "idle2": bob(ALEHOUSE_KEEPER, 24),
        "attack": ALEHOUSE_KEEPER_ATTACK,
    },
    "old_digger": {
        "idle": OLD_DIGGER,
        "idle2": keep(bob(OLD_DIGGER, 23), OLD_DIGGER, 22, 31),
        "attack": OLD_DIGGER_ATTACK,
    },
    "bonesetter": {"idle": BONESETTER, "idle2": bob(BONESETTER, 23), "attack": BONESETTER_ATTACK},
    "hedge_witch": {
        "idle": HEDGE_WITCH,
        "idle2": keep(bob(HEDGE_WITCH, 18), HEDGE_WITCH, 24, 31),
        "attack": HEDGE_WITCH_ATTACK,
    },
    "hireling": {
        "idle": HIRELING,
        "idle2": recolor(bob(HIRELING, 23), 18, 0, 26, 12, FLICKER),
        "attack": recolor(HIRELING_ATTACK, 18, 0, 26, 12, FLICKER),
    },
}

CREATURES = {slug: {k: txt(rows(v)) for k, v in e.items()} for slug, e in CREATURES.items()}
