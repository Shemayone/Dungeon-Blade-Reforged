"""48 pixel parchment miniatures for the background picker.

Patterns are inked at their final resolution. A dot leaves the underlying
layer showing. Upper case generally faces the light.
"""

from pixel import Sprite
from players import NAMES

# Parchment, ink, hair, flesh, eyes, cloth, gold, jewels and mail.
PALETTE = {
    "p": "eee8ab", "k": "171328", "w": "312538", "W": "544256",
    "b": "522d28", "s": "884532", "d": "bc6644", "D": "e89b63",
    "f": "ffca86", "F": "ffe3af", "I": "fffbe2", "i": "427b97",
    "v": "232354", "V": "3f4490", "a": "686dc3", "A": "a5b8ee",
    "o": "89531f", "O": "da8e19", "G": "ffda36", "J": "fff5a2",
    "r": "8d1639", "R": "e72d39", "1": "343348", "2": "676580",
    "3": "a6adc1", "4": "e0ebf0",
}
DYES = {
    "thief": dict(w="4d2a22", W="985536", v="251b38", V="49365a", a="785672", A="ac8e89"),
    "ranger": dict(w="422622", W="7a4521", v="203d31", V="42692f", a="81a337", A="c3d253"),
    "warrior": dict(b="2b171b", s="53242a", d="853e2b", D="b26035", f="e29750", F="ffca73"),
    "knight": dict(w="764221", W="e9a43c", v="701630", V="af192b", a="e94c27", A="ff9653"),
    "barbarian": dict(w="252143", W="54468a", i="71bfdb", v="703525", V="985133", a="cb8b4c", A="fed47f"),
    "mage": dict(s="84505b", d="af7975", D="e0ad93", f="ffd8b4", F="fff5dc", i="94a72e", W="3e3576"),
    "sorcerer": dict(w="45252a", W="7e4642", v="2a1445", V="52237d", a="a545af", A="df7ce0", i="00c5bf"),
    "gravedigger": dict(w="605041", W="b4a680", v="482e2c", V="77432c", a="b9702e", A="e29e48"),
    "necromancer": dict(w="282435", W="76697a", v="161425", V="213035", a="477362",
                         A="50bd9b", s="67536a", d="938297", D="b5a8b8", f="dcd4ca",
                         F="efe4d4", i="3cf3c9"),
    "wanderer": dict(v="6d2d20", V="b35520", a="e48c1f", A="ffcf49"),
}

# A broken nose, low brow and heavy square jaw.
BRAWN = """
........ssssssssss
......ssddDDDDDDDDds
....ssddDffFFFFFFFFfds
...sddDDffFFFFFFFFFFfd
..ssddDDfFFFFFFffffFffds
..sddDDfffffffffffffffDd
.sddDDDDDDDDDDDffDDDfffds
.sddddddDDffffDDDDfffffDs
.sdsssssddDDDDDffffDDDDds
.sdbbkkkbbssdDffDDsskkkbs
.sdDDbkkkkkksdffdbkkkkbss
.dsdbbbbssbbbsdfdkbbbbbds
.ddbkkkwwkkssdDfdskkwkkbs
.sdddDIikIFdsdDfdDIkIfdds
.sdDdssddssdDdfFDsddssdDs
.sdDfDDDDDfDsdDFFdfDffDfs
.sDDfffffDDdDdDFfdDfffFDs
.sdDffffDdDdsDfffddDffDds
.sddDDDDdDdsbssDDbsDDDDds
..dsdDDdDddDdsbssDDdDDds
..sdsdddDDffffDffDffdds
..sddsdDDdsssssddssdDds
...sdDdDsbkkkbbbbbbsdds
...sddDDDDddDDffdddDDds
....sddDDdsddddddDDDDs
.....sdddddDDDDDDDDds
......ssddDfffffffDds
........sddDfffffDss
.........ssddddddss
...........bbbbbbb
"""

# The bow-woman and the witch have high cheeks and a tapered chin.
KEEN = """
........ssssssssss
.....sssDDfffffffDDs
....sdDfffFFFFFFFFfDs
...sdDffFFFFFFFFFFFfDs
..sdDffFFFFFFFFFFFFFfds
..sdDfffffffffffffffFDs
.sdDfffffffffffffffffDs
.sdDfffffffFFffFfffffDs
.sddssssDffffffDDsssDfs
.ssbbbbbbbsfffDsbbbbbss
.sdDffDDdbbsDfdbdDfffDs
.sdbkkkbbddDdfDdssbbkbs
.sdbbkkkkksddfDdbkkkkbs
.sdskIIikIbsDffdkiIIbss
.sdDdssbbddDDffdssbddDs
.sdDfDDDDffddfFDdDDfffs
.sdDfffffffdDffFffFffDs
.sdDfffDfDddDffDdDfDDds
..sddDDDDDsbdDDbsDDdds
..sdDdDDffffDsDDfDffds
...sdDDffffDDfDDffffds
...sdDDffDsrDsrsDDfds
....sdDDdrbbbbbbrDDds
.....sdDDdRrRRRrdDDs
......sdDDdddddDffs
.......sdDDDDffffds
........sdDDfffFds
.........sdDfffds
..........sdddds
...........ssss
"""

# Chin folds and sunken eyes.
WEATHERED = """
.......ssssssssss
.....ssdddDDDffDDds
....sddDDffffffffffds
...sdDdddddDDDDdddfDds
..sdDffDDDDDDDDDDffffds
..sdDDDsdddddddDDDDDDds
.sdddDDDDfffffDfffDffDds
.sdDsddddDddDddDdddDdDDs
.sddDddDDffDdfDfdDfDfdDs
.sswWWWWwdsddsfsddwWWWWs
.sdwwwwWWwssdDfdwwWWwsss
.sdbsbbwwbbbsDfdskbwwbbs
.sdbkkkkkkbsdDfdskkkkkbs
.sdsdIIikIdssdffsbIkIdds
.sdsddbbbsdDsdffdsbssdds
.sdDdsdddsdsdDfffsdddsds
.sDffDsssddsdDfffdssdDds
.sdfffDDddsdDffffdsdDDds
.sdddddssdsdfffffDbdDDds
.sdsdddsDsbbsdDDsbsdDsds
..sdsdsDffDdsbbssdDfsds
..sdsddDdddddDddDddDsds
..sdssDsbbbbbssbbbsDDds
...sddsbddsdsddddDsdds
....ssddssbddddddsdds
.....sddDddssssddDds
......sdDDDDDDffffds
.......sddDfffDffds
........ssdDDDDdds
..........sssssss
"""

# Hair and the shadows around the face. The clothing goes over the nape.
MANE = """
................kkkkkkkkkkk
.............kkkwwwwwkkwwwkkk
..........kkkwwWWwwwwwwwWWwwkkk
........kkwwwwwwwwkkkkkkwwwwwwkk
.......kkwWWwwkkkkkkkkkkkkwwWwwkk
......kkwwwkkkkkkkkkkkkkkkkkwwwwkk
......kwwkkkkkkkkkkkkkkkkkkkkkkwkk
.....kwWkkkkkkkkkkkkkkkkkkkkkkkwwkk
....kwwkkkkkkkkkkkkkkkkkkkkkkkkkwwk
...kkwkkkkkkkkkkkkkkkkkkkkkkkkkkwwkk
..kkwwkkkkkkkkkkkkkkkkkkkkkkkkkkkwkk
..kwWkkkkkkkkkkkkkkkkkkkkkkkkkkkkwwk
..kwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
.kwwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
.kwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwkk
.kwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwwk
.kkwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk
.kkwwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk
..kkwwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
..kkwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
..kkwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwkk
.kkwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
.kwwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwkk
.kkwwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwwk
..kkwwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
...kkwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
..kkwwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwkk
..kwWkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
.kkwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
.kkwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwkk
kkwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk
kwwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwkk
kwkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkwk
kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk
"""

FRINGE = """
.............kkkkkkkkkkkkk
.......kkkkkkwwwwwkkwwwwwwkk
.....kkwWWwwkwwwwkwwwwwwwWwkk
....kkwwwwwkkwWwkkwwWwwkwwwkkk
...kwwwwkwkwwWwkkwwwwkwkwkkwwkk
..kwwWwkkwwwwwwkwkwkkkwwwkkwwwk
.kkwwwwkwwkkkwkkkwkkwwkwkwkkkwkk
.kkkwkwkwkkwkkwwkkkkwkkkkwwkwkwk
.kkwkkwkwkkwkwkk.kkkwkkkkkwkkkkkk
.kkwkkwkkkwkkwk..kkwkk.k.kkkk.kkk
.kwwkkwkkkk.kkk..kkk.k...kk.k..kk
.kwwkkkkk...kk....kk......k....kk
.kkkwkk.k....k.....k...........kk
..kkwkk........................k
..kkwk
...kkw
...kkk
"""

# The hem of a travelling hood, stitched in two shades.
HOOD = """
.................kkkkkkkkk
.............kkkvvVVVaaaaVvkk
...........kkvVVVaaAAaaaaaVVvkk
..........kvVVaaAaVVVVVVVVVvvvkk
........kvVaaAaVVVVvvvvvVVVVVvvk
.......kvVaaVVvvvvvvvvvvvvVVVaVvk
......kvVaVVvvvvvvVaaaaaVvvvVaVVvk
.....kvVaVvvvvvVaaAAaaVvVVvvvVaVvkk
.....kvVVvvvvVaaAAaVVvvkkvVVvvVaVvk
....kvVVvvvVaaAaVVvvkkk..kkVvvVVaVvk
....kvVvvVaaAaVVvkkk.......kkVVvvVvk
...kvVvvaaAaVvvkk............kVVvvVvk
...kvvVaaVVvvkk...............kVavvVvk
..kvvVaaVvvkk..................kVavvVk
..kvVaaVvkk.....................kVavvVk
..kvVaVvkk.......................kVvvVk
.kvVaVvkk........................kvVvvk
.kvVavkk..........................kVVvVk
.kvVvvk...........................kVavvk
kvVvvkk...........................kVaVvVk
kvVvkk............................kVaVvVk
kvVvkk............................kvaVVvk
kvVvkk............................kvVaVvk
kvVvvk............................kvVaVvk
kvVavk............................kvvaVvk
kvVavkk...........................kvvVVvkk
kvVaVvkk..........................kvvVVvVk
kvVaaVvkk.........................kvvVaVVk
.kvVaaVvkk.......................kvvvVaaVk
.kvVVaaVvkk......................kvvVVaVvk
.kvvVVaaavkk....................kvvvVVaVvk
.kvvvVVVaavkk..................kvvvVVaVvvk
..kvvvVVVaavkk.................kvvVVaVVvk
...kvvvVVVaavkk...............kvvVVaVVvvk
"""

GOATEE = """
.......wwwwww.....wwww
.....wwwwkkkkkwwkkkkwwww
....wwwwkk.........kkwww
....wwkk.............kkw
....wk......wwww......kw
...wk......kwwwwk......k
...........kwwwwk
........kkkwwWWwwkkk
.........kkwwWWwwwk
..........kkwWwwwk
...........kwWwwk
............kwkk
.............kk
"""

BEARD = """
.ww....................w
.wwk..................kw
.wwkk................kkw
.kwwkk....wwwwww....kkwk
..kwwkkkwwwwwwwwwwkkwwkk
..kwWwwwWWwwkkwwWWwwwWkk
..kwwwwwkkk.....kkwwwwkk
..kkwwkk..bbbbbbb..kwWkk
...kkwkw.....DD...wkwkk
....kwwwwwwwkkkkwwwwwkk
....kkwwWwwwwwwwwWwwkk
.....kwkwWwwWwwWwwwkk
......kkwwwwWwwwwkkk
.......kkkwkwkwkkwk
.........kkkkkkkk
............kk
"""

CROWN = """
....................G
...................oJG
....O..............GJGo...........G
....GO......G.....oGJGGo.....G...OG
....GGO....oG.....OGJGoG.....G...GG
....oGGO...JG....oGGJGoGO....JO.GGO
.....oGGO.OGG....OGJJoOGG....GGoGG
.....OGGGOOGG...oGGJoOOOGo...GOGGo
......OGGOOGGO..GGJooOOOGG..OGGGO
......OGGGOGGOoOGGGooOOOOGooOGGGO
......OGJGOGGOGGGOOGGGOOOGGOGGOGO
......OGGGoOOGGGOGGrRrGOOOGGGOOGO
......oGGOOGGJGOGGrIJRrGOGGGOGGGo
......oOOGGJGOOOGOrRRRrGOOGGJGGOo
......oGGGOOoOOGGGOrrrOGGGOOOGGGo
......oGGoOOOGGGGGGOGOGGGGGGOOGGo
......oOOGGGGJJJGGGGGGGGGGJJGGGOo
.......oooooOOOOOOGGGGGOOOOOoooo
.................ooooooo
"""

HELM = """
...........kkkkkkkkkk
.........kk23332323212kk
.......kk232343433323232kk
.....kk2323434343323323211k
....k1234343434333232323211k
...k212323434343332323232121k
..k21232343434343332323212111k
..k12123234343434333232321121k
.k2121232323434343332323212111k
.k1212123232323232323232121111k
k212121212121232323232121211111k
k111111111111111111111111111111k
kOOOOGGGGGJJJJJJJJGGGGGGGOOOoOok
kGOGJJGGGGGGGGGGGGGGGGGGGGGGOOGk
kOOGOoooOOooOooooOOooooooOooOOOk
kkk1111kkkkkkkkkkkkkkkkkkkk11kkk
"""
HORN = """
......3
.....34
....343
...343
..3432
.34332
.34332
3433321
34333221
3433332211
.343333322k
.23333333ko
..222332koO
...1122koOG
.....11kOGo
.......kOo
"""
CAP = """
...........kkkkkkkkkkkkkkkk
........kkkWwwWwwwwwwwwwwwWkk
......kkwwwWwwwwwWWWWWWwwwwwWkk
....kkwWwwwWwwwwwwwwwwwwwwwwwWwk
...kwwwWWwwwwwwkkkkkkkkkkkkkwwwwk
..kwwwwwkkkwwwwwwwwwwwwwwwwwkkkkk
.kwwwkkkwWwwwwwwwwwwwwwwwwwwwwwwkk
kwwkkwWwwwwwwwwwwkkkkkkkkkkkkkkkkk
kkkwWwwwwwwkkkkkkk
kkwwwwkkkkkk
kkkkkkk
"""

# The cropped mage's hair and red witch-mark.
BOB = """
............kkkkkkkkk
........kkkkwwwwwkkwwkkkk
......kkwWWwwwwwwwwwWwwwwkk
.....kwwwkkkwwkkkkwkwkwWWwwk
....kwWwkkwkwWwkkwkwwkwkwkwwk
...kwwwwkkwkwWwkkwkwwkwkwkkwwk
..kwwwkkwkwkwkwkkwkwwkwwkkkwwk
.kkwWwkkwkwkwkwkkwkwwkwwkkkkwwk
.kkwwkkkwkwkwkwkkwkkwkkwkkkkwwk
.kkwkkkkkkkkkkk..kkkkkkkkkkkkwk
.kwwkkkkkk.k.kk.r.kk.k.kkkkkkwkk
.kwwkk..........R..........kkwwk
.kwkkk.........rRr..........kkwk
.kwkk..........rRr..........kkwk
.kkwk...........r...........kkwk
.kkWk...........r...........kkwk
.kkwk.......................kkwk
.kkwk.......................kkwk
.kkwk.......................kkwk
.kkwk.......................kkwk
.kkWk.......................kwwk
.kkww.......................kwwk
..kwwk......................kkwk
..kkwk......................kwkk
..kkwk......................kwkk
...kkk......................kkk
"""


def portrait(name):
    palette = {**PALETTE, **DYES.get(name, {})}
    colors = {key: (*bytes.fromhex(value), 255) for key, value in palette.items()}
    rows = [["p"] * 48 for _ in range(48)]

    def put(x, y, pattern, flip=False):
        for j, line in enumerate(pattern.strip().splitlines(), y):
            for i, pixel in enumerate(line.strip(), x):
                if pixel != "." and 0 <= i < 48 and 0 <= j < 48:
                    rows[j][47 - i if flip else i] = pixel

    # Cloth and collarbones, followed by the hair behind the ears.
    for i in range(12):
        edge = max(0, 15 - 2*i)
        put(edge, 36+i, "k" + "V" * (46 - 2*edge) + "k")
        for flip in (False, True):
            put(edge, 36+i, "kvVaAaaVVv" if i < 9 else "aaVVvVv", flip)
            put(10+i, 36+i, "kvvaavv", flip)
    if name not in ("mage", "knight", "warrior"):
        put(3, 2, MANE)
    put(15, 30, """
        bsssssssssdddddddb
        bsssssssssdddddddb
        bsssssssssdddddddb
        bsssssssssdddddddb
        bsssssssssdddddddb
        bsssssssssdddddddb
        bsssssssssdddddddb
        bsdssssssssssdddDb
        bsdDdsssssssdddDDb
        sddDDddsssdddDDffs
        sdDffDDdddddDfffDs
        .sdDfffDDddDfffDs
        ..sdDfffDDdDffDs
        ...sdDfffDDffDs
        ....bdDfffffdb
        .....bdDfffdb
        ......bdDDdb
        .......bssb
    """)
    face = BRAWN
    if name in ("ranger", "mage", "necromancer"):
        face = KEEN
    elif name in ("gravedigger", "sorcerer"):
        face = WEATHERED
    put(10 if name in ("knight", "warrior") else 12, 9, face)

    if name in ("thief", "ranger", "wanderer", "necromancer"):
        if name == "necromancer":
            # Glowing eyes above the bone mask, ivory pins at the temples.
            put(15, 21, "kkkkkkk..........kkkkk\nkkIiikk..........kiIkk")
            put(12, 24, """
                2.....................2
                234............44...432
                .2344433333.34I4444432
                .k23444444I44I4444332k
                ..k2334444kkI4444432k
                ...k23I44kkkk444433k
                ....k2344333344432k
                .....k23444444432k
                .....k23242424232k
                ......k32I2I2I232k
                ......k323232323k
                .......k2222222k
                ........kkkkkkk
            """)
            for flip in (False, True):
                put(11, 16, "2\n23\n234\n24I\n.34I\n.24I\n..34I\n..23I\n...24", flip)
            put(20, 40, "...333\n..34443\n.343a343\n.34aia43\n..34343\n...343\n....3")
        elif name == "thief":
            put(6, 3, FRINGE)
            # A scar and a torn silk mask covering the lower face.
            put(18, 14, "s\nsd\n.s\n.s\n..s\n..s")
            put(12, 27, """
                kk.................vvvVk
                Vvvv............vVVaavk
                VaVVvvvv....vvVVaaavvk
                vVaaVVVVVvVVVVaaVVVVVk
                kvVVaaaaaAAaaVVVVvvvvk
                kkvVVVVVVVVVvvvvvvvVk
                .kkvvvVVVVvvvvvVVVVvk
                ..kvvvvVVVaaaVVvvvvk
                ...kvvvvvVVVVvvvvvk
                ....kkvvvvvvvvvvvk
                ......kkkkvVVVvvk
                ..........kkkkkk
            """)
        elif name == "ranger":
            put(7, 5, FRINGE, True)
            put(10, 18, "kwWwk\nkwwk\nkwk\nkww\nkw\nkW\nkwk\nkkk")
            put(12, 25, "GG\nGJ\n.G\nOG\nGJ\n.G")
        else:
            for i in range(32):
                put(11, 6+i, "k" * 28)
        put(3, 1, HOOD)
        for flip in (False, True):
            for j in range(14):
                put(6+j, 34+j, "kvVVaAaVvkk", flip)
        if name == "wanderer":
            put(7, 32, """
                .................vvvvvvvVVVVaaaA
                .............vvVVVaaaAAAAaaVVVvv
                ...........vVaaAAAaaaVVVVvvvvv
                ........vVaaAAAaaVVVVvvvvvv
                .....vVaaAaVVVVvvvvvvvvv
                ...vVaaaVVvvvvvvvvvvv
                ..vVaVVvvvvvvvvv
                .vVVvvvvvvvvvv
                vVVvvvvvvvvv
                vvvvvvvvv
            """)
    elif name in ("knight", "warrior"):
        for flip in (False, True):
            for j in range(16):
                put(8, 15+j, "k12#1k" if j < 10 else "k21#k", flip)
            put(9, 31, "k2#k\nk11k\n.kk", flip)
        put(8, 2, HELM)
        if name == "knight":
            for flip in (False, True):
                put(0, 0, HORN, flip)
            put(10, 29, """
                ........wwwww.wwwww
                ......wWWWWwwwwWWWWw
                .....wWWwwwkkkkwwwwwW
                .....wwk...........ww
                ....ww..............ww
                ....w................w
            """)
        else:
            put(10, 25, BEARD)
            for x in (11, 17, 24, 30, 36):
                put(x, 10, "G\nOG\nOG\nOG\nGJ\noO")
            put(1, 37, """
                .......ooooo
                ....ooOGGGGGOo
                ..oOGGJJJJJGGOo
                .oGJJGGGGGGGGGOo
                oGJGGOOOOOOGGOOo
                OGGOOooooooOGOOOo
                GOooOooooooOGGGOo
                OoOoOOOoooOOGGGOo
                ooOOOGOOOOGGGOOoo
                oOOOOGGGGGGGGOOoo
                .oOOOOOOOOOOOOoo
            """)
    elif name == "barbarian":
        put(6, 3, FRINGE)
        for flip in (False, True):
            for j in range(10):
                put(8, 29+j, "kwwkwkk", flip)
            for i in range(4):
                put(8+4*i, 37+2*i, "oOG\nbJI\n.fI\n.fF\n..f", flip)
    elif name == "mage":
        put(7, 4, BOB)
        for flip in (False, True):
            put(9, 28, "kkwk\nkwwk\nkwWk\n.kkk\n..kk\n...k", flip)
            for j in range(15):
                put(2+j, 33+j, "kvVaVAvk", flip)
            put(12, 26, "OG\nGJ\nOG\n.G\n.O\n.G")
        put(22, 42, "oGGGo\nGrRrG\nGRIrG\nGrRrG\noGGGo")
    elif name == "sorcerer":
        put(5, 0, CROWN)
        put(12, 30, GOATEE)
        for flip in (False, True):
            for j in range(15):
                put(1+j, 33+j, "kVaaVvvv", flip)
    else:
        put(12, 25, BEARD)
        put(6, 3, CAP)
        for i in range(9):
            put(8+i, 15-i, "kwWwk")
            put(33+i//3, 10+i, "wwwWk")
        for x, y in ((10, 12), (8, 17), (9, 23), (10, 29), (37, 14), (36, 24)):
            put(x, y, "wwWw\nwWwk\nWwwk\nwkwWw\n.kww\n..kw")
    if name in ("thief", "warrior", "mage", "gravedigger"):
        for row in rows:
            row.reverse()
    return Sprite.parse("\n".join("".join(row) for row in rows), colors)


def build():
    return {f"player/{name}_portrait.png": portrait(name).image for name in NAMES}
