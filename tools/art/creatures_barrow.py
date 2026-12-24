"""The hound, the bowman, the cairn walker, the keener, the burnt man and
the guard behind his shield, for the older look. The newer one draws them
in `barrow_dead.py`."""

from bestiary import CLAW, RIBS, SKULL, Creature, strip_poses, tint
from creatures_dead import PEAT
from players import CLOAK, COAT, LEGS, NEAR, SHIELD

HOUND = """
....iI
...iIFi
...iIFIi
..iIFFIIii
.iIFFkkIFIii
iIFFIkXkIIFIiii
iIIFIkkkIIIFFIIik
wiIIIIiIIIIIIIkkk
.wiIIkkIFkFkFkkk
..wikkkkkkkkkkk
..wiIIkFkFkFkF
...wwiIIIIIIi
.....wwiiiiw
"""
GAPE = """
....iI
...iIFi.....iii
...iIFIi.iiIFkk
..iIFFIIiIFFIkk
.iIFFkkIFIIFkF
iIFFIkXkIIkF.F
iIIFIkkkIkFrR
wiIIIIiIkkrRRp
.wiIIkkkkrRkF
..wiIIkkkkFkF
...wwiIIFkIIIi
.....wwiiIIi
"""


def hound(pose):
    f = Creature()
    if pose == 3:                                              # what looks like any heap of bones
        f.bone((12, 53), (25, 50), (33, 56), far=True)
        f.bone((40, 57), (50, 50), (57, 55), far=True)
        f.stamp(16, 47, """
            .....kFi..kFi
            ..kFikFIkFIkFi
            .kFIkFIkFIkFIkFi
            .FIkkFIkFIkFIkFi
            kFikkFikFIkFIkFIi
            kFikkFikFikFIkFIi
            kFikkFikFikFikFIi
            kIikkIikFikFikFii
            kIikkIikIikFikIi
            .kkkkkkkkkkkkkk
        """)
        f.bone((6, 57), (17, 59), (27, 57))
        f.bone((33, 58), (43, 59), (53, 57))
        f.stamp(38, 50, "oO\nGOo\nOGGO\n.OJGO\n..OGGO\n...ORGo\n....oo")
        f.stamp(41, 46, tint(HOUND, "X", "k"))
        return f
    leap = pose == 2
    y = (0, 1, -2, 0)[pose]
    f.stroke("wIiw", (13, 32 + y), (8, 28 + y), (5, 20 + y))
    f.bone((18, 34 + y), (24, 42), (21, 48), (23, 57), far=True)
    f.bone(*(((41, 34 + y), (48, 39), (53, 47)) if leap else ((40, 34 + y), (43, 44), (42, 57))), far=True)
    f.stamp(20, 30 + y, """
        kkkkkkkkkkkkkkkkkkkkk
        kFikFikFikFIkFIkFIkkk
        FikFikFikFIkFIkFIkFIk
        FikFikFikFikFikFIkFIk
        IikFikFikFikFikFikFIk
        kIikFikFikFikFikFikIk
        .kIikFikFikFikFikFikk
        ..kIikFikFikFikFikFik
        ...kwikFikFikFikFikk
        .....kwikIikFikFikk
        .......kkwikIikIk
        ..........kIIFFIk
    """)
    f.bone((14, 32 + y), (24, 29 + y), (34, 28 + y), (43, 25 + y))
    for k in range(9):
        f.stamp(14 + 3 * k, 26 + y - k // 3, "F\nI\ni")
    f.stamp(33, 23 + y, "..a.A..a\n.aAbaAa.a\naLbLaLLba\n.lLlLbLl\n..l.ll.l")
    f.bone((17, 34 + y), (22, 43), (14, 49), (16, 57))
    f.bone(*(((40, 34 + y), (49, 36), (56, 42)) if leap else ((40, 34 + y), (36, 44), (37, 57))))
    for x, v in ((14, 57), (21, 57)) + (((54, 42), (51, 47)) if leap else ((35, 57), (40, 57))):
        f.stamp(x, v, "iIFIIi\nIiIiIFi\ni.i.i.i")
    f.stamp(42, 11 + y, GAPE if leap else HOUND)
    f.stamp(39, 21 + y, "oO\nGOo\nOGGO\n.OJGO\n..OGGO\n...ORGo\n....oo")
    return f


def bowman(pose):
    f = Creature()
    up = pose == 2
    y = (0, 1, 0, 1)[pose]
    f.stamp(11, 9 + y, "r.F..r\nrRFi.rR\n.RrFirR\n..iWiiW\n..WlWlWl\n..lWllWWl\n...lWllWWl\n...lWllWWl\n....lWllWWl\n....lWllWWl\n.....lWllWl")
    f.stamp(7, 17 + y, tint(CLOAK, "bBaA", "qQhH"))
    f.bone((27, 39), (21, 48), (17, 57), far=True)
    f.bone((34, 39), (41, 47), (42, 57))
    for x in (13, 39):
        f.stamp(x, 50, ".wWWLw\n.wlllw\n.wWWLw\n.wWWLw\n.wlllw\n.wWWWw\n.wWWWLww\n.wWLLWWWw\n.wwwwwwwww")
    f.stamp(20, 17 + y, RIBS)
    f.stamp(20, 32 + y, "lWWWWWOGOWWWWWl\nqQhQqQQhQqQQhQq\nqQhQqQQhQqQQhQq\nqQhQq.QhQq.QhQq\n.QhQ..QhQq..hQq\n.qhQ..Qh.q..hQ\n..hq..Q.....Q\n..Q")
    f.stamp(22, 18 + y, "Wl\nLWl\n.LWl\n..LWl\n...LWl\n....LWl\n.....OGl\n......LWl\n.......LWl\n........LWl\n.........LWl\n..........LW")
    f.stamp(28, 8 + y, tint(SKULL, "X", "h"))
    f.stamp(20, 2 + y, """
        ........hhQQQQ
        ......hhQQQQQQQQ
        .....hQQQQQQQQqqqq
        ....hQQQQQQqqqq
        ....hQQQQqqq
        ...hQQQQqq
        ...hQQQQq
        ...hQQQqq
        ...hQQQqq
        ...hQQqqq
        ...hQQQqqq
        ...QhQQQqqq
        ..hQQhQQQqqqqq..qQQ
        .hQQQQhhQQQQQQQQQQQq
        .QQQQQQQhhhhQQQQQQqq
        ..qqQQQQQQQQQQqqqqq
        .....qqqqqqqqqq
    """)
    x, v = (47, 23) if up else (45, 32 + y)
    f.bone((37, 21 + y), ((37 + x) // 2, 24 if up else 29 + y), (x, v))
    if up:
        f.stroke("E", (43, 7), (34, 22), (43, 40))
        f.stroke("wLn", (42, 6), (47, 11), (49, 18), (48, 23), (49, 29), (47, 36), (42, 41))
        f.stroke("E", (34, 22), (57, 22))
        f.stamp(55, 20, "3\n443\n34444\n223\n2")
        f.bone((21, 21), (24, 28), (33, 23))
        f.stamp(31, 20, "iIFi\nIIiFI\niFIi")
    else:
        f.stroke("E", (43, 12), (43, 55))
        f.stroke("wLn", (42, 11), (46, 16), (49, 25), (47, 32), (49, 40), (46, 50), (42, 56))
        f.bone((21, 21 + y), (15, 31 + y), (18, 38 + y))
        f.stamp(15, 38 + y, "iIFi\nIiIFi\nI.i.I\ni.I.i")
    f.stamp(x - 1, v - 2, "iIFI\nIFIi\niIFI\nIFIi\n.wiw")
    return f.down() if pose == 3 else f


STONE = ("..7887\n.788887\n77888776\n67777766\n.6666655\n..5555",
         ".78887\n7888877\n7777776\n6677665\n.55555",
         "..hQhQ\n.7hQ887\n77888776\n67777665\n.6666555\n..555")


def cairn(pose, bare=False):
    f = Creature()
    up = pose == 2
    y = (0, 1, 0, 0)[pose]
    if pose == 3:                                              # the cairn again
        for k, (x, v) in enumerate(((10, 48), (18, 44), (26, 41), (34, 43), (42, 47), (6, 54), (14, 53), (22, 50),
                                    (31, 50), (39, 53), (47, 54), (10, 57), (19, 57), (28, 56), (36, 57), (52, 56))):
            f.stamp(x, v, STONE[k % 3])
        f.stamp(46, 50, tint(CLAW, "iIF", "wWl"))
        f.stamp(24, 47, "wWllWw\nWkkWkk\nWkjWkj")
        return f
    leg = "wWlllWw\nwWWllWWw\n.wWWlWWw\n.wWWllWw\n.wWWWlWw\n..wWWlWw\n..wWWWWw\n..wWWlWw\n..wWWWWw\n..wWWlWWw\n..wWWWllWWw\n..wwWwWwWwww"
    f.stamp(18, 47, leg)
    f.stamp(34, 47, leg)
    f.stamp(18, 18 + y, "\n".join("w" + "WWlWWlWWWlWWWlWWlWWWlWWl"[k % 5:][:19] + "w" for k in range(30 - y)))
    if up:
        f.stroke("wWllLWw", (20, 24), (12, 19), (8, 11))
        f.stroke("wWllLWw", (39, 23), (47, 17), (52, 10))
        f.stamp(1, 4, "..W..W\nW.l..l.W\nl.lW.l.l\nWlWlWlWl\n.WllllW\n..WllW")
        f.stamp(48, 3, "..W..W\nW.l..l.W\nl.lW.l.l\nWlWlWlWl\n.WllllW\n..WllW")
        limbs = ((12, 18), (43, 17), (6, 11), (49, 10))
    else:
        f.stroke("wWllLWw", (19, 24 + y), (12, 33 + y), (13, 44 + y))
        f.stroke("wWllLWw", (39, 23 + y), (47, 32 + y), (48, 43 + y))
        f.stamp(9, 43 + y, "WlllWW\nWlWlWlW\nW.l.W.l\nl.W.l.W")
        f.stamp(45, 42 + y, "WlllWW\nWlWlWlW\nW.l.W.l\nl.W.l.W")
        limbs = ((9, 27 + y), (44, 26 + y), (8, 35 + y), (45, 35 + y))
    wall = [(16, 43), (23, 44), (30, 43), (36, 42), (14, 37), (21, 38), (29, 38), (37, 37), (15, 32), (30, 32), (38, 31),
            (14, 26), (22, 28), (31, 27), (39, 25), (15, 20), (36, 20), (20, 23)]
    if bare:
        f.stamp(20, 23 + y, RIBS)
        wall, limbs = wall[:3] + wall[15:16], limbs[:1]
    for k, (x, v) in enumerate(wall):
        f.stamp(x, v + y, STONE[k % 3])
    if not bare:
        f.stamp(23, 33 + y, "iIkIi\nwIIIw\niIkIi")
    for k, (x, v) in enumerate(limbs):
        f.stamp(x, v, STONE[k % 3])
    f.stamp(23, 8 + y, PEAT)
    for k, (x, v) in enumerate(() if bare else ((21, 7), (32, 6), (26, 3))):
        f.stamp(x, v + y, STONE[(k + 1) % 3])
    if up:
        for k, (x, v) in enumerate(((56, 24), (55, 38), (1, 27), (16, 3))):
            f.stamp(x, v, "788\n776\n.65")
    return f


WAIL = """
....2333332
..23344443332
.2334444443332
.2333344433332
23kkk344kkk332
23kvkk34kvkk32
.3kkk3443kkk3
.3v33344333v3
.3v333kk333v3
..v33kkkk33v
..v3kkrrkk3v
..v3kkrrkk3
...3kkrrkk2
...23kkkk32
....233332
.....2222
"""


def keener(pose):
    f = Creature()
    up = pose == 2
    y = (0, 1, 0, 0)[pose]
    if pose == 3:                                              # an empty shawl, let fall
        f.stamp(8, 44, """
            ...............11112111
            ............1122222222111
            ..........11223322222222111
            .......kk1123334433322222211
            .....kkkk1233444443332122211
            ...kkkkkk123kkk4kkk332112221111
            ..kkkkkk1123kvk4kvk3321112222221111
            .kkkkk511223333kk3332115511222222111151
            kkkk5511122233kkkk33211555111122222211151
            kkk551111222111111111555551112112222221111
            .k55111122221111112211555511111211222222111
            .551111222111155111221115555111112111222221
            5511112221115555111122111555551111111111222
            .5555555555555555555555555555555555555555
        """)
        return f
    # hair and robe
    rows = []
    for k in range(38 - y):
        half = 8 + k * 9 // 38
        row = "".join("5" if (i * 3 + k // 6) % 7 == 0 else "2" if (i * 3 + k // 6) % 7 == 3 else "1" for i in range(2 * half))
        rows.append("." * (18 - half) + "k" + row + "k")
    f.stamp(12, 22 + y, "\n".join(rows))
    f.stamp(24, 34 + y, "eEEeEEeEEeEEe\n.....eEe\n......E\n......E\n......e\n......E\n......E\n......e\n.....EeE")
    f.stamp(20, 3 + y, """
        .......11111111
        .....112222222211
        ....11222222222221
        ...1122222222222221
        ..k1122222222222222
        ..k1122222222222221
        .kk1122222222222221
        .kk112222222222222
        .kk112222222222222
        .kk112222222222222
        kkk11222222222222
        kkk11222222222222
        kkk11222222222222
        kkk112222222222211
        kkk1122222222222211
        kkk11122222222222211
        kk1112222222222222211
        kk11112222222222222221
        k.111112222222222222211
        k.1111112222222222222211
        k..11111122222222222221
        k....11111122222221111
        k.......1111111111
    """)
    f.stamp(24, 4 + y, WAIL)
    for x in (24, 37):
        f.stamp(x, 13 + y, "\n".join("kK"[n % 4 == 0] for n in range(15)))
    if up:
        f.stroke("k12211k", (21, 26), (13, 19))
        f.stroke("k12211k", (40, 26), (48, 19))
        f.stamp(7, 19, "1111\n.12211\n..12221\n...122211\n....11221")
        f.stamp(46, 19, "..1111\n.12221\n12221\n1221\n11")
        f.stroke("2343", (12, 18), (8, 10))
        f.stroke("2343", (49, 18), (54, 10))
        f.stamp(4, 3, "..3..3\n3.4..4\n4.43.4.3\n.4444344\n..34443\n...343")
        f.stamp(51, 3, "..3..3\n..4..4.3\n3.4.34.4\n4434444\n.34443\n..343")
    else:
        f.stroke("k122211k", (20, 26 + y), (18, 34 + y))
        f.stroke("k122211k", (41, 26 + y), (43, 34 + y))
        f.stroke("2343", (19, 32 + y), (26, 21 + y))
        f.stroke("2343", (42, 32 + y), (36, 21 + y))
        f.stamp(24, 15 + y, "3\n43\n344\n3443\n.443")
        f.stamp(35, 15 + y, "..3\n.34\n344\n443\n43")
    return f


FIRE = """
....p
...pR..p
...RpR.R
.p.RCpR
.RpCGpR.p
..RCGGCRR
.pRGJGCpR
.RCGJJGCR
.RCGJGGCR
..RCGGCR
...RRCR
"""


def pyre(pose, out=False):
    f = Creature()
    up = pose == 2
    y = (0, 1, 0, 1)[pose]
    if pose != 3 and not out:
        f.stamp(13, 13 + y, FIRE)
        f.stamp(18, 5 - y, FIRE)
    f.stamp(12, 37, tint(LEGS, "fdDHwWlL", "k5565566"))
    f.stroke("k5665k", (36, 22 + y), (44, 27 if not up else 19), (51, 23 + y if not up else 11))
    f.stamp(18, 16 + y, """
        .....55666....5666
        ...556677665556677665
        ..55667766555566776655
        .5566666655555566666655
        5566k66kk6k55k6kk6k6655
        556kRRkRpRRkkRpRRkRk655
        .56k66566656556665666k5
        ..5kpRRGpRRkRpGGRpRRk5
        ..5566656665566656665
        ...5kRpGRRkkRpRGRRk5
        ...556665665566566655
        ....5kRRpRkkRRpRk55
        ....55665555556655
        .....5566655566555
        .....5R66655566R55
        .....56R665556R655
        ....556RR6555R6655
        ....5566555555665
    """)
    f.stamp(19, 34 + y, "wWlWWlWWWlWWlWWw\nwWlWWlWWWlWWlWWw\n.WlWWlWWwlWWlWw\n.wlWWl.Wwl.WlWw\n..lWW..WW...lWW\n..wW...Ww...wW\n...w...W.....w")
    for x, v in ((20, 44), (18, 47), (16, 52), (39, 43), (41, 46), (41, 52)):
        f.stamp(x, v, "R\npR\n.p")
    f.stamp(24, 4 + y, """
        ....566776
        ..55667776655
        .5566R67766655
        .556Rp66677665
        5566R6666666655
        55kkkk66kkkkk65
        5kkGGkk6kGGkk65
        55kkkk6kkkkk665
        .5566R6kk66R655
        .55k66RR66R6k5
        ..5kFkFkFkFkk
        ..5kRpGpGpRkk
        ..5kkFkFkFkk
        ...5kkkkkk5
        ....556665
        .....5555
    """)
    if up:
        f.stamp(48, 3, tint(CLAW, "iIF", "567"))
        f.stroke("k56665k", (22, 23), (30, 33), (48, 31))
        f.stamp(46, 28, tint(CLAW, "iIF", "567"))
        f.stamp(30, 32, "RpR..RpGR..R")
    else:
        f.stamp(47, 18 + y, tint(CLAW, "iIF", "567"))
        f.stroke("k56665k", (20, 23 + y), (13, 32 + y), (15, 42 + y))
        f.stamp(12, 41 + y, tint(CLAW, "iIF", "567"))
        f.stamp(13, 28 + y, ".R\nRp\npR\n.R\n.R\n..R\n..p\n..R")
        f.stamp(50, 18 + y, "p...p")
    if out:                                                    # every coal in it black
        f.rows = [[{"R": "k", "p": "5", "G": "8", "C": "5", "J": "8"}.get(ink, ink) for ink in row] for row in f.rows]
    return f.down() if pose == 3 else f


def oathman(pose, bare=False):
    f = Creature()
    up = pose == 2
    y = (0, 1, 0, 1)[pose]
    f.stamp(6, 17 + y, CLOAK)
    f.bone((27, 40), (21, 48), (17, 57), far=True)
    f.bone((35, 40), (41, 48), (42, 57))
    for x in (13, 38):
        f.stamp(x, 49, "..1232\n..1232\n..1232\n..1232\n..1222\n..1232\n..1232\n.wWWWWw\n.wWLLWWWw\n.wwwwwwwww")
    f.stamp(18, 18 + y, "\n".join("." * abs(k - 10 > 0 and (k - 10) // 6) + "".join("1232"[(i + 2 * (k % 2)) % 4] for i in range(23 - 2 * abs(k - 10 > 0 and (k - 10) // 6))) for k in range(28 - y)))
    f.stamp(19, 35 + y, "wWWWWWWWOGGOWWWWWWWw\nlwwwwwwwOvBOwwwwwwwl")
    f.stamp(18, 16 + y, "..a.a..aa..a..a.a\n.aLbaLLabLaLLabLba\naLlLbLLlLbLlLLbLlLa\nlLlLlLLlLlLlLLlLlLl\n.l.lLl.l.lLl.l.l.l")
    f.stamp(24, 7 + y, tint(SKULL, "X", "v"))
    f.stamp(22, 1 + y, """
        ......OGGGO
        ....112GJ23321
        ...1123OG334332
        ..11223OG3344332
        ..11223OG3344332
        .1122233OG334332
        .1122233OG333322
        .OOGGGOOOGGJGGOO
        .oOOOOoooOGOOOoo
        ..122......O32
        ..122......O3
        ..1221.....O2
        ..1221.....O
        ...122
        ...12
    """)
    board = tint(SHIELD, "wWl", "bBF")
    if up:
        f.stroke("k1221k", (21, 22), (14, 18), (13, 13))
        f.stroke("wLw", (6, 18), (26, 5))
        f.stamp(25, 1, "...34\n.3444\n3444\n343\n2")
        f.stamp(11, 11, "iIFi\nIFIi\niIFi\n.ww")
        if bare:
            f.stroke("k1221k", (38, 22), (44, 27), (49, 24))
            f.stamp(47, 22, "iIFi\nIIiFI\niFIi")
        else:
            f.stamp(33, 17, board)
    else:
        f.stroke("k1221k", (37, 21 + y), (44, 27 + y), (47, 32 + y))
        f.stroke("wLw", (48, 14 + y), (48, 60))
        f.stamp(46, 3 + y, "..4\n..4\n.344\n.344\n23443\n23443\n23443\n.234\n.234\n..OO\n..RR")
        f.stamp(46, 30 + y, "iIFi\nIFIi\niIFi\nIFIi\n.ww")
        if bare:
            f.stroke("k1221k", (20, 21 + y), (14, 31 + y), (17, 38 + y))
            f.stamp(14, 38 + y, "iIFi\nIiIFi\nI.i.I\ni.I.i")
        else:
            f.stamp(11, 23 + y, board)
    return f.down() if pose == 3 else f


CREATURES = {
    "barrow_hound": strip_poses(hound),
    "barrow_bowman": strip_poses(bowman),
    "cairn_walker": strip_poses(cairn),
    "keener": strip_poses(keener),
    "pyre_dead": strip_poses(pyre),
    "oathman": strip_poses(oathman),
    # With what they wore knocked off, put out or split.
    "cairn_walker_bare": strip_poses(lambda n: cairn(n, True)),
    "pyre_dead_out": strip_poses(lambda n: pyre(n, True)),
    "oathman_bare": strip_poses(lambda n: oathman(n, True)),
}
