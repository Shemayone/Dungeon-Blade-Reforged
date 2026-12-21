"""Barrow robbers, the blood cult and the captive princess."""

from bestiary import Creature, strip_poses, tint
from players import (CHEST, CLOAK, COAT, FACE, FAR, FIST, HOOD, JERKIN,
                     KILT, LEGS, NEAR, PICK, ROBE, THRUST)

# Maelis and her sister wear the same pointed gold setting. The princess
# keeps the pale stone, a torn ivory gown and the irons of her captivity.
HAIR = """
....................oOOGGGGGGo
..................oOGGJJJJGGGGOo
................oOGGJJGGGGGGJJGGo
...............oOGJGGOOGGGGOOGJGGo
..............oOGJGOOGGOOOOooOGJGO
..............OGJGOOGGOOoooWooOGGGo
.............oGJGOOGGOoooowwoooOGGO
.............OGGOGGOOooowwwwwWooOGO
.............OGGOGGOoowwwwwwwwoooGo
............oGGOGGOoowwwwwwwwwwooOo
...........oGGOGGGOoowwwwwwwwwwwooO
..........oGGOOGGGOoowwwwwwwwwwooOGo
.........oGGOGGJGOooowwwwwwwwwwoOGGO
........OGGOGGJGOOoowwwwwwwwwwooOGGo
......oOGJGGGJGGOoowwwwwwwwwwoooGOOo
.....oOGJGGOOGGGOoowwwwwwwwoooOGGOo
....oOGGGGOOGGGOoowwwwwwwwwooOGGOo
...oOGGGGOOGGGOoowwwwwwwwwwoOGGOo
..oOGGGOOOGGJGOoowwwwwwwww.OGOoo
..OGGGOoOGGJGOoowwwwwwwww..OGGOoo
.oGGOoOGGJGGOoowwwwwwwww....OGGGOo
.OGOOGGJGGOooowwwwwww........OGGOo
.OGOOGGGOoooowwwwwww..........oOGO
.OGoOGGOooowwwwwww.............oGOo
..OGoOGoOGGOoowww...............oGO
...OOoOGGJGOooww.................Oo
...oOoOGGGOooow..................o
..oO.oOGGOooOoo
.OGooOGGOooOGOoo
oGooOGGOooOOGGOoo
OGoOGGOooOGGOGOoo
oOoOGOoOGGOoOGOo
.o.OGooGGOoOGOo
...oOoOGO.oGOo
....OoGOo.oOo
...oOGOo..o
..oOGOo
..oOo
...o
"""
PROFILE = """
.......fdD
.....fdDHHD
....fdDHHHHD
...fdDHHHHHHD
..fdDHHHDDDHd
..fdDwfDDHfwd
..fDDDDHHHDDD
.fddDHHDDHHDH
.DfdfkkkwDDkkD
.dddDHHHHDDHD
..fdDHHHHDdD
...fdDHHdrpd
...ffdDHHDD
...dfdDDHD
..fdDffff
"""
CORONET = """
..........J
..O......OG....G
..GO....oGJ..OG
..oGO...GYO.OGO
..woGGOoGXOOGo
...woOGGOGGGO
.....woGXYGo
.......oXOo
........o
"""
DRESS = """
..........fdDDdf
.........fdDHHHdf
......ffdDDDDHHHDdf
....fdDHHDdddDDHHDfo
...fdDHHHGoDDHHHDOF4o
...dDHHHF4GGoDHDOF44Jo
..I44FHIF4F4GOdOF44J4Fo
.iF44FIII44J4FOF44J44Fo
.I4FFIiIF4J44OGG44J4Fio
iFIIi..iIF444GXYG44Iio
iIi....wiIIF4GXG4FIio
i......wiIIFFFO4FIio
........2iIF44F4FIo
........2iIF4FF4IIo
........2iIF4F4FIIo
.......w2iIF4F4FIIi
.......wiIF44F44FIi
"""
GIRDLE = """
...............oO
...o.........oOGo
..oGOo....ooOGOoi
.ioOGGOooOGGOoIFIi
IIioooOGOGOooIF4Fi
FIiiooOGXYGOo.IFIi
Ii.oo.oGXXGo...iII
..o....oOGo
.......oo
"""
SKIRT = """
....................iIFFFFFFFIi
...................iI44444FF44Fi
..................iIF44FFFIII44Fi
.................iIF4FFIiiIF4444Fi
................iIFFFIiiIF4444F4FIi
...............iIF44IiIF44444FFI4FI
...............iF44IIIF44444FFII4FIi
..............iIF44IIF44444FFIIIF44I
..............iF44IIIF4444FFIIiIF44I
.............iF44FIIF4444FFIIiIIF44Fi
............iFF44IIF444FFFIIIiIF444FI
............IF44IIF444FFFIIiiIIF444FI
...........iF44IIF444FFIIIiiIIF4444FIi
..........iIF4FIIF44FFIIIiiIIF4444FFIi
.........iIF4FFIF44FFIIIiiIIF4444FFIIFi
........iIF44FIF44FFIIIiiIIF4444FFIiIFI
.......iIF44FIF44FFIIIiiIIF444FFIIiIF4Ii
......iIF44FIF44FFIIIiiIIF444FFIiiIF44FIi
....iiIF44FIF44FFIIIiiIIF44FFIIiiIF44FIFIi
...iIF444FIF44FFIIiiiIIF44FFIiiiIF44FIiiFIi
..iIF444FFF4FFIIiiiIIF44FFIIiiIF44FFIii.I4Ii
.iIF44FFF4FFIIiiiIIF44FFIIiiIF44FFIIii...Ii
iIF4FFF4FFIIiiIIF44FFFIIiiIF44FFIIIioO
i44FIIFFIIiiiIF44FFIIIiiIF44FFIIioOGGO
IFIIiiIIIiiIF44FFIIiiiIFF4FFIioOGGGoo
IIi.iIIiIIF44FFIIiiIIF4FFIioOGGooi
Ii..i.IIF44FFIiiIIFFFIIooOGGoo...i
i....iIFF4FIiIFFFIIioOGGGo
....iIF4FIiIiIooOGGGGoo....i
....iIIIIoooOGGGooo..i
....ii..ii.ooo
"""
CUFF = """
.133332
12434321
12A22211
.111111
"""
LINK = ".3.\n2k3\n2k2\n.1."


def princess(pose, *, bound=True, awake=False):
    f = Creature()
    reach = pose == 2
    x, y = ((0, 0), (0, 1), (2, 0), (0, 0))[pose]
    f.stamp(30, 47, """
        .fdDDdf
        ..fDDddf
        ...fDDdd
        ...fdDddf
        ....dDDdf
        ....fdDdf
        ....fdDDf
        ....fdDDdf
        ....fdDDdd
        ....oOGOddf
        ....oGOodddf
        ....ooOoooOGGo
        ....owooooooOGGo
        ....kwwwwwwwwwww
    """)
    # Teal lining shows where the gold-edged hem has torn.
    f.stamp(10, 52, """
        ..XXABB...XAAA..B....XAB
        .AXXABaAXXAABqaABq.aXAB
        .XXABaAXXABqaAXBq.aXABq
        XABqAXXXBqaXXXAqaXXABq
        ABqAXXBqaXXXAqaXXABq
        qqaXBqaXXABqaXABq
        qaXABqaXABqaXABq
        .qqBqqBqqqqBBq
    """)
    f.stamp(4, 30, SKIRT)
    f.stamp(7+x, 3+y, HAIR)
    if pose == 3:
        f.stroke("wfDHdfw", (36, 22), (40, 31), (39, 38))
        if bound:
            f.stamp(36, 35, CUFF)
    elif reach:
        f.stroke("wfDHdfw", (37+x, 22), (45, 28), (51, 19))
        f.stamp(49, 10, """
            ........H
            .......DH
            ......dH..H
            ..D..dH.dH
            ..dDDHHDH.D
            ..fDHHDDDD
            ..dDHHDDd
            ..dDDdff
            .fdDdf
            .fdDf
        """)
        if bound:
            f.stamp(47, 19, CUFF)
    else:
        # A slack hand beyond the cuff. She turns the palm up on waking.
        f.stamp(37, 22+y, """
            fdf
            fDdf
            fDDdf
            fdHDf
            wdHDdf
            wfDHDf
            .fdHDdf
            .wdDHDdf
            ..fDHHHHDdf
            ..wdDHHDDDDd
            ...fdDDDdddf
            ....ffff
        """)
        if awake:
            f.stamp(46, 27+y, """
                ...........H
                ....D.....DH
                ....dH...DH.H
                ...dDHHDDHDH
                dDHHDDHHDdd
                ddDdDDdddf
                ...ffff
            """)
        else:
            f.stamp(46, 29+y, """
                ....ddD
                ..dDDHHDd
                dDHHDDDDHDd
                ddDDdfdDdDHd
                ..fDd..dDfDD
                ...d....dD.D
                .........d.d
            """)
        if bound:
            f.stamp(42, 30+y, CUFF)
    f.stamp(17+x, 17+y, DRESS)
    f.stamp(21, 30, GIRDLE)
    f.stamp(12, 35, """
        ................oO
        ...............oGO
        .............oBXq
        ............aXXB
        ..........aXYXq
        .........aXXBq
        ........aXXBq
        ......aXXABq
        ....aXXXBq
        ...aXXBq
        ..aXXq
        .aXXq
        aXB
        Bq
    """)
    f.stamp(26+x, 6+y, PROFILE)
    if awake and pose != 3:
        f.stamp(29+x, 13+y, "wwkkw...kkk\n44XkD..4Xk")
    f.stamp(24+x, 1+y, CORONET)
    f.stamp(24+x, 9+y, """
        .JGo
        GGO
        GOo
        GGo
        OGGo
        oGGOo
        ..oX
        .ooY
        oGOX
        GGo
        GOo
        OGGo
        .oGGO
        ..oGO
        ...Oo
        ..oO
        ..o
    """)
    f.stroke("wfDHdfw", (22+x, 23+y), (18+x, 31+y), (17+x, 35+y))
    f.stroke("wfDHdf", (17+x, 35+y), (18+x, 38+y))
    f.stamp(15+x, 22+y, """
        ......iI4FII
        ....iIF44Iii
        ...iF44FIi
        ..iIFFIii
        .iIIii.I
        .iiOOGGO
        .ioOGGo
        i
    """)
    f.stamp(12+x, 37+y, """
        ....fDHdfw
        ...wfDHdfw
        ...fDHHdff
        ..wfDHDDdf
        ..fdHDdDdD
        ..dHDdDdfD
        ..dDfDDf.f
        ..dfdDdw
        ...fDd
        ....f
    """)
    if bound:
        f.stamp(14+x, 35+y, CUFF)
    if pose == 3:
        body = f.down()
        if bound:
            for a, b in ((36, 47), (38, 50), (41, 52), (40, 55), (37, 56)):
                body.stamp(a, b, LINK)
        return body
    if bound:
        if reach:
            links = ((49, 22), (48, 25), (47, 28), (46, 31), (44, 34),
                     (42, 36), (39, 38), (36, 39), (33, 40), (30, 40),
                     (27, 40), (24, 39), (21, 38))
        else:
            links = ((19, 37), (21, 40), (23, 43), (26, 45), (29, 46),
                     (32, 46), (35, 45), (38, 43), (40, 41), (42, 38),
                     (43, 35), (44, 32))
        for a, b in links:
            f.stamp(a, b+y, LINK)
    return f


CREATURES = {
    "princess": strip_poses(princess),
    "princess_sleeping": strip_poses(lambda pose: princess(pose, bound=False)),
    "princess_free": strip_poses(lambda pose: princess(pose, bound=False, awake=True)),
}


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


CREATURES.update({
    "tomb_cultist": strip_poses(cultist),
    "blood_bound": strip_poses(thrall),
})
