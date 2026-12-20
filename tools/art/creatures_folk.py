"""The people in data/text/camp.ron, in the looters' 64-pixel scale.

Feet and hems stay put on the second idle beat. The third frame is each
person's trade gesture. The buyer keeps her hands still even then.
"""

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
    "veiled_buyer": dict(b="r", B="R", a="p", A="P"),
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


def buyer(put, y, lift):
    # The patron sits in the red tent. Only the candle flames move.
    for x in (11, 48):
        put(x, 13, ".OGo\nOGJGo\n.OGO\n.woo\n.OGo\n" + ".wOw\n"*36)
    put(12, 46, "O" * 40 + "\n" + "w" * 40)
    put(15, 18, CLOAK)
    put(22, 14, ROBE)
    put(26, 19, "G.........G\n.O.......O\n..OG...GO\n....OGO\n....GRG\n.....G")
    put(21, 28, """
        ....rrRRRRRRRRRRrr
        ...rRRRppRRRRRRRRRr
        ..rRRppRRRRrrrrrRRRr
        .rRRpRRRRrrrRpppRRRRr
        rRRpRRrrrRRppRRRppRRRr
        rRRrrrRRRRRRRrrrRRpRRr
        rrRRRRppRRRrrRRrrRRpRRr
        .rrRppRRRRrRppRRrrRpRRr
        ..rRRRRRrrRpRRppRrRpRRr
    """)
    put(17, 34, """
        ......rRRRRRRRRRRRRRRrr
        .....rRRppRRrrrRpppRRRRrr
        ....rRRpRRRRrrrRppppRRRRrr
        ...rRRpRRrrrRrrrRppRRRRRrr
        ...rRRpRRrRRRrrrRppRRrRRrr
        ..rRRpRRrRRRrkrRRpRRRrRRRrr
        ..rRRpRRrRRrrkrRRpRRrRRRRrr
        ..rRRpRrRRRrkkrrRpRRrRRRRRr
        .rRRpRRrRRRrkkrrRpRRrrRRRRr
        .rRRpRRrRRrrkkrrRpRRrrRRRRrr
        .rRppRrrRRrrkkrrRpRRRrrRRRRr
        rRRpRRrrRRrrkkrrRRpRRrrRRRRr
        rRRpRRrrRRrrkkrrRRpRRrrRRRRr
        rRRpRRrRRRrrkkrrRRpRRrrRRRRr
        rRpRRrrRRRrrkkrrRRpRRrrrRRRrr
        rRpRRrrRRRrrkkrrRRpRRrrrRRRRr
        rRpRRrRRRRrrkkrrRRpRRrrrRRRRr
        rRpRRrRRRRrrkkrrRRpRRrrrRRRRr
        rRRRrrRRRRrrkkrrRRRRRRrrrRRRrr
        rRRRrrRRRrrrkkrrRRRRRRrrrRRRRr
        oOGGOOOOooorrrrooOOGGOOOOooooo
        rrRRRRrrrrrrrrrrrrrRRRRrrrrrrr
        ...wwwww............wwwww
        ...wGGGGOO..........wGGGGOO
        ...wwwwwww..........wwwwwww
    """)
    put(20, 15, SLEEVE)
    put(18, 30, "bBaBBbbbb\n.BaBBBBBBbbbbb\n..BBaaaBBBBBBbbb\n....bbbbbbbbbOGGO..4\n............OJGGO44444\n.............bbI4444IIi\n...............iIiIiIi")
    put(20, 35, "bbbbbbbbb\nbBBBBBBBBbbb\n.bBaBBBBBBBBbbbb\n..bbbBBBBBBBBbbbb\n....bbbbbbbbbbbb")
    put(22, 4, """
        .......rRRRRRrr
        .....rRRpppRRRRr
        ....rRppRRRRRppRr
        ...rRpRRrrrRrrRpRr
        ..rRpRrrOOOOGGOOoRr
        ..rRRroGkkkkkkkkkOo
        .rRpRoGkkkkkkkkkkro
        .rRRrokkkkkkkkkkkro
        .rRroorrkrrrkkkrrro
        .rRroorrrrrrrrrrrro
        .rRroorrRrrrrrrrro
        rRprooRrrRrRrrrro
        rRprooRrrRrrRrro
        rRproorrRrrRrro
        rRRroo.orrRrro
        rRrooo..orRro
        rRrOo....oro
        rRrGo.....o
        rRro
        rrr
    """)
    for x, h in ((9, 41), (48, 45), (54, 38)):
        put(x, h, "IFi\n" * (57-h) + "OGO")
        put(x-1, h-6, "...p\n..pp\n.ppD\npDGDp\npGJGp\n.DG" if lift or (y and x == 54) else
            "..p\n.pD\npDDp\npDGp\npGJGp\n.DG")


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
    "hedge_witch": witch, "hireling": hireling, "veiled_buyer": buyer,
    "sealkeeper": sealkeeper,
}


def pose(name, beat):
    figure = Figure(name, DYES)
    put = figure.stamp
    y = int(beat == 1)
    lift = 5 if beat == 2 else 0
    trade = TRADES[name]
    if trade == buyer:
        trade(put, y, lift)
        return figure.sprite()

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
