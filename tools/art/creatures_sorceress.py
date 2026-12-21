"""The red tent and the last tomb. Both use the same face and diadem."""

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
# In the tent one hand stays at the veil and the other on her lap.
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
# The close arm turns back towards the face. One raised finger
# is outlined against dark hair or veil, away from the mouth.
HAND = """
................kw
................kFw
...............kIFw
..............kiFikw
.............kiIFwIFw
............wiIFFiIiw
............kIF4Iiiw
...........koGIIiw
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


def face(f, x, y):
    f.stamp(25+x, 5+y, FACE)
    f.stamp(23+x, 4+y, CIRCLET)
    f.stamp(25+x, 14+y, "Gkv\nokk\nJvv\n.vVv\n.vVv\n..vVv\n..kvv\n..vv\n.vv\n.v\n..v")


def seated(f, veiled):
    if not veiled:
        f.stamp(17, 2, SUN)
        f.stamp(20, 5, HAIR)
    f.stamp(16, 18, BODICE)
    f.stamp(28, 21, "oOGGOGGO\n...GrG\n....O")
    if veiled:
        f.stamp(16, 3, HOOD)
    else:
        face(f, 0, 1)
    f.stamp(11, 25, SLEEVE)
    f.stamp(16, 25, "....oGGOo\n..oGO..oo\n.OO....G\n.G....o\nO....o")
    f.stamp(16, 19, HAND)


# The casting pose leaves both sides of the waist open. Her elbow turns
# out to lift her hair, the mantle falling behind that arm in a long arc.
LIFT = """
.............iIFFw
............iIFwwI
..........wIFiwkv
..........IFIIwiF
.........iI4FIIiw
.........oGIIiw
........wropG
.......wiIFp
......wiIFi
.....wiIFi
....wiI4Ii
...wiI4Fi......wiIIi
...iI4Fi......iIFIIi
..wiFFI.....wOooIIiw
..i4FFi....iIGGGoIw
.wI4FIi..wiIFIIoGOiw
.wIFFIIiiIF4FFIioow
.wiI4FFF4FFFIiiw
..wiiIFFFIIiiw
....wiiiiiww
"""
VEIL = """
....................rrRr
..................rRRpRrr
...............rrRppRRr
.............rRRppRRrr
...........rRppRRRrr
..........rRpPRRrr
.........rRppRrrr
........rRppRrr
.......rRppRrr
.......rRpRrr
......rRpRRr
......rRpRrr
.....rRpRRr
.....rRpRRr
.....rRpRRr
....rRpRRrr
....rRpRrrr
....rRpRrrRr
....rRpRrrRrr
...rRpRRrrrRrr
...rRpRrrkrRRr
...rRpRrrkrRRrr
..rRpRRrkkrrRrr
..rRpRrrkkrrRRrr
..rRppRrrkkrRRrrr
..rRRpRRrkkrrRRrrr
..rRrpRRrrkkrRRRRrr
..rRrrpRRrrkkrrRRRRrr
..rRrrRpRRrrkkkrrRRRRrr
..rRrkrRpRRrrkkkkrrRRRRrr
...rRrkrRpRRRrrkkkkrrrRRRRrr
...rRRrkrRRppRRrrkkkkkrrRRRrr
....rRRrkkrrRRppRRrrkkkkkrrRRrr
.....rRRrrkkrrrRRppRRrrrrrrrrrr
......rrRRrrkkkkrrrRRppRRRRRrrr
........rrRRRrrrrrkkrrrRRRRrrrrr
...........rrrRRRRrrrrrrrrrr
...............rrrrrrrrrr
"""
# Two overlapping folds, bare collarbones and a gold chain at the throat.
SILK = """
..........wiIIFiw
.........wiIIF4Iiw
.......wiIIF4FFFIIiw
....wiII4FFIiiiIIFFIw
...iI4FFIIIIIGoGoIIIFi
..iI4FFIIiIIFOrGFiiIFFi
..iIFFiIIFF4FFGIIIF4FFIi
..iIFiiRRpppRRIFFIRRppRRr
..wiIirRpPPpppRIIRpPpppRr
...wiirRpRRRRppRRppRRRRrr
.....krRRrrrrRRpRRrrrrrro
......krrOooorRRrrrooOOo
.......krRRrrooOOGGorrr
........krpRrrrOrrrRrr
.........rRprrrGkrRrr
.........rRpRkrOkrRrr
........rRppRrrOrrrRRr
.......rRppRrroGorrrRrr
"""
# The high hip is on the left. The forward knee crosses the line of
# the belt, with the opposite folds swept back behind the ankle.
SKIRT = """
.........................rRRrrrrrrr
.........................rRRrrrrrrr
........................rRpRrrrrrRRr
.......................rRpRRrrrRRRRrr
.....................rRppRRrRRRpppRRRr
...................rRppRRRRppRRrrrRiRRr
..................rRpPRRppRRrrrRRriFIrRr
.................rRpPRpRRrrrRRRRriI4FIiRr
................rRppRRrrrRRRprriIF4FFIirRr
................rRpRrrrRRpRrrwiIF4FFFIirRr
................rRpRrrRpRRrrwiIF4FFFIIirRr
................rRpRrRpRrrkwiIF44FFIIirRRr
................rRpRrRpRrkwIIF4FFFIIirrRRr
................rRprRpRrrkwIF4FFFIIirrRrRr
...............rRpRrRpRrkwiIF4FFIIiirrRkrRr
...............rRpRRpRrrkwIIF4FFIiwkrRrkrRr
..............rRpRRpRrrkkwiIFFIIiwkkrRrkrrRr
..............rRpRRpRrkkkoGooIIiwkkrrRrkkrrRr
.............rRpRRRpRrkkkvvoOGGOowkrRrrkkkrRr
............rRpRrrRpRrkkkrvVvvvoGokrRrrkkkrRr
..........rrRpRRrRppRrkkrrkvVVvkvokrRrrkkkrRrr
.........rRppRRrRppRrrkrRrkvVavvkvvrRrkkkkrrRRr
.......rRppRRrrRpRRrrkrRrrkkvVVvkvvkrRrkkkkkrRRr
.....rRpPRRrrRRpRRrrkrRRrrkkkvVvkvvkrRrrkkkkrrRRr
...rrRppRRrRppRRRrrkrRRrrrkkkvVvkvvkrRrrkkkkkrRpRrr
..rRppRRRpPRRRrrrkkrrRRrrrkkkvVvkvkrRrrkkkkrrRpRRrr
.rRpRRRppRRRrrrrkrrRRrrrkkkkvvVvkvvrRRrrkrrRRppRRRRrr
rRRppRRRrrooooOGGooooorrrkkkvvVvkkvvrrRRRrrrooooOGGGOo
rrooooOGGOorrRRrrrrooOOrkkkvvvvkkkvvvrooooOGGGGooorr
.rrrrrrrrrrrkkkkkkrrrrrrkkkvvkkkvVVvvoOorrrrrr
....rrrrr............rrr..kvvk.kkvvvVVvvv
..........................kok....kkkkkkkkk
"""
CHAIN = """
.............oOGGo
...oo.......oGRpRGo
..oOGGOoooOGOGPpRGo
..O..ooGGGo..oGROo
...o......o...oGo
....o....O.....G
.....OoOo......o
...............p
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
        f.stroke("kiIFIiw", (39, 22), (45, 26), (52, 23))
        f.stamp(49, 17, """
            .......IF
            ......IF...F
            ..F..IF..IFi
            ..IIIF4FFIi.I
            ..wiI4FFIiII
            .OGpIFIIiw
            .oGpRiiw
            ...op
        """)
        f.stamp(46, 2, DROP)
        f.stamp(43, 1, "P.........P.....p\n.p.......J......P\n..P....p.......p\n...p..........p")
        f.stamp(42, 8, "PpR...............pP\n..rp\n.................rpR")
        f.stroke("p", (52, 23), (55, 28), (59, 29), (62, 28))
        f.stroke("R", (52, 23), (53, 30), (56, 35), (62, 37))
    else:
        f.stroke("wiIFIiw", (37, 20+pose), (45, 28+pose), (48, 28+pose))
        f.stamp(45, 23+pose, """
            ............F
            ....F......IF
            ....iF....IFi.I
            ....wIFIIIFiIF
            ...oGI4FFFIii
            ..OGopIFIIiw
            ..o.Rpriiw
            ....Rp
        """)
        f.stamp(47, 8-pose, DROP if not pose else tint(DROP, "J4pP", "4JPR"))
        f.stamp(48, 5 if pose else 6, "....p......P\n.P" if pose else ".........p\np")
        f.stroke("p", (48, 29+pose), (50, 34+pose), (55, 36+pose), (60, 34+pose))
        f.stroke("R", (48, 29+pose), (48, 36), (51, 42), (58, 44-pose))


def apparition(f):
    # A pair of echoes behind the living arms, pulling at the veil.
    f.stroke("kvVavk", (25, 24), (16, 21), (10, 14))
    f.stamp(2, 7, """
        ...A
        .A.aA
        ..AaAa...a
        ...aaAavaV
        ....vaAVa
        .....vaav
        ......vvR
        ......vRo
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
    f.stamp(49, 35, """
        ..r
        .RpVVva
        ..rovVaAa
        ....vvaaAaaaA
        .....vvaV
        ......vvaaA
        .......vvaa
        ..........A
    """)


def sorceress(pose):
    f = Creature()
    x, y = ((0, 0), (0, 1), (1, 0), (0, 0))[pose]
    if pose == 2:
        apparition(f)
    f.stamp(2+y, 11+y, VEIL)
    if pose != 3:
        spell(f, pose)
    f.stamp(1, 29, SKIRT)
    f.stamp(17+x, 1+y, SUN)
    f.stamp(20+x, 4+y, HAIR)
    f.stamp(16+x, 17+y, SILK)
    face(f, x, y)
    f.stamp(6+x, 12+y, LIFT)
    f.stamp(21, 32, CHAIN)
    return f.down() if pose == 3 else f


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
    seated(f, veiled)
    f.stamp(15, 32, LAP)
    f.stamp(35, 29, """
        ........oRppR
        ........OGooor
        ........wpOGG
        .........iRpww
        .......iI4FIiw
        .....wIF4FFIiw
        ...wiIiiIFIIw
        ..wIiwiIFiIiw
        ....wIFiiIiw
        ...wIiwIIw
        ......wiw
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
