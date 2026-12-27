"""Heroic faces at the camp counters. Run on its own like village_portraits.py.

    python3 tools/art/heroic_portraits.py [--preview board.png]
"""
import argparse
import math

from village_portraits import (Fig, HEX, OUT, beard, bust, collar, eyes, folds,
                               furrows, mouth, nose, skull, tint)


def jewel(f, x, y, stone="red", radius=4):
    f.lump("setting", x, y, radius, radius, "gold", bias=.08, line=2)
    f.lump("gem", x, y, radius * .62, radius * .68, stone, bias=.14, line=1)
    f.dot(x + 1, y - 1, HEX[stone][7], "gem")


def hoops(f, width=21):
    for x in (48 - width, 48 + width):
        f.art(x-2, 50, ".ogo.\no..Go\ng...G\no..G.\n.og..",
              {"o": HEX["gold"][2], "g": HEX["gold"][5], "G": HEX["gold"][7]}, "earring")


def cap(f, cloth, edge, lean=0):
    f.lump("cap", 48 + lean, 20, 25, 12.5, cloth, -.14, bias=.06)
    for k in range(-2, 3):
        x = 48 + k * 8
        f.stroke([(x + lean, 11 + abs(k)), (x, 21), (x + 1, 25)], -.20, .8, "cap")
    f.limb("hem", [(26, 31, 3), (36, 27, 4), (54, 25, 4), (69, 27, 3)], edge)
    f.stroke([(26, 32), (36, 29), (54, 27), (70, 29)], .30, .6, "hem")
    f.shade(46, 31, 23, 8, -.16, part="head")


def swept(f, hair, width=1., part=44):
    f.lump("crown", 48, 21, 21 * width, 10.8, hair, bias=-.12)
    for s in (-1, 1):
        for k in range(5):
            f.lock("wave", [(part + s * k, 19 - k, 3.4),
                            (48 + s * (12 + k), 25 - k * 1.4, 3.6),
                            (48 + s * (18 + k) * width, 33, 2.8),
                            (48 + s * (19 + k) * width, 45 + k * 2, .4)],
                   hair, bias=.09 * s - .025 * k)


def moustache(f, hair, y=57, curl=0):
    for s in (-1, 1):
        for k in range(3):
            f.lock("whiskers", [(48 + s, y+k, 1.2), (48 + 7*s, y+1+k, 1.7),
                                (48 + 12*s, y+3+k, 1.1), (48 + 15*s, y+6+k-curl, .3)],
                   hair, bias=.08 * s - .04 * k)


def fence():
    f = Fig(501)
    bust(f, "violet", .96)
    collar(f, "gold", open_=8, bias=-.07)
    skull(f, "skin", .94, 1.08, .83)
    eyes(f, iris="grey", brow="black", narrow=True, old=True, look=-1, tilt=.7)
    nose(f, 54, wide=.86, long=13)
    folds(f, 57)
    mouth(f, 61, wide=6, smile=1.2)
    for k in range(-3, 4):
        f.lock("tuft", [(48 + 1.6*k, 65, 1.8), (48 + k, 72, 1.6),
                        (47 + k*.7, 81 - abs(k), .4)], "black", bias=.03*k)
    cap(f, "violet", "violet", 5)
    jewel(f, 64, 23, "teal", 5)
    hoops(f, 20)
    # Jeweller's glass on a ribbon. Leave his eye visible through it.
    f.limb("ribbon", [(64, 47, 1), (71, 62, 1.2), (69, 74, 1), (65, 79, .7)], "red", line=1)
    for i in range(56):
        t = i * math.pi / 28
        for r, tone in ((9, 1), (8, 6 if math.sin(t*3) > 0 else 4)):
            f.dot(57 + r*math.cos(t), 42 + r*math.sin(t), HEX["gold"][tone], "glass")
    f.art(60, 37, ".w\nw.\nw.", {"w": "fffcde"}, "glint")
    return f


def smith():
    f = Fig(502)
    bust(f, "tan", 1.18, neck="tan", thick=1.25)
    f.cloth("apron", [(28, 80), (26, 96)], [(68, 80), (70, 96)], "leather", deep=.17)
    f.stroke([(28, 82), (68, 82)], .26, .7, "apron")
    for s in (-1, 1):
        x = 48 + s * 17
        f.limb("strap", [(x+3*s, 70, 3.2), (x, 84, 3)], "leather", bias=-.04)
        jewel(f, x, 83, "gold", 2.6)
        for k in range(6):
            f.lump("plait", 48 + s*(25+k*.8), 47 + 4.7*k, 4.7-k*.35, 4.2,
                   "auburn", (-1)**k*.6, bias=.06*s, line=2)
    skull(f, "tan", 1.04, 1., 1.06)
    swept(f, "auburn", 1.07, 53)
    hoops(f, 22)
    eyes(f, iris="brown", lid="tan", apart=9, heavy=0)
    nose(f, wide=1.1)
    mouth(f, wide=8, lips="tan")
    for k in range(3):
        f.stroke([(57+k, 55), (64+k, 49+k)], -.40, .65, "head")
    f.stroke([(35, 36), (43, 35)], -.22, .75, "head")
    f.limb("tie", [(74, 68, 1.6), (81, 66, 1.6)], "gold", line=2)
    return f


def outfitter():
    f = Fig(503)
    bust(f, "wool", 1.17, thick=1.32)
    collar(f, "gold", deep=13)
    for k in range(3):
        x = 19 + k * 4
        f.limb("rope", [(x+4, 71, 2), (x, 79, 2), (x+2, 89, 2), (x+6, 96, 2)], "bone", line=2)
        for y in range(76, 95, 4):
            u = x + abs(y-81)*.33
            f.stroke([(u-2, y), (u+2, y+2)], -.34, .6, "rope")
    skull(f, "skin", 1.14, 1.03, 1.14)
    eyes(f, 43, iris="brown", brow="auburn", apart=9.6, narrow=True, tilt=.9, heavy=1.2)
    nose(f, 53, wide=1.28, red=.12)
    for x in (33, 63):
        tint(f, x, 54, 4.4, 3.4, "red", .14)
    mouth(f, 63, wide=9, smile=3)
    moustache(f, "auburn", curl=11)
    f.art(40, 61, "b..............b\n.bbbbbbbbbbbbbb.\n..bttttttttttb..\n...bbttttttbb...\n.....bbbbbb.....",
          {"b": "361011", "t": "f9dfac"}, "grin")
    cap(f, "wool", "leather", -4)
    jewel(f, 33, 25, "gold", 3)
    return f


def keeper():
    f = Fig(504)
    bust(f, "bone", 1.01, bias=.10)
    for s in (-1, 1):
        f.limb("shawl", [(48+s*38, 89, 6), (48+s*23, 77, 9), (48+s*13, 82, 6),
                         (48, 89, 4)], "red", bias=.1*s)
        f.stroke([(48+s*39, 88), (48+s*22, 75), (48+s*13, 80), (48, 87)], .22, .8, "shawl")
    jewel(f, 48, 88, "red", 5)
    f.lump("bun", 48, 14, 12.2, 10.5, "ash")
    skull(f, "skin", .97, 1.06, .97)
    swept(f, "ash", part=46)
    f.limb("band", [(27, 30, 2), (35, 20, 2.5), (46, 17, 2.5), (62, 19, 2.5),
                    (69, 28, 2)], "red", bias=.08)
    eyes(f, 43, iris="green", old=True, brow="iron", tilt=.5)
    nose(f, 54, long=11)
    mouth(f, 61, wide=8, smile=2.3, lips="skin")
    folds(f, deep=.18)
    hoops(f)
    return f


def diggers():
    f = Fig(505)
    bust(f, "leather", 1.06, neck="tan", thick=1.14)
    collar(f, "wool", 6)
    skull(f, "tan", 1., 1.04, .98)
    eyes(f, 43, iris="grey", brow="ash", old=True, narrow=True, heavy=1.4, lid="tan")
    nose(f, 55, long=13, wide=1.24, crook=-1.2, red=.15)
    folds(f, 57, deep=.32)
    beard(f, "ash", 18, 15, 60, n=17, bias=.1)
    f.limb("thong", [(27, 35, 1.4), (37, 43, 1.6), (50, 37, 1.3), (64, 26, 1)], "black")
    f.lump("patch", 39, 43, 7.5, 6, "black", -.28, bias=-.06)
    f.stroke([(33, 42), (37, 46), (44, 44)], .24, .65, "patch")
    cap(f, "leather", "wool", -3)
    f.art(38, 17, "i..i..i.\n.ii.ii.i", {"i": "e6cca6"}, "repair")
    return f


def bonesetter():
    f = Fig(506)
    bust(f, "teal", .93, neck="skin")
    f.cloth("apron", [(34, 73), (28, 96)], [(62, 73), (68, 96)], "ivory", bias=.1)
    collar(f, "teal", deep=6, open_=9)
    f.limb("cord", [(36, 71, .8), (47, 87, .7), (60, 71, .8)], "leather", line=1)
    f.limb("cross", [(47, 85, 1.4), (47, 94, 1)], "gold", line=2)
    f.limb("cross", [(43, 88, 1), (51, 88, 1)], "gold", ("cross",), bias=.06, line=2)
    skull(f, "skin", .92, 1.12, .94)
    furrows(f, 24)
    for s in (-1, 1):
        for k in range(6):
            f.lock("tonsure", [(48+s*(13+k), 25+k, 2.6), (48+s*(18+k*.6), 30+k, 2.7),
                               (48+s*(18+k), 41+k, .4)], "umber", bias=.07*s)
    eyes(f, iris="dark", brow="umber", old=True, tilt=-.45, heavy=.85)
    nose(f, 55, long=15, wide=.94, crook=2.6)
    f.stroke([(46, 40), (49, 47), (46, 52)], -.36, .7, "head")
    folds(f, 58, deep=.25)
    mouth(f, 62, smile=-1.4, wide=6, thin=True)
    return f


def hood(f, cloth, edge, depth):
    for s in (-1, 1):
        def seam(offset):
            return [(48 + s*offset, 13, 6), (48+s*(16+offset), 19, 7),
                    (48+s*(23+offset), 39, 6), (48+s*(25+offset), 61, 8),
                    (48+s*(29+offset), 74, 9), (48+s*(40+offset), 90, 8)]
        f.limb("hood", seam(0), cloth, ("hood",), bias=.10*s)
        f.limb("piping", [(x, y+1, 1.2) for x, y, _ in seam(-4)], edge, ("piping",), line=1)
        f.limb("fold", [(48+28*s, 70, 7), (48+20*s, 78, 6), (48+4*s, 87, 5)],
               cloth, ("hood",), bias=.08*s)
    f.shade(46, 23, 24, depth, -.58, part="head")


def witch():
    f = Fig(507)
    bust(f, "moss", .88)
    skull(f, "pale", .94, 1.1, .84)
    for s in (-1, 1):
        for k in range(5):
            f.lock("hair", [(48+s*(16+k), 29, 2), (48+s*(16+k), 47, 1.8),
                            (48+s*(12+k), 60, 1.9), (48+s*(17+k), 80-k*3, .4)],
                   "corpse", bias=.06*s)
    furrows(f, 24, n=3, deep=.28)
    eyes(f, iris="green", lid="pale", old=True, tilt=-.7, brow="stone", look=1)
    nose(f, 56, long=15, wide=.81, crook=.9)
    folds(f, 57, deep=.36)
    mouth(f, 62, wide=6, smile=.7, thin=True)
    f.lump("mole", 36, 54, 1.3, 1.2, "brown", line=1)
    hood(f, "moss", "teal", 18)
    for x, y in ((9, 28), (14, 17), (8, 41)):
        f.lock("feather", [(21, 61, 1), (x+3, y+8, 3.2), (x, y, .4)], "black", bias=.1)
        f.stroke([(19, 54), (x, y+3)], .32, .55, "feather")
    for s in (-1, 1):
        for k in range(3):
            x, y = 48 + s*(9+5*k), 86-3*k
            f.limb("tooth", [(x, y, 2), (x-s, y+7, .4)], "bone", line=2)
    jewel(f, 48, 86, radius=5)
    return f


def hiring():
    f = Fig(508)
    bust(f, "iron", neck="tan")
    collar(f, "wool", 14)
    for s in (-1, 1):
        f.limb("edge", [(48+s*17, 74, 1), (48+s*7, 85, 1), (48+s*6, 96, 1)],
               "gold", line=1)
    skull(f, "tan", .98, 1.04, .96)
    swept(f, "umber", part=38)
    f.limb("band", [(27, 30, 2), (39, 27, 2.7), (60, 26, 2.5), (68, 29, 2)],
           "steel", bias=-.06, line=2)
    eyes(f, 42, iris="brown", lid="tan", brow="umber", tilt=-.55, heavy=1.2)
    nose(f, 53)
    mouth(f, 61, wide=6)
    moustache(f, "umber", curl=2)
    f.stroke([(55, 30), (60, 39), (63, 47)], .25, .6, "head")
    f.stroke([(54, 30), (59, 39), (62, 47)], -.36, .5, "head")
    f.lock("quill", [(70, 47, .6), (76, 31, 3.6), (84, 16, .4)], "ivory", bias=.18)
    f.stroke([(71, 44), (83, 18)], -.48, .6, "quill")
    for k in range(4):
        f.stroke([(76+k, 36-2*k), (81+k, 33-2*k)], -.36, .5, "quill")
    return f


def keepers():
    f = Fig(509)
    bust(f, "iron", 1.04, neck="pale")
    skull(f, "pale", .92, 1.1, .9)
    eyes(f, 44, iris="grey", lid="pale", brow="ash", narrow=True, heavy=.8)
    nose(f, 54, long=12, wide=.85)
    mouth(f, 61, lips="pale", wide=6)
    hood(f, "iron", "steel", 29)
    f.shade(48, 38, 24, 16, -.16, part="head")
    f.limb("cowl", [(25, 67, 6), (43, 75, 6), (60, 74, 6), (71, 68, 5)], "iron")
    f.lump("seal", 48, 84, 8.6, 8.6, "steel")
    f.lump("seal", 48, 84, 7, 7, "iron", bias=-.08, line=1)
    for x, y in ((42, 81), (42, 11)):
        f.art(x, y, "g..........g\n.gg......gg.\n..gggggggg..\n..g..gg..g..\n.g...gg...g.",
              {"g": HEX["gold"][6]}, "closed_eye")
    return f


def collector():
    f = Fig(510)
    bust(f, "violet", .89, neck="pale")
    collar(f, "violet", deep=5, open_=7, bias=.12)
    for k in range(-5, 6):
        x, y = 48 + 4.2*k, 90 - abs(k)**1.55
        f.lump("bead", x, y, 2, 2, "gold", bias=.06, line=1)
    jewel(f, 48, 90, "violet", 4)
    f.lump("bun", 60, 16, 13, 11.6, "white")
    skull(f, "pale", .94, 1., .92)
    swept(f, "white", part=50)
    furrows(f, 26, n=2)
    eyes(f, 43, iris="brown", old=True, brow="ash", lid="pale", narrow=True, tilt=.9)
    nose(f, 53, long=11, wide=.88)
    folds(f, 56)
    mouth(f, 60, smile=1, lips="pale", wide=6)
    hoops(f, 20)
    f.limb("pin", [(51, 25, .45), (76, 9, 1.7)], "ivory", bias=.16, line=2)
    f.lump("carving", 76, 9, 3.4, 3, "bone", bias=.18, line=2)
    return f


def goldsmith():
    f = Fig(511)
    bust(f, "teal", 1.16, neck="tan", thick=1.24)
    for s in (-1, 1):
        for k in range(8):
            f.lump("chain", 48+s*(27-2.2*k), 75+k*2.7, 2.2, 2.2, "gold", line=1)
    skull(f, "tan", 1.1, 1., 1.1)
    furrows(f, 26, n=2, deep=.14)
    eyes(f, 42, iris="green", brow="auburn", lid="tan", apart=9, old=True, heavy=1.5)
    nose(f, 53, wide=1.3, crook=-.6)
    beard(f, "copper", 25, 17, 59, n=19, mouth_y=61, seed=7)
    hoops(f, 23)
    f.art(10, 81, "...oog......\n...gkgo.....\n.ogggo......\n....go....og\n...ggggggggg\n...ogGGGGgo.\n....oooooo..",
          {"g": "df9b32", "G": "ffe695", "o": "613712", "k": "1a0c10"}, "duck")
    return f


FACES = (fence, smith, outfitter, keeper, diggers, bonesetter, witch, hiring,
         keepers, collector, goldsmith)


def preview(faces, path):
    from PIL import Image, ImageDraw, ImageFont

    out = Image.new("RGB", (4 * 212, 3 * 236), "#16181e")
    draw = ImageDraw.Draw(out)
    font = ImageFont.load_default(size=16)
    for n, (name, face) in enumerate(faces.items()):
        x, y = 10 + n % 4 * 212, 10 + n // 4 * 236
        draw.rectangle((x-2, y-2, x+193, y+193), fill="#3f1226", outline="#ca995c")
        draw.ellipse((x+7, y+7, x+185, y+185), fill="#80283b")
        large = face.resize((192, 192), Image.Resampling.NEAREST)
        out.paste(large, (x, y), large)
        draw.text((x+96, y+210), name.capitalize(), fill="#f3d9ac", font=font, anchor="mm")
    out.save(path)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", help="Draw a proof sheet instead of writing game art")
    args = parser.parse_args()
    faces = {draw.__name__: draw().done(small=3) for draw in FACES}
    if args.preview:
        preview(faces, args.preview)
    else:
        folder = OUT.parent / "heroic/portraits"
        folder.mkdir(parents=True, exist_ok=True)
        for name, face in faces.items():
            face.save(folder / f"{name}.png")
