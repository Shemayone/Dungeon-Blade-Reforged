"""The lich-dragon. Bone spars, rags of sail and a cold fire between the ribs."""

from bestiary import Creature, strip_poses, tint

# The upper jaw stays fixed to the skull. The lower one drops on a strike.
SKULL = """
..F
..IFi..........F
..iIFI.......iFI
..iI4FFIIIIIF4Fi
...iI444FFF4FIi
...iFF44FFF4FIi
..iIF4FFIIF4FFFIIi.....iI
.iIFFFIIiiiiIIFFFFIIIIIFI
iIIFIiiIIIIIIiIF4FFFFFFFII
.IiiikXkkkkIIiIIIFIIIIkkIIi
.iIiikkYYXXkIIiIiiiiiIkkIFi
..iIIIikkYYkiFIiiiIIFIIIIII
..wiiIIIIIIFIIiiIFIFIIFIFI
...iiiwiiiiiIIiIFiI.I.F.I
....iiikwwkiii.FI...I.F
.....iik..kI...F....i
......i....i...I
"""
JAW = """
...........I....I...I
i..i...I...I..I.I.I.F
Ii.IIiIFIIIFFIIFIIFIi
iFIiIFFFIFIIFIIIIIIi
.iiIIIiiiiiwiwwwwww
"""
CROWN = """
G.......J
OG.....GJ....G
.OG....OG...OG
.oOG..OJO..GGO
..oOGGOPGOOGo
...oOGPJPGOOo
....oOGpGOOGo
.....oOOOoo
"""
SAIL = """
...............vrRRr
..........vvrRRppRRr
.......vvrRRpRRRRrrr
.....vvrrrRRRRrrrKrrr
....vrrrrRRrrrKKrrrrr
...vrKrrrrrrKKrrrrrrr
...rrKrrrrKKrrrrrrKrr
..rKKrrrKKrrrrrrKrrrr
..rKrrKKrrrrrrKKrrrrr
.rKKrKrrrrrrKKrrrrrrr
.rKKKrrrrrrKrrrrrrrrr
.KK..rrrrKrrrrrrKKrrr
....rrK.KrrrrrrKKrrrr
....r...KrrrrrKKrrrrr
........KrrrKKrrrrrrr
.......KrrKKKrrrrrrKr
.......KrK..rrrrrrrKr
.......K....rrrrrK.Kr
...........rrrrrK..Kr
...........r.rrK....r
.............rK.....r
.............K......r
"""
CHEST = """
...............IIi..iIIi
...........IIiIFFIIiIFFIIi
.......iIiIFFIFFFFFFFIiIFIIi
.....iI4FFFFIIIFIFIIiIiiwIFIi
..iIFFFFFFiiIiiiIiiIiiwkwiiFI
.iIFiIiiIiiiIiwkIIkiIikkkiIFi
iIIwiIwiIiwiIi..iIwkiIikkkIIi
iiwiIiwiIikiIi..iIIkiIi..kIIi
ii.iIk.iIikiIi..iII.iIi..kIIi
i..iIk.iIikIIi..iII.iIi..iFIi
...iIikiIikIIi..iII.iIi..iFi
...wIIkiIikIIi..iII.iIi.iIFi
....iIiiIikiIi..iII.iIi.IIi
.....iIiiIikIIi.iII.IIiiIi
.......i.iIiiIi.IIiIIiii
..........IIiIIiIiIIii
............iiiiiii
"""
CLAW = """
...iIIIi
..iIFIIiIIii
.iIIiiIiiIFII
iIIiIFIIiwiIIi
iIiiFIiIFi.iIi
I..II..iFI..Ii
...F....II...i
........i
"""
FIRE = """
.......X......X
..X.....XX..XY
..XX..X.YYXXY
X..XY..YYYYY..X
.XXYYYXYY4YYXX
..XYYYYY44YYX
...XXYY444YYX
.....XXY44YYYX
......XY444YYY
.......XY44YXX
......XXY44YXYX
.....X.XYY4YXY
.......XXYYYXX
.......X.YYXX
.......X.YY.X
.........XY
..........Y
"""


def wing(f, y):
    f.stamp(2, 8+y, SAIL)
    peak = (23, 8+y)
    f.bone((25, 37), (15, 27+y), peak)
    for x, v in ((3, 23), (7, 29), (14, 33)):
        f.stroke("kIik", peak, (x+3, v-7+y), (x, v+y))
    f.bone((4, 12+y), (12, 8+y), peak)
    f.stamp(19, 2+y, "........F\n.......FI\n......FI\n.....FI\n....FFi\n..iIFFi\n.iI4FIi\n..iIIi")
    f.stamp(12, 23+y, "oOGGo\n.ooOGGo\n...ooOOG\n.....oo")


def head(f, x, y, attack=False, dead=False):
    if not dead:
        f.stamp(x-2, y-3, CROWN)
    if attack:
        f.stroke("kiIFIk", (x+6, y+15), (x+8, y+21), (x+17, y+27))
        f.stamp(x+9, y+20, ".IF\n.I...I\n...IFI\n...iI...F\n......IFI")
        f.stamp(x+10, y+14, FIRE)
    else:
        f.stamp(x+4, y+15, JAW)
    f.stamp(x, y, tint(SKULL, "XY4", "kkI") if dead else SKULL)


def dragon(pose):
    f = Creature()
    y = int(pose == 1)
    dead = pose == 3
    # The tail curls under the hind leg around a scatter of offerings.
    f.stroke("kIiwk", (21, 38), (8, 41), (4, 49), (6, 56), (13, 59), (26, 59))
    for x in range(10, 55, 6):
        f.stamp(x, 58-(x % 5), "....O\n...GJO\n.oOGGo\nGGoOoo")
    f.stamp(37, 54, "..Goo\n.OGpGO\n.GoRGO\noOGGOo\noooooo")
    if dead:
        f.bone((8, 40), (21, 51), (41, 46), far=True)
        f.bone((6, 52), (20, 33), (28, 54), far=True)
        f.stamp(8, 39, tint(CHEST, "4FI", "FIi"))
        f.stamp(11, 51, CLAW)
        head(f, 34, 39, dead=True)
        f.stamp(24, 49, tint(CROWN, "pPJ", "kwO"))
        return f
    wing(f, y)
    f.bone((34, 39), (46, 43), (51, 52), far=True)
    f.stamp(46, 51, tint(CLAW, "FI", "Ii"))
    f.bone((34, 36), (40, 30+y), (33, 23+y), (35, 16+y))
    for i, j in ((31, 16), (30, 20), (32, 24), (35, 28), (32, 32)):
        f.stamp(i-3, j+y, "I...IIi\n.IFIIFFI\n..wiIIi")
    # Leave the glow visible only through the open ribs.
    heart = """
        ....X...X
        ....YX..YX
        ..XXYYYYYX
        .XY44444YYX
        .XY44444YYX
        ..XY444YYX
        ...XY4YYX
        ....XYXX
    """
    f.stamp(21, 39+y, tint(heart, "Y4", "XY") if y else heart)
    f.stamp(11, 32+y, CHEST)
    f.bone((18, 37+y), (10, 46), (16, 54))
    f.stamp(8, 44, "GGOo\n.OGO\n.oo")
    f.stamp(12, 52, CLAW)
    f.bone((34, 37+y), (28, 45), (34, 53))
    f.stamp(30, 48, "....OGo\n..OGGOo\noGGOo\n.oo")
    f.stamp(30, 51, CLAW)
    if pose == 2:
        head(f, 36, 11, attack=True)
    else:
        head(f, 33, 5+y)
    return f


CREATURES = {"lich_dragon": strip_poses(dragon)}
