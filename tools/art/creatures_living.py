"""Barrow robbers, the blood cult and the captive princess."""

from bestiary import Creature, strip_poses, tint
from players import (BOB, CHEST, CLOAK, COAT, FACE, FAR, FIST, HOOD, JERKIN,
                     KILT, LEGS, NEAR, PICK, ROBE, THRUST)

# The princess and hired help still use the small 32px patterns.
W = 32


def rows(t):
    r = [x.strip() for x in t.strip("\n").splitlines()]
    for x in r:
        assert len(x) <= W, (len(x), x)
    r = [x.ljust(W, ".") for x in r]
    while len(r) < 31:
        r.insert(0, "." * W)
    if len(r) < 32:
        r.append("." * W)
    assert len(r) == 32 and set(r[-1]) == {"."}, "needs a blank floor row"
    return r


def txt(r):
    return "\n".join(r)


def patch(t, x, y, block):
    """Draws `block` over `t` at (x, y); `.` keeps, `_` clears."""
    r = [list(s) for s in rows(t)]
    for j, line in enumerate(block.strip("\n").splitlines()):
        for i, ch in enumerate(line.strip()):
            if ch != ".":
                r[y + j][x + i] = "." if ch == "_" else ch
    return txt("".join(s) for s in r)


def clear(t, x0, y0, x1, y1):
    """Clears the box from (x0, y0) to (x1, y1), inclusive."""
    r = [list(s) for s in rows(t)]
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            r[y][x] = "."
    return txt("".join(s) for s in r)


def bob(t, cut):
    """Second idle beat: everything above row `cut` drops a pixel."""
    r = rows(t)
    return txt(["." * W] + r[:cut] + r[cut + 1:])


def _sh(s, dx):
    if dx > 0:
        assert s[W - dx:] == "." * dx, f"shift clips: {s}"
        return "." * dx + s[:W - dx]
    if dx < 0:
        assert s[:-dx] == "." * -dx, f"shift clips: {s}"
        return s[-dx:] + "." * -dx
    return s


def lean(t, cut, top, bottom=0):
    """Attack lean: rows above `cut` move `top` pixels, the rest `bottom`."""
    return txt(_sh(s, top if y < cut else bottom) for y, s in enumerate(rows(t)))


def recolor(t, x0, y0, x1, y1, mapping):
    """Swaps palette keys inside a box (for flame flicker)."""
    r = [list(s) for s in rows(t)]
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            r[y][x] = mapping.get(r[y][x], r[y][x])
    return txt("".join(s) for s in r)


FLICKER = {"a": "A", "A": "H", "H": "A"}


def keep(t, orig, x0, x1):
    """Copies columns x0..x1 back from `orig`: props planted on the ground
    (a shovel, a staff) stay put while the body breathes."""
    a, b = rows(t), rows(orig)
    return txt(s[:x0] + o[x0:x1 + 1] + s[x1 + 1:] for s, o in zip(a, b))


# The dead lose their highlights: each light key drops one shade.
DARK = str.maketrans({
    "D": "d", "F": "E", "J": "I", "n": "m", "P": "M", "4": "3", "8": "7",
    "G": "O", "C": "c", "p": "R", "V": "U", "h": "Q", "v": "B", "H": "A",
    "s": "T", "L": "W",
})


def fallen(t, x=None, floor=2):
    """Dead frame: the figure (weapons removed first) laid on its side,
    head to the left, a shade darker, `floor` pixels above the bottom."""
    r = rows(t)
    ys = [y for y, s in enumerate(r) if s.strip(".")]
    xs = [i for i in range(W) if any(s[i] != "." for s in r)]
    crop = [s[xs[0]:xs[-1] + 1] for s in r[ys[0]:ys[-1] + 1]]
    h, w = len(crop), len(crop[0])
    rot = ["".join(crop[i][w - 1 - j] for i in range(h)).translate(DARK) for j in range(w)]
    x0 = (W - h) // 2 if x is None else x
    y0 = W - w - floor
    out = [["."] * W for _ in range(W)]
    for j, s in enumerate(rot):
        for i, ch in enumerate(s):
            if ch != ".":
                out[y0 + j][x0 + i] = ch
    return txt("".join(s) for s in out)


def lift(t, x0, y0, x1, y1, dy, dx=0):
    """Moves everything inside a box up by `dy` (and right by `dx`)."""
    r = [list(s) for s in rows(t)]
    box = [[r[y][x] for x in range(x0, x1 + 1)] for y in range(y0, y1 + 1)]
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            r[y][x] = "."
    for j, line in enumerate(box):
        for i, ch in enumerate(line):
            if ch != ".":
                r[y0 + j - dy][x0 + i + dx] = ch
    return txt("".join(s) for s in r)


# ------------------------------------------------------------- princess
# The captive princess of the realm: a once-fine ivory gown with gold trim,
# sleeves torn away, iron manacles and chain at her wrists.

PRINCESS = """
.............kkkkk
............kGGGGGk
...........kGGGGGGGk
...........kGOGGDDDk
..........kGOGGDDkDk
..........kGOGGdDDDDk
..........kGOOGkdDDk
..........kGOGOkkddk
.........kGOOGkkEOEkk
.........kOGOkEFFOFFEk
.........kOOkEFFFOFFFEk
.........kOkkEFkFOFFkFEk
..........kkdDkkFFOFFkDdkk
..........kdDk.kFFOFFk.kdk
...........kk2kkFFOFFkk2k
...........k3k232k2k232k
............kk2kEFOFEk2k
..............kkEFOFFEkk
..............kEeFOFFFEk
.............kEeFFOFFFEk
.............kEeFFOFFFFEk
............kEeFFFOFFFFEk
............kEeFFFOFFFFEk
...........kEeeFFFOFFFFFEk
...........kEeeFFFOFFFFFEk
...........keeeEEEOEEEEEek
...........kkkkkkkkkkkkkkk
"""

# She lifts one chained hand in appeal; the chain swings from it.
PRINCESS_ATTACK = patch(clear(PRINCESS, 21, 12, 27, 21), 20, 10, """
.....kk
....kdDk
...kkdDk
..FEk3kk
.kFEk2k.
.kFkk3k.
.kkk.2k.
...k32k.
..2k2kk.
.32kk...
.kk.....
""")



CREATURES = {
    "princess": {
        "idle": PRINCESS,
        "idle2": bob(PRINCESS, 21),
        "attack": PRINCESS_ATTACK,
        "dead": fallen(PRINCESS),
    }
}
CREATURES = {slug: {k: txt(rows(v)) for k, v in e.items()} for slug, e in CREATURES.items()}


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
