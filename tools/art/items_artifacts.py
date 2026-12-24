"""The twelve artifacts of the kept houses. 16 pixels per grid cell."""

from items_weapons import SPEAR

TITHE_SCALES = """
................
.......kk
......kGOk
..kkkkkkOkkkkk
.kGOOOOOOOOOook
..kkkkkkOkkkkk
..kk...kOk...kk
.k..k..kOk..k..k
.k..k..kOk..k..k
k....k.kOk.kkkkk
k....k.kOk.kGOok
kkkkkk.kOk..kok
kGOOok.kOk...k
.kook.kGOok
..kk.kGOOOok
.....kkkkkkk
"""

OTTER_CLASP = """
................
.......kkkk
.....kk4333kk
....k433kk332k
...k43kk..k332k
...k33k....k32k
..kk432k...k32k
.k3k4332k..k32k
.k43b332k..k32k
.kk33332k.k332k
...k2222kk332k
....kkk433332k
......k33222k
.......kkkkk
"""

HEARTH_RING = """
................
................
......kkkk
.....kaAAak
....kaAHHAak
....kaAHHAak
.....kaAAak
....kkkkkkkk
...kGOk..kOok
..kGOk....kOok
..kGOk....kOok
..kOOk....kOok
..kOok....kook
...kOok..kook
....kOOooook
.....kkkkkk
"""

REED_WHISTLE = """
................
............kkk
...........kFEk
..........kFkkk
.........kFEk
........kFkk
.......kREk
.......kRRk
.....kFkRk
....kFEkk
...kFEk
..kFkk
.kFEk
.kEek
..kk
"""

SMITH_KINGS_NAIL = """
................
...kkkkkkkk
..k43333322k
..k22222211k
...kkk32kkk
.....k32k
.....k32k
.....k3Ak
.....kA2k
.....k32k
.....k32k
.....k3Ak
.....kA2k
.....k32k
......k2k
.......k
"""

RECKONERS_TALLY = """
................
....kkkk
...kFFFEk
...kFFFEk
...kkkFEk
...kFFFEk
...kkkkEk
...kFFFEk
...kkkFEk
...kFFFEk
...kkkkRk
...kFFFEk
...kkkFEk
...kFFEek
....kEek
.....kk
"""

QUIET_HAND = """
.......kk
.....kk4kkk
....k4k3k3k
....k4k3k3kk
....k4k3k3k3k
....k4k3k3k3k
.kk.k4k3k3k3k
k44kk4333333k
k433k4333333k
.k4333333332k
..k433333332k
...k33kGk32k
....k3GRGk2k
....k32G22k
....k22222k
.....kkkkk
"""

GRAVEWIFES_THIMBLE = """
................
................
.....kkkkkk
....k4433332k
...k43k3k3k22k
...k3333333321k
...k3k3k3k3k21k
...k4333333321k
...k4k3k3k3k21k
...k4333333321k
..k44k3k3k3k221k
..kOOOOOOOOOOook
..kGGOOOOOOOOook
...kkkkkkkkkkkk
"""

LAMPBEARERS_HELM = """
................................
.............kkkkkk
...........kk433333kk
.........kk4433333322kk
........k44333333333322k
.......k4433kkkkkkk3332k
......k4433kGOOOOOok3322k
......k433kGkHHHHHkok332k
.....k4433kOHHZZZHHOk3322k
.....k4333kOHZZZZZHOk3332k
.....k4333kOHZZZZZHOk3332k
.....k4333kOHHZZZHHOk3332k
.....k4333kGkHHHHHkok3332k
.....k43333kGOOOOOok33332k
.....k333333kkkkkkk333332k
.....kOOOOOOOOOOOOOOOOOOok
.....kGOoGOoGOoGOoGOoGOook
.....kkkkkkkkkkkkkkkkkkkkk
.....k432k.kk3kk.....k321k
.....k432k..k3k......k321k
.....k432k..k3k......k321k
.....k432k..k2k......k321k
.....k432k...k.......k321k
......k432k.........k321k
......k432k.........k321k
.......k432k.......k321k
.......k3322k.....k3221k
........kkkkk.....kkkkk
"""

MOURNERS_HOOD = """
................
......kkkk
....kk0550kk
...k05555550k
..k0550000550k
..k05k0000k50k
.k055k0000k550k
.k050k0000k050k
.k050k0000k050k
.k055k0000k550k
.k0550k00k0550k
.k05550kk05550k
k0555500005555k
k05U55555555U50k
k0000000000000k
.kkkkkkkkkkkkk
"""

CROWN_OF_THE_LOW_DOOR = """
...............kk
..k.......k...k43k...k.......k
.k4k.....k4k..k32k..k4k.....k4k
.k3k.....k3k.k4332k.k3k.....k3k
.k32k...k432kk4332kk432k...k32k
.k432k.k43332k3ZZ3k43332k.k432k
..k432k433k3324Zv4333k332k432k
..k43343kGk333k4vk333kGk3432k
..k4333k0G0k33k33k33k0G0k332k
..k43333kGk3333333333kGk3332k
..k222222k22222222222k222221k
..k3k3k3k3k3k3k3k3k3k3k3k3k2k
..k22222222222222222222222221k
...kk1111111111111111111111kk
.....kkkkkkkkkkkkkkkkkkkkkk
"""

# An old spear with a leaf of bronze on black wood, bound in gold wire.
OLD_STANDFAST = SPEAR.translate(str.maketrans("1234", "5oOG")).translate(
    str.maketrans({"w": "K", "W": "0", "L": "5", "l": "o", "m": "O"}))

SAME = ("same",)
ARTIFACTS = {
    "tithe_scales": (TITHE_SCALES, SAME),
    "otter_clasp": (OTTER_CLASP, SAME),
    "hearth_ring": (HEARTH_RING, SAME),
    "lampbearers_helm": (LAMPBEARERS_HELM, SAME, (2, 2)),
    "reed_whistle": (REED_WHISTLE, SAME),
    "smith_kings_nail": (SMITH_KINGS_NAIL, SAME),
    "reckoners_tally": (RECKONERS_TALLY, SAME),
    "quiet_hand": (QUIET_HAND, SAME),
    "old_standfast": (OLD_STANDFAST, ("diag", 7, 27), (1, 4)),
    "gravewifes_thimble": (GRAVEWIFES_THIMBLE, SAME),
    "mourners_hood": (MOURNERS_HOOD, SAME),
    "crown_of_the_low_door": (CROWN_OF_THE_LOW_DOOR, SAME, (2, 1)),
}
