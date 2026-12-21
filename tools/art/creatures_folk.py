"""The people in data/text/camp.ron, in the looters' 64-pixel scale.

Feet and hems stay put on the second idle beat. The third frame is each
person's trade gesture.
"""

from bestiary import Creature, strip_poses, tint
from players import (CLOAK, COAT, FACE, FANGS, FAR, FIST, HOOD, JERKIN, LEGS,
                     NEAR, ROBE, Figure)

DYES = {
    "fence": dict(b="w", B="u", a="R", A="p", f="w", d="o", D="d", H="D"),
    "smith": dict(b="w", B="W", a="l", A="L"),
    "outfitter": dict(b="q", B="Q", a="h", A="j"),
    "alehouse_keeper": dict(b="r", B="R", a="p", A="L", v="2", V="3"),
    "old_digger": dict(b="W", B="l", a="L", A="I"),
    "bonesetter": dict(b="q", B="2", a="3", A="4"),
    "hedge_witch": dict(b="q", B="Q", a="h", A="j", d="i", D="I", H="F"),
    "hireling": dict(b="w", B="o", a="O", A="G", f="K", d="f", D="d", H="D"),
    "sealkeeper": dict(b="5", B="6", a="7", A="8"),
}

BOOTS = LEGS.translate(str.maketrans("fdDH", "K1Wl"))
SLEEVE = NEAR.translate(str.maketrans("fdDH", "bBaA"))
GIRDLE = """
...wWWwwwwWwwwwwww
..wWllWWwwWwOGGOWWW
.wLLlWWWWwWwGkOGOWw
.wWWwwwwwOwwOGGowww
wwwwwkkwwwkkwwwwwww
"""
BAG = """
..WlllllW
.WlLLllllw
wLllllllWWw
wllllllWWww
wWWwOOwwwWw
wlWWGOwWllw
wWlWwwWllWw
.wWllllWWw
..wwwwwww
"""
APRON = """
......aaaaaa
.....aaAAAAaaB
....BaAaaaaaaBB
....BaaBaaaaBaB
...BaaBBaaBBBaBB
...BaBBBaaaaBBaB
...BaBaaaaaaBBaB
...BaaaaaBBaaBaBB
..BaaaBBBBaaaaBBb
..BBaaaaaBaBBaaBb
..BBaaaBBaaaaBaBB
..BaBBBaaaaaaBBaBb
.BaaBaaaaaaBBBaaBb
.BaBaaaaaBBBBaaBaB
.BaBaaBBBBBaaaBBaBb
.BaBBBBaaaaaBBBaBBB
BaaBBaaaaaBBBBaBBaB
BaaBaaaBBBBaaBaBBaBb
BaaBaBBBBBaaaBaBBaBb
BaBaBBBBaaaaBaaBBaBB
aBaBBaaaaBBaBBaBBaBb
BaBaaaBBBBaBBaaBBaBb
aBaBBBBBBaBBaaBBBaBB
BBBBBBBaaBBaaBBBaaBb
BBaaaaaaBBaaBBBBaBBb
aaaaaaBBBBaaBBBaaBBb
BBBBBBBBBBBBBBBBBbbb
bbbbbbbbbbbbbbbbb
"""
PACK = """
....wwwwwwwwww
..wWGGGGOOOOLWww
.wGRppRRRRRRRoGWw
wGRRRrrrRrrrrOGWw
wOrRRRrrrrrrroOWw
.wooooooooooooow
.wWWlllllllllWww
wwlllllWWWWWWlllWw
wllWllWwllllWwllWw
wllWlWwlllWWwWllWw
wlWWwWWWWWWWwWllWw
wWWwWwwOGGOOwwWWww
wwwwWWwOwwGOwwwwww
wlWwWWwoOOoowWwWlw
wWlwWwwwwwwwWWwllw
wWlwWWWWWWWWWWwllw
wWlwWWllllllWWwllw
wWWwWlllllWWWWwWWw
wWwwoOOOOOOOoowwWw
.wWwwwwwwwwwwwWWw
..wwwwwwwwwwwwww
"""
CUP = """
....4..44
..444444444
.4FF4444FF44
.232F32222F21
1311F11F11F1211
23llFllFlWFw3121
23lWlWlWWWWw3..2
23lWlWlWWWWw3..3
23lWlWlWWWWw3121
13111111111111
.23333333332
"""
LANTERN = """
...222
..3...2
.32...22
.2.....2
..2...2
..GGGOO
.OGOOOOo
oOOOOoooo
.kJGDGOk
.kGGDGOk
.kGJJGOk
.kJJJGGk
.kGJJGOk
.kGGDGOk
oGOOOOOoo
.ooooooo
"""
SHOVEL = """
..232
..332
..332
3433332
3443332
3433322
2333221
2333221
.23321
..231
...2
"""
FIRE = """
..p
..pp...p
.ppR..pp
.pRp..Rp
pRppppRp
pDpDpRRRp
pDDGpppRp
pDGGGDppp
.pGJGGDp
.pGJJGDp
..DGGDp
...pRp
"""
BRAID = """
...vvV
..vVVv
..VVvv
.vvVV
.VVvv
.vvVv
..VVv
..vVVv
...vVV
...VVv
..vVVv
..VVv
..vVv
...GO
...vv
..vVVv
..vVv
..vv
"""


def fence(put, y, lift):
    # Garrow Pell's feather, glass and chained ledger.
    put(20, y+1, """
        .JJ
        JGJ
        JG
        .GO....RRpRRRR
        .OG..RpRpppRRRRr
        ..G.RpRrrrrRRRRRr
        ..GRRRrrrRppRRRrr
        ..OGGGGGGGGOOOOOo
        ...oOOOOOOOoooooo
        wwwwwwwwwwwwwwwwwwwww
    """)
    put(29, y+12, "G....OGGo\nO....GX4G\n.w..woGGo\n.wwww...O\n...ww..w\n....www\n.....w")
    put(17, 33, "..G.....G\n...G.O.O\n..WWOOOOW\n.WLlllllWw\nWOllllllWw\nWOllllllWw\nWOlllGOOw\nWOllllllw\nWOwwwwwww\n.IIIIIIIi")
    put(42, y+24-lift, "..OGG\n.GJJGO\n.GOGGO\n..OOO")
    if lift:
        put(42, y+16, "..J\n.JJJ\n..J")


def smith(put, y, lift):
    # Hild Ironmouth, hair tied up out of the sparks.
    put(23, y+3, """
        ...ooo
        ..oOOOo.oooooo
        .oOoooOoOLOOOOo
        .ooowwoOOOooooow
        ..woooOooowwwww
        ...wwoooow
        ..oowooww
        ..oOwow
        ..wooo
        ..oOo
        ..woo
        ..oOo
        ..woo
    """)
    put(33, y+11, "dDDDD\nd4kD")
    put(17, y+23, "fdff\n.dd\n...df\n.ffd")
    put(47, y+18-lift, "wLw\n"*22)
    put(40, y+14-lift, """
        33344433443333333
        44333223322333332
        33222212211222221
        32211112111111111
        32211112111111111
        21111111111111111
        1111...11....1111
    """)
    put(14, y+38, "21..21\n.21.21\n..211\n..32\n..12\n.21.21\n.2...2")


def outfitter(put, y, lift):
    # Dodd Tallow carries rope by the fathom.
    put(24, y+4, """
        ....BBaaaaaa
        ...BaaBBaBBBB
        ..BaaBBBBBBBbb
        .BaBBBbbbbbbbbb
        .BbooOOOOOOOOOoo
        .bOOOOOOooooooo
        .b
    """)
    put(28, y+13, "ooo..ooo\noOOooooOOoo\n.ooOowwwow\n..woooooow\n...woooow")
    put(7, y+15, """
        ...OGGGGGOO
        .OGOOooOOOoo
        .GO..OGGGOOGo
        Go..Go...oOGo
        Go.Go.....oGo
        Go.Go.....oGo
        Go.Go.....oGo
        Go.Go.....oGo
        Go..Go...oGOo
        .GO..OOOOOOo
        .OGGGOooooo
        ...ooooooo
    """)
    put(41, y+32-lift, LANTERN)


def keeper(put, y, lift):
    # Bruna's grey plait and sleeves rolled up to the elbow.
    put(21, y+2, """
        ....2222
        ...233332
        ..2332232..2222
        ..232322212333332
        ...222221233322222
        .....11123221111222
        .....1222211
        .....21221
        .....2211
        .....1111
    """)
    put(19, y+10, BRAID)
    put(13, y+26, ".IFFFFI\nIFIIIii\nIIIIii\n.iiii")
    put(32, y+15, "..RR\n.Ddd")
    put(43, y+24-lift, CUP)


def digger(put, y, lift):
    put(23, y+7, """
        .....WWWWWWWW
        ..WWllllLLllllw
        .WWlllWWWWWWWWWw
        wWWWWWWwwwwwwwwww
        wwwwwwwwwwwwwwwwww
        .w22ww
        ..33
        ..23
    """)
    put(30, y+15, """
        21....1
        23...3333
        332223111
        323333333
        233233322
        .32332332
        .2332232
        ..23323
        ...232
        ...22
        ...2
    """)
    put(46, 16-lift, "wLw\n"*38)
    put(44, 12-lift, ".33333\n32...32\n2.....2\n.2...2\n..232")
    put(44, 50-lift, SHOVEL)


def bonesetter(put, y, lift):
    # Callum's tonsure, wrapped wrist and bone saw.
    put(27, y+7, """
        ...ddDDDDD
        ..dDDHHHHHD
        .WddDDDDDDd
        .WllWWWWWWww
        .WWWWwww
        .Www
    """)
    put(35, y+13, ".dfDD\n..Dd")
    put(12, y+29, ".IIIIFi\nIFFIIii\nIIiiiIF\niIFFFFi\nIIIIiIi\n.iiiiii")
    put(16, 34, BAG)
    put(43, y+29-lift, """
        .WllWW
        .W..Ww
        .WllWW233333333332
        .wwwww344444333332
        ......333333332222
        ......232323232321
        ......2.2.2.2.2.2
    """)


def witch(put, y, lift):
    put(24, y+4, HOOD)
    put(29, y+9, "33..22222\n23..Iiii\n.3.iwwww\n.2.iijki\n..i...iFF\n......iiIF")
    put(27, y+15, BRAID.translate(str.maketrans("vV", "23")))
    put(25, y+21, FANGS)
    put(48, 19-lift, "wll\n"*41)
    put(44, 9-lift, """
        ...iIIIIi
        ..IFFFIIFi
        .iFFFIFFFFi
        .IFIiIIIIii
        .IikkIIkkIi
        .IikXIIkXii
        .iIIIkiIIii
        ..wiIkkiiw
        ...IIFIIF
        ...IiIiIi
        ..oooOoOoo
        .QhhQw.QhQ
        QhQhQ...QhQ
        hQ.hQ....Qh
        Q..Q
    """)
    if lift:
        put(40, 3, "..X..............X\n.XYX............XYX\n..X..............X\n..........X")
    put(12, y+36, ".QhhQ\n.QhhhhhQ\n.QhQhQQ\n..QQQQ")


def hireling(put, y, lift):
    put(23, y+5, HOOD)
    put(46, y+23-lift, "wLw\n"*20)
    put(43, y+13-lift, FIRE)
    put(44, y+24-lift, "3333333\n1222221\n.11111")
    put(8, y+32, ".2333332\n.2....12\n333333333\n233222222\n232222112\n.2221111\n..11111")
    if lift:
        put(40, y+4, "p\n..........G\n...D\n..............p")


def sealkeeper(put, y, lift):
    # A Sealkeeper in grey under a deep hood, a seal-stone carried on the
    # hip and raised in both hands for the gesture.
    put(23, y+4, HOOD)
    put(24, y+22, "...2222\n..233332\n...2222")
    put(37, 27+y-lift*2, """
        ....11111
        ...1222221
        ..12333321
        .1233443321
        .1234114321
        .1234114321
        .1233443321
        ..12333321
        ...1222221
        ....11111
    """)


TRADES = {
    "fence": fence, "smith": smith, "outfitter": outfitter,
    "alehouse_keeper": keeper, "old_digger": digger, "bonesetter": bonesetter,
    "hedge_witch": witch, "hireling": hireling,
    "sealkeeper": sealkeeper,
}


def pose(name, beat):
    figure = Figure(name, DYES)
    put = figure.stamp
    y = int(beat == 1)
    lift = 5 if beat == 2 else 0
    trade = TRADES[name]

    if trade in (fence, witch, hireling, sealkeeper):
        put(7, 17+y, CLOAK)
    if trade in (outfitter, hireling):
        put(6, y+10, PACK)
    put(14, 37, BOOTS)
    if trade in (fence, bonesetter, witch, keeper, sealkeeper):
        put(17, 35, COAT)
    if lift:
        put(36, 18, """
            ddddd
            dDDDdd
            ddDHDdf
            .ddDDDdf
            .fddDddf
            ..ffdddff
            ..ffdDDdf
            ...fdDDDDdd
            ...fdddddff
            ....wwooOOG
            ....wWlWww
        """)
    else:
        put(36, 18+y, FAR)
    reach = {smith: 4, hireling: 4, digger: 3, witch: 5}.get(trade, 0)
    if reach:
        put(39, 29+y-lift, "..dddddd\nfdDDDDDDdd\nfdDDDDddff\n.ffddddff\n..ffff")
    put(19, 16+y, ROBE if trade in (bonesetter, witch, keeper, sealkeeper) else JERKIN)
    if trade in (smith, keeper):
        apron = APRON
        if trade == keeper:
            apron = apron.translate(str.maketrans("bBaA", "WiIF"))
        put(20, y+19, apron)
    if trade == outfitter:
        put(21, 23+y, """
            ...WllllllllllW
            ..WllLLLlllllllW
            .WllLLlllllWWlllW
            wlllllllllWWWWlllW
            wlWllllllWWWWWWllW
            wWWWWWWWWWWWWWWWWw
            wwWWWWWWWWWWWWWWww
            .wwwwwwwwwwwwwwww
        """)
    put(20, 30, GIRDLE)
    if trade in (hireling, digger, outfitter):
        put(21, 34, BAG)
    put(11, 17+y, NEAR if trade in (smith, keeper, digger) else SLEEVE)
    put(29 if trade in (witch, digger) else 27, y+(9 if trade == digger else 7), FACE)
    trade(put, y, lift)
    grip = FIST if trade != witch else FIST.translate(str.maketrans("fdDH", "qQhj"))
    put(41+reach, 30+y-lift, grip)
    return figure.sprite()


CREATURES = {
    name: dict(size=64, idle=pose(name, 0), idle2=pose(name, 1), attack=pose(name, 2))
    for name in TRADES
}


# A fired-clay servant stands up in her palm. The smaller pieces on the
# velvet tray below are already hers.
SERVANT = """
....ddd
...dHHDo
...oDkDd
....oDd
..odDDDo
.odDHDddo
odoDddodo
ododDDodo
.ooDddoo
...dDdo
...dodo
..od.oo
..od.oo
.ooo.ooo
"""
TRAY = """
...O..................O
..oGokkkkkkkkkkkkkkkkoGo
..owoKKKKkkkkkkkkKKKKowo
..owoKKKKkkkkkkkkKKKKowo
..oWokkkkkkkkkkkkkkkkoWo
..oWokkkkkkkkkkkkkkkkoWo
..oWokkkkkkkkkkkkkkkkoWo
..oWokkkkkkkkkkkkkkkkoWo
..oWokkkkkkkkkkkkkkkkoWo
..oWokkkkkkkkkkkkkkkkoWo
..oWokkkkkkkkkkkkkkkkoWo
..owokkkkkkkkkkkkkkkkowo
.uUUuUuuuuuUuuuuUuuuuUuu
OGGOOOOOOOOOOGOOOOOOOOGGo
oOollWlWWWWwOOwWWWWllWOo
.wwwwwwwwwwwwwwwwwwwwww
"""
DOLL = """
..Dd
..od
.oDdo
oDodo
.odo
..do
.odo
.o.o
"""
PLUM_SKIRT = """
.........uuuuUUuuuuuu
........uUUuuuuuuUuuuu
.......uUUuuukuuuUUuuuu
......uUUuuuukkuuUUuukuu
......uUuuuuukkuuuUUukuu
.....uUUuuuuukkuuuUUukuuu
.....uUuuuuukkkuuuUUukkuu
....uuUuuuukkkkuuuUuukkkuu
....uUUuuukkkkuuUUuuukkuuu
....uUuuuukkkuuuUuuuukkuUu
...uuUuuukkkkuuUUuuuuukkuUu
...uUUuuukkkkuuUuuuuuukkuUu
..uuUuuukkkkuuUUuuuukuukkuuu
..uUUuuukkkkuuUuuuuukkukkuuUu
.uuUuuukkkkuuUUuuuuukkukkkuUu
.uUUuuukkkkuuUuuuuuukkukkkkuuU
.uUuuukkkkuuUUuuuuuuukkuukkuuUu
uUUuuukkkkuuUuuuuuuuukkuukkkkuuu
uUuuukkkkuuUUuuuuuuuukkkuuukkuUu
uUuukkkkkuuUuuuuuuuuukkkuuukkuuUu
uuukkkkkuuUUuuuuuuuukkkkuuukkkuUu
uurkkkkuuUUuuuuuuukkkkkuuuukkkkuu
uukkkkuuUUuuuuuukkkkkkuuuuukkkkku
uuukkuuUUuuuukkkkkkuuuUUuuuuukkuu
uUuuuUUuuuukkkkuuUUUUuuuoOGGGOooo
uUUUUUuuuoOGGGGGOOoooOGGOooouuuu
.ooOGGGOOooooouuuuuuuuu...uuu
..uuuuuuuuuuuuuuu
"""


def figurine_collector(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (2, 0), (0, 0))[pose]
    f.stamp(13, 37, BOOTS)
    f.stamp(12, 31, PLUM_SKIRT)
    f.stamp(7+x, 16+y, tint(CLOAK, "bBa", "vuU"))
    if pose != 3:
        # She lifts the clay figure to eye level to check the glaze.
        h = 17 if pose == 2 else 28+y
        f.stroke("vuUUuuv", (35+x, 22+y), (41, 31+y), (46, h+4))
        f.stamp(42, h+2, "oOG\noOGGOo\n.ooOGO\n...oo")
        f.stamp(45, h, "....d\n...dD......ddD\n..dDHDDDDDDDd\n.dDDDDDddddd\n.ddddff")
        f.stamp(47, h-13, SERVANT)
    f.stamp(19+x, 16+y, tint(ROBE, "bBa", "vuU"))
    f.stamp(20+x, 17+y, """
        ..iIIIi......iIIi
        .iIFFFIi....iIFFi
        .IF44IFFIiiIFFII
        .IIFFIIFFIIIFIIi
        ..iiiIIF4FFFIIi
        ...oooiIIFIIio
        ....GooiIIioG
        .....oGoiioO
        ......oOGO
        .......GJG
        ........G
    """)
    f.stamp(20, 30, GIRDLE)
    # A silver bun fastened by two pins and a long gold earring.
    f.stamp(14+x, 3+y, """
        ..J
        ..OG.....G
        ...OG...O...23333332
        ...2233G2.23444443332
        .234433233443332223332
        23433222343322233323332
        23322211333233322ifddDd
        2322111uG223321ifdDHHDD
        .222112uO233211fddDddDD
        .12221uoG23211fdWffddDD
        ..111..uO22111dfDkkkfDD
        ........u211ddfdD4kdDDH
        ........1211dDdfdDdDDDHd
        .........211fdfdddfDdD
        ..........11oGffdddrRf
        ...........1oOffdDDdd
        ............GJOffddd
        .............G
    """)
    f.stamp(11+x, 19+y, tint(NEAR, "fdDH", "vuUu"))
    if pose == 3:
        return f.down()
    f.stamp(3+x, 25+y, TRAY)
    for dx, inks in ((4, "Ddo"), (10, "FIi"), (16, "GOL")):
        f.stamp(3+x+dx, 29+y, tint(DOLL, "Ddo", inks))
    f.stamp(11+x, 38+y, "...dD.DD.D\n..fDDdDddD\n..ddDdddf\n...fffff")
    return f

# The burnished front hangs from two leather loops. The only bright
# stitches in the teal apron are along the seams and the hammer pocket.
WORK_APRON = """
....oO..............oO
....oO..............oO
....oOqqqqqqqqqqqqqqoO
...qXQOGQQQQQQQQQGOQXq
...qqQXQQQQQQQQQQXQQqq
...qQXXQQQQQQQQQQQQQQq
...qQXXQQQQQQQQQQQQQQq
...qQXXQQQQQQQQQQQQQQq
..qQXQQXQQQQQQQQQQQqqq
..qQXQQXXXXXQQQQQqqqqq
..qQXQQQQQQQQQQqqqqQQq
..qQXQQQQQQQqqqqqQQQQq
..qQXQQQQQqqqqqQQQQQqq
..qQQQQqqqqqQQQQQQQQqq
..qQQqqqqqQQQQQQQQQqqq
..qqqqQQQQQQQQQQQQQQqq
..qQXQQQQQQQQQQQQQQQXq
..qQXQQQQQQQQQQQQQQQXq
.qQXQQQQQQQQQQQQQQQQXqq
.qQXQQQQQQQQQQQQQQQQQXq
.qQXQQQQQQQQQQQQQQQQQXq
.qQXQQQQQQqqQQQQQQQQQXq
qQXQQQQQqqQQQQQQQQQQQXqq
qQXQQQQqqQQQQQQQQqqQQQXq
qQXQQQqqQQQQQQQqqqQQQQXq
qQXQQqqQQQQQQqqqqQQQQQXq
qQXQQQQQQQQqqqqqQQQQQQXq
qQXQQQQqqqqqqQQQQQQQQQXq
qQXXXXXXXXXXXXXXXXXXXXXq
.qQQQQQQQQQQQQQQQQQQQQq
..qqqqqqqqqqqqqqqqqqqq
"""
TORC = """
...OGG......GGO
..OGJG......GJG
.OJGo........oGO
.GGo..........OG
oJGo..........oGo
oGO............GO
oGO............GO
oGOo..........oGO
.OGG..........OG
.oOGGo......oGGo
..oOGGGooooGGGo
....ooOGGGGOo
......oGpRGo
......GpJpRG
......oGRRGo
.......oGGo
........o
"""


def goldsmith(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (2, 0), (0, 0))[pose]
    f.stamp(13, 37, BOOTS)
    if pose != 3:
        # Offer up the ruby torc by its open end.
        h = 12 if pose == 2 else 22+y
        f.stroke("kfdDHDDdfk", (37+x, 20+y), (42, 28+y), (48, h+1))
        f.stamp(39, 27+y, "w...DDd\nwdDDDdd\nwddddd\n.wfff\n..ww")
        f.stamp(45, h, TORC)
        f.stamp(44, h-2, FIST)
        if pose == 2:
            f.stamp(56, 8, "..J\n..J\nJJJJJ\n..J\n..J")
    f.stamp(17+x, 14+y, tint(JERKIN, "bBa", "iIF"))
    f.stamp(16, 16, WORK_APRON)
    f.stamp(36+x, 17+y, "..iIIi\n.iIFFFIi\n.iIF44IIi\n.iFFIIii\n..Iiii")
    f.stamp(18, 30, GIRDLE)
    f.stamp(23+x, 3+y, """
        .......ffddddd
        .....fdDDHHHHHDd
        ....fdDDHHHHHHDDd
        ...odDDHHDDDDDDdd
        ..oodDDDddddddddd
        .ooWdddffffddffff
        .oWwWwWWwwwoGOooO
        oWWwWOOGGGGJ43GOo
        oWwwWoofddoGYXODH
        .WWdDDdoffoGGGoDHd
        .WWdDfoofdDddDDDH
        .WWfdoooLlOoooddf
        ..WooOOLLlooOOOOoo
        ..wooOOLloowwooOoo
        ...ooOoolloooooooo
        ...wooOoooooLlooow
        ....wooOollloooow
        ....woooOlooooww
        .....wooOooowww
        ......wooooow
        .......wwoow
    """)
    f.stamp(26+x, 13+y, "GO....O\noo.....O\nG.....o\n.....o\n....o\n...o")
    f.stamp(9+x, 17+y, NEAR)
    f.stamp(10+x, 16+y, """
        .......iIIIIii
        .....iIFFFF4FFI
        ....iIF4444FFFIIi
        ...iIF44FFIIIIIii
        ...iIFFIIIIiiii
        ..iIiiiIiiIIIi
        .iIFFFFFIIIIi
        .iIiiiiIIIIi
        ..iiiii
    """)
    f.stamp(20, 33, "..2\n.34\n.32.3\n.32.3\n.32.2\n.32.2\nGoooOO\nGooOoo\n.22.1\n.12")
    f.stamp(25, 32, """
        .433334333
        33322333332
        2222122111
        ....olW
        ....olW
        ....olW
        qXXXXXXXXXq
        qXQQQQQQQXq
        qXQQQQQQQXq
        qQXQQQQQXQq
        .qQXXXXXQq
        ..qqqqqqq
    """)
    return f.down() if pose == 3 else f


CREATURES.update({
    "figurine_collector": strip_poses(figurine_collector),
    "goldsmith": strip_poses(goldsmith),
})
