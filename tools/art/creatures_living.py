"""Barrow robbers, the blood cult and the captive princess."""

from bestiary import Creature, strip_poses, tint
from players import (BOB, CHEST, CLOAK, COAT, FACE, FAR, FIST, HOOD, JERKIN,
                     KILT, LEGS, NEAR, PICK, ROBE, THRUST)

# Maelis and her sister wear the same pointed gold setting. The princess
# keeps the pale stone, a torn ivory gown, and the irons of her captivity.
HAIR = """
....................oOOOGGGGOo
..................oOGGJJGGGGGOo
................oOGGJGGGOOOOGGGo
...............oOGJGGOOGGOOoooOO
..............oOGJGOOoOOGGoo...o
..............oGJGOooOooOOo
.............oOGGOGGOOoow
............oOGOGGGOOooow
...........oOGGOGGOOooww
.........oOOGGOOGGOooow
........oOGGGOOGGGOooow
.......oOGGOOoOGGOoOoww
......oOGGOooOGGOoOOoww
....ooOGGooOOGGOooOGoow
...oOGGGooOGGGOooOGOOow
..oOGGOooOGGGOooOGOooow
..oGOOooOGGOoooOGGOoow
.oGOooOOGOOooOOGOOooow
.OOooOGGOoooOGGOOowow
.OooOGGOooOGGOoowwoow
.o.oOGOOoOGGOoowwOow
...oGOOoOGGOoowwOow
..oGOooOGOooowwOow
..OOooOGOoowwwOow
..Oo.oGOooww.Oow
..o..OGOoow..ow
....oGOoow
....oOOow
.....Oow
......o
"""
PROFILE = """
...ooOOOGOO
..oOOGGOGGGo
.oOOGooofDDD
.oOGoodDDHHH
.oGOoDHDddDD
.oGOfdDfkkkf
.oGOfoDdF4kD
.oOofdDDDHDDH
..GofddDHHDD
..OofdDDdRRd
..OGoffdDDD
..Gooffffd
..o..fdDHD
"""
DRESS = """
...iIFIIi........iIi
..iIFFFOiifdddffoIFII
.iIFF4FIOOiIDHHIOFF4I
.iFIIFIIIIOOIFOOIF4FIi
iIIiIiIIIIFOGGOIF4FFII
iIi.IiIFFFFOXGOFF4FFII
ii..iIIF44FIOOIF4FFFII
i...iIIIF44FFFF4FFIIII
....iIIIIFF44FF4FIIIii
.....iiIIIF44FFFIIIi
......iIIIF4FFFIiIi
......iiIIF4FFFIIi
......iIIIF4FFIIFi
.....iIIIFF4FIIIFIi
.....iIIIF44FFIIFIIi
"""
SKIRT = """
..................iIIFIIIIIi
.................iIIIFFIIIFIIi
................iIIFFF4IIIFFFFi
...............iIIFF4FIIiIIF4FFi
..............iIIFFF4FIiiIIFF4FIi
.............iIIFIF4FIIiiIIF44FFIi
.............iIIFIFFFIiiIIIF4FFIFIi
............iIIFIFFFIiiIIFIFF4FIFIi
...........iIIFIFFFIiiIIFIIFF4FIIFi
..........iIIFIFFFIiiIIFIIIF4FFIIFi
.........iIIFIFFFIiiIIFIIIFF4FFIiFIi
........iIIFIFFFIiiIIFIIIFF4FFFIiIFI
.......iIIFIFFFIiiIIFIIIF4FFFFIIiiFIi
......iIIFIFFFIiiIIFIIIFF4FFFFIIiiIFI
.....iIIFIFFFIiiIIFIIIF4FFFFFIIIiiiFIi
....iIIFIFFFIiiIIFIIIFF4FFFFFIIiiiIFIi
...iIIFIFFFIiiIIFIIIF4FFFFFFIIIiiIIFIi
..iIIFIFFFIiiIIFIIIF4FFFFFFIIIIiiIIFFIi
.iIIFIFFFIiiIIFIIIF4FFFFFFIIIiiiIIFFFIi
iIIFIFFFIiiIIFIIIF4FFFFFFIIIiiiIIFIIIFi
iIIIFIFIiiIIFIIIF4FFFFFIIIIiiiIIFIIIiIIi
.iiIIIiiiiiIIIIF4FFFFIIIIiioOGGOFIIi.iII
..iii...iiIIIIF4FFFIIioOOGGoooiiIIi...II
......iiIIIIF4FFIoOOGGooo..ii.iIii....i
....iIIIIIFFIoOGGoooww....i...ii
...iiiIioOOGGooii...w........i
......ooo.i.i..i
..........i
"""
CUFF = """
.1333321
12344321
12121211
.111111
"""
LINK = ".33.\n2kk3\n2kk2\n.11"


def princess(pose):
    f = Creature()
    reach = pose == 2
    x, y = ((0, 0), (0, 1), (2, 0), (0, 0))[pose]
    f.stamp(16, 37, tint(LEGS, "fdDHwWlL", "WiIFwloO"))
    f.stamp(9, 33, tint(COAT, "bBaA", "krrR"))
    f.stamp(8, 33, SKIRT)
    f.stamp(8+x, 4+y, HAIR)
    if reach:
        f.stroke("kfDHdfk", (37+x, 21), (45, 28), (50, 16))
        f.stamp(48, 9, """
            .....D
            ....H..H
            ..d.D.D
            .dDDHD.H
            .dDHDdD
            fdDDdd
            .fDdd
            .fdf
        """)
        f.stamp(45, 16, CUFF)
    else:
        f.stroke("kfDHdfk", (37, 20+y), (41, 28+y), (45, 32+y))
        f.stamp(43, 30+y, "dDDd\nDHHDDd\ndDDddd\n.fdDdf\n..fdf")
        f.stamp(39, 28+y, CUFF)
    f.stamp(20+x, 17+y, DRESS)
    f.stamp(24, 31, "oOGGGOGGOoOGGGOoo\nooOooOGGJJGOoooo\n.....oGOXYGO\n......oOGGo\n........O")
    f.stamp(27+x, 6+y, PROFILE)
    f.stamp(26+x, 5+y, """
        G.......J
        OG.....OG..G
        .OGGGGGOOOGGo
        ..oOOOGXGooo
        ...G..oOo
        ..oO
        ..G
    """)
    # The near sleeve hangs in ribbons above a bare arm and gold armlet.
    f.stroke("kfDHddfk", (22+x, 22+y), (18+x, 30+y), (27+x, 37+y))
    f.stamp(17+x, 18+y, """
        ....iIFIIi
        ...iIF44FFIi
        ..iIFF4FFIIi
        ..IF4FIIIFIi
        .iIFFIIi.Ii
        .iIiIii..i
        .ii.i
        .OGGGGOo
        ooOOOGGo
    """)
    f.stamp(24+x, 35+y, "dDHDdd\ndDDDDdd\nfdDddddf\n.ffd..ff\n..f")
    f.stamp(19+x, 32+y, CUFF)
    if pose == 3:
        body = f.down()
        for a, b in ((16, 55), (19, 57), (22, 58), (25, 58), (28, 57)):
            body.stamp(a, b, LINK)
        return body
    if reach:
        links = ((49, 18), (49, 21), (48, 24), (47, 27), (46, 30),
                 (44, 33), (42, 36), (39, 38), (36, 39), (33, 39),
                 (30, 38), (27, 37), (25, 35))
    else:
        links = ((23, 35), (24, 38), (25, 41), (27, 44), (30, 46),
                 (33, 47), (36, 46), (39, 44), (41, 41), (42, 38),
                 (42, 35), (42, 32), (42, 30))
    for a, b in links:
        f.stamp(a, b+y, LINK)
    return f


CREATURES = {"princess": strip_poses(princess)}


# The raiders use a looter's stance, but wear their own gang colours.
SACK = """
.......liLli
.......wllw
.......oOGo
.....WllLlWW
...WllLiLllWw
..WliLLllWllWw
.WliLLllWllWWw
.WlLlllWOWWlWWw
WlLllwWWllWWWWw
WllllWwwwwlWWww
WllWllwwwWWwwww
WWwwllWWwwwWww
.wWlllWWwwwww
..wwWWwwwww
"""
BASINET = """
...O
..OGo
..OJO........G
..oGO..ooOOGGo
...oOGGGJJGGo
....GOGGOOOGOO
...GGOO12123323
..OOGG2122233322
..OGoO21223333G3O
.oGoGo11222222OoO
.oGoOo2121111oGOO
.oGGooOGGGGGGJJJGO
.OOoOGGGOoooOOoOGo
oOOoOo1111k...oGO
ooOoOO112k....oG
oOOoO1211k
oOooO111k
o..oO12kk
....o11k
"""


def robber(kind, pose):
    f = Creature()
    attack = pose == 2
    chief = kind == "leader"
    thief = kind == "scavenger"
    x, y = ((0, 0), (0, 1), (3, 2), (0, 0))[pose]
    if thief:
        y += 3
        x += 2
    cloth = "wWlL" if thief else "qQhj"
    if chief:
        f.stamp(6+x, 15+y, tint(CLOAK, "bBaA", "KrRp"))
    if thief:
        f.stamp(6+x, 14+y, SACK)
    f.stamp(14, 37, tint(LEGS, "fdDH", "K1Wl"))
    if not chief:
        f.stamp(22, 33, tint(COAT, "bBaA", cloth))
    if not attack:
        f.stamp(36, y+18, tint(FAR, "fdDH", cloth))
    f.stamp(19+x, y+16, tint(JERKIN, "bBaA", cloth))
    f.stamp(20, 31, KILT)
    f.stamp(27+x, y+7, FACE)
    if chief:
        f.stamp(24+x, 1+y, BASINET)
        f.stamp(30+x, 14+y, ".kkwwww\nkwWwkkww\nkwWWwww\n.kwWwWw\n.kwwww\n..kwk\n...k")
        for i in range(4):
            f.stamp(24+x, y+23+2*i, "121312131212\n212121212121")
    else:
        f.stamp(22+x, y+5, tint(HOOD, "bBaA", cloth))
        if thief:
            f.stamp(28+x, y+14, "wwlWWwwwww\nWlllllWWww\nwwWWwww\n.wwww")
            f.stamp(32, 42, "wIWw\nIlLlI\nwlllW\nIlLlI\nwIWw")
        else:
            f.stamp(30+x, y+13, "w.....w\nww..www\nwWwwwWw\n.wwWww\n..wwWw\n...ww")
    if attack:
        f.stamp(23, 18+y, tint(THRUST, "fdDH", cloth))
    f.stamp(11+x, 17+y, tint(NEAR, "fdDH", cloth))
    if chief:
        f.stamp(12+x, 14+y, """
            .......iIIIi
            ....iIFFFIFIIii
            ...iIFIIFIIIiIIii
            ..iIIIiIIiIiIiiiiiw
            .iIiiwiiiiiwiwiwwii
            iiwiwiiwwiwiwwwwwwi
            i.wiwiwwwwiwkwkww.w
            ..wwiwkwkwGwwk.w
            .kk.w..k.GJG
            ..........O
        """)
    elif thief:
        f.stamp(16+x, 23+y, "wIWw\nIWWlI\nwWllW\nIwWWI\nwIWw")
    if pose == 3:
        return f.down()

    if not (thief or chief):
        # A swinging square horn lantern in the off hand.
        u, v = 7+x, 35+y
        f.stamp(u, v, """
            ....wOww
            ...O....o
            ..O......o
            .ooOGGGOooo
            .OooOOooooo
            .oLLOoLLLoo
            .oGGOoGGGoo
            .oGJOoJJGoo
            .oJJOoJJGoo
            .oOOOoOOOoo
            OooOGGGOoooo
        """)
        if pose == 1:
            f.stamp(u+2, v+6, "GJ..JG\nJJ..JJ")
    if thief:
        if attack:
            f.stamp(44, 18+y, "......O\n......G4333\nwwwWwwG44444444443\n......O32222222\n......O")
        else:
            f.stamp(41, 28+y, "...G\n...W\n...w\n...W\n...w\n...W\nOGOGOGG\n..234\n..234\n..234\n..234\n...34\n....4")
    elif chief:
        if attack:
            f.stroke("kLwk", (38, 22+y), (58, 22+y))
            f.stamp(51, 15+y, """
                .222223333
                ..1222233
                ...12222
                ...12222
                ..1233322
                ..12OGO22
                ..12OOo22
                ...12222
                ...12222
                ..1222223
                .122223333
                22223333334
                33333444444
                44444....44
            """)
        else:
            f.stroke("kwLwk", (44, 9+y), (44, 45+y))
            f.stamp(41, 6+y, """
                ............34
                ..........2334
                .22332..123334
                23333322223334
                21122322222334
                .12GOO22223334
                .12Ooo21223334
                .1222211222334
                ..1221..122334
                .........12234
                ..........1234
                ...........124
                .............4
            """)
    elif attack:
        f.stroke("kLwk", (38, 22+y), (57, 22+y))
        f.stroke("k321", (54, 13+y), (57, 18+y), (57, 25+y), (54, 31+y))
    else:
        f.stroke("kwLwk", (44, 8+y), (44, 47+y))
        f.stamp(35, 3+y, PICK)
    f.stamp(44 if attack else 41, y+(20 if attack else 30), FIST)
    return f


CREATURES.update({
    "scavenger": strip_poses(lambda pose: robber("scavenger", pose)),
    "rival_looter": strip_poses(lambda pose: robber("rival", pose)),
    "gang_leader": strip_poses(lambda pose: robber("leader", pose)),
})

# Both the thrall and the votary wear the cult's red thread.
THREAD = """
..ppppRRR
..RRpRRpr
...r..Rp
..R...R
.p....r
R
"""
SASH = """
..rRRrrrRppRRrRRrr
rRRppRRRrOGGOrRppRRr
.rRrrrrRrGprGrrrRrr
.rprRRrrrOGGOrRrrRp
.rrrpr.......rr.rRr
.rr.R.........r..rR
.r..r............r
"""
DIADEM = """
G..............G
OG.......G....OG
.OG.....OJO..GGo
.oGO...GJOOGOGo
..oGGGGOPpOGGo
...oOOGpJpGOo
....oGGOPOGGO
.....OooGoGoG
.....G..o
....Go
....G
"""


def cultist(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (3, 1), (0, 0))[pose]
    for i in (9, 17, 26):
        f.stamp(i, 35, tint(COAT, "bBaA", "k1Wi"))
    f.stamp(23 if x else 36, y+18, tint(THRUST if x else FAR, "fdDH", "k1Wi"))
    f.stamp(19+x, y+14, tint(ROBE, "bBaAd", "k1Wik"))
    f.stamp(20, 30, SASH)
    f.stamp(23+x, y+4, """
        ........wW
        ......wWWlW
        .....wWlLlWw
        ....wWlLLlWw
        ...wWlLlllWWw
        ..wWlLllWWwlW
        .wWlLlWWwkkwWw
        .wWllWwkkkkkww
        wWllWwkkkkkkkw
        wWlWwkkkRpkkp
        wWlWwkkkrkkkr
        wWWwkkkkkkkk
        wWWkkwkkkkkk
        wWwwkwkkkkkk
        wwwwwwwkkkww
        .wwWlWWwwwwW
        ..wwwWlllWWWw
        ....wwwwwwww
    """)
    f.stamp(11+x, 17+y, tint(NEAR, "fdDH", "k1Wi"))
    f.stamp(8+x, 34+y, THREAD)
    f.stamp(25+x, 22+y, "O......O\n.O....O\n..O..O\n...GG\n..GpJG\n..GRpG\n...GG")
    if pose == 3:
        return f.down()
    # Thick tallow taper, curved bone knife.
    f.stamp(10+x, y+19, """
        .IIIi
        .IFFII
        .IFIII
        .IIFIi
        .iIFii
        .iIFii
        .iIIii
        .iIIii
        .iIIii
        OOGGGGoo
        ..oOo
        ..oOo
        ..oOo
        ..oOo
        .oOGOo
        ..ooo
    """)
    f.stamp(11+x, y+13, "..p\n..Gp\n.pJG\npGJJp\n.pGp\n..k" if pose == 1
            else ".p\n.p\npGp\npJGp\n.pGp\n..k")
    if x:
        f.stamp(44, 18+y, "......G\n......O........FFI\n.GwwwwGFFI..IFFII\n......OIIIFFFFII\n......OiiIIIII\n......G..iii")
    else:
        f.stamp(41, 12+y, """
            .........F
            ........IF
            .......IFI
            ......IFF
            .....IFFi
            ....IFFI
            ...IFFIi
            ..iFFII
            ..iIFIi
            ..iIFIi
            ..iiFIi
            ...iFII
            ...iIFI
            ...iIFi
            .GOOGOOGG
            ....o
            ....w
            ....w
            ....w
        """)
    f.stamp(44 if x else 41, y+(20 if x else 30), FIST)
    return f


def thrall(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (3, 1), (0, 0))[pose]
    pale = "WiIF"
    f.stamp(14, 37, tint(LEGS, "fdDH", pale))
    f.stamp(23 if x else 36, y+18, tint(THRUST if x else FAR, "fdDH", pale))
    f.stamp(19+x, y+16, tint(CHEST, "fdDH", pale))
    f.stamp(20, 30, tint(KILT, "rRp", "k12"))
    f.stamp(27+x, y+7, tint(FACE, "fdDH4", "WiIFp"))
    f.stamp(27+x, y+6, """
        ...wiiIIii
        ..iIIFFIIII
        .iIFFFFFIII
        wiiIIIIIRIII
        wiIIiiIiRiII
        wiIiWRi.r
        wiiikR.
        .wiiwR
        ..wWwR
    """)
    f.stamp(24+x, y+16, "wwwwwwwwwwwwww\n1A2A22OGO2A2A1\n111111OOO1111")
    f.stamp(24+x, 21+y, "p........p\n.Rp.....R\n...R...R\n....RrR\n.....p\n....R.R\n...R...R\n..r.....p")
    f.stamp(11+x, 17+y, tint(NEAR, "fdDH", pale))
    f.stamp(8+x, 34+y, THREAD)
    if pose == 3:
        return f.down()
    if x:
        f.stamp(44, 18+y, "......O\n......G44333344334\nOwwwwwo33222333334\n......O22212222223\n......G111.1111112\n......O")
    else:
        f.stamp(41, 6+y, """
            ..4333
            ..4332
            ..4332
            ..432
            ..4322
            ..4321
            ..4321
            ..4321
            ...321
            ..4321
            ..4321
            ..4321
            ..4321
            ..4321
            ..4321
            ..4332
            ..4332
            ..4332
            ..4321
            ..4321
            .GOOGOOG
            ...o
            ...w
            ...w
        """)
    f.stamp(44 if x else 41, y+(20 if x else 30), tint(FIST, "fdDH", pale))
    return f


def sorceress(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (3, 0), (0, 0))[pose]
    f.stamp(5+x, 15+y, tint(CLOAK, "bBaA", "krRp"))
    f.stamp(14, 37, tint(LEGS, "fdDH", "kvVu"))
    for i in (11, 18, 24):
        f.stamp(i, 35, tint(COAT, "bBaA", "krRp"))
    f.stamp(20+x, 6+y, """
        .......vVVVVvv
        .....vVVVVvvvkk
        ...vVVVvvvvvvkkk
        ..vVVvvvvkkkkkkkk
        .vVvvvvvkkkkkkkkkk
        vVvvvvvkkkkkkkkkkk
        Vvvvvvkkkkkkkkkkkk
        vvvvkkkkkkkkkkkkkk
        vvvkkkkkkkkkkkkkkk
        vvkkkkkkkkkkkkkkkkk
        vkkkkkkkkkkkkkkkkkk
        vkkkkkkkkkkkkkkkkkkk
        kkkkkkkkkkkkkkkkkkkk
        kkkkkkkkkkkkkkkkkkkk
    """)
    f.stamp(19+x, 14+y, tint(ROBE, "bBaAd", "krRpI"))
    f.stamp(27+x, 7+y, tint(FACE, "fdDH4", "WiIFp"))
    f.stamp(25+x, 6+y, BOB)
    f.stamp(24+x, 1+y, DIADEM)
    f.stamp(27+x, 14+y, "G......R\no\nG\nO")
    f.stamp(24+x, 19+y, "G..........G\n.GO.......G\n..OO.....G\n....GOGGO\n.....GpG\n.....GPG\n......G")
    f.stamp(20, 30, tint(SASH, "rRpO", "oOGJ"))
    f.stamp(11+x, 17+y, tint(NEAR, "fdDH", "krRp"))
    if pose == 3:
        return f.down()
    u, v = (54, 18) if x else (46, 26+y)
    f.stroke("krpRRr", (36+x, 19+y), (u-6, v+4), (u-2, v+1))
    f.stamp(u-4, v, "iI....IFI\niIIIIFII\n.iIIIii\n..wiwi")
    f.stamp(u-6, v+3, "OG..G\n.GGG")
    f.stamp(u-5, v-14-y, """
        ...R
        ..rR....R
        ..Rp...p
        ..RPp..pR
        R.pPpRRPR
        .pPpppPPpR
        .RpPPPJPpR
        .pPPJJJPPp
        RPPJJJJJPpR
        RpPPJJJPPpR
        .RpPJJJPpR
        ..RppPppR
        ...rRRRr
    """)
    if x:
        f.stamp(46, 9, "P...............p\n.R..............R\n.....P.........p\n..R....J")
        f.stamp(52, 20, ".p....R\n..R....p\n...p....R\n...R....R\n........p")
    return f


CREATURES.update({
    "tomb_cultist": strip_poses(cultist),
    "blood_bound": strip_poses(thrall),
    "blood_sorceress": strip_poses(sorceress),
})
