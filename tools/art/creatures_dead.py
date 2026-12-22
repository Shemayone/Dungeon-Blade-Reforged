"""Burial rags, grave gold, peat, stone and bone."""

from bestiary import CLAW, RIBS, SKULL, Creature, bones, mirror, strip_poses, tint
from players import CLOAK, COAT, LEGS, NEAR, SHIELD


# The ghoul crawls forward on its knuckles. The ragged black tongue
# hangs below the fangs, well clear of the long near arm.
GHOUL = """
.....12222333
...1233444433321
..123444433333321
.1233333332222332
.1233322221111122
.123222kkk322kkk1
.12231kkpk23kkpk1
.1223211121221122
..12233332k1133221
..122223312kk2332
...121122IIFIIFII
....1122kkkkrkkk
....1221kkrRRrr
.....1223IFIIrkk
......1123322kkv
........1111..kkv
................kvkk
"""
GREY_CLAW = tint(CLAW, "iIF", "123")


def ghoul(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (6, -6), (0, 2))[pose]
    f.stroke("k2332211k", (17, 40), (30, 48), (22, 57))
    f.stroke("k23433221k", (16, 40), (11, 48), (7, 57))
    f.stamp(4, 53, "123321\n122321\n.122333211\n..122222233321\n..11111k211k21\n.........1...1")
    f.stroke("k233221k", (33+x, 31+y), (43, 41), (46, 51))
    f.stamp(44, 49, GREY_CLAW)
    f.stroke("k233332211k", (16, 40), (19+x, 32+y))
    f.stamp(10+x, 21+y, """
        ...............122333321
        ............122344444333221
        ..........1234444333333332211
        ........1233333333332233333221
        .......123332221122222222223321
        .....12333322233211111222111221
        ....123322333333332222111111111
        ...122223344433333222221112221
        ..123322333332221112333221121
        .12332233332211133321233211
        .12322233221113332233123321
        123222222111333221122312321
        12222211111222211331221111
        1222333222111111222111111
        12333333322221111111111
        12333322222211111111
        1222221111111111
        .11111111111
    """)
    f.stamp(30+x, 20+y, GHOUL)
    f.stamp(9, 36, ".rRrrr\nrppRRrrr\nRrrRRRRRrr\nrr..rrRprr\nr....rRRRr\n.....rRr\n.....rr")
    if pose == 2:
        f.stroke("k2333221k", (29, 22), (35, 34), (47, 32))
        f.stamp(46, 29, GREY_CLAW)
        f.stamp(51, 35, "r\n.Rr\n..Rrp\n....Rr")
    else:
        f.stroke("k2333221k", (24, 29+y), (21, 41+y), (31, 54))
        f.stamp(18, 38+y, ".233221\n2322111\n122111\n.1111")
        f.stamp(28, 52, GREY_CLAW)
    return f.down() if pose == 3 else f


WEEDS = """
......qQhQQQqqq
....qQhhQhhQQQQq
...qhQhQqQhQqQqQh
..qQhQQq.qQh..qQh
..qhhQqq..Qq...qQ
.qhQQhQ...qQ....q
.qhQqQq...q....q
qQQqhQq
qQq.Qq
hQq.Qq
Qq..qhq
Qq..qQ
qQq.Qq
.qQ.q
.q..q
"""
PEAT = """
...wWlllWWw
..wWlLLllWww
.wWlllWWWWllw
wWlWWWWlllllWw
wWWwWwwwWwwwwW
wWlwwkkkwllkkk
wWWwkkjkwWwkjk
wwWllwwwWWlwWw
.wWWWWlWwWWLlw
.wwlWwWWwwwww
..wWWwkkkFkw
...wWWwkwkIi
...wwWWllWw
....wwwWWw
"""
REEDS = """
.....h..q
q....Q..h..Q
.Q..qQ.qQ.q
.Qq.Qh.Q.Qq
..qQqQhQQq
...qQQQQq..q
q..QqQqqq.Q
.QqQqqQqqQq
.qqqQqqqqq
"""


def bog(pose):
    f = Creature()
    x, y = ((0, 0), (0, 2), (5, 0), (1, 25))[pose]
    for i in (5, 24, 43):
        f.stamp(i, 50, REEDS)
    if pose != 3:
        f.stroke("qWlWw", (25, 34), (16, 45), (17, 56))
        f.stroke("qWlWw", (33, 34), (40, 43), (35, 57))
        f.stamp(13, 36, tint(WEEDS, "hQ", "Qq"))
        f.stamp(18, 31, tint(COAT, "bBaA", "qQhQ"))
        f.stroke("qllWw", (32, 24), (45, 28+y), (48, 36+y))
        f.stamp(47, 35+y, tint(CLAW, "iIF", "wWl"))
        f.stamp(15+x, 18+y, tint(RIBS, "wFiI", "qLwl"))
    if pose == 3:
        f.stamp(16, 47, tint(WEEDS, "hQ", "Qq"))
    f.stamp(25+x, 7+y, PEAT)
    f.stamp(18+x, 5+y, WEEDS)
    f.stamp(18+x, 19+y, """
        WWlllWww........O
        lLlllLLlllllllLOo
        WwlLLllLlLlLLLloo
        wwwwwwwwwllllw
        llWw
        .llw
        .Wll
        ..llw
        ..Wll
        ...llw
        ...Wll
        ....ll
    """)
    if pose == 2:
        f.stroke("kWllWww", (24, 22), (36, 22), (47, 13))
        f.stamp(45, 10, tint(CLAW, "iIF", "WlL"))
        f.stamp(35, 24, REEDS)
    elif pose != 3:
        f.stroke("kWllWww", (19, 22+y), (11, 32+y), (20, 42+y))
        f.stamp(16, 41+y, tint(CLAW, "iIF", "WlL"))
        f.stamp(11, 32+y, "qhQ..qQ\nQq...Q\nqQ...q\nq....X\nQ\nX")
        f.stamp(30, 24+y, "lLllw\nWLllW\n.lLW\n.lLw\n.lW\n.lw")
    for a, b in ((4, 58), (11, 55), (21, 59), (34, 56), (39, 60), (45, 57)):
        f.stamp(a, b, "qQQhQQQqq\n..qqqqqqq")
    return f


# Out on the moor the dead still wear a scrap of red for the weather.
# The reed heads stand clear of the bent neck, even at map scale.
BOGWALKER_HEAD = """
.....wwwWWww
...wwWllLllWWw
..wWllhjjhhhQWw
.wWQhhjiijhhQhQw
.WQhjjIijhhhQQQq
wWQhhhhhQQQQhhQq
wWQQhhQQQQqqqqqqq
WlQhhQqkkkkQqqkkk
WWQhhQkkXYkqQkXkq
WwqQQQqkkkqQhqqQq
.wqQhhhQQqqQjhhQ
.wqqQQQQqkkkQiQq
..wqqQqkkIFIkiI
..wqQQqkkwwwkk
...wqQQqIikiFi
...wqqQhhQQQq
....wqqqqqqq
"""
BOGWALKER_CLOAK = """
..........rRRppRRRrr
.......rRRpPPpppRRRRrr
.....rRpPppRRRRprrrRRrr
...rRpPppRRRrrrrrrrrrrrr
..rRppRRRRRrrRRRRRRrrwrr
.rRpRRRRrrrRpppRRRRRRrrr
.rRRRrrrRppRRRRrrrrrrrr
rRRrrRpppRRrrrwwwwrrROO
rRrRppRRrrrwww..wwrrOGJO
rrRpRRrrrww.......rrOGOo
rRRRrrww...........rrro
RRrrww..............rr
rrww.................r
rw
"""
BOGWALKER_HAND = """
..QhhQq
.QhjhhQq
QhhQQQQQQ
QjQhqQqQhQ
QhQjqhqqQh
.hqhQhQ.QQi
.h.hQhQ..i
.i.Q.Qh
...i..i
"""


def bogwalker(pose):
    f = Creature()
    strike = pose == 2
    fell = pose == 3
    x, y = ((0, 0), (1, 2), (5, 1), (2, 20))[pose]
    # A torn hem flaps clear of the elbow and settles over the back heel.
    if not fell:
        f.stamp(4+x, 25+y, """
            ...........rRRRr
            ..........rRpRRr
            .........rRpRrrr
            ........rRpRrrr
            .......rrRRRrrr
            ......rRRRrrrr
            .....rRRRrrRrr
            .....rrRrrRrr
            ....rRRrrRRrr
            ...rRRrrRRrr
            ..rRrrrRrrr
            .rRrrr.rrr
            rrrr..rrr
            rr....rr
            r....rr
            .....r
        """)
    if fell:
        # Knees folded under the cloak, a boot jutting out behind.
        f.stroke("kQhhQQqk", (25, 50), (36, 57), (17, 58))
        f.stroke("klWWwwk", (13, 57), (5, 53), (4, 57))
        f.stroke("kIihQqqk", (20, 54), (9, 58))
    else:
        # One foot still shod, its fellow bare and stained with peat.
        f.stroke("kQhQQqqk", (30, 36), (40, 43), (37, 51))
        f.stamp(33, 47, """
            ..wwWWWWw
            .wLllWWWWWw
            .wwwwwwwww
            .wlWWWWww
            wWWWWwww
            wlWWwww
            .WWwwww
            .wWWWWww
            .wlWWWwwww
            .wWWWWWWllWWw
            .wwwwwwwwwwww
        """)
        f.stroke("kQhjhQQqk", (24, 37), (18, 45), (15, 56))
        f.stamp(12, 47, "....QhQq\n...wWwww\n..wiIIiWw\n..wwWWww\n.QhhQQq\n.QhQQq\n.QhQq")
        f.stamp(11, 55, ".QhhQq\nQhjhhQq\nQhhQQhhQQQ\nQQqQhhQhQhQ\nqqqqqiQiqii")

    # Two tall seed heads rock apart when the shoulder dips.
    for a, b in ((12-x, 6+y), (20+x//2, 3+y)):
        f.stroke("hQ", (23+x, 25+y), (a, b+5))
        f.stamp(a-1, b, ".O\nOlo\nLWo\nlWo\nWww\n.W")
    f.stroke("Qh", (23+x, 24+y), (14-x, 16+y), (9-x, 15+y))
    f.stroke("Qhj", (22+x, 23+y), (22+x, 13+y), (25+x, 10+y))
    # The far hand drags lower as the near one comes up to strike.
    a, b = ((45, 37), (46, 39), (39, 43), (48, 52))[pose]
    f.stroke("kQhQQqk", (34+x, 22+y), (42+x, 30+y), (a, b))
    f.stamp(a-3, b-1, tint(BOGWALKER_HAND, "jhQ", "hQq"))
    f.stamp(15+x, 19+y, """
        ....qqqqQQQQQQQQqqq
        ...qQQQhjjjjjjhhhQQqq
        ...qQQhhhhhhQQQQQQQqq
        ...qQQQQQQqqqqqQQqqqq
        ...qQhhhiiiiIiiiQiiiq
        ...qQhhiqkwwwwiiqiqq
        ...qQQhQqqiiiiiQiqQq
        ...qQhQqkkwwwwiiqQq
        ...qQQhqqiiiiiQiQq
        ...qQQQqqqqwwqqQq
        ...qqQQQQqqqqQQqq
        ...wWWwwqqqqqqqww
        ..wwWllLLllllllWww
        ..wWwwwwwwwWWwwwwW
        ..wWWWwwwwwwwwwww
        .wllWWWWwwwWllWWw
        .wWlWwwwWwwWlWWww
        wWWWWwwwwwwWWWwwww
        wWwWw.wWWw.wwWWw.w
        w.ww..wWw...wwww
        ...w...ww...w..w
        .......w
    """)
    # Slashed mantle and a bronze fastening.
    f.stamp(11+x, 19+y, """
        .....rRRRrr
        ....rRRRRrrr
        ...rRRRrrrrr
        ..rRRRrRrrr
        ..rRpRrRRrr
        .rRpRrrRrr
        .rRRrrRrrr
        .rRRrrRrr
        .rRrrrRrr
        rRRrrRrr
        rRrrrRrr
        rRrrRrr
        rrrRrrr
        rr.Rrr
        r.rrr
        ..rrr
        ..rr
        ..r
    """)
    f.stamp(14+x, 15+y, BOGWALKER_CLOAK)
    if fell:
        f.stamp(29, 34, tint(BOGWALKER_HEAD, "XYj", "kkh"))
        f.stroke("kQhjhQQqk", (24, 43), (20, 52), (33, 58))
        f.stamp(32, 54, "QhjhhQQQhhi\nQhhQQQhii\nQQqhQhQQi\n.qqQhhi\n...qqQhi")
        return f
    f.stamp(26+x, 6+y, BOGWALKER_HEAD)
    if strike:
        f.stroke("kQhjhQQqk", (24, 23), (36, 28), (50, 23))
        f.stamp(48, 18, """
            .......Qhjjjhi
            ...QhhhjQqqq
            ..QhjhQQQhhhhi
            .QhjhQQqqqqqq
            QhjhQQQhhhhQi
            QhhQQqqqqqq
            QQqqQQQhhhi
            .qqQhQq
            ...Qhhi
        """)
        f.stamp(56, 27, "q..X\nQ\nX")
    else:
        f.stroke("kQhjhQQqk", (21+x, 23+y), (15+x, 34+y), (25+x, 41+y))
        f.stamp(12+x, 32+y, ".QhjjhQQ\nQhIihhQq\nQhhQQQq\n.QQqqq")
        f.stamp(21+x, 40+y, BOGWALKER_HAND)
        f.stamp(24+x, 49+2*y, "q\nX" if pose else "q\nQ\nX")
    return f


def lurker(pose):
    if pose == 3:
        return bones()
    f = Creature()
    x, y = ((0, 0), (-1, 2), (7, -4))[pose]
    # The legs fold almost double round the pelvis.
    for a, b, c in ((28, 43, 31), (17, 9, 10)):
        f.bone((a, 45), (b, 34), (c, 55), far=b > 30)
        f.stamp(c-1, 53, tint(CLAW, "FIi", "Iil"))
    f.bone((17, 45), (29, 45))
    f.stamp(14, 41, "lIIliilllliiillW\n.iIiillWWlliili\n..wiIilllliiiw\n....wwwllwwww")
    f.bone((18, 45), (17+x, 32+y), far=True)
    for i in range(10):
        f.stamp(13+i//3+x, 42-3*i+y, "wiiIw\nliIFiw\n.liIWw")
    f.bone((17+x, 17+y), (28+x, 11+y), (36+x, 17+y))
    f.stamp(14+x, 18+y, tint(RIBS, "iIF", "Wli"))
    f.stamp(29+x, 15+y, tint(SKULL, "iIFX", "WlIp"))
    f.stamp(30+x, 26+y, "wiiw..wIi\n.wllwwilw\n..wwillw\n....www")
    f.bone((15+x, 20+y), (9+x, 32+y), (23+x, 49))
    f.stamp(21+x, 48, CLAW)
    if pose == 2:
        f.bone((34, 14), (32, 29), (48, 27))
        f.stamp(47, 25, CLAW)
    else:
        f.bone((25, 19+y), (44, 32+y), (35, 43+y))
        f.stamp(34, 42+y, CLAW)
    return f


CREATURES = {
    "ghoul": strip_poses(ghoul),
    "bog_dead": strip_poses(bog),
    "bogwalker": strip_poses(bogwalker),
    "niche_lurker": strip_poses(lurker),
}

# Three ranks of honoured dead. Each keeps a different regalia in the
# resting pose, where the looter has time to read the danger.
CUIRASS = """
......GGGGGGGGGO
....OOGo11111oGGOo
..OOGoo222322211oOGo
.OooO1223333332211oOo
o1oo122331122333221oO
11112333222332333211o
.1123332223321222211
..11111233223111111
...122321111123221
...111122332211111
...11221122112221
...11112222111111
...wWOooOGGGOooWw
...WwWwOGJJJGOwwW
..oOOOOOGGpGGOOOOO
..wWwwwwOGGGOwwwww
..w1OGo1ooooo1oGO1
.w12211oRRpRRo11221
.w12121oRpRRRo12121
w121211oRRpRro112121
w121211orRpRro112121
1111.11orRRrro11.111
.o.o..1orRrrro1..o.o
.......oorrroo
........oOGOo
..........G
"""

MASK = """
.......OGGGO
.....OGJJJJGGO
...OGJGGGGGGGGO
..OGGGOOGGGOOGGO
.OJJGGOGJJJGOOGGO
.OGGOOGGRpRGGOOGO
.OOooOOOGGGOOoooO
.OoGGOoooooooOGGo
oOGOoOGGGGGGGOoGGo
oOGoGGooOGOooGGoOo
oOGoGkkkoGokkkGoOo
oOGoOOYkoGokYOOoOo
oOGooGGOOGOGGGoOGo
oOOoOGGoGGGoGOooOo
ooo.oOGooooGGo.ooo
oo..oOOGGGGGOo..oo
o....ooGOOOGo....o
.....oOOGGGOo
.......oooo
"""
TORC = """
O................G
GGo............oGG
.OOGOo......oOGGO
...oOGGGGGGGGOo
......oGJGo
......oGXGo
.......oGo
"""

DIADEM = """
...........J
..G........JG........G
..GO......GJO.......GO
..JGO.....GJO...G..JGO
..OGO.G..GJGG...G..GO
..OGO.GO.GGGO..GO.OGO
...OGOOGOGJGGOGGOGGO
...OGGGGOGRROGGGGGGO
...OOGGOGRJpRGOGGOOO
....oOOOOORROOOOOOo
....oGGGGGGGGGGGGGo
....oooOoooooooOooo
"""


def sword(f, x, y, attack, edge):
    if attack:
        f.stroke(tint("k4321k", "43", edge), (x, y), (58, y))
        f.stamp(56, y-2, tint("443\n33332\n222221\n1111", "43", edge))
        f.stamp(x+4, y-6, "G\nOG\n.O\n.GO\n.GO\n.GO\n.GO\n.GO\n.GO\n.GO\n.O\nOG\nG")
    else:
        f.stamp(x-2, y-27, tint("...4\n..43\n..432\n" + ".44321\n"*19, "43", edge))
        f.stamp(x-5, y-6, "G.........G\nOGGOoooOGGO\n..OOGJGGO\n....wLw\n"+
                "....wLw\n"*7 + "....OGO\n.....G")
    f.stamp(x-2, y-2, ".iiIIi\niFIIFi\nIiIiiw\nwFiFii\n.wiwi")


def noble(pose, rank):
    f = Creature()
    lord = rank == "king"
    masked = rank == "mask"
    step = pose == 2
    x = 4 if step else 0
    y = (0, 1, 2, 1)[pose]
    if not masked:
        f.stamp(6+x, 15+y, tint(CLOAK, "bBaA", "rRpP" if lord else "vBaA"))
    f.stamp(12, 37, tint(LEGS, "fdDHwWlL", "wiIFwliI" if masked else "k123K123"))
    if masked:
        f.stamp(16, 29, tint(COAT, "bBaA", "qQhi"))
    elif not lord:
        f.stamp(14, 33, tint(COAT, "bBaA", "vVBa"))
    if step:
        f.stroke("kiIFIik", (34+x, 22+y), (41, 28), (47 if masked else 44, 27))
    else:
        f.stroke("kiIFIik", (35, 20+y), (41, 32+y), (47, 31+y))
    if masked:
        f.stamp(17+x, 16+y, tint(RIBS, "wFiI", "qFhi"))
        f.stamp(17+x, 20+y, TORC)
        f.stamp(22+x, 5+y, MASK)
        f.stamp(17, 30, "ooOGGGGGGGGGGGGOO\nwwwOOOOOOOGXGOOOOw\noOOoooooooOGOoooooo")
    elif lord:
        f.stamp(17+x, 16+y, CUIRASS)
        f.stamp(25+x, 9+y, tint(SKULL, "X", "p"))
        f.stamp(19+x, 2+y, DIADEM)
    else:
        f.stamp(17+x, 15+y, tint(CUIRASS, "orRpOG", "1vVUBa"))
        f.stamp(21+x, 5+y, """
            ..........3
            ..........43
            .3.......343......3
            .43...333343333..34
            ..4333a333A3333334
            ..133a3a2222aaaa3a
            ...12a22233333221
            ...1222aa3X3aa221
            ...2211111111111
            ..2211
            ..211
            .2211
            .2111
            .21
        """)
        f.stamp(16+x, 19+y, TORC)
        f.stamp(24+x, 11+y, tint(SKULL, "iIF4X", "23A4Y"))
    if lord:
        f.stamp(10+x, 19+y, tint(NEAR, "fdDH", "1234"))
        f.stamp(7+x, 22+y, tint(SHIELD, "wWl", "krR"))
        f.stamp(12+x, 26+y, "....J\n.G..G..G\n.GOGGOG\n.OGGGGO\n.OkkGkkO\n..OGOOG\n...GGG\n...O.O")
    else:
        f.bone((19+x, 21+y), (12+x, 32+y), (18+x, 38+y))
        f.stamp(14+x, 34+y, "GGOO\nOGGGO\n..Oo")
        f.stamp(17+x, 38+y, tint(CLAW, "IF", "OG") if masked else CLAW)
        f.stamp(20+x, 40+y, "G.G.G\n.O...G")
    if pose == 3:
        return f.down()
    if masked:
        f.stamp(47 if step else 43, 25 if step else 29+y, tint(CLAW, "IF", "OG"))
    else:
        sword(f, 44 if step else 47, 27 if step else 32+y, step, "43" if lord else "YX")
    return f


# Basalt, squared off joints and the blind face of a buried idol.
RINGED = """
.........iI
..iIi..iFIi
.iFIIiIFIi
iIFIIIIIi..J
wiIIIFIIIJGOI
.wiIIIIIIIiiw
..wwiiiiiw
"""


def groom(pose):
    """The waiting husband: rusted plate, lank hair, and a hand held out
    for somebody to take. The ring is still on it."""
    f = Creature()
    step = pose == 2
    x = 4 if step else 0
    y = (0, 1, 2, 1)[pose]
    f.stamp(6+x, 15+y, tint(CLOAK, "bBaA", "KwWi"))
    f.stamp(12, 37, tint(LEGS, "fdDHwWlL", "wiIFkwWl"))
    f.stamp(14, 33, tint(COAT, "bBaA", "KwWi"))
    # The arm he holds out, level, palm up. A blow is the same arm swung.
    if step:
        f.stroke("k1oO1k", (34+x, 22+y), (42, 23))
        f.bone((42, 24), (48, 27))
        f.stamp(46, 24, CLAW)
    else:
        f.stroke("k1oO1k", (34, 21+y), (40, 27+y))
        f.bone((40, 27+y), (46, 28+y))
        f.stamp(45, 23+y, RINGED)
    f.stamp(17+x, 15+y, tint(CUIRASS, "GJ1234OopRr", "OLwoOLo11Kk"))
    f.stamp(24+x, 7+y, tint(SKULL, "X", "a"))
    # Hair the damp has kept.
    f.stamp(20+x, 4+y, """
        ......WWlWWW
        ....WWlLlWWlW
        ...WlLWWWwwWWw
        ..WlWWwwwwwwww
        ..WlWww.....w
        ..WWWw
        .WlWw
        .WlWw
        .WWww
        WlWw
        WWw
        Ww.w
        w
    """)
    # The arm at his side drags what is left of its glove.
    f.bone((18+x, 21+y), (12+x, 32+y), (15+x, 41+y))
    f.stamp(11+x, 17+y, "..oOLo\n.oOLLOo\noOLOOo1\nooOoo11\n.1oo1")
    f.stamp(11+x, 40+y, CLAW)
    return f.down() if pose == 3 else f


IDOL = """
.......2222222
.....23333333322
....2334444333332
...233322222233332
..23222aaa33aaa2221
.2322a3333333333a221
.22aa322222222223a21
.11a333333333333aa11
.2222222222222222221
.1222321112221112321
.122131kkk221kkk1311
..12111222222222111
..12133322333223321
..12123222333222321
..12122211111112221
...112222333332221
....1112222222211
.....11111111111
"""
STONE = """
....2222222222222222
..233333333333333333322
.23444333222222333444332
2333333222333322233333221
2333322223111132223322221
2223222231333313222322211
112222223132231322222221
.1112222313333132222111
..11222223111132222211
...122222233332222221
...112233322223332211
...111122222222221111
....1233333333333221
....1322222222222321
....1223333333332221
....1111111111111111
...122233333333322221
..12222322222222322221
..12222323333332322221
.1222213232222323122221
.1222213232222323122221
112221132322223231122211
111111132322223231111111
.......1233333321
.......1111111111
"""


def warden(pose):
    f = Creature()
    if pose == 3:
        for x, y in ((5, 48), (22, 45), (34, 41), (42, 51)):
            f.stamp(x, y, "....2222\n..23333221\n.2333332221\n23222222211\n12222222111\n11111111111")
        f.stamp(13, 42, IDOL)
        return f
    x = 3 if pose == 2 else 0
    for a in (13, 31):
        f.stamp(a, 35, """
            .233332221
            .233322221
            .233222211
            .233222211
            .232222211
            .111111111
            23333333221
            12222222211
            .111111111
            .233322211
            .233322211
            .233222211
            .233222211
            .232222211
            .232222211
            .232222211
            .232222211
            .232222211
            23333333221
            11111111111
            1233322222211
            122233333333221
            122222222222211
            111111111111111
        """)
    f.stroke("k233332221k", (36+x, 24), (43, 34), (48, 30))
    f.stamp(15+x, 19, STONE)
    f.stamp(17+x, 4, IDOL)
    if pose:
        f.stamp(24+x, 14, "XX...XX\n..X.X")
        f.stamp(25+x, 24, "XX\nXYX\n.X")
    f.stroke("k2333322211k", (15+x, 24), (11+x, 32), (18+x, 40))
    f.stamp(6+x, 17, """
        ....2222222222
        ..2333333333332
        .233444433333322
        2333322222222221
        2332222222222111
        2332222111221111
        222222211112111
        1111111
    """)
    f.stamp(8+x, 20, "3....2\n.3..22\n..32\n..12\n.21\n.1")
    f.stamp(29+x, 26, "1.....2\n.1...12\n.12.1\n..11\n...12\n...21\n..1")
    f.stamp(13+x, 37, "222222222\n2323232321\n2323232321\n1212121211\n1212121211\n.11111111")
    a, b = (52, 25) if pose == 2 else (48, 6)
    f.stroke("k32321k", (32, 34) if pose == 2 else (47, 56), (a, b+5))
    f.stamp(a-8, b, """
        .23333333333333322
        2344444333333333321
        2332222222222222221
        2321112222222222111
        2321112222222222111
        1222222222222222111
        1222222222222221111
        .11111111111111111
    """)
    f.stamp(39 if pose == 2 else 45, 28, "133333321\n122122121\n123333321\n122222211\n122222211\n111111111")
    return f


CREATURES.update({
    "wight": strip_poses(lambda n: noble(n, "frost")),
    "masked_dead": strip_poses(lambda n: noble(n, "mask")),
    "barrow_lord": strip_poses(lambda n: noble(n, "king")),
    "stone_warden": strip_poses(warden),
})

# The heap heaves up on two sets of stolen arms. Don't let the rear
# skulls blink in unison with the one in front.
def heap(pose):
    f = Creature()
    y = (0, 2, -3, 10)[pose]
    for x, v in ((6, 48), (22, 52), (40, 48)):
        f.bone((x, v), (x+10, 58), (x+16, 50), far=True)
        f.bone((x+1, 58), (x+14, v), far=True)
    for x, v in ((7, 27), (20, 20), (31, 25), (39, 32), (14, 33)):
        f.stamp(x, v+y, tint(RIBS, "IF", "iI"))
    for i, (x, v) in enumerate(((15, 16), (28, 12), (39, 22), (6, 30),
                                (14, 37), (33, 35), (24, 26))):
        face = mirror(SKULL) if i in (0, 3, 4) else SKULL
        if pose == 3 or (i+pose) % 3 == 0:
            face = tint(face, "X4FI", "kFIi")
        f.stamp(x, v+y, face)
        if pose != 3 and (i+pose) % 2:
            f.stamp(x+5, v+y+13, "i..i..i\n.IiIiIi\n..iIIi")
    if pose == 3:
        return f
    f.bone((29, 43+y), (24, 51), (34, 55))
    f.stamp(32, 52, CLAW)
    f.bone((17, 26+y), (8, 24+y), (6, 42))
    f.stamp(2, 41, mirror(CLAW))
    if pose == 2:
        f.bone((34, 38), (44, 32), (48, 21))
        f.stamp(47, 19, CLAW)
        f.bone((37, 17), (41, 10), (50, 7))
        f.stamp(48, 5, CLAW)
    else:
        f.bone((40, 36+y), (51, 41+y), (49, 51))
        f.stamp(47, 50, CLAW)
        f.bone((21, 21+y), (15, 14+y), (18, 7+y))
        f.stamp(16, 6+y, CLAW)
    return f


BONE_CROWN = """
...........4
4..........F........4
F.........IFI......FI
FI........IFI......I
.IF...I..IFII..F..FI
.IFI..F..IFIi..I..Ii
..IFI.IF.IFi..IF.IFi
..IFIiIFIIFiIIIFIFi
...IFIIFIFGiIIFIFi
...iIIIFGXXGiFIIii
....iIOGXYYXGOIii
.....iIOGXXGOIii
.....iFFIGGIFFIi
.....iIi....iIIi
.....Ii......iIi
....iI........Ii
"""
CURSE = """
..........X
...X.....XY
..XX....XYX...X
...XYY.XXY..XX
...XYYYXYX.XX
.X..XYYXYYYX
.XX.XYYYYYYXX
..XXYYYY4YYX.X
...XYY444YYXX
...XXYY4YYX
....qXYYYX
.....qXXX
"""


def lich(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (3, 2), (0, 0))[pose]
    if pose == 3:
        f = bones()
        f.stamp(28, 38, tint(BONE_CROWN, "XY", "12"))
        return f
    f.stamp(5+x, 15+y, tint(CLOAK, "bBaA", "kqBX"))
    for a in (9, 21, 29):
        f.stamp(a, 35, tint(COAT, "bBaA", "kqB2"))
    f.stamp(16, 35, tint(COAT, "bBaA", "kbBX"))
    f.stamp(18+x, 16+y, tint(CUIRASS, "123orRp", "kbB1qBX"))
    f.stamp(19+x, 20+y, tint(TORC, "OG", "IF"))
    f.stamp(22+x, 12+y, tint(SKULL, "iIF4", "23A4"))
    f.stamp(17+x, 2+y, BONE_CROWN)
    f.stamp(14+x, 24+y, "IiFFi\ni..Ii\n...i.F.II\n.....i..F.iI\n........i..F")
    f.bone((19+x, 24+y), (10+x, 34), (11+x, 43))
    f.stamp(7+x, 41, mirror(CLAW))
    f.stamp(9+x, 36, "oGGo\nOGGGO\nooOoo")
    if pose == 2:
        f.bone((37, 24), (43, 26), (50, 25))
        f.stamp(47, 23, CLAW)
        f.stamp(45, 10, CURSE)
        f.stamp(58, 18, "..X\n.XY\n.X\nX")
        f.stamp(46, 33, "..X....X\n..Y...X\n.X...X\n..X")
    else:
        f.bone((35, 25+y), (43, 33+y), (48, 26+y))
        f.stamp(45, 24+y, tint(CLAW, "iIF", "23A"))
        f.stamp(44, 11-y, CURSE)
    return f


CREATURES.update({
    "bone_heap": strip_poses(heap),
    "waiting_husband": strip_poses(groom),
    "hand_of_the_lich": strip_poses(lich),
})
