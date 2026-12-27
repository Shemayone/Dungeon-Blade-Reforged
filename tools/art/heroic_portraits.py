"""Heroic camp miniatures. All marks are inked on the 48-pixel grid.

    python3 tools/art/heroic_portraits.py [--preview faces.png]
"""
import argparse
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


OUT = Path(__file__).resolve().parents[2] / "godot/art/heroic/portraits"

# Deep plum ink, brass, warm silver, the lip and a cold emerald.
COMMON = {
    "k": "161125", "i": "30213b", "I": "fff8d7",
    "o": "834023", "O": "da8428", "G": "ffcd45", "J": "fff59a",
    "1": "473452", "2": "786483", "3": "bcadc3", "4": "f1ebde",
    "r": "8b2440", "R": "e94b4e", "p": "ff9680",
    "t": "165069", "T": "28b697", "u": "98fadb",
}
WARM = "582536 9d4336 d97446 f6a759 ffd585 ffe9b6"
SUN = "482031 853039 ba4a2f df7639 f4a455 ffce7b"
COOL = "532642 8c404c c8705b e69a74 fbc591 ffe3b0"
ASH = "373049 76617b b8a8b0 ece3ce"
RED = "4e1930 962635 dc5336 ff973f"
DARK = "2f1e32 5a3040 975040 d58950"


class Face:
    def __init__(self, cloth, hair, flesh=WARM):
        palette = dict(COMMON)
        for keys, values in (("vVaA", cloth), ("hHjL", hair), ("bsdmfF", flesh)):
            palette.update(zip(keys, values.split()))
        self.ink = {c: "#"+hexcode for c, hexcode in palette.items()}
        self.image = Image.new("RGBA", (48, 48))
        self.draw = ImageDraw.Draw(self.image)

    def fill(self, colour, *points):
        self.draw.polygon(points, self.ink[colour])

    def line(self, colour, *points):
        self.draw.line(points, self.ink[colour])

    def put(self, x, y, rows):
        for j, row in enumerate(rows.strip().split()):
            for i, key in enumerate(row):
                if key != ".":
                    self.draw.point((x+i, y+j), self.ink[key])

    def coat(self):
        p = self.fill
        p("k", 0,47, 1,42, 6,38, 15,35, 18,29, 31,30, 34,35, 44,39, 47,43, 47,47)
        p("v", 1,47, 3,42, 7,39, 17,35, 31,35, 43,40, 46,44, 46,47)
        p("V", 2,47, 4,42, 10,39, 17,37, 19,47)
        p("a", 3,44, 6,40, 15,37, 9,40, 6,44, 5,47, 3,47)
        self.line("A", 4,42, 7,40, 11,39)
        p("v", 8,47, 10,43, 13,41, 12,45, 13,47)
        p("V", 32,40, 37,39, 43,41, 46,45, 45,47, 42,44, 38,43, 36,47, 31,47)
        self.line("a", 35,39, 42,41, 44,43)
        p("b", 15,37, 17,30, 31,30, 32,38, 25,46)
        p("s", 16,37, 18,32, 24,39, 30,37, 25,44)
        p("m", 15,37, 17,33, 18,37, 23,41)

    def collar(self):
        self.fill("k", 8,33, 16,35, 26,43, 35,34, 41,34, 31,47, 20,47)
        self.fill("V", 11,35, 16,36, 27,45, 25,47, 22,47)
        self.line("A", 11,35, 15,36, 26,45)
        self.line("a", 13,38, 22,46)
        self.fill("v", 28,43, 36,35, 39,35, 30,47, 28,47)
        self.line("a", 28,43, 36,35, 38,35)
        self.line("V", 38,36, 30,46)

    def head(self, chin=36, jaw=17):
        # A three-quarter turn. The outer line of the jaw and the lit
        # cheek share a step so a beard can start at the sideburn.
        p = self.fill
        p("k", 10,22, 12,12, 19,6, 30,6, 36,12, 37,21, 35,29,
          30,chin, 23,chin+1, jaw,chin-3, 12,27)
        p("b", 11,22, 13,12, 19,7, 29,7, 35,12, 36,21, 34,29,
          30,chin-1, 23,chin, jaw+1,chin-3, 13,27)
        p("s", 13,21, 14,12, 26,8, 34,12, 35,19, 34,28,
          29,chin-1, 24,chin-1, jaw+1,chin-4, 15,26)
        p("d", 14,21, 16,12, 25,8, 33,12, 34,17, 33,28, 29,chin-2,
          24,chin-2, 20,31, 16,26)
        p("m", 15,17, 17,12, 28,9, 33,14, 33,18, 30,19,
          31,25, 33,24, 31,28, 30,31, 24,32, 19,28, 16,25)
        p("f", 16,15, 21,11, 29,11, 31,14, 30,17, 26,18, 20,16, 16,17)
        p("F", 18,15, 22,12, 28,12, 24,14)
        p("f", 16,24, 21,23, 24,25, 26,29, 23,28, 21,28)
        self.line("F", 17,24, 21,24, 23,25)
        self.line("f", 31,24, 33,23)
        self.put(23, chin-4, "sdddmmds .mmfffm ..mmdd")
        self.put(9, 20, ".kkk kmdsk kffdb kmbsb kdsmb .kdmk ..kbk")
        self.put(24, 20, "dmfs .mfs .mfms .mfFs dmFFmd bsdmsb .sbbs")

    def eyes(self, brow=True, iris="T", look=0):
        self.put(15, 18, "ssdddddss bssmmddsss .ssbbbbbbss")
        self.put(29, 18, ".ssss ssddds sbbbbb")
        if brow:
            self.put(15, 16, "..kkkkkb .khHHhhkk khbssdddhb")
            self.put(29, 16, "...kkk .kkhHb bhhbsd")
        self.put(15, 20, "bkkkkkkkb .b4II44Ibs ..b4444bs ...sddss")
        self.put(29, 20, ".kkkkkb bk4II4s .s444b ..ssd")
        for x in (19+look, 31+look):
            self.put(x, 21, "kIk "+iris+"kk")

    def jewel(self, x, y):
        self.put(x-3, y-3, "...k ..kJk .kJGOk kJGTTok .kGuok ..kOk ...k")

    def hoop(self):
        self.put(10, 25, ".kJk kGOk kGkOk kOkGk .kGk ..k")


def fence():
    f = Face("30152f 633059 ac4e78 f29190", DARK)
    f.coat()
    f.collar()
    f.line("O", 11,34, 16,35, 25,42)
    f.line("J", 12,34, 16,35)
    f.line("G", 29,41, 36,34, 39,34)
    f.jewel(27, 45)
    f.fill("k", 7,29, 8,13, 30,6, 38,12, 38,30, 40,34, 32,30, 14,31, 6,34)
    f.head(36, 17)
    f.eyes(iris="t")
    f.put(15, 14, ".sdmdmmffmf ..khhhhkk .kHhhhhhkk ksbbssddhb")
    f.put(15, 23, "s.sbbsss .s.ddddbs ..s....ds")
    f.put(19, 21, "kkt kts")
    f.put(21, 26, "..shhh..hh .hHHhhkkhhh khhkk..h.khh khsdbbbbbsd.k b.dmmmds")
    f.put(20, 32, "k.dshhHhs..k .hhdhHHhhkh .kHHhhhHhhk ..khhHHhhk ...kHhhhkk ....khhk .....kk")
    # Purple velvet cap, gathered at the temple.
    f.fill("k", 4,12, 6,7, 12,3, 22,1, 32,2, 39,6, 39,11, 36,13, 14,15, 7,19)
    f.fill("V", 5,12, 7,7, 14,3, 23,2, 31,3, 38,7, 37,10, 12,14, 7,17)
    f.fill("a", 7,10, 10,6, 18,3, 24,3, 18,5, 15,8)
    f.line("A", 10,7, 14,5, 19,4)
    f.fill("v", 6,13, 15,9, 17,6, 18,9, 31,6, 37,7, 34,11, 9,15)
    f.line("a", 19,8, 23,5, 30,4)
    f.fill("k", 7,15, 13,11, 24,9, 37,9, 37,12, 15,14, 9,17)
    f.line("O", 9,15, 15,12, 23,11, 36,10)
    f.line("J", 12,13, 15,12, 21,11)
    f.jewel(32, 9)
    f.put(7, 15, "...kkHhk ..kHHhhk .kHjhhk .khhk ..kk")
    f.hoop()
    # Brass rim, visible eye and a hanging chain.
    f.put(26, 16, """
        ...kOOOk
        ..kGJJGGk
        .kG.....Ok
        kG.I.....ok
        kJ.I.....Ok
        kG......JOk
        kO......Gok
        .ko....Gok
        ..kOGGGok
        ...koookOk
    """)
    f.put(35, 26, "kO kGk .Ok .kJ .kOk ..Gk ..Ok ..kG ...Ok ...Gk ...Ok")
    return f.image


def smith():
    f = Face("32172f 642836 9f4935 e57d44", RED, SUN)
    f.fill("k", 4,39, 6,23, 5,14, 10,6, 19,3, 29,3, 37,7, 42,19, 41,28, 45,38)
    f.coat()
    f.head(36, 16)
    f.eyes(False, "O")
    f.put(16, 20, "kkkkkkb b4kkI4b .sOk4s")
    f.put(29, 20, "skkkkk sIkk4b .4Oks")
    f.put(15, 17, "mffffmmdd .msddmmmd")
    f.put(21, 29, ".sdrRRrrrd .rbkkkkkbr ..rRpRRrs ...srrrs")
    f.put(15, 24, ".1..1 11is .1i1. ..1")
    f.put(30, 24, "..d .s.s .d")
    # A full mane tied off with brass.
    f.fill("h", 6,20, 6,13, 12,6, 25,3, 37,8, 40,16, 39,25, 35,19, 31,11, 25,14, 16,13, 13,19)
    f.fill("H", 7,16, 9,10, 17,5, 23,4, 34,7, 38,13, 34,11, 29,9, 25,12, 17,11, 10,18)
    f.put(9, 5, """
        .......jLjj...jj
        ....jjLjjj..jjLjj
        ...jLjjHj..jjjHjj
        ..jLjHh...jHh..jjH
        .jjHHh..jHh..HHhj
        HHhhh.HHhh..hHHhh
    """)
    f.line("j", 30,6, 35,9, 38,14)
    f.fill("h", 13,16, 16,11, 23,10, 20,14, 19,11)
    f.line("k", 14,16, 22,10, 21,14, 26,10)
    f.line("h", 15,17, 17,13, 15,12)
    f.line("j", 9,21, 10,17, 13,14)
    f.line("j", 37,17, 38,20, 37,24)
    f.fill("s", 0,47, 2,42, 9,39, 16,38, 24,42, 32,37, 44,41, 46,47)
    f.fill("m", 1,47, 4,42, 11,39, 18,40, 25,44, 36,39, 42,42, 35,45, 14,46)
    f.fill("v", 12,44, 34,44, 37,47, 11,47)
    f.line("a", 15,45, 32,45)
    for x in (12, 32):
        f.put(x, 38, "kvVak kvVak kvVak kvVak kvVvk koGOk kGJok kvVvk kvVvk kvvvk")
    for x, y in ((5,24), (35,22)):
        for n in range(4):
            f.put(x, y+4*n, ".kHjhk kjjhHHk kHhjjhk .khHHk ..kkk")
        f.put(x, y+16, ".kOOOk .kGJGk ..kHhk .kjHhhk khHkk .kk")
    f.hoop()
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def outfitter():
    f = Face("4e2431 98512b e48e2d ffd46c", DARK)
    f.coat()
    f.collar()
    f.fill("k", 7,27, 8,14, 14,7, 33,8, 39,15, 41,25, 38,34, 30,39, 20,39, 10,34)
    f.fill("H", 8,25, 9,15, 20,10, 35,10, 37,19, 40,26, 37,32, 29,37, 15,33)
    f.head(38, 15)
    f.fill("s", 14,26, 20,21, 33,21, 36,24, 35,31, 31,36, 24,37, 17,33)
    f.fill("m", 15,26, 20,21, 30,22, 35,23, 34,29, 30,35, 25,36, 18,32)
    f.put(15, 16, "..kkkkk .kHjjHhk .hsmmmddh s.mffffms ..bbkkkbb .bk44kk4b. .sdmdddsd")
    f.put(29, 16, "..kkk .kHjHh .hssmd .dmffm .bkkkb b4kk4b .sdds")
    f.put(23, 20, "dmfs .ffms smFFmds dfFfmmd dmmdmds .bssbb")
    f.put(16, 23, ".mffmm .ppppd .ddddd")
    f.put(31, 23, "mffm dppd ddd")
    f.put(18, 27, "bmmmmmmmmffffff .kbmmmmmmffsbk .bkkkkkkkkkkb ..kIIIIIII4kb ...bkrrrRrkb ....sbbbbb .....dfff")
    f.put(14, 25, """
        ...k..kkk....kkk....k
        ..khkhHHhhkkhhHHh..kh
        .khHHjLjjHHhHjjjHHHhk
        kHjjjHhhhkkkhhhhHjjHk
        khhhhkkk....kkkhhhkk
        .kkk
    """)
    # His split cap, the tucked feather and the rope on his shoulder.
    f.fill("k", 6,16, 8,7, 14,3, 25,2, 33,4, 37,9, 41,11, 42,15, 27,13, 14,15, 9,18)
    f.fill("V", 8,14, 9,8, 15,4, 23,3, 32,5, 36,11, 18,12)
    f.fill("a", 9,12, 12,7, 17,4, 25,4, 20,7, 18,10)
    f.line("A", 13,7, 17,5, 21,5)
    f.line("a", 26,4, 31,8, 32,11)
    f.fill("v", 8,13, 17,10, 29,9, 37,11, 40,13, 23,12, 10,16)
    f.line("A", 11,13, 21,10, 30,10, 38,11)
    f.fill("k", 14,10, 8,5, 4,4, 1,4, 7,9, 14,13)
    f.fill("T", 12,10, 5,6, 9,7)
    f.line("u", 3,5, 8,6, 12,9)
    f.jewel(14, 11)
    f.line("J", 32,42, 37,37)
    for i in range(6):
        f.put(11-i, 36+2*i, ".kok kOGJk kGJok kOokk")
    f.put(22, 43, "kkkkkk kOGJJOk kGokkGk kGkkOGk kOGGOOk")
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def keeper():
    f = Face("461832 8e1c36 d32b3b ff7250", ASH, COOL)
    f.coat()
    f.head(36, 16)
    f.eyes(iris="T")
    f.put(16, 16, ".hhHhh .hHjjHhh bsdmddshh")
    f.put(30, 16, ".hhHHh hHjjjs hdssdm")
    f.put(15, 23, "s.dsbbbsd .sd...d.s .d")
    f.put(20, 27, "..d....sd..s .d..mdmdd..s .bdrRRrRRdsb ..rbbbbbbbr ...rRpRRrr ....ssssd")
    # Two combed waves and a high knot above the red ribbon.
    f.fill("k", 13,11, 13,6, 17,1, 25,0, 31,3, 32,10)
    f.fill("H", 15,10, 15,6, 17,3, 23,1, 28,3, 30,7)
    f.put(16, 2, "..jLjj..hH .jjLjh.Hjh jLjjHh.jhH LjjHhh.hH")
    f.fill("k", 6,27, 6,16, 10,10, 17,7, 27,5, 36,8, 40,14, 41,26, 38,34,
           35,30, 34,16, 29,12, 21,14, 17,15, 14,20, 12,18, 9,21, 10,28)
    f.fill("H", 7,25, 7,16, 13,10, 21,7, 28,6, 34,8, 39,13, 40,24, 37,30, 35,16,
           29,10, 24,12, 16,14, 11,17)
    f.fill("j", 8,18, 11,12, 16,10, 24,8, 19,11, 12,14)
    f.line("L", 10,15, 14,12, 21,10)
    f.line("h", 13,16, 20,13, 27,9, 32,13, 34,16)
    f.line("j", 28,8, 36,13, 38,21)
    f.fill("k", 6,15, 17,8, 27,6, 35,7, 40,11, 39,15, 32,10, 25,10, 15,12, 7,18)
    f.fill("a", 7,15, 17,9, 28,7, 34,8, 39,11, 39,13, 32,9, 22,10, 15,11, 8,16)
    f.line("A", 12,12, 18,9, 25,8)
    f.hoop()
    f.put(8, 18, """
        hk.
        Hhk
        jhk
        Hhk
        jhk
        Hk
        hhk
        Hh
        jHk
        Hjhk
        hHjk
        kHjk
        .Hhk
        .jhH
        kHjk
        kHjhk
        kjhHk
        kHjhk
        .koOk
        .kGJk
        .kHhHk
        khHjhkk
        .kkk
    """)
    f.line("k", 3,42, 15,36, 22,41, 31,41, 35,36, 45,42)
    f.fill("a", 2,45, 4,42, 14,37, 24,44, 13,41, 7,44)
    f.line("A", 7,41, 14,38, 20,42)
    f.fill("V", 29,43, 35,37, 44,42, 37,40, 31,45)
    f.line("G", 14,37, 22,42, 26,43, 30,42, 35,37)
    f.put(23, 41, "..kGOk .kOJGOkk kGJrrGGk kJrRpROk .kGRrOk ..kGOk ...kk")
    return f.image


def diggers():
    f = Face("382034 683539 a85e35 eb9a52", ASH, SUN)
    f.coat()
    f.collar()
    f.fill("k", 8,32, 7,11, 17,8, 29,9, 38,14, 40,33, 37,31, 34,35, 32,28,
           15,29, 13,34, 11,32, 7,36)
    f.head(37, 16)
    f.eyes(iris="2")
    f.put(15, 14, ".sdmdmmddddds ..dssssssddddmmmf .ddmmmmmmsssd")
    f.put(28, 17, ".khHHjH hHjLjjHH hhhHHhh kbkkkkk .4kk4ds .bssbb d.sddds s.dddss")
    f.line("k", 12,14, 21,21, 34,12)
    f.line("i", 12,15, 21,22, 34,13)
    f.put(15, 19, ".kkkkkkkk ki1111ikk k11iiiikk ki1kiikk .kiiiikk ..kkkkk")
    f.put(25, 21, ".mds .dfms .dmfs .mfFms bbdmdsb .ssssb")
    f.put(9, 29, ".kHjk kHjhkk kjHhhk kHhkk kkk")
    # Grey whiskers over a lined jaw. A missing tooth in the grin.
    f.put(13, 26, """
        kHhHh....hhHHHHhh..hHHk
        kHjHh..hhHjjLjjHHhhHjHk
        khHjHhhHjjHHHHjjjHHhhhk
        .kHjHHjLhhkkkkhhHHjHhk
        .kHHjjHhbk44kk4IbhjHhk
        ..khHHhkbsbbkkkbskHHhk
        ...kHjHHHhsdmmdsHHhHk
        ...kHHHjLjhhHHhhHhjHk
        ....khHjjHhHjjjHhjHk
        .....khHHhHjLjHhHHhk
        ......kkhHHjjHHhHkk
        .......kkhHHjHhhk
        .........kkhhkkk
        ...........kk
    """)
    f.fill("k", 7,14, 10,8, 16,5, 29,4, 36,6, 39,11, 36,14, 18,14, 11,18)
    f.fill("V", 8,14, 11,9, 16,6, 26,5, 33,6, 38,11, 26,11, 12,16)
    f.fill("a", 12,11, 16,7, 24,6, 20,9)
    f.line("v", 15,12, 20,10, 35,10)
    f.line("a", 10,15, 19,12, 27,11, 37,12)
    f.put(25, 6, "vAvaAaVAv .AavAaVA vaVvavVav")
    f.put(11, 41, ".kkk kOOGk kGJOk kooOk .kkk")
    return f.image


def bonesetter():
    f = Face("16213c 28515e 4e8880 83c9aa", DARK)
    f.coat()
    f.collar()
    f.head(38, 17)
    f.eyes(iris="2")
    f.put(15, 16, ".hkHHkk hHhhhkkk .sddmmdkk")
    f.put(16, 23, ".sbbsssd s.dmmds .dsssd")
    f.put(23, 19, "ddmss .dmfms .dmFfms ..dmFd ..smfs .smfFms .bsdmmsb ..bssbb")
    f.line("s", 23,27, 21,29, 20,32)
    f.put(22, 30, ".ssddddss bbbbbbbbs .dmmddss ..ssbbsd")
    # Bare tonsure, russet temples and a clean white apron.
    f.put(10, 10, "...khHHk ..kHjjHk .khjjHhk .kHjHhk khjHHhk khHHhk khhhhk khkhk khhk .kk")
    f.put(32, 11, "Hjk hHjk .hHHk ..hHHk ...hHk ...hHk ...hHk ....hk")
    f.line("d", 18,13, 23,12, 30,12)
    f.line("m", 20,15, 25,14, 31,15)
    f.fill("1", 10,38, 14,37, 22,46, 31,45, 37,37, 41,39, 38,47, 8,47)
    f.fill("3", 11,38, 14,38, 22,47, 10,47)
    f.fill("4", 12,39, 13,38, 17,43, 13,44, 11,47)
    f.fill("3", 30,46, 37,38, 40,39, 35,41, 36,47, 29,47)
    f.line("4", 30,46, 37,39)
    f.line("o", 13,36, 25,43, 35,37)
    f.line("G", 14,36, 24,42)
    f.put(22, 41, "..kGk ..kJk kkOJGkk kGJJOGk ..kGk ..kOk ..kkk")
    return f.image


def hood(f, closed=False):
    p = f.fill
    p("k", 0,47, 2,36, 4,25, 4,17, 7,10, 16,4, 25,1, 34,4, 41,12,
      44,26, 43,33, 47,43, 47,47)
    p("v", 1,47, 5,31, 5,16, 12,8, 24,2, 34,5, 40,13, 43,28, 42,34, 46,45, 46,47)
    p("V", 2,44, 7,35, 6,19, 9,11, 23,3, 32,5, 39,12, 39,16, 31,9,
      18,13, 10,24, 11,34)
    p("a", 7,32, 7,19, 10,12, 22,4, 29,5, 18,9, 10,20)
    f.line("A", 10,14, 14,10, 22,5)
    f.line("V", 9,40, 4,46)
    f.line("a", 8,37, 3,42)
    p("k", 9,28, 11,18, 19,12, 29,8, 36,13, 40,26, 39,31, 29,43, 20,42)
    f.head(36, 17)
    f.eyes(iris="T")
    if closed:
        p("b", 12,20, 13,14, 27,8, 34,12, 36,17, 30,16, 22,18)
        p("k", 8,27, 11,15, 24,6, 32,8, 37,14, 29,16, 20,20, 14,23, 12,33)
        p("V", 7,24, 11,15, 22,7, 29,6, 38,13, 31,14, 19,19)
        p("a", 9,20, 14,14, 23,9, 32,9, 21,13)
        f.line("A", 12,18, 19,14, 30,10)
        f.put(23, 7, "J.......G .G.....G ..GOOOG ..O.G.O .o..O..o")
    else:
        f.line("s", 18,13, 29,12, 32,13)
        f.line("d", 19,15, 26,14, 32,15)
        f.jewel(26, 13)
        f.put(9, 13, """
            .....kHj
            ...kHjLh
            ..kHjLhh
            .kHjLhh
            kHjLHhk
            kHjLHhk
            kHjLhHk
            kHjHhHk
            kHjHhhk
            kjLhHk
            kjLhHk
            kjHhHhk
            kjHhHhk
            kHjHhHhk
            kHjHhhHk
            khHjHhHk
            .khHHhhHk
            ..khHhkk
        """)
        f.put(34, 16, "jhHk .jhHk .jhHk .Hhhk .HjHk .HjHk .HjHk .HjHk .jhHk .jhHk .jhHk .HjHk .jhHk")
    p("k", 6,21, 12,31, 17,35, 26,41, 34,35, 39,27, 43,32, 29,47, 22,47, 6,34)
    p("V", 7,28, 13,35, 24,42, 26,46, 21,46, 8,34)
    p("a", 7,26, 14,35, 22,41, 14,37, 8,32)
    f.line("A", 9,32, 14,37, 20,41)
    p("v", 27,43, 34,37, 40,29, 42,32, 29,47, 26,47)
    f.line("V", 31,43, 41,32)
    f.line("a", 28,43, 37,35, 40,30)
    p("V", 1,47, 8,37, 15,42, 8,40, 4,47)
    p("V", 33,45, 41,36, 44,41, 40,39)
    f.line("a", 3,45, 8,38, 13,41)
    f.line("a", 36,42, 40,38)


def witch():
    f = Face("122638 155046 258063 79c878", ASH, COOL)
    hood(f)
    f.put(17, 16, "hhHjjHh .hHjjjhh. .ssddHhhs")
    f.put(16, 22, "bssTkkbs .sbbbs.s s.mmmms .dsdds. .s...ds .d..sb .d.sb")
    f.put(29, 22, ".s4Tk4 .sbss ..dssd ..sss")
    f.put(24, 23, ".fFs .dfms .sfFms bsdfmb .bbbs")
    f.put(20, 29, ".s....ds..db .bbsddsmsdsb ..bkbbbbkkb ...smdffdb ....bsssb")
    f.put(5, 5, "..kk .k3k .k42k .k32k .k12k .k31k k232k k21k k12k .k2k ..k")
    f.put(23, 40, "..kGGk .kGJJGk kJOrRRGk kJGpRrOk .kGrrok ..kOOk ...kk")
    f.put(14, 38, "kGk k4k k3k .2k .k")
    f.put(34, 38, "kOk k3k k4k k2k .k")
    return f.image


def keepers():
    f = Face("1d1930 3c3454 706182 b8b6ce", DARK, COOL)
    hood(f, True)
    f.put(21, 29, ".sdrRRrrds ..rbkkkkbr ..srpRRrs ...sddss")
    f.put(17, 21, ".4kk4I .s3Tks ..ssbd")
    f.line("O", 6,27, 13,35, 26,44, 37,34, 40,30)
    f.line("J", 11,33, 15,37, 22,42)
    f.put(22, 39, "...kkk ..k444k .k43333k k4k111k3k k31kkk12k k2k1k1k2k .k21112k ..k222k ...kkk")
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def hiring():
    f = Face("201933 39324e 67617b b9aa96", DARK, SUN)
    f.coat()
    f.collar()
    f.head(37, 16)
    f.eyes(iris="t")
    f.put(20, 27, ".s..hhhhh.hh .hhHjjhkhHHhk khhkkkbdskkhhk khksbbkkkbbhsk h.dsdmmmmmb..h")
    f.put(23, 33, "..bssb .hHHHhk .hhHhhk ..khhk")
    f.fill("k", 8,23, 7,13, 10,8, 15,6, 14,4, 27,3, 39,9, 37,16, 33,12, 24,14,
           26,11, 14,14, 14,24, 12,23)
    f.fill("H", 9,18, 10,11, 19,6, 16,5, 25,4, 37,9, 36,11, 31,9, 27,12, 28,9, 13,12)
    f.line("j", 12,10, 19,7, 26,6)
    f.line("h", 13,13, 22,8, 31,7)
    f.line("j", 16,11, 22,9, 25,9)
    f.line("k", 10,15, 23,11, 36,11)
    f.line("a", 10,16, 23,12, 36,12)
    f.line("V", 10,17, 23,13, 36,13)
    f.line("A", 13,15, 23,12, 26,12)
    f.line("s", 18,15, 17,19)
    f.line("b", 17,22, 14,26)
    f.line("f", 18,22, 15,26)
    f.put(6, 18, "..khHk .khHhk khjHhk kHhhk khhhk kHhhk khhhk kHhkk .khhk ..khk ...k")
    f.put(2, 7, "k k4k k34k k43Ik .k334k .k443k ..k432k ..k232k ...k42k ....k42k .....k2k ......k2k .......k2k ........k2k")
    f.line("O", 10,35, 21,44, 26,46, 39,35)
    f.line("J", 11,36, 18,42)
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def collector():
    f = Face("331637 642455 a84272 ee8aad", "685071 a2859b d4c0bf fff1cd", COOL)
    f.coat()
    f.collar()
    f.head(36, 16)
    f.eyes(iris="O")
    f.put(15, 16, ".jLLjjH hjjjhhhHh hsddmdssh")
    f.put(29, 16, "..HjjL HjjjHHH hhsdd")
    f.put(15, 22, "b.sbOkkb sd.bsssb .sd.mmmds ..sd...s")
    f.put(29, 22, ".s4Oks. .dbsbs. ..sdds")
    f.put(20, 27, ".ds...ds..s .s..ddmd.ds .b.sRRrRrds .dbbbbbbbs ..drpRRrs ...bdmds")
    f.line("d", 21,14, 28,14)
    # White hair, dark comb and the bone pin through her bun.
    f.fill("k", 7,24, 4,21, 4,12, 9,6, 12,5, 15,2, 22,1, 25,3, 32,4, 38,9, 39,20,
           36,27, 35,16, 29,11, 24,13, 17,14, 13,21)
    f.fill("H", 8,22, 5,18, 5,12, 12,6, 16,3, 22,2, 28,5, 33,6, 37,12, 37,21,
           34,14, 28,10, 21,12, 13,17, 12,19)
    f.fill("j", 6,16, 7,11, 14,6, 16,4, 22,4, 17,7, 22,6, 13,12, 10,16, 9,13)
    f.line("L", 6,14, 10,10, 14,8)
    f.line("L", 13,12, 20,8, 24,5)
    f.line("h", 13,16, 16,13, 23,10, 26,7)
    f.line("L", 18,5, 20,4, 26,5)
    f.line("j", 29,6, 34,9, 36,15)
    f.line("h", 29,9, 33,12, 35,16)
    f.put(5, 16, "..kHjL .kHjjh .kjLh. kHjHk kHjh. kjHh. kjHh. kLjh. khHk. .kjHk .khjHk ..khHk .kHjhk .kLhk. ..kHk. ...k")
    f.line("k", 20,13, 38,2)
    f.line("4", 21,13, 38,3)
    f.put(36, 1, ".k4k k4I4k k443k .k3k")
    f.hoop()
    f.put(10, 29, ".kOk k3I3k .k3k ..k")
    for x, y in ((10,37), (14,40), (18,43), (22,45), (29,45), (33,42), (37,39)):
        f.put(x, y, ".ko kJGk kGOo .ok")
    f.jewel(27, 45)
    return f.image


def goldsmith():
    f = Face("171931 1a4158 197481 5bd4ba", "592038 a03022 e7581b ffa130", SUN)
    f.coat()
    f.collar()
    f.head(37, 15)
    f.eyes(iris="T")
    f.put(15, 16, ".hHHjjHH hHjjjjHHhh hhddmmdhhb")
    f.put(30, 16, ".hhHjh hHjjHh hhsddh")
    f.put(18, 11, "...mmmffF ..mffF ...mmmmdddmm ....ffmf")
    f.put(23, 24, "mmfFfm dmfmmds bsmdssb .ssbbbs")
    f.put(13, 25, """
        kHk
        hHHh.......hh....hh..h
        kHjHhk..hhHjjhhkhHHjHhhk
        kjLHHHHHjjLjjHHhHjLjLHhk
        kHjjHHjLjHhkkkkkhhHjHhhk
        khHjhHjhkkbsmmddsskhjHhk
        .kHHjhHhHHhbbbbbshhHjHhk
        .khjjHhHjHHhhhhhhHjHhHk
        ..kHjjHhHjLjhHHjhLHhjk
        ..khHjhHhHjjhjjHhHjHhk
        ...kHjHjHhHhhHHjHhjHk
        ...khHHLHjHhhHjjHhHhk
        ....kHhjHjhHjjHhHjhk
        .....kHjhhjHjjHhHhk
        ......kHjhHjjLHhhk
        .......kHHhHjHhhk
        ........khHhHhhk
        .........khHhhk
        ..........khhk
        ...........kk
    """)
    f.hoop()
    f.put(34, 24, ".kGk kGkOk kOkGk .kGk")
    for n in range(5):
        f.put(9+2*n, 37+2*n, ".kGk kGJO kOkk")
    f.put(34, 39, ".kkk .kJGk kOkkGk .kOOk ...kGk..k ...OGGGJOkk ..kJGJGOk ..kOGGOk ...kkkk")
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


FACES = (fence, smith, outfitter, keeper, diggers, bonesetter, witch,
         hiring, keepers, collector, goldsmith)


def build():
    return {f.__name__: f() for f in FACES}


def preview(faces, path):
    out = Image.new("RGB", (4 * 212, 3 * 236), "#16181e")
    draw = ImageDraw.Draw(out)
    font = ImageFont.load_default(size=16)
    labels = {"hiring": "Hiring clerk", "keeper": "Alehouse", "keepers": "Sealkeepers"}
    for n, (name, face) in enumerate(faces.items()):
        x, y = 10 + n % 4 * 212, 10 + n // 4 * 236
        draw.rectangle((x-2, y-2, x+193, y+193), fill="#3f1226", outline="#ca995c")
        draw.ellipse((x+7, y+7, x+185, y+185), fill="#80283b")
        large = face.resize((192, 192), Image.Resampling.NEAREST)
        out.paste(large, (x, y), large)
        draw.text((x+96, y+210), labels.get(name, name.capitalize()),
                  fill="#f3d9ac", font=font, anchor="mm")
    out.save(path)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", help="Draw a proof sheet instead of writing game art")
    args = parser.parse_args()
    faces = build()
    if args.preview:
        preview(faces, args.preview)
    else:
        OUT.mkdir(parents=True, exist_ok=True)
        for name, face in faces.items():
            face.save(OUT / f"{name}.png")
