"""Source for the three opening pictures. Run python3 tools/art/opening.py.

All coordinates are physical pixels in the original sprite. The pictures
use the same inks, with warm light from below and cold light from above.
"""

from pathlib import Path

from PIL import Image, ImageDraw

FRONT = Path(__file__).resolve().parents[2] / "godot" / "front"

# Night, slate, verdigris, fire, bronze, bone.
INK = {
    "k": "100e1a", "v": "201931", "V": "392a46", "A": "684058",
    "1": "292b46", "2": "495273", "3": "8894ae", "4": "c0d0dc", "I": "fcf7db",
    "t": "17303e", "T": "25515c", "a": "468487", "X": "6ed5bc", "Y": "c2ffe1",
    "w": "452030", "r": "772033", "R": "b23330", "p": "df5731",
    "s": "884135", "d": "c57442", "D": "f4a957", "G": "ffda79", "J": "fff1af",
    "b": "615052", "B": "a18873", "F": "dac2a0",
}
COLORS = {key: "#" + value for key, value in INK.items()}


class Picture:
    def __init__(self, width, height, paper="k"):
        self.image = Image.new("RGBA", (width, height), COLORS.get(paper))
        self.pen = ImageDraw.Draw(self.image)

    def shape(self, ink, *xy):
        self.pen.polygon(xy, fill=COLORS[ink])

    def line(self, ink, *xy):
        self.pen.line(xy, fill=COLORS[ink])

    def dot(self, ink, x, y):
        self.pen.point((x, y), fill=COLORS[ink])

    def stamp(self, x, y, sprite, flip=False):
        for j, row in enumerate(sprite.strip().splitlines(), y):
            for i, ink in enumerate(row.strip()):
                if ink != ".":
                    self.dot(ink, x - i if flip else x + i, j)


def vault(frame=0):
    pic = Picture(174, 174)
    vault_walls(pic)
    shroud(pic)
    king(pic)
    hoard(pic)
    hero(pic, frame)
    for x, y in ((77, 116), (97, 104), (85, 111), (69, 130), (18, 123)):
        t = (frame + x) % 4
        pic.line("pDGd"[t], x+t, y-2*t, x+t, y-2*t-1)
    return pic


# The far socket is foreshortened. Leave the eye fires a pixel of black.
KING = """
....................kkkkkkkk
..............kkkkkkbbBBBBBBkk
.........kkkkkbbBBBBFFFFFBBbbbkk
......kkkbbBBBBFFFFFBBbVVVbbbbbbk
....kkbBBBBBFFFFFBbbVVkkkkkVVVbbbk
...kbBFFFFFFFBBbbbVVkkkkkkkkkVbbbVk
..kBBFFBFFBBbbbVVVkkkkkkkkkkkkVbbVk
.kVbBBBBBBbVbVkkkkkkkkkkkTTTkkVbVkk
.kVVbbbbbVbbVkkkkkkktTaXXYakkVVbkVk
.kVkkkVVbBBbVkkkktTaXYYYXTkkVbbVVVk
.kTtkkkVbFFbVkkkktTaaaTTkkkVBFBVkk
.kXXakkkbFFBbVkkkkkkkkkkkVbBFFBbVkk
.kTYXakkVFBBbVkkkkkkkVVVbBFFFBBbVkk
.kktTtkVbFbVBbVVVkkVVbbBFFFBbbVVkk
.kbVkkVbFbkkVBbbbbbbbBFFBBbVVkkkkk
.kFBbbBFBVkkkVbBBBBFFFBBbVkkkVBbkk
.kBFFFFBkkVkkkVbBBFFFBBVkkkkVBFbVkk
..kbbBBVkkbkkkVbbBFFBbVkkkkkVBFbbVk
...kVbBVkkBVkVbbbBFBbVkkkkkkVbFFbVk
....kVBBVVBBBBBFBBFbVkkkkkkkkVbFBbVk
.....kBFFFBFFBFFbFBbVkkkkkkkkVBFBBVk
......kFbFBFFbFFbFbVVkkkkkkkkVBFBbVk
......kBbFbFFbBBVbVkkkkkkkkkVbFBbVkk
.......kVBbBBVbVkkkkkkkkkkkkVbFBbVk
........kkVVVkkkkkkkkkkkVkkVbFFBbVk
.........kkkkkkkkkkkkkVbVkVbBFFBbVk
...........kkkkkkkkkVkkBbVbBFFBbVk
...........kkkkkkVkkBbVBBbBFFBbVk
...........kkVkkkBbVBBbBFFFFBbVk
...........kVBkkbFBbBFFFFFBbbVk
............kBBbBFFFFFFBBbbVkk
............kBFFFFFBBbbVVkkk
.............kBBBBbbVVkkk
..............kVVVkkkk
"""

CROWN = """
.....................J..............G
....................JG.............JG
...................JGd............JGD
...J..............JGDs......G....JGDs
...JG............JGGDs.....GD...JGDds
...JGD..........JGDdds....JGd..JGDds
...JGDs........JGDddds...JGdd.JGDDds
D..JGDDs......JGDdswds..JGDddJGDDds
GD..GDDds....JGDdswDds.JGDddJGDDdds
DGd.GDDdds..JGDdswDDdsJGDDdJGGDDds
dDGdGDdsdd.JGDdswGGDdJJGDDJGGDddds
sDDGGDswsdJGGDswGGDDJGGGGGGGGDDds
.sDDGGDwsJGDDswGDDGGGGGGGDDDDDdd
.sDDGGDDJGGDsdGGGGGDDddddsswDDds
..sGDGGJGGDsdGGDDdswwssGGGdDdss
..sDGGGGGDdGGDDdswwDGGGGDDdddss
...sGDGGGDDDDdswwDGGDDddsswwww
...sDGGGGDDdswwDGGDddssww
....sDGGDdswwDGGDssww
....sDDDdswDGDssww
.....sDdswDDssw
.....sDdddsww
......ssssw
"""


def king(pic):
    pic.stamp(118, 16, KING)
    pic.stamp(115, 1, CROWN)
    pic.stamp(122, 11, """
.....G
....JGd
...JGpDs
..JGpRRDs
.JGpJpRrs
.GpJpRRrs
.DpRRRrsD
.sDRRrsD
..sdDsD
...sdD
....s
""")
    pic.stamp(140, 13, "JGd\nGRD\n.ds")
    pic.line("b", 137, 19, 134, 20, 136, 21, 132, 22)
    pic.stamp(136, 32, "V..b\n.Vb\n..b\n.b")
    pic.stamp(134, 43, "k..k....B\nFk.Bk.B.B\nFFbBFbFFBb\nBBFBBBb")
    pic.stamp(146, 40, "G.\nDG....G\n.DG..GD\n..DGGD")


def vault_walls(pic):
    # A furnace behind the ruined arcade.
    pic.shape("v", 0, 0, 173, 0, 173, 173, 0, 173)
    for y, ink in ((78, "w"), (103, "r"), (116, "R"), (129, "p"), (144, "D")):
        pic.shape(ink, 0, y, 42, y+7, 86, y-2, 132, y+4, 173, y, 173, 173, 0, 173)
    for x, y, ink in ((41, 96, "R"), (29, 71, "R"), (95, 92, "R"),
                      (105, 107, "p"), (51, 109, "p"), (75, 110, "p"),
                      (40, 120, "D"), (60, 124, "D"), (97, 125, "D")):
        pic.shape(ink, x-10, y+25, x, y+11, x+3, y, x+4, y+8, x, y+17,
                  x+8, y+11, x+4, y+22, x+11, y+16, x+7, y+30, x-11, y+29)
    for x, y in ((22, 111), (27, 105), (27, 116), (69, 120), (76, 106),
                 (95, 101), (83, 105), (85, 100), (110, 111), (74, 129), (68, 128)):
        pic.line("D", x, y, x+1, y-2)
    for x in (100, 126, 152):
        pic.shape("k", x, 94, x+26, 94, x+26, 154, x+22, 154,
                  x+22, 112, x+18, 106, x+14, 104, x+10, 104,
                  x+6, 107, x+3, 113, x+3, 154, x, 154)
        pic.line("V", x, 110, x+3, 105, x+9, 101, x+16, 101, x+22, 105, x+25, 111)
        pic.line("s", x-3, 113, x-3, 141)
        pic.line("w", x-1, 115, x-1, 141)
        pic.stamp(x-5, 111, "kkkkkkkkkkk\nsbbbbbbbVVk\n.kVvvvvvkk\n..sAwwwwk")
    pic.shape("k", 155, 94, 173, 94, 173, 162, 155, 162)
    for y in range(96, 153, 14):
        pic.shape("1", 157, y, 173, y-3, 173, y+9, 157, y+12)
        pic.shape("v", 157, y, 171, y-3, 166, y+1, 161, y+2, 160, y+10, 157, y+12)
        pic.line("2", 157, y, 167, y-2)
        pic.line("s", 156, y+2, 156, y+9)


def shroud(pic):
    # Strands of the winding sheet trail into the broken arch.
    pic.shape("k", 0, 0, 173, 0, 173, 109, 158, 111, 143, 104,
              138, 98, 141, 103, 113, 94, 94, 99, 85, 94, 77, 97,
              61, 93, 26, 90, 0, 101)
    p = pic.shape
    p("t", 173, 3, 160, 7, 138, 28, 163, 19, 171, 13, 165, 16, 173, 9)
    p("T", 173, 2, 158, 8, 151, 15, 162, 8)
    p("t", 173, 19, 154, 26, 137, 43, 107, 53, 134, 51, 161, 33)
    p("T", 173, 19, 160, 24, 149, 37, 135, 46, 155, 38, 164, 25)
    p("a", 171, 21, 161, 26, 157, 31, 164, 25)
    p("T", 168, 31, 163, 39, 139, 52, 157, 48, 147, 48, 165, 40)
    p("t", 173, 34, 170, 45, 154, 53, 140, 54, 159, 57, 173, 50)
    p("t", 172, 49, 158, 53, 132, 56, 144, 74, 173, 107)
    p("T", 173, 49, 158, 54, 141, 55, 152, 59, 166, 71, 157, 58, 168, 54)
    p("T", 172, 79, 159, 68, 167, 80, 152, 75, 172, 95, 168, 85)
    p("k", 172, 70, 165, 64, 157, 62, 164, 67, 173, 81)
    p("t", 158, 91, 147, 78, 123, 80, 138, 85, 144, 96, 143, 86)
    p("T", 138, 89, 128, 83, 112, 90, 102, 90, 111, 93, 128, 86)
    p("t", 132, 46, 113, 46, 101, 51, 84, 48, 76, 52, 82, 50, 93, 55, 114, 50)
    p("T", 127, 40, 113, 41, 96, 48, 104, 43, 92, 45, 108, 38, 118, 41)
    # Distant wisps against the negative space around the blade.
    p("t", 133, 16, 105, 10, 88, 18, 71, 15, 59, 20, 69, 19,
      57, 26, 77, 19, 91, 22, 104, 15)
    p("t", 116, 5, 105, 4, 88, 11, 77, 6, 65, 12, 72, 10, 79, 9, 88, 15)
    p("T", 104, 10, 88, 18, 75, 15, 88, 17)
    p("t", 112, 25, 95, 26, 82, 33, 75, 31, 58, 37, 66, 36,
      54, 44, 75, 34, 84, 36, 98, 29)
    p("T", 65, 34, 48, 36, 39, 43, 18, 49, 36, 41, 47, 34)
    p("t", 28, 63, 23, 50, 47, 36, 27, 51, 37, 50)
    p("t", 102, 74, 87, 87, 80, 86, 67, 92, 79, 83, 90, 82)
    # Barrel vault, three voussoirs and a fluted pier.
    p("1", 0, 0, 53, 0, 35, 7, 21, 18, 12, 35, 12, 73, 0, 73)
    p("v", 0, 0, 34, 0, 22, 6, 12, 16, 2, 34, 0, 42)
    for x, y, u, v in ((24, 0, 32, 9), (9, 9, 23, 17), (2, 24, 15, 29)):
        pic.line("2", x, y-1, u, v-1)
        pic.line("k", x, y, u, v)
    pic.line("2", 10, 35, 19, 18, 34, 6, 50, 0)
    pic.line("2", 11, 45, 11, 63)
    pic.stamp(0, 37, "222222222222222\n111111111111111\nkkkkkkkkkkkkkkk\n11111111111111\nvvvvvvvvvvv11")
    # Far hand, coming out of the smoke behind the looter.
    p("t", 79, 2, 67, 8, 84, 6, 70, 13, 69, 21, 59, 27, 38, 21,
      48, 16, 54, 7, 67, 3, 54, 10, 52, 16)
    p("T", 77, 3, 60, 12, 57, 19, 62, 16, 64, 13)
    p("T", 76, 11, 64, 24, 58, 25, 68, 15, 66, 20)
    p("k", 30, 21, 40, 16, 54, 16, 60, 24, 55, 30, 42, 26, 34, 26)
    pic.shape("b", 35, 18, 54, 15, 58, 21, 54, 26, 46, 21, 35, 20)
    for x in range(35, 55, 5):
        pic.line("V", x, 20, 54, 16)
        pic.line("B", x, 18, 55, 15)
    for x, y, tip in ((38, 19, 25), (44, 18, 30), (49, 19, 39), (53, 21, 48)):
        pic.line("b", x+7, y+1, x, y, tip+2, y+6, tip, y+13)
        pic.line("B", x+6, y, x, y-1, tip+1, y+5, tip, y+9)
        pic.stamp(x-2, y-2, ".BBb\nBFBB\nbbV")
        pic.stamp(tip, y+4, ".BBb\nBbbV\nbbV")
    pic.line("B", 57, 24, 60, 27, 58, 32, 55, 35)
    pic.line("b", 56, 24, 59, 27, 58, 31)
    pic.line("F", 46, 16, 54, 15)
    p("t", 53, 14, 69, 5, 85, 7, 106, 1, 84, 11, 76, 11, 61, 22)
    p("T", 55, 14, 68, 7, 82, 6, 69, 9)
    p("T", 57, 16, 74, 9, 87, 10, 78, 11, 65, 16)
    p("a", 56, 14, 68, 8, 63, 12)
    pic.stamp(51, 12, "......Taa\n...TTaXT\n..TaXTt\n.aXTt\n.TXTt\n..TXTt\n...TXaT\n....TTaTT")
    claw(pic)


def claw(pic):
    # One knuckle at each bend. A dark joint separates the finger bones.
    def finger(points, light):
        for (x, y), (u, v) in zip(points, points[1:]):
            for dy, ink, width in ((0, "k", 7), (0, "b", 4), (-1, "B", 3), (-1, light, 1)):
                pic.pen.line((x, y+dy, u, v+dy), fill=COLORS[ink], width=width)
            pic.stamp(x-2, y-3, ".kkk\nkFFBb\nBFBBbk\nbBBbVk\n.VbVV\n..kk")
        x, y = points[-1]
        pic.stamp(x-5, y-2, """
....BFB
...BFFb
..BFBB
.BFBb
.BFb
bFb
Bb
B
""")

    pic.shape("k", 142, 57, 134, 61, 136, 80, 145, 84, 150, 73)
    pic.line("b", 145, 70, 155, 74)
    pic.line("B", 145, 69, 156, 74)
    pic.line("F", 145, 68, 153, 72)
    pic.line("B", 146, 76, 158, 82)
    pic.line("b", 146, 77, 157, 83)
    pic.shape("V", 129, 59, 142, 59, 148, 66, 143, 74, 133, 71)
    finger([(145, 72), (134, 72), (128, 78), (122, 80)], "B")
    finger([(143, 69), (128, 66), (118, 72), (109, 75)], "F")
    finger([(141, 65), (122, 59), (110, 63), (101, 69)], "F")
    finger([(137, 62), (118, 53), (107, 54), (99, 58)], "J")
    finger([(146, 65), (139, 55), (130, 52)], "F")
    # Splay the metacarpals out of the cuff.
    pic.stamp(130, 58, """
........bbBBb
........kVbFBb
FBb.....kVbBFBb
bBFBb....kbBFBBb
VbBFFBb..kVbBFFBb
kkVbBFFBBbVbBFFFB
BbbVVbBBFFBbbBFFBb
bBFFbbVbbBFFbbbBBB
VbbBFFFBbbVBFBbBBB
kkkVbbBFFFBbVbBBBb
..kkkkVbbBFBbbBFBV
BbbbbkkkkVbBbbBFBV
bBBFFBBBBbbbVbBBBb
VVbbBBBFFFBBbbBFBV
.kkVVVbBBFFBbbBBbV
...kkkVbbbVbbBbbV
""")
    for x, y in ((117, 53), (122, 59), (128, 66), (133, 72)):
        pic.stamp(x-2, y-2, ".kFFb\n.BJFBb\nbBBbV\n.VbVV")
    pic.stamp(143, 64, """
..k1aT
.k1aXXaT
.k1aTXaTTt
k1aXTtTaTTtt
k1aXTTttTaTTtt
.k1aXTTttttTTtt
.k1aXTTtktTttttt
..k1aXTTtkktttttt
..k11aXTTtkkttt
...k11aXTtkkktt
....k1aXTTtkkk
....k1TaXTtkkkk
.....k1TaXTtkk
......k1Tattt
.......k1TTttt
""")


# The shin pieces have the same bindings but different pitches.
def legs(pic):
    p = pic.shape
    p("k", 51, 91, 67, 87, 77, 89, 84, 89, 94, 95, 98, 102, 98, 108, 104, 125,
      109, 128, 117, 129, 120, 133, 119, 136, 99, 142, 95, 138, 91, 126,
      85, 118, 85, 111, 82, 105, 68, 111, 59, 113, 48, 126, 40, 133,
      31, 151, 34, 157, 41, 160, 41, 164, 33, 166, 14, 162, 16, 151,
      23, 137, 25, 129, 29, 122, 34, 120, 36, 112, 42, 100)
    p("s", 53, 96, 62, 103, 56, 111, 45, 127, 37, 132, 28, 127, 36, 121, 38, 112)
    p("d", 50, 100, 54, 105, 49, 114, 40, 121, 37, 118, 40, 112)
    p("D", 47, 105, 49, 109, 46, 114, 39, 118, 41, 112)
    p("d", 56, 104, 54, 111, 48, 118, 42, 120, 51, 111)
    p("D", 40, 121, 45, 121, 37, 125, 35, 130, 30, 127)
    p("s", 66, 94, 80, 90, 87, 92, 94, 98, 96, 106, 94, 111,
      86, 114, 85, 107, 81, 103, 64, 109)
    p("d", 64, 95, 79, 91, 86, 93, 92, 97, 82, 97, 71, 102, 65, 103)
    p("D", 63, 97, 76, 91, 83, 91, 85, 93, 71, 97, 65, 102)
    p("G", 69, 94, 80, 91, 77, 93)
    p("w", 65, 104, 77, 100, 82, 98, 77, 103, 65, 108)
    p("d", 83, 99, 91, 99, 94, 103, 93, 109, 88, 110, 86, 105)
    p("D", 87, 96, 93, 99, 94, 105, 90, 103)
    pic.line("D", 89, 106, 87, 110)
    for n in range(5):
        x, y = 27 - n*2, 126 + n*6
        p("w", x, y, x+12, y+5, x+10, y+11, x+3, y+7, x-2, y+6)
        p("s", x, y, x+12, y+5, x+11, y+7, x+6, y+4, x, y+3)
        pic.line("k", x-2, y+5, x+10, y+10)
        pic.line("d", x+2, y+1, x+5, y+2)
        x, y = 85 + n*3, 113 + n*5
        p("w", x, y, x+9, y-5, x+13, y, x+11, y+4, x+3, y+6)
        p("s", x, y, x+9, y-5, x+11, y-3, x+6, y-2, x+1, y+3)
        pic.line("k", x+3, y+4, x+13, y-1)
        pic.line("d", x+2, y-1, x+5, y-3)
    p("w", 17, 156, 27, 154, 32, 158, 39, 161, 39, 162, 33, 163, 16, 160)
    pic.line("s", 29, 158, 37, 161)
    p("w", 98, 134, 105, 127, 110, 130, 117, 131, 118, 133, 99, 139)
    pic.line("s", 106, 128, 116, 131)
    pic.line("k", 99, 140, 119, 134)


TORSO = """
...........kkkkkkk.............kkk
........kkkddDdddskkk........kksdDk
......kkdDDDDDDdddddskk...kkksdDDdk
....kkdDGGGGGGDDDDdddddskksddDDDddk
..kkdDDDDDDDDDDDDDDDdddsddDDGGDDdsk
.ksdDDDDDDDDDDDDddddddsddDGGGDDddsk
kssdddddDDDddddddddssssdDDDDDDddsdk
kwwssssddddddddsssswwwsdDDDDddddssk
.kwwwwssssssssswwwwssssdddddddsswdk
..kswwwwwwwwwwwwssddsswwsssssswwsdk
..ksdswwwwwssddDDDDDDdswwwwwwwssdsk
...ksdsswwsdDDGGGDDDDdssdDDDDDddssk
...kwdddswdDDDDDDDDdddwsddDDDDdsswk
....kwssswssdddddddssswssdddsswwwwk
.....kwswwwsssssssswwwwwsssssswdDsk
......kwsswwwwwwwwssdDdswwwwwsdDDdk
.......kwsdsswwssdDDDDDDswsdDDDDddk
.......kwwsdDdsddDDGGDDdswdDDDDddsk
........kwssddsddDDDDddsswddddsswsk
........kwwssswssddddssswwwsswwssdk
.........kwswwwwwwsswwwsssswwsdDDdk
.........kwsssswwsdDDDdddswsdDDddsk
.........kwsddssdDDDDDDDdswdddsswwk
.........kwwsdswdddddssssswwwwssdsk
.........kwwsswwwwsswwssdddswsdDDdk
........kwwwssssswwwsdDDDDDdswddssk
.......kwssdDdswwssdDDDDddsswwswwk
......kwwssssswwsddddsssswwwwwwwwk
......kwwwsswwwwwsssswwwwwwwwwwwk
"""

LOOTER = """
.............kkkkkkkk
...........kk1111vvvkkk
.........kk122111kkkv11kk
.......kk111kkk11111kkk1k
.....kk1vkkk111kkkkkksdkkk
..kkk1vkkk1vkkkkkksdDDDdsk
kk111kkk11kkkkkkkssdDGGDDdk
..k1kkk1kkk11kkkssddsssswsk
...kkk1kkk1kkkksdswwkkkkkkk
..k11kkk11kkkksdssskkJIksDk
kk1vkkk11kkkkkkksdssdddDdDDk
..kkk11kkkkkssksdwsdDDDdsdDGk
...kk1kkkkksDdskswsdDDdswwssk
..k1kkk1kkkdsdskswssddssdDdk
kk1kkk1kkkkswdddswsdsswwwwsk
...kk1kkkkkkswwssswssddDDdsk
...k1kkk1kkkwdswsdsswwwssdDdk
..kkk11kkkkwsddswssdddDDDddsk
.k1kkkkkkkwsdDDdsswwwwsswwkk
kkkkk1kkksddDDDddswwkkkkkk
..kk1kkksdddDdddddsswsk
..kkkkksddddddssssddssk
"""


def hero(pic, frame):
    legs(pic)
    # Left forearm and clenched fist.
    pic.shape("k", 38, 66, 30, 68, 19, 84, 18, 88, 13, 96, 13, 108,
              21, 112, 25, 105, 27, 97, 31, 92, 39, 88, 48, 73)
    pic.shape("s", 34, 68, 21, 84, 19, 92, 16, 97, 25, 99, 32, 88, 37, 86, 44, 71)
    pic.shape("d", 34, 69, 27, 77, 23, 84, 23, 88, 28, 88, 35, 80, 37, 72)
    pic.shape("D", 34, 71, 27, 78, 25, 85, 29, 83)
    pic.shape("D", 21, 88, 23, 90, 29, 89, 25, 94, 17, 96)
    pic.stamp(12, 94, """
....kkk
...kJJGGGkk
...kDDsddDGkk
...ksswwwssDGk
..kkswVVVkwssk
..kGbV11vvkkk
..kDv1211vkk
..ksv111vkk
.kkkvvvvkkk
.kGdkkkvvk
.kDswwkkk
kGGGGddsk
kdsssdDGk
kddDddsskk
kdDDDDDdsk
kdDGDGGDdsk
ksdDDdddDdk
ksdssdsdsdk
kssdsdsdsdk
.kssdsdsssk
..kwsssskk
....kkkk
""")
    pic.line("s", 21, 91, 24, 87, 30, 90)
    pic.line("d", 26, 83, 28, 79, 32, 76)
    pic.line("D", 25, 87, 30, 83, 33, 76)
    pic.line("w", 30, 87, 34, 81, 35, 78)
    pic.stamp(32, 62, TORSO)
    sword_arm(pic, frame)
    pic.stamp(29, 41, LOOTER)
    pic.stamp(37, 43, "....1111221\n..1211vk\n.11k")
    pic.stamp(45, 54, "D\nJ\nd")
    cape(pic)
    belt(pic)


def sword_arm(pic, frame):
    p = pic.shape
    p("k", 56, 61, 58, 55, 66, 51, 72, 49, 77, 43, 82, 39,
      91, 43, 89, 49, 85, 54, 80, 57, 78, 64, 69, 72, 64, 73)
    p("s", 58, 62, 59, 56, 68, 52, 72, 50, 79, 43, 87, 47, 86, 51,
      79, 56, 77, 62, 69, 70, 65, 72)
    p("d", 58, 64, 60, 57, 69, 52, 74, 52, 74, 56, 70, 58, 66, 65, 60, 67)
    p("D", 59, 62, 62, 56, 70, 53, 65, 57, 63, 61)
    p("d", 67, 65, 71, 58, 76, 57, 74, 62, 67, 68)
    p("D", 70, 59, 74, 56, 72, 60)
    p("w", 57, 64, 62, 65, 68, 59, 63, 66, 58, 68)
    pic.stamp(71, 42, """
........kGGGkk
.......kGdssDGkk
......kGdw11sdGk
......ksv1221wdDk
.....kkv1211vvksk
....kGkv111vvkkk
...kDGkkvvvvkk
..kDsDGk1vvkk
.kGdwsDGkkvk
kGdsswsDGkkk
kswwsswsDGk
...kwwswsk
.......kk
""")
    # Wide double-edged blade, with a bright edge on the left.
    p("k", 84, 36, 102, 7, 113, 1, 110, 14, 92, 42)
    p("3", 86, 35, 103, 8, 111, 3, 108, 14, 91, 41)
    p("4", 86, 35, 103, 8, 111, 3, 89, 38)
    p("2", 89, 38, 111, 3, 107, 13, 91, 39)
    pic.line("I", 86, 35, 103, 8, 111, 3)
    pic.line("I", 92, 40, 108, 14)
    pic.line("3", 89, 37, 108, 7)
    pic.stamp(75, 29, """
...kkk
..kJGdk
..kGDdk
...ksGDkk
....ksdGGkk
.....ksdDGGkk
.....kkksdDJGkk
....kssdDdsdGJGkk
...kddDsDDdkGJJGDkk
..kdDGGDdsDskGGdDGGkk
..kDdsdsDDdsksDsksdJGk
.ksDGGDdsDdk.kssk.ksDk
.ksdsdsDDdsk..kk..kDGk
.ksDGDdsDdk.......kkk
.kwssDDdssk
kGdwwssssk
JGDDswwwk
kDdsdsk
.kGGdk
.kJDsk
..kkk
""")
    # A quiet beat between the two sizes of glint on the blade.
    if frame == 0:
        pic.stamp(94, 10, """
.....I
.....I
.....I
.....4
....4I4
...4III4
III4III4III
...4III4
....4I4
.....4
.....I
.....I
.....I
""")
    elif frame != 2:
        pic.stamp(96, 13, "...I\n...4\n..4I4\nI4III4I\n..4I4\n...4\n...I")


def cape(pic):
    p = pic.shape
    p("k", 0, 60, 7, 59, 25, 67, 40, 64, 48, 69, 35, 77, 15, 87,
      6, 100, 0, 107, 0, 89, 10, 78, 0, 81)
    p("r", 0, 62, 9, 61, 21, 67, 35, 66, 44, 68, 22, 76,
      12, 86, 2, 95, 10, 83, 16, 75, 0, 79)
    p("R", 0, 63, 8, 61, 23, 68, 32, 68, 22, 71, 6, 65, 0, 68)
    p("R", 38, 68, 14, 76, 0, 89, 0, 97, 16, 80)
    p("p", 11, 78, 17, 74, 29, 71, 17, 76)
    p("w", 25, 69, 11, 69, 6, 71, 0, 71, 10, 66)
    p("r", 0, 108, 8, 95, 13, 92, 7, 101)
    p("k", 23, 112, 33, 88, 42, 84, 46, 94, 29, 110, 31, 106)
    p("r", 23, 110, 41, 85, 44, 92, 33, 99, 35, 95)
    pic.line("R", 27, 105, 40, 91)
    pic.line("k", 44, 68, 61, 60)
    pic.line("w", 44, 69, 61, 61)
    pic.line("k", 44, 70, 61, 62)
    for x, y in ((39, 64), (56, 57)):
        pic.stamp(x, y, """
..kkkkk
.kDGGGDk
kDGJJJGdk
kGJsddGsk
kGdsGsDsk
kDdsssDsk
.ksdddsk
..ksssk
...kkk
""")


def belt(pic):
    pic.shape("k", 37, 93, 67, 85, 72, 91, 68, 98, 68, 109, 63, 105,
              59, 113, 55, 112, 50, 121, 47, 111, 44, 114, 45, 106, 34, 111)
    pic.shape("s", 64, 96, 73, 92, 77, 95, 78, 102, 67, 107, 62, 107)
    pic.shape("d", 64, 97, 74, 93, 66, 100, 64, 103)
    pic.line("D", 67, 95, 72, 93)
    pic.shape("d", 66, 104, 76, 98, 84, 99, 77, 100)
    pic.line("w", 62, 106, 76, 100)
    pic.line("k", 69, 92, 65, 98, 68, 105)
    pic.stamp(34, 86, """
............................kkkkk
.....................kkkkkkkssssk
.................kkkkssssdDssswkk
.............kkkkssdDsswwwwwwkk
........kkkkksdDsswwwwwwwkkkkkk
......kkssssdsswwwwwwkkkkkbFFBbkk
.....ksddsswwwwwwkkkkbbFFFBBbkk
....kswwwwwwwkkkkbBBFFBbbVVbk
....kwwwwkkkbbBFFFbbVVkVVVbVk
....kkkkkbbFFFBBBBbVVBVBVVBbk
....kkbBBBFBBbVVVbVVBVFFVbFBk
...kbBFBBbbVVBVBBVbBFbFBbBFBk
...kFFBbVVBVbFbFbVBFFbFBbBFbV
..kFBBbVbBbVFFbFbBFFbBBbVBFVb
.kFBVbbBFBbBFFBBbBFBbFBbVbB.V
kFbVbBFBbVbFBFFBBFFbBFbV.bb
.b.bBbbV.bFFBFFBBFBVBbV..b
..BBV..V.bFBbFBbBFbVbV
.bV.....bFBBbFBbBbV.b
........BFbVbFbbBb
.......bBbV.BFbBbV
.......Bb..bFBBbV
......bV...bFBbV
...........BFbV
...........BbV
...........bV
...........V
""")
    pic.stamp(55, 84, """
...kkkkkk
..kGJJJGDk
.kGJdddDGdk
.kGdwwssdGk
kJGdwDGssDdk
kGdsdGGdsDdk
kGdswDDssdsk
kdDdswwsdDsk
.ksDGddGDsk
.kwsdDDdssk
..kwsssswk
...kkkkkk
""")


def hoard(pic):
    p = pic.shape
    p("k", 0, 144, 16, 143, 33, 149, 42, 155, 55, 140, 66, 138, 72, 133, 90, 139,
      124, 128, 147, 130, 151, 139, 173, 127, 173, 173, 0, 173)
    for x, y in ((-6, 145), (7, 163), (39, 154), (53, 143), (68, 137),
                 (77, 157), (133, 134), (148, 153), (157, 136), (159, 166)):
        p("1", x, y+6, x+8, y, x+18, y, x+24, y+6, x+17, y+10, x+13, y+18, x+4, y+15)
        p("2", x, y+6, x+8, y, x+18, y, x+12, y+2, x+9, y+6, x+4, y+5)
        p("v", x+4, y+10, x+9, y+8, x+7, y+14, x+11, y+13, x+10, y+16)
        pic.line("s", x+10, y, x+14, y)
    # A bronze-bound chest, the lid broken off its hinges.
    p("k", 72, 140, 128, 121, 142, 128, 149, 159, 92, 168, 75, 156)
    p("w", 74, 142, 128, 124, 140, 130, 146, 156, 92, 164, 79, 158)
    p("k", 81, 152, 134, 135, 123, 150, 88, 161)
    for x, y in ((76, 141), (86, 138), (110, 130), (125, 125)):
        p("s", x, y, x+4, y-1, x+8, y+12, x+4, y+13)
        pic.line("D", x, y, x+4, y+12)
        pic.line("G", x, y, x+4, y-1)
        pic.stamp(x+3, y+6, "Gd\nsw")
    pic.line("s", 90, 144, 123, 133)
    pic.line("b", 90, 145, 123, 134)
    pic.line("D", 78, 141, 128, 124, 140, 130)
    pic.line("D", 120, 139, 130, 136)
    pic.line("d", 131, 137, 140, 130, 145, 155)
    pic.line("s", 83, 152, 132, 136, 136, 153)
    for y, start, end in ((152, 112, 133), (156, 94, 134), (159, 88, 140),
                          (163, 47, 127), (167, 40, 121), (171, 33, 140), (172, 2, 30)):
        for x in range(start, end, 8):
            pic.stamp(x, y-(x//4 % 3), "..kGGGdk\n.kGJDDdsk\nksddssswk\n.wwwwwwk")
    pic.stamp(-3, 151, SKULL)
    pic.stamp(70, 155, SKULL, flip=True)
    pic.stamp(132, 150, SKULL)
    pic.line("b", 139, 151, 142, 154, 140, 154, 141, 156)
    pic.stamp(50, 163, "kdk\ndGdk\nGssdk\nDdsGdk\n.Gdsdd\n..sDGsk")
    pic.stamp(116, 140, "GJJGGGGd\nDGdddDDd\nDdswwsds\n.Dskksd\n.GDssdD\n.sDGGds")
    for x, y in ((98, 151), (103, 149), (77, 164), (116, 162), (67, 169)):
        pic.stamp(x, y, "..GJJGDd\n.GGGDdss\n.GGDDds\n..ddss")
    pic.stamp(89, 160, "..DDGGDD.\n.DdRppRsD\nDGRGJpRrdD\ndsRppRrrsD\n.sDRrrrsD\n..sdDDds")

SKULL = """
.......kkkkkkkk
.....kkBFFFFFFBkk
...kkBFFJJJFFFFBBk
..kBFFFJJFFFFFBBBbk
.kBFFFFFFFFFFBBBbbVk
.kBBBBFFFFFFBBBbbbVk
kBbbbBBBBBBbbbbbVVVk
kVkkkVbBBbVkkkkVbVk
kVkkkkVBbVkkkkkkVVk
kBkkkkbFbVkkkkkkVbVk
kBbVVBFVFbVkkkkVbBBk
.kbBFBVkVFFbbbbBBBbk
.kbBBkkkVbBFFBBbVVk
..kkBbkVbBFBbVkkVk
..kBFFBBBFBbVkkVk
..kFbFBFFBBVkkVk
..kBbBbFbBVkkVk
...kVbkVkkkVbVk
...kkkkkVbbBbk
..kBBbBbBBFbk
...kBFFBBBbk
....kkkkkkk
"""

# The road to the barrows ---------------------------------------------------

RAVEN = """
..kkkk
.kDkkkk
kkkkkkkk
..kkkkkkk
...kkkkkkk
....kkkkkkkk
.....kkkkkkkk
.....k.k...kkk
....kk.kk
"""

STONE = """
....kkk
...kBbbk
..kBB21k
..kB2211k
.kB22111k
.kB2v211k
.kBv2211k
.kv2221vk
.k22221vk
kb2221vvk
kb2111vvk
k2211vvvk
k2211vvvk
k211vvvvk
k11vvvvvk
k1vvvvvvk
kvvvvvvvk
"""


def moor(frame=0):
    pic = Picture(320, 124, "1")
    p = pic.shape
    # Broken banks of cloud. Narrow bands of checkerboard soften the
    # horizon. No dithering on the silhouettes or on the torch.
    for y, shade, ink in ((12, "1", "V"), (24, "V", "A"), (37, "A", "s"), (49, "s", "d")):
        pic.pen.rectangle((0, y, 319, 89), fill=COLORS[ink])
        for j in range(3):
            for x in range(j % 2, 320, 2):
                pic.dot(shade, x, y+j)
    pic.pen.ellipse((106, 6, 148, 48), fill=COLORS["D"])
    pic.pen.ellipse((109, 8, 146, 45), fill=COLORS["G"])
    pic.shape("J", 113, 24, 114, 18, 119, 13, 126, 11, 120, 14)
    pic.shape("D", 128, 41, 136, 35, 136, 39, 144, 30, 141, 38, 135, 42)
    for x, y, ink in ((0, 3, "v"), (72, 0, "1"), (150, 6, "v"), (206, 12, "1"),
                      (-18, 21, "1"), (23, 28, "V"), (121, 21, "V"),
                      (77, 36, "A"), (178, 30, "V"), (262, 27, "v")):
        p(ink, x, y+5, x+23, y+4, x+32, y+1, x+45, y+1, x+51, y-2, x+59, y,
          x+64, y+3, x+85, y+5, x+63, y+5, x+46, y+7, x+12, y+7,
          x+26, y+6)
        pic.line(ink, x+6, y+9, x+24, y+9)
    # The far pass and the ruined watchtower behind it.
    p("A", 0, 37, 27, 45, 50, 39, 70, 50, 90, 43, 107, 54, 118, 51, 123, 53,
      135, 48, 147, 51, 170, 35, 188, 50, 208, 43, 230, 52, 230, 80, 0, 80)
    p("V", 0, 34, 30, 46, 42, 44, 75, 58, 95, 55, 127, 66, 144, 54, 153, 55,
      169, 40, 174, 47, 171, 45, 187, 56, 211, 48, 240, 56, 240, 92, 0, 92)
    p("1", 0, 59, 34, 48, 69, 65, 98, 70, 119, 64, 148, 61, 157, 56, 177, 64,
      203, 54, 237, 65, 237, 100, 0, 100)
    pic.stamp(119, 41, """
        ......1
        ......11.1
        ...1.11111
        ...1111111
        ...111s111
        ...1111111..1
        1..11111.1.11
        11.1111111111
        11.1111111111
        11111111111111.1
        1111111111111111
        1111111111111111
        11111111111111111
        11111111111111111
        111111111111111111
        111111111111111111
        111111111111111111
        111111111111111111
        111111111111111111
        111111111111111111
        111111111111111111
    """)
    p("1", 93, 72, 119, 56, 131, 53, 146, 61, 162, 68)
    for x, y in ((146, 35), (156, 29), (161, 34), (215, 15)):
        pic.stamp(x, y, "kk....kk\n..k..k\n...kk")
    # Pools of mist cut into the distant slopes.
    for x, y in ((60, 67), (81, 70), (121, 69), (138, 72), (158, 66)):
        p("2", x, y, x+22, y-2, x+17, y-1, x+49, y, x+10, y+1)
    p("v", 0, 62, 65, 70, 104, 79, 133, 74, 160, 76, 182, 68, 238, 62,
      319, 62, 319, 123, 0, 123)
    for x, y in ((14, 70), (31, 72), (72, 72), (94, 77), (102, 80), (159, 76)):
        pic.stamp(x, y-7, "...v\n...v\n..vvv\n.vvvvv\n..vvv\n.vvvvv\nvvvvvvv\n...v")
    # The camp fires are single, warm pinpricks across the valley.
    for x, y in ((96, 84), (105, 83), (108, 84), (113, 83), (121, 82)):
        pic.stamp(x, y, ".s\nsDsk\nwsw")
    pic.stamp(101, 80, "p\n.D\n.Dp\nDGp\nsDss")
    tomb(pic, frame)
    traveller(pic, frame)
    return pic


def tomb(pic, frame):
    p = pic.shape
    # Crown of upright stones.
    for x, y in ((165, 52), (189, 39), (210, 26), (229, 24), (252, 19), (283, 17), (300, 30)):
        pic.stamp(x, y, STONE)
    pic.stamp(249, 11, RAVEN)
    pic.stamp(288, 9, RAVEN, True)
    p("k", 96, 93, 136, 79, 152, 74, 181, 56, 196, 49, 224, 36,
      251, 31, 279, 29, 292, 32, 319, 44, 319, 123, 96, 123)
    p("w", 148, 77, 178, 60, 201, 49, 228, 37, 258, 32, 282, 32, 319, 46,
      319, 55, 282, 40, 246, 40, 201, 54, 184, 65)
    pic.line("d", 155, 73, 193, 52, 226, 37, 250, 32, 280, 30, 297, 35)
    p("V", 97, 94, 142, 80, 186, 72, 221, 55, 211, 67, 191, 74, 202, 74,
      175, 83, 189, 83, 136, 95)
    pic.line("A", 138, 83, 184, 73, 210, 61)
    p("1", 307, 52, 319, 57, 319, 83, 311, 78, 312, 68)
    # Cold light between the posts.
    p("t", 232, 90, 237, 76, 246, 77, 248, 59, 252, 75, 257, 65, 260, 74,
      265, 52, 266, 70, 269, 65, 271, 78, 291, 80, 319, 94, 274, 99)
    p("T", 221, 90, 242, 81, 251, 82, 253, 71, 255, 82, 258, 74, 259, 81,
      264, 66, 264, 78, 270, 75, 276, 84, 294, 90, 268, 94)
    p("a", 220, 92, 246, 84, 255, 85, 257, 78, 260, 84, 264, 74, 265, 82,
      273, 81, 284, 87, 259, 91)
    p("X", 238, 89, 254, 86, 260, 87, 264, 83, 265, 86, 278, 85, 261, 89)
    pic.line("Y", 252, 88, 269, 86)
    for x in (255, 259, 263, 266):
        height = (8, 11, 6, 9)[(frame + x) % 4]
        pic.line("a", x, 84, x+1, 84-height)
        pic.line("X", x, 85, x, 85-height//2)
    for x, y in ((250, 72), (254, 62), (259, 68), (264, 57), (268, 75), (263, 79)):
        pic.dot("X", x, y - (frame + x) % 4)
    for x, y in ((216, 50), (267, 48)):
        p("k", x, y+36, x+5, y, x+22, y, x+27, y+35)
        p("1", x+2, y+35, x+6, y+1, x+15, y+1, x+13, y+35)
        p("2", x+3, y+31, x+6, y+3, x+11, y+1, x+7, y+10, x+8, y+13)
        p("v", x+15, y+34, x+18, y+2, x+22, y+6, x+25, y+34)
        pic.line("B", x+2, y+29, x+6, y+5, x+9, y+2)
        pic.line("k", x+13, y+10, x+8, y+17, x+11, y+16, x+6, y+24)
    pic.line("a", 244, 83, 242, 72, 243, 81, 243, 74)
    pic.line("a", 270, 80, 271, 68, 270, 73)
    p("k", 216, 52, 218, 45, 229, 39, 282, 36, 293, 41, 294, 49)
    p("1", 217, 51, 220, 45, 229, 40, 280, 37, 289, 41, 284, 48)
    p("2", 217, 51, 220, 45, 230, 40, 280, 37, 233, 43, 226, 49)
    pic.line("B", 220, 45, 229, 40, 256, 39)
    pic.line("k", 242, 40, 239, 45, 236, 46, 233, 50)
    pic.stamp(245, 42, "a..a\n.a.a\n..aX\n...a\n..a.a\n.a...a")
    pic.stamp(257, 41, "a.a.a\na.a.a\n.aaa\n..X\n..a\n..a\n..a")
    pic.stamp(270, 40, "..a\n.a.a\na...a\n.a.X\n..a\n.a.a\na...a")
    # The track curls round a bluff and vanishes under the lintel.
    p("1", 80, 109, 121, 92, 178, 88, 222, 81, 255, 86, 319, 81, 319, 123, 80, 123)
    p("2", 83, 123, 146, 102, 175, 94, 202, 92, 136, 111, 121, 123)
    p("k", 103, 109, 165, 94, 219, 86, 233, 88, 185, 96, 153, 105, 117, 121, 110, 123)
    p("T", 190, 102, 236, 90, 280, 85, 252, 92)
    p("a", 231, 93, 248, 88, 271, 87, 249, 91)
    p("b", 167, 123, 191, 116, 161, 109, 165, 105, 198, 98, 239, 92, 220, 96,
      185, 105, 177, 108, 213, 114, 217, 118, 204, 123)
    pic.line("D", 168, 123, 193, 116, 163, 109, 166, 105, 196, 99)
    pic.line("B", 191, 123, 208, 117, 170, 108, 205, 98)
    p("k", 211, 123, 246, 105, 254, 104, 293, 90, 319, 85, 319, 123)
    p("T", 255, 106, 284, 94, 314, 88, 288, 96)
    p("v", 264, 114, 296, 101, 319, 95, 319, 113, 310, 110, 295, 114, 301, 108)
    for x, y in ((132, 82), (154, 68), (192, 65), (207, 72), (294, 73)):
        pic.stamp(x, y, STONE)
    for x, y in ((117, 101), (121, 102), (141, 97), (158, 86), (168, 84), (211, 84),
                 (283, 93), (310, 88), (236, 111), (249, 105), (229, 113)):
        pic.stamp(x, y-5, "k..k\nk..k..k\n.k.k.k\n.kkkk\n..kkk\n..kkk")


def traveller(pic, frame):
    p = pic.shape
    # The outcrop and its broken ledges.
    p("k", 0, 89, 15, 97, 32, 99, 46, 109, 61, 104, 69, 97, 88, 96,
      100, 103, 105, 113, 121, 112, 137, 123, 0, 123)
    for x, y in ((-12, 95), (6, 105), (27, 109), (56, 103), (70, 97), (86, 109), (106, 115)):
        p("v", x-4, y+10, x, y, x+13, y, x+24, y+12, x+16, y+8, x+6, y+19)
        p("1", x, y, x+15, y, x+22, y+6, x+12, y+4, x+4, y+12, x+6, y+6, x-3, y+8)
        pic.line("b", x, y, x+15, y, x+20, y+4)
        pic.line("2", x+2, y+2, x+9, y+1)
    # Back foot on the ledge, front foot one step up.
    p("k", 47, 59, 64, 59, 80, 68, 84, 72, 81, 92, 88, 95, 88, 97,
      72, 98, 71, 92, 71, 75, 58, 72, 46, 90, 38, 104, 43, 107, 42, 110,
      27, 110, 30, 101, 34, 89, 37, 82)
    p("s", 61, 64, 69, 64, 80, 70, 82, 74, 80, 79, 74, 79, 73, 73, 64, 71)
    p("d", 62, 63, 67, 63, 78, 70, 69, 68, 65, 68)
    p("D", 78, 70, 81, 72, 81, 76)
    p("s", 48, 71, 54, 72, 43, 88, 37, 85)
    pic.line("d", 52, 74, 42, 88)
    for j in range(4):
        x, y = 36-j*2, 87+j*5
        p("w", x, y, x+7, y+3, x+5, y+7, x-1, y+4)
        pic.line("s", x+3, y+1, x+7, y+3)
        pic.stamp(73, 80+j*4, "wwwssssd\nwwwwwwws\nwwwwwww")
    pic.line("d", 79, 91, 85, 95)
    pic.line("s", 35, 104, 40, 107)
    p("v", 45, 54, 64, 56, 62, 66, 54, 79, 52, 74, 45, 80)
    for x, y in ((65, 63), (61, 61), (56, 63)):
        pic.line("B", x, y, x-8, y+12)
        pic.line("b", x+1, y, x-7, y+11)
    # The near shoulder catches the torchlight.
    p("k", 37, 42, 55, 37, 68, 39, 78, 42, 81, 33, 89, 35, 86, 46,
      82, 51, 70, 53, 65, 62, 46, 68)
    p("w", 42, 47, 61, 39, 68, 44, 63, 57, 57, 61, 41, 58)
    p("s", 58, 40, 67, 40, 74, 43, 81, 43, 85, 40, 84, 47, 79, 49, 71, 47, 64, 52)
    p("d", 65, 44, 68, 40, 73, 43, 69, 47, 65, 48)
    p("D", 65, 43, 68, 40, 72, 42, 69, 42)
    p("d", 72, 45, 77, 43, 81, 44, 79, 47, 74, 47)
    pic.line("D", 75, 43, 80, 43)
    pic.stamp(78, 32, """
        ...kkkkkkkk
        ...kdsddDdk
        ..kdDDDDdsk
        ..kdsdsddsk
        ..kssssdsk
        ..kGGDDGdk
        ..kwVvkwk
        .kGk1Vkwk
        .kDdkVksk
        .ksDDGdsk
        kDdksssk
    """)
    pic.stamp(81, 11, FLAME[frame])
    pic.stamp(81, 24, TORCH)
    pic.line("p", 80-frame, 19-frame, 79-frame, 17-frame)
    pic.dot("G", 84-frame, 9-frame)
    pic.dot("D", 90, 12-frame)
    pic.line("k", 64, 58, 72, 62)
    pic.line("D", 64, 59, 72, 63)
    pic.stamp(67, 51, "...G\n..GD\n..s\n.s\n.s\ns\ns")
    pic.stamp(53, 55, "..........Ddk\n.......ddssdG\n....ssswGwww\n.ssdwwwwwww\nswGwwwwssdd\nwwwwsssb")
    # Ragged travelling cloak caught by the wind.
    p("k", 53, 38, 65, 40, 57, 49, 47, 67, 38, 75, 28, 79, 19, 92,
      19, 82, 9, 87, 17, 74, 0, 79, 0, 61, 11, 51, 3, 52, 19, 41, 35, 44)
    p("r", 61, 41, 50, 58, 33, 73, 36, 68, 20, 84, 23, 74, 12, 79,
      28, 61, 14, 66, 0, 75, 8, 63, 4, 64, 25, 50, 42, 50)
    p("R", 60, 41, 54, 47, 39, 52, 21, 51, 11, 58, 18, 49, 8, 50, 21, 42, 36, 45)
    p("p", 61, 41, 49, 44, 38, 50, 49, 42)
    p("w", 32, 51, 19, 48, 12, 49, 20, 45)
    p("w", 46, 53, 25, 62, 10, 64, 21, 58)
    p("R", 47, 56, 37, 62, 23, 74, 28, 66)
    p("R", 50, 55, 42, 67, 32, 72)
    p("r", 20, 50, 11, 51, 1, 57, 10, 48, 16, 46)
    pic.stamp(39, 40, SATCHEL)
    pic.stamp(34, 22, HAIR)
    pic.line("k", 30, 34, 40, 35, 48, 31)
    pic.line("1", 34, 32, 42, 32, 53, 26)
    pic.line("k", 26, 36, 34, 36, 40, 34)
    pic.stamp(59, 28, "kkdsdk\nkksddk\nkkkksk\nkskJsk\nksddDdk\nsddssdk\nsdswsk\nswssd")
    pic.stamp(67, 45, "Dds\ndsw\n.s\nw")
    pic.line("w", 75, 43, 73, 46, 70, 47)
    pic.line("d", 75, 72, 80, 74)
    pic.line("d", 74, 69, 78, 71)
    pic.stamp(75, 78, "kkkwwwkk\nssdddssd\nwwwwwwwk")
    pic.line("w", 54, 72, 49, 80, 43, 84)
    pic.line("d", 47, 77, 44, 80)


HAIR = """
....................kkkkkk
.................kkk1111vvkkk
...............kkk111kkkkkkkDk
.............kk111kkkvvvvkkkdk
............kk11kkk111kkkkskdDk
..........kkk1kk111kkk11kkkkdsdk
.......kkkk11kk11kkk11kkkksksskk
.....kkk11kk111kk111kkkkkkskkksk
...kk11kkkk11kkk11kkkkk11kkkksdk
..k1kkkkk11kkk11kkkkk11kkkkksdDk
.k....kk11kk11kkkkk11kkkkksksdDDk
....kk11kkk1kkkkk11kkkkkkskksdddk
..kk11kk11kkkkk11kkkkkkskkksdssk
kkkkkkk1kkkkk11kkkkkkskkkksddDdk
..kkk1kkkkk11kkkkkkkskkkksdsssk
.kk1kkkkkkk1kkkkkkkskkkksdssk
kkk.....kk1kkkkkkkskkksddssk
k.....kk1kkkkkkkkkkkssddssk
....kk111kkk....kkkssddssk
..kkkkkk......kkk
"""

SATCHEL = """
....kkkkskkskkkkk
..kkdsswGdwsddDDdkk
.kdswwwsGdwwsssdDGGk
kswwwwksGdwwwwsdDsdsk
kswwwwwsGdwvwwsdssDsk
kwwwwwksGdwvwksdsGdsk
kwwwwwksGdwwwwsdsssdk
.kkkkkksGskkkkksddsk
.kssssksGsssssskkkk
.kkkkkkkkkkkkkkkkk
ksdssswsssdssswssk
ksswwwwwwwswwwwssk
kwGwwwwwwwGwwwwsk
kGGDsssswGGDssssk
kwdsswwwswdswwsk
kwwwwwwwwwwwwsk
.kkkkkkkkkkkkk
"""

FLAME = ("""
...p
....p
....Rp
....Rp...p
...pRp...p
..pRDpp.pp
..pDDGp.pRp
.pRDGGDpDRp
.pDGJJDDDDp
pRDGJJJGDDp
pDDGJIJJGDp
.pGJIIIJGp
.pDGJIJGGp
..pDGJGDp
""", """
.
..p
..Rp
...Rp..p
...pRp
..pDDRp.p
..pDGDRppp
..pDGGRDRp
.pDGJJGDDp
.pGJJIJJGDp
pDGJIIJJGp
.pDGJJJGGp
..pDGJGDp
""", """
.
.
.p
..p
..Rp...p
.pDRp.pp
pDDRGpDRp
.pDGGGDpRp
.pDGJJGDRp
.pDGJIJGGp
.pGJIJJGDp
.pDGJIGGp
..pDGJGDp
""", """
......p
.....p
....Rp
...pRp
...ppDp.p
..pDRDp.pp
...pDGpDRp
..pDGJGDRp
.pDGJJJGDRp
.pGJJIJGGDp
pDGJIJJJGp
.pDGJIGGDp
..pDGJGDp
""")

TORCH = """
..kDDGDdk
.kkkDGDkkk
..kGGGGGk
...ksssk
...ksdsk
...ksssk
...ksdsk
...ksssk
"""

# Lettering ---------------------------------------------------------------
# Each letter is cut from a solid outline. Keep the hollow of the O angular
# and let the feet of the A extend under its neighbours.

def cut_letter(pen, letter, x, y):
    def cut(*xy, hole=False):
        pen.polygon([(x+i, y+j) for i, j in zip(xy[::2], xy[1::2])],
                        fill=0 if hole else 1)

    if letter == "D":
        cut(0, 0, 10, 0, 16, 2, 20, 6, 20, 11, 16, 15, 10, 17, 4, 17,
            0, 19, 2, 14, 2, 4)
        cut(7, 3, 10, 3, 14, 5, 15, 7, 15, 10, 13, 13, 10, 14, 7, 14, hole=True)
    elif letter == "U":
        cut(0, 0, 8, 0, 6, 3, 6, 12, 8, 14, 12, 14, 14, 12, 14, 3,
            12, 0, 20, 0, 18, 3, 18, 13, 16, 15, 10, 18, 4, 15, 2, 13, 2, 3)
    elif letter == "N":
        cut(0, 0, 6, -1, 8, 2, 16, 10, 16, 4, 14, 1, 21, -1,
            19, 4, 19, 15, 21, 17, 16, 19, 14, 16, 5, 7, 5, 13,
            7, 16, 0, 18, 2, 14, 2, 4)
    elif letter == "G":
        cut(20, 0, 18, 5, 14, 3, 10, 3, 6, 6, 5, 9, 7, 12, 11, 14, 14, 14,
            14, 11, 10, 11, 13, 8, 21, 8, 19, 11, 19, 15, 12, 19, 13, 17,
            8, 17, 3, 14, 0, 10, 0, 7, 4, 3, 10, 0)
    elif letter == "E":
        cut(0, 0, 18, 0, 15, 5, 14, 3, 7, 3, 7, 7, 17, 6, 14, 10,
            7, 10, 7, 14, 15, 14, 18, 12, 15, 18, 14, 17, 4, 17,
            0, 19, 2, 15, 2, 4)
    elif letter == "O":
        cut(11, -1, 18, 2, 22, 6, 22, 11, 18, 15, 11, 18, 4, 15,
            0, 11, 0, 6, 4, 2)
        cut(11, 3, 15, 5, 17, 7, 17, 10, 15, 12, 11, 14, 7, 12, 5, 10,
            5, 7, 7, 5, hole=True)
    elif letter == "B":
        cut(0, 0, 19, 0, 25, 2, 27, 5, 26, 8, 22, 11, 28, 14, 29, 17, 26, 21,
            18, 24, 6, 24, 0, 27, 3, 20, 3, 5)
        cut(10, 4, 17, 4, 20, 5, 20, 7, 15, 10, 10, 10, hole=True)
        cut(10, 14, 17, 14, 21, 16, 21, 18, 17, 20, 10, 20, hole=True)
    elif letter == "L":
        cut(0, 0, 11, 0, 8, 6, 8, 20, 16, 20, 22, 17, 18, 25, 14, 24,
            4, 24, 0, 26, 2, 21, 2, 5)
    elif letter == "A":
        cut(10, -1, 19, -4, 21, 1, 31, 20, 36, 24, 27, 26, 25, 20, 9, 20,
            7, 25, -2, 26, 3, 21, 14, 2)
        cut(17, 6, 22, 15, 12, 15, hole=True)
    elif letter == "D2":
        cut(0, 0, 15, 0, 23, 3, 29, 9, 29, 15, 23, 21, 16, 24, 6, 24,
            0, 26, 3, 20, 3, 5)
        cut(10, 4, 14, 4, 19, 6, 22, 10, 22, 14, 19, 18, 14, 20, 10, 20, hole=True)
    elif letter == "E2":
        cut(0, 0, 28, 0, 24, 7, 21, 4, 9, 4, 9, 10, 24, 9, 20, 14,
            9, 14, 9, 20, 21, 20, 28, 17, 22, 26, 18, 24, 6, 24,
            0, 26, 3, 20, 3, 5)


SUBTITLE = {
    "R": "########./.##....##/.##....##/.##....#./.######../.##..##../.##...##./.##....##/####....#",
    "E": "#########/.##....#./.##....../.##...#../.######../.##....../.##....../.##....##/########.",
    "F": "#########/.##....#./.##....../.##...#../.######../.##....../.##....../.##....../####.....",
    "O": "...###.../.##...##./##.....##/##.....##/##.....##/##.....##/##.....##/.##...##./...###...",
    "G": "...######/.##....#./##......./##......./##...####/##.....##/##.....##/.##...##./...####..",
    "D": "#######../.##...##./.##....##/.##....##/.##....##/.##....##/.##....##/.##...##./#######..",
}


def title():
    pic = Picture(166, 64, None)
    metal = Image.new("L", pic.image.size)
    face = ImageDraw.Draw(metal)
    for ch, x in zip("DUNGEON", (2, 24, 47, 71, 95, 116, 141)):
        cut_letter(face, ch, x, 2)
    for ch, x in zip(("B", "L", "A", "D2", "E2"), (5, 37, 60, 98, 130)):
        cut_letter(face, ch, x, 26)

    def edge(x, y):
        return not metal.getpixel((x, y))

    for y in range(1, 54):
        for x in range(2, 164):
            if not edge(x, y):
                pic.dot("1", x+1, y+1)
    for y in range(1, 54):
        for x in range(2, 164):
            if edge(x, y):
                continue
            if edge(x, y-1) or edge(x-1, y):
                ink = "I"
            elif edge(x+1, y) or edge(x, y+1):
                ink = "2"
            elif edge(x-2, y) or edge(x, y-2):
                ink = "4"
            elif edge(x+2, y) or edge(x, y+2):
                ink = "3"
            else:
                ink = "3" if y in (10, 11, 12, 37, 38, 39, 40) else "4"
            pic.dot(ink, x, y)
    for i, ch in enumerate("REFORGED"):
        for y, row in enumerate(SUBTITLE[ch].split("/")):
            for x, pixel in enumerate(row):
                if pixel == "#":
                    pic.dot("JGGDDDdDG"[y], 29+i*14+x, y+55)
    for x, flip in ((6, False), (159, True)):
        pic.stamp(x, 58, "..d\nDGJGGGGDDDDddddsss\n..d", flip)
    return pic


def save_scene(scene):
    frames = [scene(i).image for i in range(4)]
    w, h = frames[0].size
    strip = Image.new("RGB", (4*w, h))
    for i, frame in enumerate(frames):
        strip.paste(frame, (i*w, 0))
    strip.save(FRONT / (scene.__name__ + ".webp"), lossless=True, method=6)


if __name__ == "__main__":
    save_scene(vault)
    save_scene(moor)
    title().image.save(FRONT / "title.webp", lossless=True, method=6)
