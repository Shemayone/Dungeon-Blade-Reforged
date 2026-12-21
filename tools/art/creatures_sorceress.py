"""The red tent and the last tomb. Both use the same face, hands and jewels."""

from bestiary import Creature, strip_poses, tint


# A fan of hooked rays behind the hair. The centre stone has the
# same pointed mount as her sister's, with a blood-red drop below it.
SUN = """
..........O....G
......G...GO...G...O
......OG..oG..GJ..OG
..O....OG..JO.GO.OG...G
...GO..oGGoOOGOGOJ..OG
....GGOOGGJJGGGGOOOGG
.....oOGGGOooooOGGGG...O
.OOooOGOOorrRRrrooGGOOG
..OGGGOorRRppRRRrroGGo
....oGorRpRRrrrrRRroO
....OOrrRRrrrkkkrrRrOOOG
.GOOGorrRrrkkkkkkrrroGO
..oGOrrRRrkkkkkkkkrRr
....orrRRrkkkkkkkkrrroO
...OorRRrkkkkkkkkkkrrr
"""
HAIR = """
........vvVVvvv
......vVVaVVVVvvv
....vVVaVVvvkkvVVv
...vVVaVvvvkkkvvVvv
..vVVVVvvkkvvkkvVVv
..vVVvvkkkvVVvkkvVvv
.vVvvkkkvVvvkkvkkvVv
.vVvkkvVvvkkkkkkkvvv
.vvvkvVvvkkkkkkkkkvv
vvvkvVVvkkkkkkkkkkkv
vVvkvVvkkkkkkkkkkkkv
vVvkvVvkkkkkkkkkkkvv
vvvkvvvkkkkkkkkkkkvvv
vvkkvvvkkkkkkkkkkkkvVv
vvkkkvvvkkkkkkkkkkkvVv
vVvkkkvvvvkkkkkkkkvvv
.vVvkkkvVvvkkkkkkvvv
..vvvkkkvVvkkkkkvvv
...vVvkkkvvkkkkkkvvv
...vvvkkkvvkkkkkkkvVv
..vvvkkkvvkkkkkkkk.vv
..vkkkvvvkkkkkkkk..v
.vvkkvvkkkkkkkkkk
"""
# Cheekbones in candlelight, the far eye foreshortened.
FACE = """
.......iI
.....wiIFI
....wiIF4FI
...wiIF44FFI
..kiIF44FFIFi
..iWwwiIIFwwW
.IiIiiiIIFiii
.iwkkkkkiFkkk
..w4JkpiIF4kp
..wiIFFIF4IFII
...wiIFFIIiF
...wiIFIRpRi
....wiIFFrI
....WwiIFI
....WiIiw
"""
CIRCLET = """
.O.............O
..GO.....G....O
..oGGoo.OJO.OG
...oOGGGOpOGo
....G..oGRG
...O....oO
...G
...J
"""
# Folded over the lower half of the same face.
HOOD = """
..........rrrRRRRrr
........rRRpppppRRRRr
.......rRppPRRRRpppRRr
......rRpPRRrrrrrRRpRRr
.....rRpRRrooOGOOorrpRRr
....rRpRroOGGooOOGOorRRr
....rRRroGOkkkkkkkoGorRr
...rRpRoGkkvvvkkkkkkoORRr
...rRRrOkkvvkkwiIIIiwkORr
..rRpRookvvkwWwwwiIwwWkOr
..rRpROkvvkkIkkkkiFikkko
..rRRrGkvvkw4JkpiIF4kpwo
.rRpRrokkvkkwiIiirrRRRro
.rRpRrokkkOkrRRppRRRrRRr
.rRRrOkkkGrRppRRrrrrRrr
rRpRrokvkJrRRrrrRRRRrrr
rRRrrOkvkrRrrRRRRrrrrr
rRrrGkvvkrrRRRRrrrrrr
rrrrokvvkrrRRrrrrrrr
rRrOkkvvvrRrrrrrrr
rRrokkkvvrrrrrrrr
rrokkvkvvkrrrrrr
"""
# Pinned silk at one shoulder, bare at the other. The dark waist
# takes the eye down to a second pointed setting at the hip.
BODICE = """
..........WiIIFiw
.........wiiIFFIiw
......wiiIIIF4FFIIiw
....wiI4FFIIIIIIIFFIRO
...wiIFFFIIiiIIFIIIGpRO
..wiIFFFiiIFFIiiIFGRRpr
..iI4FFiRRpRRIIFIGRppRRr
..iIFFiRpPppRRiIORpPRRRr
.riIIirRpPRRppRGRppRRRrr
.rrrrooRRRrrrrRopRRrrrro
.rRppRrooorrroGRRrrroOo
rRppRRrkrrooGRRrrrROor
rRRrrrkkrrGRRrrrROorr
rrrkkkkrROpRrrrROrrr
..rkkkrrRpRrrROorrr
......rRRrrrOorrrr
......rrrrooOrrrkr
......rrroOrrrrrkr
"""
BELT = """
..............ooOG
..o........oOGGOoo
.oGGOoooOOGORGOrr
.rrroOOGGGOppOGOrr
rRRrrrrooOGrROrrRRr
rRpRrrRO..oGOkrRpRrr
"""
# The close arm turns back towards the face. One raised finger
# is outlined against dark hair or veil, away from the mouth.
HAND = """
................wI
...............wIFw
..............wIFw
.............kIFw..I
.............kIFwiIw
............kiIFIIw
............kiI4Fiw
...........koGIIi
..........iRpOGw
.........iI4Rp
........iI4FIo
......wiIF4Fw
....wiIF4FFi
..wiIF4FFIi
.wiIFFFIIw
.iIFIiiw
..wiww
"""
SLEEVE = """
.........rRppRr
.......rRppRRRroo
......rRpRRrroOGO
.....rRpRrrooGOo
....rRprrrOGOo
....rRRrrROo
...rRrrrROr
...rRrrOor
..rRrrOor
..rRroor
.rRrro
.rRro
rRro
rro
ro
"""


def queen(f, x, y, veiled=False):
    """The neck meets the shoulders at (32, 19) in the standing pose."""
    if not veiled:
        f.stamp(17+x, 1+y, SUN)
        f.stamp(20+x, 4+y, HAIR)
    f.stamp(16+x, 17+y, BODICE)
    f.stamp(28+x, 20+y, "oOGGOGGO\n...GrG\n....O")
    if veiled:
        f.stamp(16+x, 2+y, HOOD)
    else:
        f.stamp(25+x, 5+y, FACE)
        f.stamp(23+x, 4+y, CIRCLET)
        f.stamp(25+x, 14+y, "Gkv\nokk\nJvv\n.vVv\n.vVv\n..vVv\n..kvv\n..vv\n.vv\n.v\n..v")
    f.stamp(11+x, 24+y, SLEEVE)
    f.stamp(16+x, 24+y, "....oGGOo\n..oGO..oo\n.OO....G\n.G....o\nO....o")
    f.stamp(16+x, 18+y, HAND)

# The hem stays on the ground through both idle beats. A crossing
# step opens the slit over a single high boot.
SKIRT = """
...................rrRRRRrrRRrrrrRRr
.................rrRppRRrrRRrrrRRpRRr
................rRppRRrrrRrrrRRppRRRr
...............rRpPRRrrRRrrrRRpRRRrRRr
..............rRpPRRrrRRrrrRRpRriIRpRr
.............rRppRRrrRRrrrRpRrrIFIrRRr
.............rRpRRrrRprrrRpRrwiIFFIrRr
............rRppRrrRprrrRpRrwiIF4FIrRr
............rRpRRrRprrrRpRrwiI4FFIirRRr
...........rRppRrRprrrRpRrwiIF4FFIirRRr
...........rRpRRrRprrRpRrkwIIF4FFIirRrr
..........rRppRrRRrrRpRrkkwiI4FFIirRRkr
..........rRpRrrRRrRpRrkkkwiIFFIIirRRkr
.........rRppRrRRrRpRrkkkvVoGIFIIirRrkr
.........rRpRrrRrRpRrkkkrvVvOGGooiRRrkr
........rRppRrrrRpRrkkkrrvVVvvoGGorRrkrr
.......rRppRrrrRpRrkkkrRrvVvkkvvvorRrkrRr
......rRpRRrrrRpRrkkkrRrkvvVvkkvvrRrrkrRr
.....rRpRRrrrRpRrkkkrRrrkkvVvkkvvrRrkkrrRr
...rrRpRRrrrRpRrkkkrRRrkkkvVvkkvvrRrkkkrRRr
..rRppRRrrrRRRrkkkrRRrrkkkvVvkkvvrRrkkkrrRRr
.rRpPRRRrrRppRrkkrrRrrkkkrvVvkkvvrRrkkkkrRprr
rRppRRRrrRppRrrkrrRrrrkkrrvvVvkkvrRRrkkkrrRpRrr
RpRRRrrrRppRrrkrrRrrkkkrRrkvVvkkvrrRrkkkrrRRpRRr
RRrrrRRppRRrrkrrRrrkkkrRRrkvVvkkvrrRRrkkrrrRpRRRr
rrRRppRRRrrkrrRRrrkkrRRrrkkvvvkkvvrrRRrrrroooGGOo
rRRRRrrrooOOOGGooooOGGorrrkvvvkkvvvrrrooOGGGOorr
roooOGGOoorrrrrooooorrRrrrkvvkkkvVvvvvooorrrr
.rrrrooorrrrrrrrRRrrrrrrrkvvk.kkvvVVvvv
....rrrrrrr....rrrrr.....kkk...kkkkkkkk
"""
MANTLE = """
...................rrRrr
.................rrRRpRRr
................rRRppRRr
...............rRppRRrrr
..............rRpRRrrRrr
..............rRpRrrRRrr
.............rRppRrrRrr
.............rRpRRrRRrr
............rRpPRrrRrr
............rRpRRrrRrr
...........rRppRrrRRrr
...........rRpRRrrRrrr
..........rRppRrrRRrkr
.........rRppRrrRRrkkr
........rRppRrrRRrkkrr
.......rRppRrrRRrkkrRr
.....rrRppRrrRRrkkrRRr
....rRRppRrrRRrkkrrRrr
...rRppRRrrRRrkkkrRrkr
..rRpRRrrrRRrkkkrRrrkr
.rRpRRrrrRRrkkkrRRrkkr
.rpRRrrrRRrkkkrRRrkkr
rRpRrrrRRrkkkrRRrkkrr
rRRrrrRRrkkkrRRrkkrr
rRrrrRRrkkkrRRrkkrRr
rrkrRRrkkkrRRrkkrrRr
rkrRRrkkkrRRrkkrrRr
.krRrrkkrrRrkkrrRr
.rrRrrkrrRrkkrrRr
.rRrrkrrRrkkrrRr
.rrrkrrRrkkrrRr
..rrrRrrkkrrRr
..rrRRrkkrrRr
..rRRrkkrrRr
...RrrkrrRr
...rrkrrRr
...r.rrRr
....rrRr
....rRr
....rr
"""
# A ruby suspended inside a broken, turning ring.
DROP = """
.......p
..p....P...p
.R....pP...R
.p....pPp...p
R....pJPp....R
p....P4Pp....p
p...p4JPPp...P
p...pJPpRp...p
P...pPppRp...R
.p...pRrp...p
.Rp...pp...R
...P......p
.....pPRR
"""


def spell(f, pose):
    if pose == 2:
        f.stroke("kiIFIIiw", (39, 22), (45, 26), (53, 21))
        f.stamp(50, 16, """
            ....I...F
            ...I...FI
            ..iF..II...I
            ..IFIIFIiII
            .iI4FFIIi
            wiIIFIIi..iI
            ORpiIIiIiI
            GOpRooi
            .GOpr
        """)
        f.stamp(46, 2, DROP)
        f.stamp(43, 1, "P.........P.....p\n.p.......J......P\n..P....p.......p\n...p..........p")
        f.stamp(42, 8, "PpR...............pP\n..rp\n.................rpR")
        f.stroke("p", (53, 24), (55, 28), (59, 29), (62, 28))
        f.stroke("R", (52, 23), (53, 30), (56, 35), (62, 37))
    else:
        f.stroke("wiIFIIiw", (36, 22+pose), (42, 32+pose), (49, 27+pose))
        f.stamp(45, 22+pose, """
            .....I.......F
            .....F......I
            .....I....IF..I
            ....iFI..IF.II
            ...iI4FIIFII
            ..wiI4FFIIi
            .GOpIIIIiw
            GOopRriw
            o..Rp
        """)
        f.stamp(47, 8-pose, DROP if not pose else tint(DROP, "J4pP", "4JPR"))
        f.stamp(48, 5 if pose else 6, "....p......P\n.P" if pose else ".........p\np")
        f.stroke("p", (48, 29+pose), (50, 34+pose), (55, 36+pose), (60, 34+pose))
        f.stroke("R", (48, 29+pose), (48, 36), (51, 42), (58, 44-pose))


def apparition(f):
    # A pair of echoes behind the living arms, pulling at the veil.
    f.stroke("kvVavk", (25, 24), (16, 21), (10, 14))
    f.stamp(4, 8, """
        .a..A
        .Va.a..A
        ..aVa.a
        a.VAaVa
        .avaAVV
        ..Vaavv
        ...vvro
        ....OOR
    """)
    f.stamp(1, 15, """
        .......rRr
        ......rRpRr
        .....rRpRrRr
        .....rPRRrrRr
        ....rRpRrrrRrr
        ....rRpRrrkrRRr
        ....rPRRrrkrrRRr
        ...rRpRrrkkrkrrRRr
        ...rRpRrrkkrkkrrRRr
        ...rRpRrrkkrrkkrrrRr
        ..rRpRrrrkkrrkkkrrr
        ..rRpRrrkkkrRrkkkr
        .rRpRrrrkkkrRrrkk
        .rRpRrrkkkkrRrrk
        rRpRrrrkkkkrRRr
        rRRrrrkkkkrRRrr
        rRrrrkkkkrRRrr
        rrrrkkkrrRRrr
        rkrrkkrrRRrr
        r.rrkrrRRr
        ..r.rrr
    """)
    f.stroke("kvVavk", (42, 24), (44, 32), (52, 37))
    f.stamp(50, 35, """
        .r
        RpVVva
        .rovVaAaa
        ...vva...aA
        ...vaVa
        ....V.Va
        ....a...A
        ....A
    """)


def sorceress(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (3, 0), (0, 0))[pose]
    if pose == 2:
        apparition(f)
    f.stamp(2+y, 12+y, MANTLE)
    if pose != 3:
        spell(f, pose)
    f.stamp(6, 31, SKIRT)
    queen(f, x, y)
    f.stamp(22, 31, BELT)
    f.stamp(20, 33, """
        o...........OGGGo
        O..........oGpPpGo
        .O..........GRprG
        ..o........ooGGO
        ...o......O...G
        ....O...oO....O
        .....oOo......p
    """)
    if pose == 3:
        return f.down()
    return f

# Both visits to the red tent show the same chair, crossed knees
# and still, white hands. Only the candle wicks change from beat to beat.
LAP = """
...........rrRRRRRRrrrRrrr
.........rrRpppppRRRRppRRRrr
.......rrRppPRRRRppppPRRrrRRr
.....rrRppPRRrrrrrRRRrrrRRppRRr
....rRRppRRrrrRRRrrrRRRppPRRRRr
...rRppRRrrrRRrrrrRRpppRRRrrRRRr
...rRpRRrrRRrrrrRRpPRRRrrrRRpRRr
..rRRrrrRRrrrkrrRpPRRrrrRRpRRRrr
..rRrrRRrrrkkrrRppRRrrRRpRRrrrro
..rrrRRrrkkkrrRppRRrrRpRRrrrooGO
..rrRRrrkkkrrRpPRRrrRpRRrroOGGoi
..rRRrrkkkrrRpPRRrrRpRRroOGoIIFi
..rRrrkkkrrRppRRrrRpRRroOwiIFFIi
..rrrkkkrrRpPRRrrRRRrroowiIFFIir
..rrkkkrrRppRRrrRRRrroowiIFFIirRr
..rrkkrrRppRRrrRRRrroowiIFFIirRRr
.rRrkrrRppRRrrRRRrroowiIFFIirRRRrr
.rRrrRppRRrrrRRRrooGvOGGGoirRRrrRr
.rRrRppRRrrrRRRroOGvVvvvvOrRRRrrRrr
rRrRpRRrrrRRRrroOGkvVvvvkrRRRrrkRRr
rRRpRRrrrRRRrrOGokvVvvvkrRRRrrrkrRr
rRpRRrrrRRRroGokkvVvvvkrRRRrrrkkrRRr
RpRRrrrRRrooGokkvVvvvkrRRRrrrkkkrrRr
RRrrrRRrroGoookvVvvvkrRRRrrrkkkrrrRRr
rrRRrrroGOorrrkvVvvvkrRRrrrkkkrrrRRRr
RRrrooGOorrRRrkvVvvvvrRrrrkkrrrRRRrrro
ooOGGoorrrRRrrkvvvvVvvvrrooooOGGGGGOOo
orrrrrRRRRrrrkkvvkvvVVvvvvrooorrrrrrr
.rrrrrrrrr....kkk.kkkkkkkk
"""


def buyer(pose, veiled):
    f = Creature()
    for x in (13, 49):
        f.stamp(x, 15, ".O\nOGOo\nGJGo\n.OGo\n.oO\n" + ".woW\n" * 36 + ".OOO\noOGGo")
    f.stamp(15, 20, ("wW" + "K"*31 + "w\n") * 27)
    f.stamp(16, 20, "O" * 34)
    f.stamp(14, 45, "O" * 37 + "\n" + "w" * 37)
    f.stamp(12, 12, """
        ..........rrRRRRrrrrr
        ........rrRppRRRRRRRrr
        .......rRppRRrrrRRRRrrr
        ......rRpRRrrrRRRrrrrrr
        .....rRpRRrrRRrrrkkkkkk
        ....rRpRRrrRRrrkkk
        ....rRRRrrRRrrkkk
        ...rRpRrrRRrrkkk
        ...rRRrrRRrrkkk
        ..rRpRrRRrrkkk
        ..rRRrrRrrkkk
        ..rRRrRRrrkk
        .rRpRrRrrkk
        .rRRrrRrrkk
        .rRRrRRrrkk
        rRpRrRRrrkk
        rRRrrRrrkk
        rRRrRRrrkk
        rRrrRRrrkk
        rRrrRRrrkk
        rRrrRrrrkk
        rrkrRrrrkk
        rrkrRrrrkk
        rrkrrrkkk
    """)
    f.stroke("rRpRr", (38, 22), (45, 28), (45, 33))
    queen(f, 0, 1, veiled)
    f.stamp(15, 32, LAP)
    f.stamp(37, 29, """
        ......oRppR
        ......OGooor
        ......wpOGG
        ......iRprw
        ....iI4FFi
        ..iIF4FFIi
        .iIFIIIFiw
        iFiiIIiIi
        I.iF.I.iI
        ..I..I..i
    """)
    flame = ("..p\n.pP\n.pPp\npGJp\npJGp\n.Oo",
             "...p\n..Pp\n.pPp\npGJGp\npJGp\n.Oo",
             ".p\n.Pp\n.pPp\npGJp\n.GGo\n.Oo")
    for x, h, phase in ((6, 40, 0), (11, 48, 1), (52, 45, 0), (57, 34, 2)):
        f.stamp(x, h, "IFI\n" * (57-h) + "OGO")
        f.stamp(x-1, h-6, flame[(phase+pose) % 3])
    return f.down() if pose == 3 else f


CREATURES = {
    "blood_sorceress": strip_poses(sorceress),
    "veiled_buyer": strip_poses(lambda pose: buyer(pose, True)),
    "unveiled_buyer": strip_poses(lambda pose: buyer(pose, False)),
}
