"""Five companions from the hiring post, on the same grid as the looters."""

from bestiary import Creature, strip_poses, tint
from creatures_folk import BAG, BOOTS, GIRDLE, LANTERN, SHOVEL
from players import (CHEST, CLOAK, COAT, FACE, FANGS, FAR, FIST, JERKIN, KILT,
                     LEGS, NEAR, PICK, ROBE, SHIELD, THRUST)

# A light carried above eye level. The second beat moves the tongues of fire
# independently of the hand. The third swings the torch out in front.
FLAMES = ("""
.......p
.......Rp
...R...pp
...p..pPp
...pRpPGp..R
..pPpPGPp..p
..pGPPGpRpPp
.RpGPGGGppPp
.pPGGJJGPGPp
pPGGJJJGGGpR
pPGGJJJGGGp
.RpGGJJGGpR
..ppGGGGpR
...RpPGpp
""", """
....p
....Rp....p
.....pP..R
.....pGppR
..p.pPGpR
..RpPGGpp..R
..pPGJGppRp
..pGGJGPPGp
RpPGGJJGGGpR
.pGJJJJGGGp
.pPGJJJGGPR
.RpPGJGGpR
..RpGGGpR
...RpPpR
""")
TUNIC = """
.....aAAAAAAAAa
...aAaaBBaBBBBBaa
..aAaaBBBaBBBaaBaab
.aAaaBBBBaBBaBBBaab
.aAaBBbBBBBaBBBaaab
.aBaBBbbBBbBBBaaBbb
.bBBBbBBBBBBaaBBBb
..bbbbaBBBBaaBBBBb
....bBaaBBaaBBaaBb
....bBBaaaaBBaBBBb
....bBBBabBBBBaBb
.....bBBaaBBBaBBb
.....bBaBBaBBBBBb
.....bBBBBBaaaBBb
.....bBBaaBBBBBb
.....bBBbbbbbbbb
"""


def torchbearer(pose):
    f = Creature()
    swing = pose == 2
    x = 3 if swing else 0
    y = (3, 4, 4, 3)[pose]
    f.stamp(14, 37, BOOTS)
    f.stamp(19, 32, tint(KILT, "rRpvK", "bBaBb"))
    # Three waxed rushlights bound to his back.
    if pose != 3:
        for a, b in ((12, 14), (16, 11), (20, 13)):
            f.stroke("wLw", (a+x, b+y), (a+7+x, 39))
            f.stamp(a+x-2, b+y-3, "WWllW\nliiLL\nWlllw\nwiiiW\n.wwww")
    if swing:
        f.stamp(23, 19+y, tint(THRUST, "fdDH", "bBaA"))
    else:
        f.stroke("kbBaAab", (34, 20+y), (43, 24+y), (47, 19+y))
        f.stamp(42, y+20, ".WlLLl\noGGGGo\nwwooo")
    f.stamp(20+x, 16+y, TUNIC)
    f.stroke("kwLwk", (35+x, 19+y), (23, 33))
    f.stamp(18, 32, GIRDLE)
    f.stamp(18, 35, BAG)
    f.stamp(12+x, 17+y, tint(NEAR, "fdDH", "bBaA"))
    f.stamp(12+x, 35+y, ".fdDDd\nfDDDddd\n.fdDddf\n..fdf")
    f.stamp(24+x, 16+y, """
        .oOOGGGOOOOo
        oOGOOooOOGGGo
        .ooOOOGOOooo
        ...oOGGoo
        ..oGOO.....G
        .oGo
        .oo
    """)
    f.stamp(26+x, 7+y, FACE)
    f.stamp(23+x, 5+y, """
        ....wWw..ww
        ...wWlWwWllWw
        .wWlLlllWllWWw
        .WWlllWlWlWWWW
        wWllWWWWwWWwWw
        wWlWwwWww.w..w
        .wWWwwww...w
        .wWwwW
        wWWwWw
        wWwww
        .w.w
    """)
    if pose == 3:
        body = f.down()
        body.stroke("kwLw", (7, 59), (26, 60))
        body.stamp(3, 56, ".2211\n211221\n112221\n.1111")
        return body
    if swing:
        f.stroke("kwLwk", (42, 28), (56, 23))
        f.stamp(53, 20, ".1232\n.1222\n12212\n12221\n12211\n.111")
        f.stamp(49, 9, FLAMES[0])
        f.stamp(45, 24, FIST)
    else:
        f.stroke("kwLwk", (44, y+29), (51, y+12))
        f.stamp(47, 12+y, "12332321\n.122211\n.23O321\n.11211")
        f.stamp(45, y-2, FLAMES[pose])
        f.stamp(44, 16+y, FIST)
        f.stamp(42 if pose else 58, 4, "p\n\n.G")
    return f


# The porter's pack leans into the harness. A roll of crimson felt tops a
# wicker frame. The bundle stays behind on the floor when he falls.
LOAD = """
....wwwwwwwwwww
..wWrRRRRRrWRppRww
.wRpppppppRWRRRRRrw
wRpRRRRRRRrwrRrrRrrw
wRRrrRrrRrrwrRrpprrw
wrRRrrRRrrRwrRrRrrrw
.wrrrrrrrrrwrrrrrrw
.wwooOOooooooOOowww
..Wliiiiiiiiiiiilw
.wWWWWlWWWWWWWlWWww
.wlLlWwllLlWllwlLLw
.wllllwllWlllLwlllw
.wwwwwWWwwwwwwWWwww
wwlLllwLlLlLllwllLww
wWlWLLwlLlllLLwllWWw
wwwwwwWwwwwwwwWwwwww
wWlLLlwlLlllLLwlLLWw
wWlWllwllLlLllwllWWw
wwwwwOGowwwwwOGowwww
wWiIlOoOlllllOoOiiWw
wWlLloOowwwwwOOolLWw
wWWwWlWwllllllWwwWww
wWllWlWwllllllWlWWww
wWllWlWwllllllWlWWww
.wWlWlWwlllllWWlWww
.wwWWWWWwWWWWWwwwww
..wOOOoowwwwoOOoow
...wwwwwwwwwwwwww
"""


def porter(pose):
    f = Creature()
    swing = pose == 2
    x, y = ((0, 0), (0, 1), (3, 1), (0, 0))[pose]
    skin = "wfoL"
    f.stamp(14, 37, tint(LEGS, "fdDH", "KqQh"))
    if pose != 3:
        f.stamp(3+x, 5+y, LOAD)
        f.stamp(3+x, 24+y, ".IIIi\niIiiIi\nIiIIiI\nIiIiiI\niIiiIi\n.iIIi")
    f.stamp(24 if swing else 36, 19+y, tint(THRUST if swing else FAR, "fdDH", skin))
    f.stamp(20+x, 17+y, tint(CHEST, "fdDH", skin))
    f.stamp(25+x, 20+y, FANGS)
    f.stroke("kwLllwk", (23+x, 18+y), (30, 34))
    f.stamp(21, 31, tint(KILT, "rRp", "qQh"))
    f.stamp(21, 35, BAG)
    f.stamp(13+x, 18+y, tint(NEAR, "fdDH", skin))
    f.stamp(29+x, 9+y, tint(FACE, "fdDH", skin))
    f.stamp(24+x, 6+y, """
        ......fffooooof
        ....ffooLLLoooof
        ...ffoLLLLoooofff
        ...foooLoooooooff
        .rRRppRRRRRRRRRrr
        rRRRRRRrrrRrrrrrr
        rpRrrrffff
        Rr.rRwww
        r..rrwGw
        ...r..GO
        ..r...o
    """)
    f.stamp(31+x, 16+y, "ww...wwww\nwww.wwkwww\n.wwwwwwww\n..wwwkw\n...wk")
    if pose == 3:
        body = f.down()
        body.stamp(38, 29, LOAD)
        return body
    if swing:
        f.stroke("kLlWk", (40, 24), (58, 20))
        f.stamp(52, 16, "..wWWlllw\n.WlLLiLLlw\nWlLlWwWllw\nWllWw3wwWw\nwwlwWwwww\n.wwwwWww")
    else:
        f.stroke("kwLwk", (42, 40+y), (51, 22+y))
        f.stamp(47, 16+y, "....wwWw\n..wWllLLw\n.wlL3lLLWw\n.WllllWlWw\nwWlWl3Www\nwllWllWw\nwWlWWww\n.WWWWw\n.www")
    f.stamp(44 if swing else 41, (21 if swing else 31)+y, tint(FIST, "fdDH", skin))
    return f


# The blade of a spare shovel sticks up behind the digger's cap. Keep it
# separate from the pick, which pivots to a two-handed blow.
CAP = """
........wwwwww
.....wrRRRpRRRrw
...wrRRpppRRRRrrw
..wrRRRRRRRrrrwww
.wrrrwwwwOOOOOOooww
.wwooOOOGGoOOoOOOGGo
.woOGoOOoooooowwwww
wwwwwwo2oow
.ww.w.1O1
"""
WHISKERS = """
w......Wll
Wlw..wWllWw
WlWwWlWw.ww
wWlWWWllWw
.wlWWlWlW
..WWlWWW
...wWlw
....Ww
"""
PICK_STRIKE = """
3
23
.23
..23
..132
...132
...132
...1332
...1332
...12321
...11221
..112211
...11221
...1321
...1321
...132
..132
..132
.132
.32
32
2
"""


def digger(pose):
    f = Creature()
    swing = pose == 2
    x, y = ((0, 1), (0, 2), (3, 3), (0, 1))[pose]
    if pose != 3:
        f.stroke("kwLw", (12+x, 13+y), (20, 45))
        f.stamp(8+x, 4+y, "\n".join(reversed(SHOVEL.strip().splitlines())))
    f.stamp(14, 37, tint(LEGS, "fdDH", "wWli"))
    if not swing:
        f.stamp(36, 18+y, FAR)
    f.stamp(19+x, 16+y, tint(JERKIN, "bBaA", "WiIF"))
    f.stamp(20, 30, tint(KILT, "rRp", "wWl"))
    f.stamp(21, 33, BAG)
    f.stamp(33, 33, "12....12\n12333332\n.111112\n...wW\n...wW\n...wW\n...wW")
    f.stamp(27+x, 7+y, FACE)
    f.stamp(22+x, 3+y, CAP)
    f.stamp(29+x, 14+y, WHISKERS)
    if swing:
        f.stamp(21+x, 19+y, THRUST)
        f.stroke("kwLlwk", (18, 30), (57, 25))
        f.stamp(53, 14, PICK_STRIKE)
        f.stamp(43, 23, FIST)
        f.stroke("kfDDdfk", (20+x, 22+y), (21+x, 31), (33, 28))
        f.stamp(29, 26, FIST)
    else:
        f.stamp(11, 17+y, NEAR)
        if pose == 3:
            body = f.down()
            body.stroke("kwLw", (15, 59), (47, 57))
            body.stamp(36, 54, PICK)
            return body
        f.stroke("kwLlwk", (48, 8+y), (46, 49+y))
        f.stamp(42, 3+y, "\n".join(row[3:] for row in PICK.strip().splitlines()))
        f.stamp(44, 30+y, FIST)
    f.stamp(15+x, 17+y, """
        ....iIIIIi
        ..iIFF4FFFIII
        .iIFFIIIFFIIii
        .iFIIiiIIIiii
        iIIiwwiIIiii
        iiiiIIIIiii
        .iiIIiiii
        .wwwiiw
    """)
    return f


# The reader's staff is capped with a bronze fork and an unblinking eye.
# The same cold green appears in the pupil and the seals on the robe.
EYE = """
G...........G
OG.........GO
.OG...G...GO
.OOo.OJO.oOO
..OGGGOGGGO
..oGqXYXqGo
...GOXkXOG
....OGXGO
.....oOo
....oOGOo
.....OGO
"""
COWL = """
.........ooOOGOOOo
.......oOGGGGOOOOo
.....oOGGGOOOOOooOo
....oOGGOOoooowwooO
...oOGOOooowkkkkwwO
..oOGOOoowkkkkkkkwo
..OGOOoowkkkkkkkkk
.oGOOOowkkwiiiIiiI
.oGOOowkwWiikkkIIk
oGOOookkWiWw4kiIFi
oOOoowkkWiiiiiIIFI
OOoOowwkWiiIiiIII
OooowowkW3A223WiWw
ooowOOoww33A33323
oowOGOOow2A3A222
"""
SCROLLS = """
..IFi..IFi
.IFIIiIFIIi
.iIii..iIi
.IiIi..iIi
.IiIi..iIi
oOGGGOOOGGo
.wWlllWllw
.wwWllWlww
..wWlWWww
..wWWWWww
...wwwww
"""


def reader(pose):
    f = Creature()
    jab = pose == 2
    x = 2 if jab else 0
    y = int(pose == 1)
    f.stamp(7+x, 14+y, tint(CLOAK, "bBaA", "woOG"))
    f.stamp(14, 37, BOOTS)
    f.stamp(14, 35, tint(COAT, "bBaA", "woOG"))
    f.stamp(21, 35, tint(COAT, "bBaA", "kvVu"))
    f.stamp(24 if jab else 36, 18+y, tint(THRUST if jab else FAR, "fdDH", "woOG"))
    f.stamp(19+x, 15+y, tint(ROBE, "bBaAd", "woOGw"))
    f.stamp(19, 30, GIRDLE)
    f.stamp(22, 32, SCROLLS)
    f.stamp(31, 33, "G....O\nO..GO\n.GO\n.O\n.G\nOGOo\nGXYG\noGOo\n.O")
    f.stamp(12+x, 17+y, tint(NEAR, "fdDH", "woOG"))
    f.stamp(21+x, 4+y, COWL)
    f.stamp(28+x, 17+y, """
        .122333333
        .12333323
        .12343232
        ..234323
        ..233232
        ...2332
        ...2322
        ....32
        ...OGO
        ...122
        ...12
        ..1
    """)
    if pose == 3:
        body = f.down()
        body.stamp(30, 42, SCROLLS)
        return body
    if jab:
        f.stroke("kwlwk", (21, 26), (56, 21))
        # Turn the fork with the shaft.
        rows = EYE.strip().splitlines()
        padded = [row.ljust(len(rows[0]), ".") for row in reversed(rows)]
        f.stamp(52, 15, "\n".join("".join(col) for col in zip(*padded)))
        f.stamp(45, 20, tint(FIST, "fdDH", "wiIF"))
    else:
        f.stroke("kwlwk", (46, 11), (46, 58))
        f.stamp(40, 2, EYE)
        f.stamp(43, 29+y, tint(FIST, "fdDH", "wiIF"))
    f.stamp(11+x, 37+y, LANTERN)
    if y:
        f.stamp(13, 47, "JJJGG\nGJJJG")
    return f


# The red horsehair falls back from the bronze ridge. A broken white
# serpent on an oxblood shield distinguishes him from the player's knight.
PLUME = """
............rpRrpRRRr
........rRRpppppRrrppRr
......rRRppRRRrrrRrrrRrr
....rRRppRRrrrRrrr..rrrRr
...rRppRRrRrrr.r......rRr
..rRppRrrr..r.........oGo
.rRppRrr..............OGo
.RpRrrr
rRRrr
rRrr
r.r
.r
"""
HELM = """
.......OOo
.....123GO21
....2333OG321
...23343OG3321
..233433oO33221
..234332oO32211
.2333222oO22111
.OOGGGOOGGGGGGGOO
oGOOooOOooooooOOOo
1221oOOkk......Go
1121oOG........Go
1211OOG........o
2121oOO
1211ooO
21211o
12121
.111
"""
SERPENT = """
kkrrkrrrkkrrk
krkrIIFFIIkrk
rkrIFIIIkkkrk
krIIikkiF4FIr
rrFIkrkIFkFFk
krIIkrkrkiIik
rriIFIIkrrkrk
krkiIIFFIkrkk
rFkkkkiIFIrkr
kIIrkrkIIFrrk
rkiIIIIIFikrk
kkkiiiiikkrrk
"""
BLADE = """
...4
..43
.4432
.4432
.4321
.4321
.4321
..321
.4321
.4321
.4321
.4321
.4321
.4321
.4321
.4321
.4321
.4321
.4332
.4332
.4332
.4332
.4332
"""


def guard(pose):
    f = Creature()
    thrust = pose == 2
    x, y = ((0, 0), (0, 1), (3, 1), (0, 0))[pose]
    f.stamp(6+x, 15+y, tint(CLOAK, "bBaA", "krRp"))
    f.stamp(14, 37, tint(LEGS, "fdDH", "k123"))
    if not thrust:
        f.stamp(36, 18+y, tint(FAR, "fdDH", "k123"))
    f.stamp(19+x, 16+y, tint(JERKIN, "bBaA", "krRp"))
    for j in range(5):
        f.stamp(24+x, 21+y+2*j, "1213121312131\n2121212121212")
    f.stamp(20, 31, KILT)
    f.stamp(27+x, 8+y, FACE)
    f.stamp(10+x, 1+y, PLUME)
    f.stamp(23+x, 4+y, HELM)
    f.stamp(30+x, 12+y, "fDkkkD\nfdf4kD\ndddDdDH\nfdDDDd\nkw..wwk\nkwkkkwk\n.kkvkk\n..kkk")
    if thrust:
        f.stamp(21+x, 20+y, tint(THRUST, "fdDH", "k123"))
        f.stamp(41, 18+y, """
            .......G
            .......O
            ........G
            ........O444.444433
            oGOWwwwwG333333333333
            ........O22222222222
            ........O111111111
            ........G
            .......O
            .......G
        """)
        f.stamp(42, 20+y, FIST)
    elif pose != 3:
        f.stamp(44, 4+y, BLADE)
        f.stamp(41, 25+y, "G.........G\n.OGGOGOOGGO\n....oOo\n.....w\n.....w\n.....w\n.....w\n.....w\n.....w\n.....w\n.....w\n....OGO")
        f.stamp(43, 30+y, FIST)
    f.stamp(11+x, 17+y, tint(NEAR, "fdDH", "k123"))
    if pose == 3:
        f = f.down()
    a, b = (20, 41) if pose == 3 else (7+x, 22+y)
    f.stamp(a, b, tint(SHIELD, "wWl", "krR"))
    f.stamp(a+3, b+3, SERPENT)
    return f


CREATURES = {
    "torchbearer": strip_poses(torchbearer),
    "porter": strip_poses(porter),
    "digger": strip_poses(digger),
    "lore_reader": strip_poses(reader),
    "man_at_arms": strip_poses(guard),
}
