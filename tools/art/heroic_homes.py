"""Six householders drawn in the same 48-pixel inks as camp and player portraits."""
from PIL import Image

from heroic_portraits import ASH, DARK, SUN, Face


def farm():
    f = Face("163742 216457 469964 91c97a", DARK)
    f.ink.update({"c":"#fff7dd", "C":"#e7d7bb", "n":"#b3a1a1", "N":"#76607a"})
    f.coat()
    # Broad shoulders and the clean kerchief knotted over her work dress.
    f.fill("k", 6,38, 15,33, 23,40, 30,39, 34,33, 42,39, 36,40, 27,47, 21,47, 13,40)
    f.fill("N", 8,38, 16,34, 24,42, 30,40, 34,35, 40,39, 34,40, 26,46, 22,46, 13,39)
    f.fill("C", 9,38, 15,35, 23,42, 21,44, 16,40)
    f.line("c", 9,38, 14,36, 18,38, 22,42)
    f.line("n", 12,38, 16,38, 19,41)
    f.fill("n", 27,43, 34,35, 39,38, 34,39, 28,45)
    f.line("C", 28,42, 34,36, 36,37)
    f.put(21, 42, "..kkk .kccCnk kCCnnNk knnNNk .kNCnnk ..kNnCnk")
    f.fill("k", 9,29, 7,14, 17,7, 34,8, 39,14, 37,28, 33,33, 15,35)
    f.head(37, 15)
    f.fill("b", 12,24, 21,25, 27,28, 35,23, 35,29, 31,35, 27,37, 21,36, 15,32)
    f.fill("s", 13,24, 22,25, 33,24, 34,30, 30,35, 24,36, 17,32)
    f.fill("d", 14,24, 22,23, 33,24, 33,29, 29,34, 24,35, 17,31)
    f.fill("m", 15,23, 20,23, 27,25, 33,22, 32,28, 29,32, 24,33, 18,30)
    f.eyes(iris="O",look=-1)
    # A quizzical raised brow and the beginnings of crow's feet.
    f.put(15, 15, "..hHHhh .hHjjHhh hHddmmmdh bsfmmmmms")
    f.put(29, 16, "...hhh .hHHjH hhdss")
    f.put(14, 22, "bss.s .dsssd ..mffm .dpppmd ..dddmms ....smmb")
    f.put(29, 23, ".sdmd .mffd .dppd ..dd")
    f.put(23, 22, "..mfms ..mFfms .mfFFmd dsdmmdsb s.bssb.d")
    # Lips parted, counting. Flour from the baking on one cheek.
    f.put(20, 27, ".s......s dmfmmmmmds .drdrrrdm .srbkkbrr ..drppRd ...sdds ...mffm")
    f.put(15, 24, ".c..C ..Cc ..m")
    f.put(30, 26, "..C .c")
    # Brown curls and a loose wisp by the ear.
    f.put(8, 12, "kkhhhhhHHhhh khHHjjjHhhHhh khjHHhhh.HjH hkHHhkh..hHh khjHkh..hHh khHhHh..hh khhhHh.h khkhHkh ...hHh ....hHh .....h")
    f.put(34, 12, "hhhhk HjjHhk hHjHhk .hHHk .hhHk ..khk ..khk")
    f.put(9, 26, "khHhkk khHjHhk .khHHhk .khhjHhk khHhjHhk kHhhHhk .kkhhk")
    # Work cap gathered in pleats on a scalloped band.
    f.fill("k", 5,12, 6,7, 11,3, 18,1, 29,1, 37,4, 41,9, 41,14, 38,17, 26,12, 11,17, 7,16)
    f.fill("N", 6,12, 7,7, 11,4, 18,2, 29,2, 36,5, 40,9, 40,14, 38,16, 25,11, 10,16)
    f.fill("n", 7,10, 10,6, 16,3, 26,2, 33,5, 38,9, 39,13, 31,11, 18,11, 9,14)
    f.fill("C", 8,10, 13,5, 20,2, 29,3, 35,7, 36,11, 27,9, 19,10, 13,12)
    f.fill("c", 10,9, 14,5, 20,3, 27,3, 30,5, 26,7, 15,8)
    f.line("N", 9,13, 9,11, 12,7)
    f.line("C", 10,12, 14,9)
    f.line("n", 26,5, 26,8, 28,10)
    f.line("C", 27,4, 29,7)
    f.line("n", 9,13, 12,9, 16,6)
    f.line("N", 14,11, 17,9, 18,7)
    f.line("c", 16,10, 19,7, 22,4)
    f.line("n", 21,10, 22,7)
    f.line("n", 29,6, 31,10)
    f.line("N", 35,8, 37,12)
    for x,y in ((7,13),(11,12),(15,11),(19,10),(23,10),(27,10),(31,11),(35,12)):
        f.put(x, y, ".CCn. ccCnN cCnNk .Nkk")
    return f.image


def trapper():
    """Osk, looking where he will put his foot. Grey beard, fox and winter pelts."""
    f = Face("432337 893931 c87034 ffbc60", "262138 574a61 908493 e5d7c9", SUN)
    f.coat()
    f.fill("k", 0,46, 4,38, 13,32, 29,33, 38,32, 46,40, 47,47, 42,44,
           43,47, 34,44, 18,47, 12,45, 9,47, 7,44)
    for x, y, d, colours in ((7,37,-1,"hHjL"), (12,34,-1,"vVaA"), (17,35,-1,"HjL4"),
                             (21,37,-1,"vVaA"), (37,35,1,"hHjL"), (33,35,1,"vVaA"),
                             (30,37,1,"HjL4"), (39,37,1,"vVaA")):
        base, mid, light, tip = colours
        f.fill(base, x,y, x+4*d,y+1, x+7*d,y+9, x+4*d,y+7, x+3*d,y+11, x,y+7)
        f.fill(mid, x,y, x+3*d,y+2, x+5*d,y+7, x+2*d,y+5, x+3*d,y+9, x,y+5)
        f.line(light, x,y+1, x+2*d,y+3, x+3*d,y+6)
        f.line(tip, x+d,y+1, x+2*d,y+2)
    f.fill("k", 6,36, 8,16, 15,8, 36,11, 40,31, 37,35, 29,30, 14,31)
    f.head(38, 18)
    f.eyes(False, "3", 1)
    f.put(14, 17, "jjjHh.....b hHHjjjHHHh .hhhhHHHhh .bbkkkkkkkb .s.bII4kIk .dsdbb3kks ..mdsddds")
    f.put(29, 17, "...Hjjj .hHjjLjh hHHhhhh .kkkkkb .4IkIkb .sb3kk .mssds")
    f.put(23, 21, "dmfms .mfms .mfms .mfFms .dmFfms sbdmmdsb .sbsssb")
    f.put(15, 23, ".ssddddb ..ddmds ...dms ..sds ..ss")
    # Ear flaps, beard forks and two crumbs in the silver streak.
    f.put(8, 14, ".khHHh khjLjh kHjjh khjHh khHhH kjHhH kHhhH kHjhH kHjhH kjHhH khHhh kHhh kHh kh")
    f.fill("k", 12,24, 21,29, 29,27, 35,24, 36,34, 30,41, 28,40, 26,46,
           21,41, 20,43, 16,37, 14,38)
    f.fill("h", 13,26, 22,30, 32,29, 35,26, 34,33, 29,39, 27,37, 26,44, 21,38, 20,41, 15,35)
    f.put(14, 26, """
        jH...shHHh.....hhHh
        jHh.hHHjjHh..hHjHHhh
        HjHhHjjLLjHHHjjjjHHh
        HHjHjLjjHhhhhHHjjjHh
        hHjjjHhbbkkkkbbhHjHh
        .hHjHhbssdmmdsshHhHh
        .hjHhHHhHHjjHHhHhhH
        .hHjhHhHHjLLjjHHhH
        ..jHhHjhHjHjhHHhjh
        ..HhhjHhHjHhHjHHh
        ...hHjHhhjHhjHHh
        ....Hjhh.HjhHhh
        ....hHh..HGhHH
        .....H...HhhG
        .........hhj
        ..........Hh
    """)
    # A fur cap with the tail over one ear.
    f.fill("k", 6,15, 8,8, 15,3, 25,1, 34,3, 39,9, 40,17, 33,14, 16,14, 7,19)
    f.fill("V", 8,14, 10,8, 15,4, 25,2, 33,4, 38,10, 38,15, 18,12)
    f.fill("a", 9,11, 13,6, 21,3, 29,3, 19,7, 16,10)
    f.line("A", 14,6, 22,3, 27,3)
    f.fill("v", 7,14, 13,10, 22,8, 35,8, 39,13, 36,15, 15,13, 8,18)
    for x,y in ((7,12),(10,11),(13,10),(16,10),(19,9),(22,9),(25,9),(28,9),(31,9),(34,10),(37,11)):
        f.put(x, y, "aAV VaV Vav aVv Vvv v")
    f.fill("k", 37,13, 41,12, 44,19, 43,27, 39,34, 36,31, 38,23)
    f.fill("H", 38,14, 40,13, 43,19, 42,26, 39,32, 37,30, 39,23)
    f.line("j", 39,14, 41,20, 40,27)
    f.put(37, 24, "..hhhh ..hHHh .Hjjj .jLLj jLLj jLj jL .j")
    return f.image


def fisher():
    """Merrin Sluice in the old man's felt hat, with the float in the band."""
    f = Face("253537 456239 799648 aec36a", ASH, SUN)
    f.coat()
    f.fill("k", 6,29, 8,13, 37,14, 41,35, 36,32, 39,38, 14,34, 8,38)
    f.head(36, 17)
    f.eyes(False, "T", 1)
    f.put(15, 17, ".hHjjjjH .HHhHhhHHh hsssssssb kkkkkkkk .s4IkIkIb .db4Tkkb s.ddsssds")
    f.put(29, 17, "..jjjH .jHHhh hssssd kkkkkb .4IkIk .bTkk .dsss")
    f.put(15, 24, "dssddb .mffds sddds .bsdds .sbsdd ..dsbs")
    f.put(24, 20, ".dms .dms .dmfs .dmfms .dmffmd ssdmmdsb .bssbs")
    f.put(20, 27, "...dmfffm... .sdmmmddmds bsddddssdbb .bkkkkkkkb ..k44kbI ...srrrs ....fmm")
    f.put(31, 24, ".ss .dd .s .ds .ds")
    f.put(8, 17, """
        kHHjLjH
        kHjLjjh
        kHjLjh
        kjLLjh
        kHLjHh
        kjLjHh
        kjLjhH
        kjLjHh
        kHjjhH
        kHjhHh
        kHjhH
        kjhH
        kHhH
        kHh
        kh
    """)
    f.put(35, 16, "HHjjh hHjjh hjLjh .jLjh .jHjjh .Hjjjh .HjHjh .HjhHh .HjHjh .HjHjh HjjHjh HjhHHh .HhHHh .Hh.Hh .h..h")
    f.fill("k", 10,13, 13,5, 17,2, 26,1, 32,4, 35,13, 26,16)
    f.fill("1", 11,13, 14,6, 18,3, 26,2, 31,5, 34,13)
    f.fill("i", 12,13, 15,6, 20,3, 21,8, 25,12, 34,10, 33,13)
    f.line("2", 16,5, 20,3, 25,3, 29,5)
    f.line("1", 16,6, 15,11)
    f.line("a", 12,10, 21,12, 34,10)
    f.line("V", 12,11, 21,13, 34,11)
    f.line("O", 32,11, 38,4)
    f.put(35, 3, "..kkk .kppRk .kRRRk k4rrk kI4k .kk")
    f.fill("k", 1,13, 12,12, 26,14, 40,11, 46,10, 44,14, 32,17, 8,17, 3,16)
    f.fill("1", 2,14, 10,13, 23,15, 39,12, 45,11, 42,13, 30,16, 8,16)
    f.line("2", 2,14, 23,15, 43,12)
    f.line("3", 3,14, 10,14)
    # Red neckerchief with a soldier's brass button below.
    f.fill("k", 9,35, 16,34, 25,38, 35,33, 39,37, 32,40, 36,47, 31,47,
           27,43, 21,44, 13,41)
    f.fill("r", 10,36, 15,35, 24,39, 35,34, 37,37, 30,40, 35,47, 32,47,
           27,42, 21,43, 14,40)
    f.line("R", 11,36, 20,40, 26,41, 34,35)
    f.line("p", 11,36, 14,37, 16,38)
    f.line("R", 29,40, 33,46)
    f.put(25, 38, ".pRr pRrrr rRRr .rr")
    f.put(16, 43, ".kkk kJGOk kGGO kOok .kk")
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def shieling():
    """Bryde Tarn, the sideways glance, freckles and the hill in her hair."""
    f = Face("4c3a48 95807a eace96 fff4cf", "663332 ac5928 e99a34 ffdb66", SUN)
    f.ink.update({"g":"#507a39", "l":"#c3d75b", "w":"#293d2d"})
    f.fill("k", 3,35, 7,30, 5,22, 7,12, 12,6, 20,3, 31,4, 39,10,
           42,20, 40,26, 44,35, 40,38, 42,43, 6,42)
    f.fill("h", 5,34, 8,30, 6,22, 9,11, 18,6, 35,10, 40,18, 38,26,
           42,33, 39,37, 36,32, 29,39, 12,38, 9,32)
    f.coat()
    f.collar()
    f.fill("w", 13,44, 18,44, 23,46, 34,43, 34,47, 13,47)
    f.line("g", 14,45, 20,46, 25,47, 33,44)
    f.line("l", 16,45, 19,46)
    f.head(35, 18)
    f.eyes(False, "T", -1)
    f.put(15, 16, "..hHHhh .HjsddHH hdmmmmms")
    f.put(29, 15, "....hh .hhHHh hHmdm dssd")
    f.put(15, 20, "kkkkkkkkk .kIkIkIIk ..kTkkIIb ...bbbb")
    f.put(29, 20, ".kkkkkb bkIk4Is .Tkk4b ..bsd")
    f.put(16, 24, "mffmffmd .dsppsp .pppspd ...ddd")
    f.put(30, 24, ".mfmd .pspp dspd")
    f.put(24, 23, ".mffm dmFFms ssdmss .bsbs")
    f.put(22, 28, ".mrRrRrd srbrrbbr .drppRd ..sdds")
    # Uneven bangs, one wisp over the brow, two heavy locks held by the collar.
    f.fill("k", 6,25, 7,11, 12,5, 23,2, 33,4, 40,12, 41,25, 38,31,
           35,20, 34,15, 30,10, 31,16, 24,11, 21,17, 18,14, 14,19, 13,27, 11,23)
    f.fill("H", 7,20, 9,11, 14,5, 23,3, 32,5, 39,13, 40,22, 38,26,
           35,15, 29,9, 29,14, 24,10, 21,15, 18,13, 11,21, 11,17)
    f.fill("j", 8,18, 12,9, 20,4, 24,4, 17,9, 14,14, 13,12)
    f.fill("j", 18,11, 23,4, 26,4, 21,12, 21,9)
    f.fill("j", 26,5, 32,6, 36,10, 37,15, 33,10, 35,15, 30,9)
    f.line("L", 10,13, 13,9, 18,6)
    f.line("L", 17,10, 21,5)
    f.line("L", 24,5, 22,9)
    f.line("L", 28,5, 31,8)
    f.line("h", 13,17, 14,12, 17,8)
    f.line("h", 27,7, 28,11, 31,14)
    f.line("h", 23,10, 20,14, 22,19)
    f.line("j", 22,10, 19,13, 20,17)
    f.line("L", 20,12, 19,14)
    f.fill("k", 8,16, 14,16, 11,26, 17,33, 17,42, 14,39, 14,43,
           9,37, 6,34, 7,29, 5,28)
    f.fill("H", 9,16, 13,16, 10,26, 16,33, 16,39, 12,35, 13,40,
           8,34, 9,27, 6,27)
    f.line("j", 11,17, 8,22, 9,27, 15,34)
    f.line("L", 10,18, 8,22, 8,24)
    f.line("j", 10,29, 9,33, 12,38)
    f.line("L", 9,32, 10,35)
    f.line("H", 38,22, 37,30, 40,35)
    f.line("j", 36,22, 37,26, 35,30, 36,34, 34,38)
    f.line("L", 37,23, 38,26)
    for x,y in ((8,20), (12,34), (32,7), (38,27)):
        f.put(x-2, y-2, "..w .wlg wlgww .wgw ..w")
    return f.image


def bees():
    """Quill. A bare brow, a fleck of ink and two golden bees."""
    f = Face("242033 50465e 88839a d1c9c1", ASH,
             "60344b a3686c d19989 ecb699 ffdaaf ffefd1")
    f.coat()
    # A cowl with one shoulder lifted as he listens.
    f.fill("k", 2,43, 6,34, 11,31, 16,32, 22,38, 27,41, 34,34, 40,35, 46,44, 36,42, 29,47, 18,47, 9,41)
    f.fill("V", 4,41, 8,34, 12,32, 16,34, 24,43, 26,46, 20,46, 12,39)
    f.fill("a", 5,40, 9,34, 12,33, 22,43, 15,39, 11,37)
    f.line("A", 8,36, 11,33, 15,36)
    f.line("A", 11,39, 15,41, 20,46)
    f.fill("a", 25,44, 35,35, 39,36, 43,42, 36,39, 26,47)
    f.line("A", 27,43, 35,36, 38,36)
    f.line("V", 30,46, 36,41, 41,42)
    f.fill("k", 7,23, 8,13, 16,10, 36,13, 40,20, 37,27, 33,26, 11,29)
    f.head(38, 19)
    # Dome and furrows in the plane above the eyes.
    f.fill("k", 10,18, 10,9, 15,4, 22,2, 28,3, 35,8, 37,16, 35,19, 19,17)
    f.fill("s", 11,18, 11,9, 15,5, 22,3, 28,4, 34,9, 36,16, 34,19, 20,16)
    f.fill("m", 13,16, 13,9, 17,5, 23,3, 28,5, 33,9, 34,17, 23,16)
    f.fill("f", 15,13, 16,7, 21,4, 27,5, 31,8, 31,12, 23,14)
    f.fill("F", 18,9, 21,5, 26,5, 28,8, 24,7)
    f.line("d", 17,13, 21,11, 29,12)
    f.line("d", 17,15, 22,14, 30,15)
    f.line("f", 18,16, 22,15, 29,16)
    f.put(7, 12, "..kHj .kHjLh .kLjHh kHjHh kjHHh kjHhH kHjhH kHhH kHh khh kh")
    f.put(35, 13, "khh kHjh kHjHh .Hjjh .HjHh .HjHh .hHHh .hHh .hh")
    f.eyes(False,"t",1)
    f.put(15, 17, ".mffmffm..m ssdddddds .ssdmmdms")
    f.put(15, 23, "s.dssbbbs .sdmddds .sdmmmf .sdmm .ssdm ..ssdm")
    f.put(30, 23, "bssbb mdds mdss ds.s")
    f.put(24, 20, ".mfs .mfs .mfs .mfms .mfFs .mfFms dmffmsb .bssbs")
    f.put(20, 27, "...ss...sd .dsdmmmmds dsddmfmmmh .sdrbbbbbs ..srrrrrd ...dmmm ...msdd")
    f.put(23, 17, "mffffmmd mmmdmmd dmfmmsd")
    f.put(30, 27, "..h .h")
    for x,y in ((9,29),(34,11)):
        f.put(x, y, ".4u.4 .3I3 .kkkk kGkGkk kOkOk .kkk")
    return f.image


def peat():
    """Gorm Pike, square cut as the peat, leather braces over a brown smock."""
    f = Face("3e2532 804333 b87241 f7b969", "22192b 442638 753d34 ac693d", SUN)
    f.coat()
    f.fill("k", 0,47, 0,39, 5,36, 16,33, 35,33, 44,37, 47,39, 47,47)
    f.fill("V", 1,47, 1,40, 6,37, 14,35, 34,35, 44,39, 46,40, 46,47)
    f.fill("a", 1,45, 2,40, 8,37, 13,36, 8,42, 4,41)
    f.line("A", 2,40, 8,37, 12,37)
    f.line("v", 3,46, 7,43, 6,46)
    f.line("a", 38,39, 44,40, 46,42)
    f.fill("v", 14,37, 36,37, 32,43, 26,45, 16,43)
    f.line("a", 17,44, 26,46, 30,46)
    for x, d in ((8,1),(39,-1)):
        f.fill("k", x,35, x+5*d,34, x+7*d,47, x,47)
        f.fill("H", x+d,36, x+4*d,35, x+5*d,47, x+d,47)
        f.line("L", x+d,36, x+2*d,47)
        f.put(x if d>0 else x-6, 40, "kkkkkk kGGOOk kOhHOk kOGOok kkkkkk")
    f.fill("k", 5,25, 6,11, 12,5, 33,4, 39,11, 40,25, 37,33, 30,39, 16,35)
    f.head(36, 14)
    f.eyes(False, "o")
    f.line("s", 14,14, 20,13, 30,14, 34,14)
    f.line("d", 18,15, 23,14, 29,15)
    f.put(14, 16, ".hhhhh ..HHjjHHh hhhHHHHhhh bkhhhhhhhhb .bkkkkkkkbb ..sIIkIk4b ..bssOkkb")
    f.put(29, 16, "...hhh .hhHHHh hHHjjHh hhhhkhb bkkkkbb b4kIkb ssOkk")
    f.put(22, 21, "...dmms ..dmfms .dmffmd dmfFFmmd bsdmddbs .bsssbb")
    # Rough dark fringe, with a square off-centre part.
    f.fill("h", 6,18, 7,10, 14,5, 33,5, 38,11, 38,19, 34,13,
           28,10, 29,13, 24,10, 17,13, 15,12, 12,20)
    f.fill("H", 8,15, 10,9, 17,5, 30,5, 35,8, 37,14, 32,10, 34,13,
           28,8, 21,9, 17,12, 18,9, 13,15, 14,11)
    f.line("j", 10,11, 16,6, 20,6)
    f.line("j", 15,10, 20,6, 24,5)
    f.line("L", 13,8, 16,6)
    f.line("j", 20,10, 25,6, 28,6)
    f.line("j", 29,6, 34,9)
    f.line("H", 12,20, 12,23, 15,28)
    f.fill("k", 10,23, 16,25, 19,28, 23,26, 29,26, 34,28, 38,23,
           37,35, 32,40, 21,40, 12,35)
    f.fill("h", 12,25, 18,29, 23,27, 31,27, 34,30, 37,26, 36,34, 31,39, 21,39, 13,34)
    f.put(13, 26, """
        jHH........hh....H..h
        hHHh....hHHjHh.hhHh.hHh
        hHjHh.hHjjLjjHHjjjHhhH
        .hHjHHjjHHhhhhHHHjjHhh
        .hHjHjhhbkkkkkkkbHHjhh
        .hHHjHHhbdsdddsbhhHjhh
        .hhHjjHhhhbbsssbhhhHHh
        ..hHjHHHhhHHjHjHHHhHhh
        ...hHhhHhHjjLHHHjhhHh
        ....hhHjhhHjHhhHjhHh
        .....hHhhHhhHhHhhHh
        ......hhHhHhhHhhh
        ........hhHhhhhh
    """)
    f.line("H", 12,14, 11,18, 12,21)
    f.line("j", 12,14, 12,16)
    f.line("j", 22,35, 25,34, 28,34)
    f.line("H", 30,35, 33,33, 35,30)
    f.line("H", 36,16, 37,19, 37,23)
    # Smuts across the temple, nose and shirt.
    for x,y in ((16,14),(18,15),(21,12),(30,14),(31,15),(15,24),(16,25),(19,24),
                (25,23),(33,24),(34,24),(5,40),(3,43),(17,43),(42,42),(43,45)):
        f.put(x, y, "h")
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def build():
    return {f"home_{draw.__name__}": draw() for draw in (farm, trapper, fisher, shieling, bees, peat)}
