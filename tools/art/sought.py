"""Whoever the jobs of the village lead to, down in the barrows.

The woman who has the other glove, the empty grave of a carrier of water,
Arn Hallam with his eleven tokens, and Corm Addy: with his candle, and
without. All of them sit or lie as they are found, plain and lit under the
pointer.

    ONLY=sought python3 tools/art/build.py --extra
"""

from bestiary import Creature
from gate import lit

HOODED = """
..........666
........667776
.......66777776
......6677777776
......677GGGO776
.....667GdDDdO76
.....667GOdDdO776
.....667OGddOG776
......67GOOOGO76
......667OG.O776
.....5666777776665
....566667777766665
...56666777777776665
...5667667777776.7665
..56676.6777777..67665
..5667..677777...67765
..567...677777....6776
..dDd...566666....llmn
..ddf..lllllllll..lmmn
...llllmmmmmmmmmllkmn
..KlmmmmnnnnnnnmmmmllFk
..KlmmnnnnnnnnnnnmmmllKkk
...KllmmmmmmmmmmmmmmmllKKkk
....KKKKKKKKKKKKKKKKKKKKKKK
"""
PICK = """
.12.........................
1233........................
.1233.......................
..1234LLLLLLLLLLLLLLLLLLLLLL
...234WWWWWWWWWWWWWWWWWWWWWW
..1233......................
.1233.......................
1233........................
.12.........................
"""


def digger():
    """On the step she cut, her hood up and the pickaxe across her knees."""
    f = Creature()
    # The step, and the marks of the pick in it.
    f.stamp(8, 50, """
        .5666666666666666666666666666666666665
        566677777777777777777777777777777776665
        5667766667777667776666777766677777766665
        5666666566666666666656666666666666666555
        555555555555555555555555555555555555555
    """)
    f.stamp(13, 26, HOODED)
    f.stamp(20, 41, PICK)
    # Her hands on it: one in the glove, and one bare.
    f.stamp(24, 43, "lmn\nmnn\nlmm")
    f.stamp(24, 42, "k")
    f.stamp(36, 43, "dDD\nddD\nfdd")
    return f


JAR = """
..lWWWl
.lwwwwwl
..tTTt
.tTTTTt
tTTssTTt
tTsssTTt
tTTsTTTt
tTTTTTtt
.tTTTTt
..tttt
"""


def carrier():
    """A narrow grave with the lid off, swept, and its two jars full."""
    f = Creature()
    f.stamp(6, 22, "\n".join(
        ["." + "5" * 50 + "."]
        + ["56" + "7" * 48 + "65"]
        + ["567" + "6" * 46 + "765"]
        + ["567" + "K" * 46 + "765"] * 2
        + ["567K" + "w" * 44 + "K765"] * 11
        + ["567" + "w" * 46 + "765"]
        + ["56" + "7" * 48 + "65"]
        + ["5" + "6" * 50 + "5"]
        + ["." + "5" * 50 + "."]))
    # The marks of the broom.
    for x in range(14, 42, 5):
        f.stroke("W", (x, 29), (x + 4, 35))
        f.stroke("W", (x + 2, 34), (x + 6, 37))
    # Over the head end: a jar, a line, another jar.
    f.stamp(9, 13, """
        .8888888888888888888
        877777777777777777775
        87755577777777577557
        877.5.7777777775.577
    """.replace("77557", "75557").replace(".", "7"))
    f.stamp(8, 11, """
        .88888888888888888888.
        8777777777777777777775
        877555777755777755577.
        8775775777557775775775
        8757777577557757777575
        8757777577557757777575
        8775555777557775555775
        8777777777777777777775
        .55555555555555555555.
    """)
    # The lid, leaned on the foot of it.
    f.stamp(8, 43, "\n".join(
        ["." + "8" * 44]
        + ["87" + "7" * 42 + "65"]
        + ["876" + "7" * 40 + "665"] * 2
        + ["." + "5" * 44]))
    for x in (37, 46):
        f.stamp(x, 28, JAR)
        f.stamp(x + 2, 28, "vVv")
    return f


CURLED = """
..............................kkkkk
.....wwww....................kmmnnmk
....wWWLLw....eeEEEEEEee...kkmnnnnnmk
...wWLLLLw.eeEEFFFFFFFEEekkbbmnnnnnmk
...wLdDDDdeEEFFFFFFFFFFFEebbbbmmnnmk
..wwdDDDDdeEFFFeeFFFFFFFFebbBBbkmmk
..wwdDkDDdeEFFeEFFFFFFFFEebBBBBbkk
...wwdDDDfeEFFeEFFFFFFFEEebBBBBbb
....wwddf.eEEFeEEFFFFFEEebbBBBbbbkk
.....oOoOoeeEEFeeEEEEEEebbbBBbbbllmk
....O.O.O.OdDDdeeeeeeeebbbbbbbbllmmnk
......O.O.OddDdFFFk....kkkkkkkkklllmk
...........fdd.FEFk............kkkkk
...............kkkk
"""


def hallam():
    """On his side with his knees drawn up, his tokens and his letter."""
    f = Creature()
    f.stamp(12, 36, CURLED)
    return f


HELMET = """
....1222221
..1233334432
.123334443332
.1233k4433332
11222222222221
"""
SITTING = """
..qQQQQQQQQq
.qQQhhhhhQQQq
qQQhhhhhhhQQQq
qQhQhhhhhhQqQQq
qQhqQhhhhQQqQhq
qQQqQQQQQQQqQQq
.qQQqoOOOoqQQq
..dDDQQQQQDDd
.llmmnnnnnmmlll
llmnnnnnnnnnnnmll
lmnnkmnnnnnkmnnml
lmnnkkmnnnkkmnnml
.lmmmk.lll.kmmml
.kkkkk.....kkkkkk
"""
SPADE = """
..............................12
LLLLLLLLLLLLLLLLLLLLLLLLLLLL12333
WWWWWWWWWWWWWWWWWWWWWWWWWWWW123334
WW............................12333
.L.............................12
"""


def boy(gone):
    """In a corner, the spade across his knees; the candles by the wall."""
    f = Creature()
    y = 5 if gone else 3
    # The shirt is inside out on the one who had no light left.
    cloth = str.maketrans("qQh", "eEF") if gone else {}
    f.stamp(19, 37, SITTING.translate(cloth))
    if gone:
        f.stamp(23, 36, "rRRRRRr\n.RrRrR")
    # The face, up to see who it is, or on his chest.
    f.stamp(21, 23 + y, HELMET)
    f.stamp(22, 28 + y, """
        .dDDDDDDd
        .dDkDDkDd
        .fdDDDDDd
        ..fdDddd
        ...fddf
    """ if not gone else """
        .fdddddddf
        .fdkkdkkdf
        ..fdddddf
        ...fffff
    """)
    f.stamp(14, 45, SPADE)
    f.stamp(21, 45, "dDd\nddf")
    f.stamp(33, 45, "dDd\nddf")
    if gone:
        for n in range(12):
            f.stamp(5 + n * 4 + n // 6, 53 + n % 2, "F\nEe" if n % 3 else "Ee")
    else:
        f.stamp(9, 43, """
            ..G
            .GFG
            .OFO
            ..k
            .FFE
            .FFE
            .FEe
            .FEe
            oOOOo
            .ooo
        """)
    return f


def build():
    return {
        "structures/sought_digger.png": lit(digger()),
        "structures/sought_carrier.png": lit(carrier()),
        "structures/sought_hallam.png": lit(hallam()),
        "structures/sought_boy.png": lit(boy(False)),
        "structures/sought_dead_boy.png": lit(boy(True)),
    }
