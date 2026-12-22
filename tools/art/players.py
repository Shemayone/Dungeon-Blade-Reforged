"""64px looters. One character per pixel, seen from the sword side.

The feet stay planted. Idle frames move the ribs, hair and cloth. For a
strike the far arm reaches forward, the near shoulder follows and the
weapon changes from its resting pose to its own striking pose.
"""

from pixel import Sprite, strip

# Ink, blue-black hair, steel, leather, bronze, bone, flesh, blood,
# midnight blue, moss, spectral fire. Caps usually catch the light.
RAMP = {
    "k": "100d19", "K": "211825", "v": "251d40", "V": "3e325a",
    "1": "383345", "2": "635f70", "3": "a89da0", "4": "efe1c7",
    "w": "382129", "W": "614038", "l": "906047", "L": "c68956",
    "o": "83462b", "O": "cc883c", "G": "f3c761", "J": "fff1be",
    "i": "92755c", "I": "d0b389", "F": "fae0aa",
    "f": "7e3c36", "d": "bc6b4c", "D": "e59b68", "H": "ffcb90",
    "r": "541625", "R": "982436", "p": "e14935", "P": "ff8760",
    "b": "222139", "B": "34385a", "a": "53557a", "A": "8280a0",
    "q": "213035", "Q": "40533b", "h": "79804a", "j": "b7b461",
    "u": "52224c", "U": "9e3679", "X": "43bdac", "Y": "b2fff0",
}
COLORS = {key: (*bytes.fromhex(value), 255) for key, value in RAMP.items()}
NAMES = ("thief", "ranger", "warrior", "knight", "barbarian", "mage",
         "sorcerer", "gravedigger", "necromancer", "wanderer")
CASTERS = ("mage", "sorcerer", "necromancer")
# Skins and mantles share the same cuts but not the same dyes.
DYES = {
    "thief": dict(b="K", B="1", a="2", A="3"),
    "ranger": dict(b="q", B="Q", a="h", A="j"),
    "warrior": dict(f="w", d="o", D="d", H="L", b="r", B="R", a="p", A="P"),
    "knight": dict(b="r", B="R", a="p", A="P"),
    "mage": dict(f="2", d="3", D="4", H="J"),
    "sorcerer": dict(b="K", B="v", a="V", A="U"),
    "gravedigger": dict(b="W", B="i", a="I", A="F"),
    "necromancer": dict(f="1", d="2", D="3", H="4", b="K", B="q", a="Q", A="X"),
    "wanderer": dict(b="w", B="o", a="O", A="G"),
}


class Figure:
    def __init__(self, name, dyes=DYES):
        self.dye = str.maketrans(dyes.get(name, {}))
        self.rows = [["."] * 64 for _ in range(64)]

    def stamp(self, x, y, art):
        for j, line in enumerate(art.strip().translate(self.dye).splitlines(), y):
            for i, pixel in enumerate(line.strip(), x):
                if pixel != ".":
                    assert 0 < i < 63 and 0 < j < 63, (i, j, pixel)
                    self.rows[j][i] = pixel

    def sprite(self):
        # Ink the outside after the pieces meet, leaving the inside to
        # hand-placed shadow lines.
        out = [row.copy() for row in self.rows]
        for y, row in enumerate(self.rows):
            for x, pixel in enumerate(row):
                if pixel == ".":
                    continue
                for i, j in ((x+1, y), (x-1, y), (x, y+1), (x, y-1)):
                    if out[j][i] == ".":
                        out[j][i] = "k"
        return Sprite.parse("\n".join("".join(row) for row in out), COLORS)


# A wide stance, calf bindings, turned-down hide boots.
LEGS = """
.........fffffddddddfff
........fdDDDddfffddDddf
.......fdDHHDDdf.ffdDDDdf
......fdDDDDddf...ffdDHDdf
.....fdDDDddff.....ffdDDDdf
.....fDDdddf........ffdDDdf
....fdDddff..........fdDddf
...fdDDDdf...........fdHDddf
...fdHHddf...........fdDdddff
...fdddf.............ffdddff
..wWlllWWw..........wWlllLWww
.wWLLlllWww.........wLLWWlWWw
.wlWWwwWwww.........wwWwwwWWw
..wWwkkww............wWwwwWw
..wllWWw.............wWWllWw
..wWlWw..............wwWlLWw
.wwwwlw..............wWWwWw
.wllWWw..............wwllWw
.wWwww...............wwWlWw
.wlWWw...............wWwwww
.wWWWWw..............wWWllWww
.wWwwWlWWw...........wwWwwWWlWWw
.wwwwwWWWWw..........wwwwwWWWWWWw
.kkkkkkkkkk..........kkkkkkkkkkkk
"""
KILT = """
...wwwwwwwwwwwwwwww
..WlllllllWwOGGOwllw
..wwWwOwWwwwOkGOwwww
..wwwwwwwwwwoOOowwww
.WwWwWwkrRRRrRrkwWwWw
.lWwwWwkrRpRRRrkwlwWlw
.WWWvwvkrRpRRRrkvvKwwW
.KwvvvkrRRRRRrrkvvvKwK
.wkvv.krRRRRrrrk..vvK
..Kv..krrRRrrrk...K
..K....krrRrrk
........krkrk
"""
COAT = """
.....bbbBBBBBaBBb
....bBBBaaBBBabBBb
....BBaBBBBBbaBBbb
...bBaBBBBbBbaBbBBb
...BBabBBbbBbaBbbBb
..bBabBBbkbBbaBbbBBb
..BBabBbbkbBbaBbkbBb
.bbabbBbkkbBaBBbkbBBb
.bBabBbb..bBaBBbkbBBb
bBabbBb...bBaBBbkbbaBb
bbabBbb...bBaBBbkbbaaBb
bBabbB....bBaBBbkbBbaBbb
bBbbBb....bBaBbbkbBbaBBb
bBbBb.....bBaBBbkbBBbaaBb
bbBb......bBaBBbkbBbbBaBBb
bBb......bBBaBBbkbBbbbBaBbb
b.b......bBaBBBbkbBb.bbBaBBb
.........bBaBBBbkbBb..bBBabb
........bBaBBBBbkbb....bBbb
........bBaBBbbbk........b
.......bBaBbboOOk
.......oOGGobbb
"""
CHEST = """
.........fffddd
......fffddDDddfff
....fddDDdddddDDddf
...fddDHHDDdddfdDDDdf
..fddDDDDDDddfdDDHHDD
..fdddddddddffdDDDDdd
..ffdddddfffffddddddf
...fffffffdddffdffff
....ffdddddffddDddf
....fffdddDddfdDddf
.....ffffdddfkdddf
.....ffdddddffDDdf
.....ffdDDddffdddf
.....fffffffkffff
.....ffdddddffddf
.....fffdddfffddf
"""
JERKIN = """
......bbbbaBBBb
....BBaaaaBBBBbbbbb
...bBbbBBBaBBbbWaBbb
..bBaBBbbbbbWGOkBaaBb
.bBaBBabkWllwOoWkBBabb
.bBbBBbkWlllWkwlwkBBbb
.bbBbbkwWlWWklLWwwkbb
.bbbbkwWlWWkllWWWWkb
...bkwWlWWkWWwWlWwk
....kwwwwkwlWWwWWwk
....kwWwkwlLlwkwWw
.....kwkWllWwwkllw
.....kkwWWwwWwwWWw
.....kwWwllWWWwWwk
.....kwWlllWWwwwwk
.....kwwwwwWWwwwk
"""
ROBE = """
..aB............aBB
..bBaB.........aBBb
...bBaaB.dddd.BaBb
...bbBaBbfddfbBBb
....bBBaBbddbaBBb
...bBBbBaabbBaBbBb
..bBaaBBbaBBaBBaaBb
..baBBbaBbbaBbaBBBb
...bBBbbBaaBbbBBbb
....bbbbbaBbbbbb
.....bBBbaBbbBBb
.....bBBbaBbbBBb
.....bBBbaBbbBBb
.....bbBbaBbbBbb
.....bBBbaBbbBBb
.....bBBbaBbbBBb
"""
FANGS = """
I.........I
iF.......FI
.FiF...FiF
...FIFIi
.....F
"""
CLOAK = """
...........aBBbb
.........aBBbbbbb
........aBbaBBbBbb
.......aBbaBBbbbbb
.......BBaBBbbkbbb
......aBaBBbbkbBBb
.....aBaBBbbkbBBbb
.....BBaBbbkbBBbbb
....aBBabbkbBBbbkb
....BBaBbkbBBbbkbb
...aBaBbkbBBbbkbbb
...BaBbkbBBbbkbbb
..aBBbkbBBbbkbbBb
..aBbkbBBbbkbbBb
..BbkbBaBbkbbBbb
.aBkbBaBbkbbBbb
.aBbBaBbkbbBbB
.BbBaBbkbBBbb
aBbaBbkbBBbb
BbaBbkbBBbb
baBbkbBBbb
BBbkbBBbb
BbkbBBbb
bkbBBbb
.bBBbb
.bb.b
.b
"""

# Head stamps start at the nape, facing right. Hair and helm crests
# extend beyond the face so they read against unlit stone.
FACE = """
...kkkkkkk
..kvvVVvvvv
.kvvvkkkkdd
.kvvkkdfdDD
.kvkfdDkkkD
.kkkfddf4kD
.kvkffddDdDH
..kkffdDDDd
...kfdfdfff
....ffddDdf
....fffddd
"""
HOOD = """
......BaaaaaBB
.....aAaBBBBaBB
....aABBBBbbBaB
...aaBBbbkkkbbaB
...aBBbkk....kbb
..aBBbkk
..BBbkk
.bBBbk
.bBbbk
.aBbbbk
bBbbbbk
bBbBbbbk
bbBbBBbbk
"""
MANE = """
..........vvvVVVVvv
........vvVVVvvvvvvv
.......vVVvvvvkVvkVv
......vvvkvvkkvkkvkk
.....kvvkvvvkkk
....kvvkvvvvkk
....vvkvvVvvkk
..kvvkvvVvvkkk
..vvkvvVvvvkk
.vvkvvVvvkvkk
.vkvvvvkkvvk
kkvvvkkvvvk
.vvvkvvvvk
.vvkvvvvk
.kvvvkvk
..kvkvvk
...k.kv
"""
BOB = """
......vvVVVvv
....vvVvvvvvvv
...vVvkkvkkkvv
..vVvk...R...k
..vvvk...p
..vvk....R
..vvk
.vVvk
.vVvk
.vVvk
vVvvkk
vvvkvk....kkv
kvkk......kvvk
"""
CROWN = """
........G
G.......J...G
G...G..OG...G
OG..G..OG..OG
.OO.OOOGGO.OG
.OGOOOGpRGOOG
..OGGGRPROGGG
...oOOGpRGOoO
...GOooGOOGGG
...GOkk...kkk
...Go
...Oo
"""
HELM = """
......G
......G
.....OG
....oOGo
...oOGGOO
..oOOGGOOO
.OOoOGGOoOo
oGGGGGGGGGGO
oOooOoOOoooO
.OokkkkkkkO
.Oo.......O
.Oo.......o
oOo
oo
"""
HORNS = """
I.................F
FI...............IF
iFI.............IFI
.iFFI.........IFFI
..iFFI.......iFFI
...iiII......iii
.....oG
"""

# Shoulders, bronze cuffs and clenched fists. The forward fist is the
# weapon pivot at (44,32), or (47,23) on the attacking frame.
NEAR = """
......dddDDDd
.....dDDHHHDDd
....fdHDDDDDdd
....fdDDDDddff
....fddddfff
...ffdddff
...fdDDDdf
..fdDHHDDf
..fdDDDDdf
.fddDDddf
.fdDddff
fdDDddf
fdddfww
wwwWOOG
OGGOoow
owwWllw
wWWllWw
wWWWWww
woOGGOo
.ffdddff
.fdDDdddf
.ffddfdf
..fffdff
...ffff
"""
FAR = """
ddddd
dDDDdd
ddDHDdf
.ddDDDdf
.fddDddf
..ffdddff
..ffdDDdf
...fdDDddf
...fdddddff
....wwooOOG
....wWlWww
....wWWWlw
.....wOGGO
......fDDdf
......fdDdd
......fffdf
"""
THRUST = """
...dddDDDDd
.ddDDHHHDDddddddddd
ddDHDDDDDddfddDDDDDDwOo
dDDDDDDddffddDDHHDDdwGOwWOGddd
ddDdddddfffdddDDDDDdwoowWOGDHDd
fddddffffddfffffffffwwwWWooDDdf
.fffff...fffff...........ffddf
"""
FIST = """
.dDDDd
dHDDDDd
dDdddff
fdDddfd
.ffddff
..ffff
"""
SHIELD = """
......OOOOOOO
....OGJJGGGOOOo
...OGGOooOOOoooO
..OGowWlllllWWwoO
.OGowWlWwWlWwWWwoO
.GowWllWwWlWwWWwoo
OGowWlWwwOwwwwWWwoO
GOwWllwOGGGowwwWwoO
GowWlwoGJJGOowwWwoO
GowWlwoGGGOoowwWwoO
OowWWwoGOOooowwWwoo
OowWWwwOooowwwwWwoo
oOwwWWwwwowwwwwWwoo
.OowwWWwwwwwwwWwoo
.oooowWWwwwWwwwooo
..oOooowwwwwwoooo
...oooOOOOOOOOoo
....wooooooooow
......wwwwwww
"""
AXE = """
....wllw......2
.32.wllw...1234
.432wllw12233444
..43233333332344
..432122222112344
..3321oGGGo112334
..321122211112344
.321wllw11112344
.2..wllw..123344
....wllw....123
"""
PICK = """
......123333321
...12344433322221
..13432221111112221
.1332111wllw...111222
1321....wllw......1122
31......wllw.........1
"""
BOW = """
.oO
..oGO
...ioO
...i.oO
...i..oO
...i..wGO
...i...oO
...i...oO
...i...woO
...i...woO
...i....oO
...i....oO
...i...wOO
...i...wO
...i..woO
...i..woO
...i..wOG
...i..wOG
...i..wOG
...i..woO
...i..woO
...i...wO
...i...wOO
...i....oO
...i....oO
...i...woO
...i...woO
...i...oO
...i...oO
...i..wGO
...i..oO
...i.oO
...ioO
..oGO
.oO
"""


def head(f, name, x, y):
    put = f.stamp
    put(x + 27, y + 7, FACE)
    if name in ("thief", "ranger", "wanderer", "necromancer"):
        put(x + 22, y + 5, HOOD)
        if name == "necromancer":
            # A bone half-mask and a glimmer beneath a deep cowl.
            put(x + 25, y + 7, """
                ...aB......i
                ..aB......iI
                .aB......iF
                .Bk...kkki
                iIk...kXYk
                IFk...kkkk
                .IkiIIIFIIF
                .ik.IFFIkIk
                ....iIIFFF
                .....iFiFI
                .....iIiII
            """)
        elif name == "wanderer":
            put(x + 28, y + 9, """
                kkkkkkkk
                kkkkkkkk
                kkkkkkkk
                kkkkkkkk
                kkkkkkkkkk
                kkkkkkkkk
                kkkkkkkk
                kkkkkkk
            """)
        elif name == "ranger":
            put(x + 27, y + 13, "vG\nkvI\nkvF\nkvF\nvkk\nvk")
        else:
            put(x + 30, y + 13, "G\nO\n.fffff\n..fwwww\n...www")
    elif name == "barbarian":
        put(x + 16, y + 6, MANE)
    elif name == "mage":
        put(x + 25, y + 6, BOB)
    elif name == "sorcerer":
        put(x + 24, y + 2, CROWN)
        put(x + 31, y + 14, "..wwww\n.w..D\n..kww\n..kkw\n...k")
    elif name in ("knight", "warrior"):
        put(x + 26, y + 3, HELM)
        if name == "knight":
            put(x + 22, y + 4, HORNS)
            put(x + 25, y + 11, "1233\n1232\n1232\n1232\n1222\n1221\n2111")
        else:
            put(x + 24, y + 6, "G.........G\n.G.......G\n.oOG...oOG")
            put(x + 28, y + 13, """
                kw.....k
                kkww..wk
                kkkwkkkw
                .kkkwwk
                ..kkkkk
                ...kkk
            """)
    else:
        put(x + 25, y + 6, """
            ...WllllllW
            .WllLLLlllWW
            wWllWWWWWwww
            wWWwwwwwllllll
            wwwwwww
        """)
        put(x + 28, y + 13, """
            wW....W
            wwW.WWWW
            .wWwWWwW
            .wwwWwWw
            ..wwWWw
            ...www
        """)


def kit(f, name, y, attack, flicker):
    put = f.stamp
    if attack and name in ("knight", "thief", "warrior", "barbarian", "gravedigger"):
        if name == "warrior":
            put(38, y + 21, """
                ..................43
                LLLLLLLLLLLLLLLL44333
                wwwwwwwwwwwwwwww222112
                ..................21
            """)
        elif name in ("barbarian", "gravedigger"):
            put(36, y + 22, "LLLLLLLLLLLLLLLLLLLLL\nwwwwwwwwwwwwwwwwwwwww")
            if name == "barbarian":
                put(50, y + 13, """
                344444444444
                .3333333333
                .1233333321
                ..12222221
                ...122221
                ....1221
                ....1221
                ....1231
                ...223332
                ...13OGO2
                ...13OOO2
                ....1221
                ....1221
                ...122221
                ..12222221
                .1233333321
                334444444444
            """)
            else:
                put(53, y + 13, """
                    1
                    22
                    .32
                    .132
                    ..132
                    ..132
                    ..132
                    ..1332
                    ..1332
                    ..1322
                    ..132
                    ..132
                    .132
                    .132
                    .32
                    32
                    2
                """)
        else:
            put(43, y + 18, """
                ......G
                ......O
                ......O44333333
                ......O44444444443
                OwwwwwG222222222223
                ......O3333333333
                ......O
                ......o
            """)
    elif name in CASTERS:
        x, h = (54, 15) if attack else (43, 21)
        fire = """
            ...X
            ...YX..X
            .X.XY..X
            .X.XYXX
            .XXYYYX
            XYYJYYYX
            .XYYJYX
            ..XXYX
        """
        if name == "mage":
            fire = fire.translate(str.maketrans("XYJ", "RpP"))
        elif name == "necromancer":
            fire = """
                .X....X
                ..XXXX..
                .XYYYYX
                XYYYYYYX
                XYqqYqqX
                XYqqYqqX
                .XXYqYX
                ..YXYX
            """
        put(x, y + h - int(flicker), fire)
        put(x - 1, y + h + 8, "fD..dDDH\nfdDDDDd\n.ffddf")
    elif name == "ranger":
        put(41 if attack else 37, y + (6 if attack else 14), BOW)
        if attack:
            put(30, y + 21, """
                FI..........................3
                .IILLLLLLLLLLLLLLLLLLLLLLL44332
                FI..........................3
            """)
    elif name == "thief":
        put(41, y + 27, """
            ..G
            ..W
            ..W
            ..w
            ..w
            ..w
            ..w
            GOOGOOG
            ..232
            ..234
            ..234
            ..234
            ...34
            ...34
            ....4
        """)
    elif name == "knight":
        blade = "...4\n..43\n..432\n" + ".44321\n" * 20
        hilt = "GoOGOOOG\n" + "..wWw\n" * 5 + "..OGo"
        put(42, y + 4, blade + hilt)
    elif name in ("warrior", "barbarian", "gravedigger"):
        put(43, y + 12, "wLw\n"*36)
        if name == "warrior":
            put(42, y + 3, """
                ..4
                ..4
                .43
                .432
                .432
                44321
                44321
                .321
                .321
                .OGO
            """)
        elif name == "barbarian":
            put(40, y + 7, AXE)
        else:
            put(35, y + 3, PICK)
            put(43, y + 7, "wLw\n"*6)
    if attack and name in ("barbarian", "gravedigger"):
        put(24, y + 20, """
            dDDd........dDDDd
            dDHDDdddddddDHHHHd
            fdDDDDDDDDDfdddddf
            .ffdddddffooWwGfff
            ..fffffffwWWwwGOww
        """)
    if name not in CASTERS:
        put(44 if attack else 41, y + (20 if attack else 30), FIST)


def frame(name, n, bare=False):
    """Frame n of a looter (6 the strike, 7 the fallen pose). A bare
    figure holds nothing and carries no shield: gear.py draws what is
    held over it."""
    f = Figure(name)
    put = f.stamp
    attack = n == 6
    # Throw the weight onto the leading leg.
    x = 3 if attack else 0
    y = 2 if attack else -int(n in (2, 3))
    mage = name in CASTERS
    if name not in ("barbarian", "gravedigger"):
        put(8 + int(n in (1, 2, 3)), 18 + y, CLOAK)
    if name == "ranger":
        put(14, 11 + y, """
            F..I..F
            IF..F.IF
            .I..I..I
            ..i.i..i
            ..i.i..i
            ..i.i..i
            ..WlWlWW
            ..Wlwwww
            ...Wllll
            ...Wlwww
        """)
    legs = LEGS
    if name not in ("barbarian", "warrior"):
        legs = legs.translate(str.maketrans("fdDH", "K1Wl" if name != "knight" else "k123"))
    put(14, 37, legs)
    if mage or name == "wanderer":
        put(17, 35, COAT)
    put(24 if attack else 36, y + 18, THRUST if attack else FAR)
    if name in ("barbarian", "warrior"):
        put(19 + x, y + 16, CHEST)
        if name == "barbarian":
            put(26 + x, y + 17, FANGS)
        else:
            for i in range(12):
                put(35 + x - i, y + 18 + i, "wLw")
    elif mage:
        put(19 + x, y + 14, ROBE)
        if name == "necromancer":
            put(24 + x, y + 18, """
                I...........I
                .FI.......IF
                ..iF.....Fi
                ...iFIIIFi
                ....iIXIi
                ......i
                .....IiI
                ......I
            """)
        else:
            put(26 + x, y + 19, FANGS if name == "mage" else "OGGOGOGO\n...GRpG\n....RG")
    else:
        put(19 + x, y + 16, JERKIN)
        if name == "knight":
            for i in range(4):
                put(26 + x, y + 23 + 2*i, "1213121312\n2131213121")
    if mage or name == "wanderer":
        put(22, 30, "wWOwWWwwGOOowWww\nWWWwWllwGROGwwWw\nwwwwwwwwoGOowwww")
    else:
        put(20, 30, KILT)
    if name in ("thief", "gravedigger", "wanderer"):
        put(22, 33, "..WllW\n.lLLllW\nwlOOOOw\nwlwoGww\nwlWWwww\n.wWWww")
    near = NEAR
    if mage or name in ("ranger", "thief", "knight", "wanderer"):
        near = near.translate(str.maketrans("fdDH", "bBaA"))
    if attack and name in ("gravedigger", "barbarian") and not bare:
        put(18 + x, y + 17, """
            dddDDDD
            dDHHHHHDd
            dHDDDDDDd
            fdDDDDdddf
            fddddddfff
            .ffffffff
        """)
    else:
        put(11 + x, y + 17, near)
    if name in ("warrior", "knight") and not bare:
        put(9 + x, y + 23, SHIELD)
    head(f, name, x, y)
    if bare:
        put(44 if attack else 41, y + (20 if attack else 30), FIST)
    elif n != 7:
        kit(f, name, y, attack, n % 2)
    return f


def fallen(figure):
    """Keep the cloak and face, leaving the held weapon behind."""
    out = Figure("")
    for y, row in enumerate(figure.rows):
        for x, pixel in enumerate(row):
            if pixel != ".":
                out.rows[69 - x][y] = pixel.translate(str.maketrans("HDG4F", "DdO3I"))
    return out.sprite()


def build():
    out = {}
    for name in NAMES:
        right = [frame(name, n).sprite() for n in range(6)]
        out[f"player/{name}_d.png"] = strip(right)
        out[f"player/{name}_a.png"] = strip([s.flip_x() for s in right])
        out[f"player/{name}_act.png"] = strip([frame(name, 6).sprite(), fallen(frame(name, 7))])
        bare = [frame(name, n, bare=True).sprite() for n in range(6)]
        out[f"player/{name}_bare_d.png"] = strip(bare)
        out[f"player/{name}_bare_a.png"] = strip([s.flip_x() for s in bare])
        out[f"player/{name}_bare_act.png"] = strip(
            [frame(name, 6, bare=True).sprite(), fallen(frame(name, 7))])
    return out
