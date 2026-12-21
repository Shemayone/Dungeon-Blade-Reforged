"""Camp miniatures, inked with the face patterns from the background picker."""

from pixel import Sprite
from portraits import PALETTE, BRAWN, KEEN, WEATHERED, BEARD, MANE, CAP, HOOD, FRINGE, GOATEE

# Coat, edging and hair dyes. A plain background lets the pavilion show through.
DYES = {
    "fence":      "2c1e39 54304d 965572 ca8891 271828 634042",
    "smith":      "341d29 613039 a44a37 e7894a 693024 d15f29",
    "outfitter":  "493127 98612b e7a337 ffe68a 542d20 ad6334",
    "keeper":     "4a1830 912438 c7423b f58959 6d5f73 c3b6b4",
    "diggers":    "352739 713f36 b36239 de9554 76665d cebd90",
    "bonesetter": "243841 49645e 8ca385 e9dfa4 42232b 754031",
    "witch":      "172c32 265148 44874a 99c75d 68566a c8b7b2",
    "hiring":     "282638 585467 988570 dbbf82 3f262a a05032",
    "keepers":    "212336 40445a 737991 bdc9c7 40334a 75687b",
    "collector":  "331d43 68315e a65082 da8aa0 a397a6 f6ead2",
    "goldsmith":  "173346 285563 419183 8fd8b6 903d22 ea812c",
}


def head(who):
    palette = dict(PALETTE)
    palette.update(zip("vVaAwW", DYES[who].split()))
    if who in ("smith", "hiring", "goldsmith"):
        palette.update(s="712f28", d="a74c2d", D="d27a3c", f="f2ac61", F="ffcb8a")
    if who in ("witch", "keepers"):
        palette.update(s="794051", d="ad6259", D="cb9276", f="efbc8e", F="f7deb6", i="71c584")
    inks = {k: (*bytes.fromhex(v), 255) for k, v in palette.items()}
    pixels = [["."] * 48 for _ in range(48)]

    def put(x, y, pattern, flip=False):
        for j, line in enumerate(pattern.strip().splitlines(), y):
            for i, p in enumerate(line.strip(), x):
                if p != "." and 0 <= i < 48 and 0 <= j < 48:
                    pixels[j][47-i if flip else i] = p

    narrow = who in ("keeper", "smith", "witch", "collector", "keepers")
    old = who in ("diggers", "witch", "collector", "fence")
    hood = who in ("keepers", "witch")
    if narrow or old:
        put(3, 2, MANE)
    else:
        for i in range(28):
            edge = 10 + max(0, 7-i)
            put(edge, 5+i, "k" + "w"*(46-2*edge) + "k")
    for j in range(14):
        edge = max(0, 15-2*j)
        put(edge, 34+j, "k" + "V"*(46-2*edge) + "k")
        for flip in (False, True):
            put(edge, 34+j, "kvVaaAaVvV", flip)
            put(6+j, 34+j, "kvVaAVv", flip)
        if j < 10:
            put(14+j, 34+j, "b" + "s"*(18-2*j) + "b")

    face = WEATHERED if old else KEEN if narrow else BRAWN
    if who == "smith":
        face = face.replace("bbbbbbbsfffDsbbbbb", "dddddddDfffDDddddd")
    put(12 if narrow or old else 11, 9, face)
    for flip in (False, True):
        put(9, 21, "bsD\nbfd\nbDd\n.bD\n.bd", flip)
        if who in ("collector", "keeper", "smith", "fence", "goldsmith"):
            put(9, 26, "OGo\nG.J\nOGo", flip)
        if who in ("keeper", "collector", "smith"):
            for j in range(11):
                put(7+j//4, 12+j, "kwWww", flip)
                put(7+j%2, 29+j, "kwWwk", flip)
            put(7, 37, "oGGo\n.wwk\nkwWwk\nkwwk\n.kk", flip)

    if who in ("keeper", "collector", "smith", "hiring"):
        put(7, 3, FRINGE, who == "smith")
    if who in ("diggers", "goldsmith"):
        put(11, 25, BEARD)
    if who in ("outfitter", "diggers", "fence"):
        cap = CAP.replace("w", "V").replace("W", "a")
        put(6, 3, cap)
        put(14, 11, "o" + "O"*20 + "o")
        put(28, 8, "ooGoo\noGJGo\nGJRGG\noGRGo\nooGoo")
    if hood:
        put(3, 1, HOOD)
        for flip in (False, True):
            for i in range(15):
                put(6+i, 33+i, "kvVaAaVv", flip)

    if who == "fence":
        put(12, 30, GOATEE)
        put(27, 16, "..oOGGoo\n.oG.....o\noG......Go\nG.J......G\nG.J......G\nO......J.G\noO......Go\n.oG....Go\n..oOGGoo\n........G")
        for i in range(12):
            put(35+i//3, 25+i, "oG" if i%2 else "Go")
    elif who == "outfitter":
        put(15, 28, "..wwwwwwwwwwwwww\n.wwWWWwwwwwWWWWww\nwwwwwww...wwwwwwww\nwwk............kww\nwk...bIIIIIIb...kw")
        for i in range(8):
            put(3+i*2, 37+i, "oOGJo\nboOOo")
    elif who == "smith":
        # A soot smudge and the riveted band of her leather apron.
        put(29, 24, "....1k\n..11w\n.w1.\n.1")
        for flip in (False, True):
            for i in range(12):
                put(9+i//3,36+i,"k1vV2k",flip)
            put(11,41,"oOGo\noJGo\n.oo",flip)
    elif who == "keeper":
        put(9, 9, "v"+"V"*28+"v\n"+"Va"*15+"\nv"+"V"*28+"v")
        put(19, 40, "GG......GG\n.OGG..GGO\n...oJGo\n...GrRG\n...oRGo\n....Go")
    elif who == "diggers":
        put(12, 17, "kk...........kk\n..kk.......kk\n..kkkkkkkkkk\n...k11kk11k\n...kk1111kk\n....kkkkkk")
    elif who == "bonesetter":
        put(23, 21, "sD\n.sD\n..sf\n..sDf\n.sDD\nsbss")
        for i in range(7):
            put(14+i,39+i,"aAAAa",True)
            put(14+i,39+i,"aAAAv")
        put(21, 43, "..oO..\n..JG..\noGJJGo\n..GO..\n..Go..")
    elif who == "witch":
        put(21, 12, "...a\n..aAa\n.aAkAa\n..aAa\n...a")
        put(31, 26, ".w\nwk")
        put(20, 40, "..ooo..\n.oGGGo\noGJrRGo\noGrRRGo\n.oGRGo\n..oGo")
    elif who == "hiring":
        put(14, 11, "vs"+"V"*22+"k\n"+"Va"*11+"VV\nv"+"V"*23)
        put(29, 16, "d\nsd\n.s\n..d\n..s\n...s\n...d")
        put(14, 29, ".wwwwwwwwwwwwwwwwww\nwwWWwww....wwwWWwww\nwwk.............kww")
    elif who == "keepers":
        put(17, 7, "..............\n.oG........Go\n..oGG....GGo\n....oGGGGo\n...Go.GG.oG\n......GG")
        put(20, 40, "...3...\n..343..\n.34243.\n..313..\n...2")
    elif who == "collector":
        for i in range(15):
            put(22+i,14-i//2,"4F\n2")
        put(35, 5, "k44k\n4FF4\n.44")
        for i in range(9):
            put(11+i*3, 39+4-abs(4-i), "oG\nGo")
    elif who == "goldsmith":
        put(6, 38, "....oo\n...oJGo\n....Go\n.oGoGo..o\noGJGGGOGo\n.ooOOOoo")
        for i in range(10):
            put(35-i//2, 37+i, "oGo")

    if who in ("keeper", "outfitter", "hiring", "witch", "goldsmith"):
        for row in pixels:
            row.reverse()
    return Sprite.parse("\n".join("".join(row) for row in pixels), inks).image


def build():
    return {f"portraits/{who}.png": head(who) for who in DYES}
