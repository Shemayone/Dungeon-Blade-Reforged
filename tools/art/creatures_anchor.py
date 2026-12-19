"""Style anchors for creatures: the bone-walker and the shambler."""

BONE_WALKER = """
.............kkkkk
............kJJJJJk
...........kJJJJJJIk
...........kJNNJNNIk
...........kJNNJNNIk
...........kIJJNJJik
............kIJJJik..........kk
............kJkJkJk.........k4k
.............kkkkk.........k32k
..............kIk.........k32k
..........kkkkkJkkkkk....k32k
.........kJJIIIJIIIJJk..kc2k
.........kIkkkJIJkkkIk.kc2k
........kJk.kIIJIIk.kJkkc2k
........kIk..kJIJk..kIkC2k
........kJk.kIIJIIk.kJkcck
.......kJk...kJIJk...koOOOk
.......kIk....kJk....kkJIk
.......kJk...kIJIk....kJk
......kIIk..kJIIIJk..kIIk
......kkkk..kkJkJkk..kkk
.............kJk.kJk
.............kIk.kIk
.............kJk.kJk
.............kIk.kIk
.............kJk.kJk
............kIIk.kIIk
............kkkk.kkkk
................................
"""

BONE_WALKER_ATTACK = """
.............................kk
.............kkkkk..........k4k
............kJJJJJk........k32k
...........kJJJJJJIk......k32k
...........kJNNJNNIk.....k32k
...........kJNNJNNIk....kc2k
...........kIJJNJJik...kc2k
............kIJJJik...kc2k
............kJkJkJk..kC2k
.............kkkkk..kcck
..............kIk..koOOOk
..........kkkkkJkkkkJIkk
.........kJJIIIJIIIJJk
.........kIkkkJIJkkk
........kJk.kIIJIIk
........kIk..kJIJk
........kJk.kIIJIIk
.......kJk...kJIJk
.......kIk....kJk
.......kJk...kIJIk
......kIIk..kJIIIJk
......kkkk..kkJkJkk
.............kJk..kJk
.............kIk...kIk
............kJk.....kJk
............kIk.....kIk
...........kJk.......kJk
..........kIIk.......kIIk
..........kkkk.......kkkk
................................
"""

BONE_WALKER_DEAD = """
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
................................
................................
................................
................................
................................
.................kk..........
................kJIk....kkk...
.....kkk...kk..kJJIk..kIJJk..
....kJJIk.kIJk.kIkk..kJNNJk..
...kIk.kJkJkkJkkJIk.kJJNJIk..
...kk...kkIk..kIJk..kIJJJk...
..........kk...kk....kkkkk...
....kJIIk.....kcc22334k......
....kkkk.......kkkkkkk.......
................................
"""

SHAMBLER = """
................................
.............kkkkk
............kfqqfdk
...........kfdddddfk
...........kfNdddNfk
...........kfddfddfk
...........kfdkkkdfk
............kfdrdfk
.............kkkkk
...........kkkfdfkkk
.........kkeEEEeEEeEkk
........keEeEEEEeEEEEek
.......keEke=EEEE=ekEEek
.......kEek.eEEEEe.kEEek
.......kEek.k=EE=k.kEdk
.......kddk.keEEek..kdfk
......kfdfk.k=EE=k..kffk
......kdfk..keEEek...kdk
.......kk...kmmmmk...kk
............kEeeEk
............kEekEk
............kEek.kEk
...........kEek..kEk
...........kEk...kfk
...........kfk...kfk
..........kfdk...kdfk
..........kkkk...kkkk
................................
"""

SHAMBLER = SHAMBLER.replace("d", "S").replace("f", "9").replace("q", "9")

CREATURES = {
    "bone_walker": {"idle": BONE_WALKER, "attack": BONE_WALKER_ATTACK, "dead": BONE_WALKER_DEAD},
    "shambler": {"idle": SHAMBLER},
}
