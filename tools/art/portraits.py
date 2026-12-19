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
    "ranger": {
        "b": "493022", "w": "835226", "W": "bd7c2d", "O": "e9b23a", "G": "ffdc60",
        "s": "925537", "d": "c1825d", "D": "eba773", "f": "ffd093", "F": "ffdfb1",
        "v": "254330", "V": "57803e", "i": "585498", "a": "9197df",
        "r": "973735", "R": "db6550", "1": "354565", "2": "63799e", "3": "a4c4d6",
    },
    "warrior": dict(b="2b171b", s="53242a", d="853e2b", D="b26035", f="e29750", F="ffca73"),
    "knight": dict(w="764221", W="e9a43c", v="701630", V="af192b", a="e94c27", A="ff9653"),
    "barbarian": dict(w="252143", W="54468a", i="71bfdb", v="703525", V="985133", a="cb8b4c", A="fed47f"),
    "mage": {
        "b": "44375e", "s": "605981", "d": "8581a8", "D": "b9b9d1", "f": "dfdfed", "F": "f4f2ee",
        "w": "24213b", "W": "4c476f", "v": "251f48", "V": "4b437c", "i": "72d6cf",
        "r": "412145", "R": "9b4978", "1": "37304c", "2": "645e86", "3": "9d9cc0", "4": "d6dbed",
    },
    "sorcerer": dict(w="45252a", W="7e4642", v="2a1445", V="52237d", a="a545af", A="df7ce0", i="00c5bf"),
    "gravedigger": dict(w="605041", W="b4a680", v="482e2c", V="77432c", a="b9702e", A="e29e48"),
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

# The ranger turns to look across her shoulder. Her hood rests on her
# mail. The mage looks straight out through the two curves of her horns.
# Keep both on separate grids so the face angles and silhouettes can differ.
RANGER = """
................................................
..................bbbbbbbbb.....................
...............bbwWWOOOOWwwbbb..................
............bwWOGGGGOOOGGOOWWwbb................
...........bwOOGJJGGOOWOOOOOOOWwb...............
..........bwOOGGJJJGOWwwbwwOOOOWWb..............
.........bwOOGGGGGOWwWOOGGOWwWOOOWWb............
.......bbwWOGJGGOWWGGJGGOWWbbwWOOOOWbb..........
......bwwWOGGGOOWwOGJGGOwbsDDDDdswWOOWWbb.......
.....bwOWOGGGOWwWOGJGGOwbbsdDffFDdswOOGOWb......
.....bWOGOGOWwWOGGJGGOWbbsdDffFFFfdswOGGOWb.....
.....bWOOGGOWwGGGJGGOWbbsdDffFFFFFfdsWOGGOWb....
....bwOOGGOWwOOGGGGOWbbsdDffFFFFFFfdswOGGOWb....
....bWOOGOWwGOGGGGOWwbsdDffFFFFFFFFdbwOGGOWb....
....bWOGGOwWOGGGOOWwbddDffFFFFFFFFFdbwWOGGOWb...
...bwOGOWWGOGGOOWwsbsdDffFFFFFffFFFdbwWOGGOWb...
...bWOGOWOWWGOWwsdbsdDffFffFFFFFFfDdbwWOGGOWb...
...bOGGOWOGOOsDffssdDfdsdddddFFfddsbbwWOGGOWb...
..bwOGGWGWOOsDfffDsDDsbbbbbbsFFdskksbwWOGGOWb...
..bWOGOwOGWOsfdssDddfffDDDdsbfFfdsDdbwWOGGOWb...
..bWGGOWOGOWdDsddsfffdbbbbsdfFFfdbbbbwWOGGOWb...
.bwOGGOGGOOwsDsdFsDfbkkkkkkbDFFDbkkkbwWOGGOWb...
.bWOGOGOWOwbbdDsdssDdbIIkkiIdFFfDIkibwwOGGOWb...
.bWGGOWOGOwbbsdDsDddfddDaiaDDFFFfdaDsWOOOGOWb...
.bOGOWWOGOwbbbsDDffdFffDdddffDFFfffdswWOOGGOwb..
bwOGOWWOGGOwbbssOGdsFFFFFFFFFFfFFFFDswWOGGGOWwb.
bWOGOWWOGGOwbbwbGObbfFFFFFFFFFffDfFfdsWOOGGGOWbb
bOGGOWWOGGOWwbwOWGwbffFFFFFFfdsDDdsbwWWOOOGGGOWb
kkkkkkkkkGOWwbwObJbdDfffFFFFFFFfDddswWwWOOOGGGOw
3444444332kkbbbOGGbddDfffFfFffDDfffsbwWwWwOGGGOw
2222222344332kkbObbdsdDDfffffdrsRsDsbwWWwWwOGGGO
111111222334432kksddssdDDfffdsbbbbdwWWwWOGwWOGGO
11111111122234432kssdDdsDffffffRRDsbwWWwWOOwWOGG
1123322211112234432ksdDDdDffffddDsbbwWwwWOGGwOGO
223433222211112234432kksdDDffffDsbbwwWwWOOOGGOOb
11234332222111112234432kkddDffDsbbWOObwWwOOOOGOw
111123422221vVVVVvvv344332kkkkkkkwOOOGbOwWOGGOOW
k1111234221vVVVvvVVVv234444333333bGJGbkwOwWOGGOW
2kk1112421vV2kvVvVVVVVVv222222111bOGGbVkwOwWOGGO
342kk11321V2kVVVVVVvvvVVVVvvvvvvVwbOobVVVkOwWOGG
23442k121v2kVVVvvVvvvvvvvVVVVVVvVVwwVVVvvVkOwWOG
1123442kvVVkVVVvvVVVVVVVVVVVVVVVVvwwVvvvvvVkOwWO
111223432VvvvvVVVVvvvvvvvvvvvvvvvVvwwvvvvvVVkOwW
21111223432vvVVVvvvvvvvvvvvvvvvvvvvwwvvvVVVVVkOw
332111222342kVvvvvvvvvvvvvvvvvvvvVbOObvVVVVVVVkO
2432111112234kvvvvvvvvvvvvvvvvvvvbOGGObvVVVVVVVk
12433211112224kvvvvvvvvvvvvvvvvvbOGJJGObvVVVVVvv
112343321111234kvvvvvvvvvvvvvvvvvbOGGObvVVVVvvvv
"""

MAGE = """
................................................
...............kkkkk........kkkkk...............
.............k2223211kkkkkk1123222k.............
...........k1223334321k11k1223333221k...........
.........kk12334443321kkkk12334443321kk.........
........k12233333332211kk11223333333221k........
.......k233213213322111kk111223312312332k.......
......k233221221223211kkkk112322122122332k......
.....k23332222121kkkk11kk11kkkk12112223332k.....
....k233332221kkwkkk1k1kk1k1Wkkwkk112333332k....
...k123333221kkwk2kkk112211kkk2kwkk122333321k...
...k13434221k1kwk23k11233211k32kwk1k12243431k...
..k12334221kk1wkk132k234432k231kkw1kk12243321k..
..k1233321kk1kkWk12k123ii321k21kWkk1kk1233321k..
.k12212211k1w1k321k1k12ii21k1k123k1w1k11221221k.
.k122233321W1wk344331k1221k123432kw1W123332221k.
.k1234432k1W1kkk122331k121133221kkk1W1k2344321k.
.k1233211kk1Wk1kkfDffFkkkk3ffDfkk1kW1kk1123321k.
.k1222211kw1Wk1kDffFFFf11fffFffDk1kW1wk1122221k.
.k1232211kk1WwkdffFFFffDDffFFFdsdkwW1kk1122321k.
.k13422111k1WkksdffFFFFFfDFFFfdsskkW1k11122431k.
..k1332211kk1wkkbbbsDffffffDsbbbkkw1kk1122331k..
..k1221221k1wkkskkkbbsdffdsbbkkkskkw1k1221221k..
...k1212211k1wkDkkkkkkDffDkkkkkkDkw1k1122121k...
...k122332111wkDdIikIDdFFdDIkiIdDkw111233221k...
....k11332111wkfDDssddfFFfddssDDfkw11123311k....
.....k112221k1kDDkbDfffFFfffDbkDDk1k122211k.....
.......k1231k1kdffkDfDdFFdDfDkffdk1k1321k.......
.......k12211wkdDfkDffDfFdDfDkfDdkw11221k.......
........kk1211ksDfbDffbdsbffDbfDsk1121kk........
........kkk11kksDfdsfFffffFfsdfDskk11kkk........
.......kwkk11k1kdDfffdrbrRdfffDdk1k11kkwk.......
......kk1kk1WwkksdDfbkkkkkkbfDdskkwW1kk1kk......
.....kk1Wkk1W1kkksDffdrRrddffDskkk1W1kkW1kk.....
....kk1Wkkk1W1kkkksDffdDDdffDskkkk1W1kkkW1kk....
.kkk11W1kk1W1k1kkkksDffffffDskkkk1k1W1kk1W11kkk.
k22111k1kk1W1k1ww11ssDffffDss11ww1k1W1kk1k11122k
k43221k1kk1W1k1wwwddssdDddssddwww1k1W1kk1k12234k
.k43221kkk1W1k1w11ddDddssddDdd11w1k1W1kkk12234k.
..k43221kk1W1k1www1dDDddddDDd1www1k1W1kk12234k..
...k43221kk11k1ww111ddDDDDdd111ww1k11kk12234k...
..kk432221kk1kkk1k111223322111k1kkk1kk122234kk..
.kvvk432221k1kk111W1123333211W111kk1k122234kvvk.
kvvVvk432221kkk11Wv1122112211vW11kkk122234kvVvvk
vVVVVvk432221kk1VVv11k2222k11vVV1kk122234kvVVVVv
VVVVvvvk432221k1VVVVk23ii32kVVVV1k122234kvvvVVVV
VVVvvvVvk432221k1VvVkk2222kkVvV1k122234kvVvvvVVV
vvVVVVvvvk432221k1VvVv1111vVvV1k122234kvvvVVVVvv
"""


def portrait(name):
    palette = {**PALETTE, **DYES.get(name, {})}
    colors = {key: (*bytes.fromhex(value), 255) for key, value in palette.items()}
    pattern = {"ranger": RANGER, "mage": MAGE}.get(name)
    if pattern:
        return Sprite.parse(pattern.replace(".", "p"), colors)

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
    if name not in ("knight", "warrior"):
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
    face = WEATHERED if name in ("gravedigger", "sorcerer") else BRAWN
    put(10 if name in ("knight", "warrior") else 12, 9, face)

    if name in ("thief", "wanderer"):
        if name == "thief":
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
    if name in ("thief", "warrior", "gravedigger"):
        for row in rows:
            row.reverse()
    return Sprite.parse("\n".join("".join(row) for row in rows), colors)


def build():
    return {f"player/{name}_portrait.png": portrait(name).image for name in NAMES}
