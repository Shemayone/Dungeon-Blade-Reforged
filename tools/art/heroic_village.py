"""Ashlode's eight speakers. Hand-inked miniatures for the 48px portrait set."""
from PIL import Image

from heroic_portraits import COOL, DARK, RED, SUN, WARM, Face


def farrier():
    f = Face("3d1926 73302a b45c33 f29947", "252138 514d6a 898aa3 d7dbd4", SUN)
    f.coat()
    # Broad shoulders in the forge light. Leather apron with brass buckles.
    f.fill("b", 0,47, 0,41, 5,38, 17,34, 30,35, 40,36, 47,41, 47,47)
    f.fill("d", 0,47, 2,41, 10,37, 18,36, 28,39, 39,37, 46,41, 47,47)
    f.fill("f", 0,45, 3,41, 10,38, 17,37, 8,40, 4,43)
    f.fill("m", 15,47, 14,39, 25,43, 38,38, 42,43, 36,42, 34,47)
    f.line("s", 41,41, 34,44, 21,47)
    f.put(4, 41, "...d.d ..f.d mmd .dm..s .m..d")
    f.put(39, 39, ".d.m. sd.dm .sd..m ..d.d")
    f.fill("k", 11,47, 10,42, 36,42, 37,47)
    f.fill("V", 12,47, 12,43, 35,43, 35,47)
    f.line("a", 16,44, 30,44)
    for x in (11, 32):
        f.put(x, 35, "kvVakk kvVaVk kVAaVk kVavvk kVaVvk kvaaVk koOOok kGJOGk koGOok kvVaVk kVavvk kvVvvk kvvvvk")
    f.head(38, 14)
    # A heavy brow, bald pate and a few spark scars.
    f.fill("k", 10,21, 10,15, 13,9, 18,6, 25,5, 32,7, 36,11, 38,18, 37,23)
    f.fill("s", 11,20, 12,14, 14,10, 20,7, 27,6, 33,9, 36,13, 37,21)
    f.fill("d", 13,19, 14,12, 19,8, 28,7, 34,11, 36,20)
    f.fill("m", 15,18, 16,11, 21,8, 28,8, 33,11, 34,18)
    f.fill("f", 16,15, 19,10, 25,8, 30,10, 24,12)
    f.put(19, 9, "...FFF .FFFf FFf")
    f.line("d", 17,15, 22,14, 30,14)
    f.line("f", 19,15, 27,15)
    f.line("F", 28,13, 33,11)
    f.put(15, 11, ".md .sd.s .d")
    f.put(32, 13, "s.d md")
    f.eyes(False, "o", 1)
    f.put(14, 16, ".kkhhhkk ..jLjHhhhk kHHhhHHhhkk hhbbsssbbbs .bkkkkkkkbs ..s44kIk4b ...s4okk4")
    f.put(29, 16, "....hhk ..hhHjhk khHHhhk .hsbbb skkkkkk .b4kIkb ..4okk")
    f.put(14, 23, ".dsssbsss .sfmdddss d.b..ffm ..s..dd")
    f.put(30, 23, "dssbbs .fmds ..b.m")
    f.put(23, 21, "...mfs ...mfms ..dmffds .dmfFFfds sbbddmmbb .sbbsbbs")
    f.put(10, 21, ".mds .34m .I4b .2d")
    # Steel-grey beard combed into blunt, uneven locks.
    f.fill("k", 12,23, 16,27, 24,29, 35,27, 37,22, 38,31, 35,39, 28,43,
           26,42, 23,44, 18,41, 17,42, 12,36)
    f.fill("h", 13,26, 17,28, 29,30, 36,27, 36,34, 32,39, 27,42, 19,40, 14,35)
    f.put(13, 26, """
        jHh.....hhHh...hhHH...h
        jHjH..hHjLjHhhHjjHHH.hh
        HjjHHhHjLjHhHHhHjjHhhh
        HjhHhjjHhhhkkkkkhhjHhhH
        hjHHjHhhbsddmmmdbkhHHhh
        hHjjhhHhhhhHHHHhhhHhhH
        jhHjHjHHhhjLLjjHhhHhh
        HhjLjHhHHjHhHjHHhhHhHh
        .HhjHhjhHjhhhHjjHhhHh
        .hjhhhjjHHHjhhjHHhhHh
        ..hHhjLHhHjLHhHHhhHh
        ...hhjHhhHjHhHHh.hH
        ....HhHHhhHHhhHhh
        ......hHhhHHhHhh
        ........hHhhHh
    """)
    return f.image


def alewife():
    f = Face("4e1733 9f2031 e44230 ff8757", RED)
    f.coat()
    # Cream shift and the shawl knotted over it.
    f.fill("1", 1,47, 6,40, 15,36, 26,44, 35,35, 44,41, 47,47)
    f.fill("3", 3,47, 7,40, 17,40, 24,46, 34,38, 43,42, 45,47)
    f.line("I", 6,47, 10,42, 14,41)
    f.line("2", 16,43, 19,47)
    f.line("2", 34,43, 31,47)
    f.collar()
    f.put(21, 42, "...kkk .kkaaVk kVAaaVVk kVavvVk .kVvVakk ..kkkVaVk")
    f.fill("k", 8,29, 7,15, 14,9, 34,8, 38,14, 38,27, 33,32, 13,33)
    f.head(36, 15)
    f.eyes(iris="T", look=1)
    f.put(15, 16, ".hhHHHh hHjjHHhhb hsdddmmms")
    f.put(30, 16, "..hHHh .hHjjh hhsssd")
    f.put(14, 23, "s.dsbbss .sfmmmds .dpppmd .ddddd ..dmd.s")
    f.put(30, 23, ".sbbd .fmd .ppp .dd")
    f.put(20, 27, ".s.......ds bdmfmmmmmmdb .brRRrrRRrb ..bkkkkkkb ...rRppRr ....sdds ....mffm")
    f.put(16, 24, ".4. .I4 ..4")
    f.put(8, 13, "khhHHjjHh kHjjjHHhh kjHHhjHh kHhhHjh khkhjhk khHjHh .HhHHh ..hHh .hhk")
    f.put(34, 13, "hHHhk .HjHhk .hHjhk ..hHhk ...hk ..khk ..kk")
    # A saffron headcloth, tied at the side. The tally chalk goes behind her ear.
    f.fill("k", 6,16, 7,9, 12,4, 20,2, 29,2, 36,5, 40,12, 39,17, 26,13, 16,15, 9,19)
    f.fill("o", 7,16, 8,9, 13,5, 20,3, 29,3, 35,6, 39,12, 38,16, 25,12, 14,15)
    f.fill("O", 8,12, 12,6, 21,3, 26,3, 33,6, 36,12, 25,9, 15,11)
    f.fill("G", 10,10, 15,5, 22,4, 29,5, 32,9, 22,8)
    f.line("J", 14,8, 19,5, 25,5)
    for x in (13, 19, 26, 32):
        f.line("O", x,6, x-1,9)
        f.line("o", x-1,9, x-2,11)
    f.line("k", 8,14, 14,11, 25,9, 34,10, 39,13)
    f.line("G", 8,16, 14,13, 24,11, 34,12, 38,14)
    f.line("J", 11,14, 15,12, 22,11)
    f.put(5, 12, ".kk..kk kGOkOGOk kJGGGok .koOOk .kGOok kJGOk kGok kOk .k")
    f.put(5, 17, "...kk ..kI3k ..k43k .kI3k .k43k kI3k k43k .kk")
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def hob():
    f = Face("333324 5e652b 97ac43 e0e990", "44374b 8f7e82 d7c7ae fff6d8", SUN)
    f.coat()
    # Woven shirt, moss-green kerchief.
    f.fill("1", 1,47, 6,40, 15,36, 29,42, 36,36, 44,41, 46,47)
    f.fill("2", 2,47, 7,40, 13,38, 21,47)
    f.fill("3", 3,47, 8,40, 13,39, 20,47)
    f.fill("2", 31,47, 36,38, 44,42, 46,47)
    f.fill("3", 35,39, 43,42, 45,47, 42,44, 34,41)
    f.line("I", 4,45, 7,41, 12,40)
    f.line("2", 10,43, 9,47)
    f.line("2", 13,41, 16,47)
    f.line("1", 38,42, 41,47)
    f.line("3", 36,43, 39,47)
    f.collar()
    f.fill("k", 7,33, 8,15, 16,8, 35,12, 38,17, 37,31, 35,34, 11,36)
    f.head(37, 18)
    f.eyes(False, "2", -1)
    f.put(13, 16, "...hHHhh ..HjLLjjHh hHjjHhhhHhh .hhsdddsbhh ..bkkkkkbbb ...b4kI44bs ...s42k4sd")
    f.put(29, 16, "..hHHhh .HjLLjHh hHHhhHhh .ssdds .kkkkkb b4kI4bs .s2k4s")
    f.put(13, 23, "sdssbbbbss d.smmddds .s.dsssd .s..dd..s ..s....sd")
    f.put(30, 23, "ssbbs mmdds ds.d .d.s")
    f.put(23, 22, "..mdfs .dmffss .mfFfms dfFfmds bssddsb .hbssb")
    f.put(7, 15, "..khHHhk .kHjjhHk kHjLHhkk kHjHHhk kHjhHhk kjHh .kH .kHk kHhk kHhk kjhk kHjk .kHhk khHhk .khHHk ..khhk")
    f.put(35, 15, "hHhk HjjHk .HjHk .hjHk ..hHk ..hjHk ..kHhk ...khk")
    f.fill("k", 12,25, 16,28, 24,29, 31,29, 36,26, 36,35, 32,40, 31,44,
           28,43, 25,47, 20,43, 18,44, 14,38)
    f.put(13, 27, """
        Hhh....hHjjH..hHjH....h
        jHhh..HjLLjhHHHjjjH..hh
        HjHHhHjLjjHhjHHHHjjjHhh
        hjjjHjjHhhkkkkkkhhhHHh
        hHjLHhhkkbb4444bkkhHhH
        .hjjHhHHhhbbssbhHhHhhH
        .hhHjHjjHhHjjjHhHjHhHh
        .hHjLHjLLHHjjLjhHjHhh
        ..hjjHHjLjHhhjjHHHhh
        ..hHHjhHHjHjjHhHjHhh
        ...hhjHhhHjLjjhHjhh
        ...hHjLhHHHjjHhHjHh
        ....hHHhHjHhHhHHHh
        ....hhHhhjLHhHjHhh
        ......hHHjHhHjHHh
        .......hhHHjHhhHh
        .........hHjhh
        ..........hHh
        ...........h
    """)
    # Worn straw brim and a thin strip of leather round its crown.
    f.fill("k", 9,12, 12,6, 19,2, 29,2, 35,5, 39,12)
    f.fill("O", 10,12, 13,6, 20,3, 28,3, 34,6, 37,12)
    f.fill("G", 13,10, 15,6, 20,4, 28,4, 32,7, 26,8)
    f.line("J", 15,7, 21,4, 27,4)
    f.line("o", 13,9, 25,7, 32,8)
    f.line("h", 10,10, 24,11, 37,10)
    f.fill("k", 1,11, 23,12, 45,10, 46,12, 36,16, 20,17, 6,15)
    f.fill("O", 3,12, 28,13, 44,11, 39,14, 24,16, 9,14)
    f.line("J", 4,12, 17,13, 28,13)
    for x in range(7, 41, 4):
        f.put(x, 13, "Go .O")
    # Willow switch between his teeth.
    f.line("k", 2,28, 8,33, 16,34, 22,31)
    f.line("a", 3,28, 9,32, 16,33, 22,31)
    f.put(3, 28, "AAa .aV")
    return f.image


def jenet():
    f = Face("4c1424 9a2028 e44a2c ff9248", RED, SUN)
    f.fill("k", 5,37, 7,14, 14,6, 32,6, 39,12, 42,31, 39,29, 42,36, 34,34, 32,39, 12,39, 10,34)
    f.fill("h", 6,34, 9,13, 35,10, 40,28, 37,25, 40,34, 32,32, 29,37, 14,37, 12,30, 11,34)
    f.coat()
    f.collar()
    f.put(19, 43, "koooooook koGOooOGk khhGOOohk kHhoGOohk kHoOooGok")
    f.head(36, 16)
    f.eyes(False, "o")
    f.put(15, 16, ".hhHh hHHhhHhh hssdddhhhb .mfffmdssb .kkkkkkkkb .b44kIk4bs ..b4ok4sd")
    f.put(29, 16, "....hh .hhHHh hhhsds bsddm .kkkkkb b44kIkb .b4oks")
    f.put(14, 23, ".ssbbsd ..dfmffd .dsmmsdm ..dmsmd.s")
    f.put(30, 23, ".sbsd .fmf .dsd .dsm")
    f.put(21, 28, ".sdmdmmmds .drRRrrrs .rbkkkkkbr ..rRpRrs ...sdds ..dffm")
    f.put(30, 29, "...b ..sb .ob .s")
    # Copper bob. The heavy fringe parts in points across her forehead.
    f.fill("k", 6,25, 7,14, 12,7, 21,3, 32,4, 38,10, 41,20, 39,29, 34,16,
           36,20, 29,13, 30,17, 25,13, 22,16, 21,12, 14,19, 15,16, 10,22)
    f.fill("H", 8,21, 8,15, 13,8, 21,4, 31,5, 37,10, 40,19, 39,25, 35,15,
           28,10, 28,14, 24,11, 23,14, 21,9, 15,16, 17,11, 12,17)
    f.fill("j", 10,17, 14,9, 21,5, 30,6, 34,9, 25,8, 19,8, 16,12, 15,10)
    f.line("L", 13,12, 16,8, 22,6)
    f.line("h", 8,22, 14,12, 16,9)
    f.line("j", 22,6, 24,9, 24,13)
    f.line("L", 27,7, 31,9, 32,11)
    f.line("j", 33,8, 36,12, 38,18)
    f.line("k", 12,17, 10,26, 13,33)
    f.put(7, 18, "..jH .jHh .jHh jHhh jHh HHh Hhh hhHh hhHh .hjHh .hjHh ..jHHh ..hjjHh ...hHHHh ....hh")
    f.put(35, 21, ".Hjh .hHh hHHh hHjH HjHh HjHh Hjh HhhH HhHj h.Hj ..hHj ..hHHh ...hh")
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def corm():
    f = Face("18292a 365333 749137 b1c65a", "30182b 653326 9a6332 e7a663", WARM)
    f.coat()
    f.collar()
    # Linen under the green tunic. His mark in red thread.
    f.line("3", 15,34, 26,42, 34,34)
    f.line("I", 14,35, 25,43, 35,35)
    f.put(32, 39, "R.R .R. R.R")
    f.put(24, 45, ".Gok .okk .vVk")
    f.head(35, 18)
    f.eyes(iris="t", look=-1)
    f.put(15, 16, ".hhhhhh hHjjjjHhh hhdmmmdshh")
    f.put(30, 17, ".hHHhh hHjhhd")
    f.put(16, 23, "..ddmmdd .mffmfms .dmsmdm .ds.dm")
    f.put(30, 24, ".fmd .ds .s")
    f.put(20, 27, ".d......ds sdmmmmmmmds bbdmmmmmdkb .kbkkkkkb ..bIIIIb ...srRs ...mffm")
    f.put(9, 15, "kHjjHhk kHjHhhk kjHhHk kHHhhk khHhh .hHhh ..hh .kHh .hJh ..Hh ...h")
    f.put(34, 15, "hjHhk .hjHhk .hHjhk ..hHhk ..hHhk ..kHhk ..hHhk ..hhh ...h")
    # Riveted helmet under a battered wool cap.
    f.fill("k", 7,13, 25,6, 40,12, 39,17, 30,16, 20,16, 9,18)
    f.fill("2", 8,13, 26,9, 39,13, 38,16, 30,15, 22,15, 10,17)
    f.line("4", 9,15, 22,13, 37,13)
    f.line("3", 10,16, 22,14, 31,14)
    for x, y in ((12,15), (19,14), (26,14), (33,14), (37,14)):
        f.put(x, y, "I 1")
    f.fill("k", 6,13, 7,7, 14,3, 24,1, 34,3, 39,7, 43,11, 42,13, 25,12, 9,15)
    f.fill("H", 7,12, 8,8, 14,4, 24,2, 33,4, 38,8, 40,11, 25,11)
    f.fill("j", 8,11, 13,6, 22,3, 29,4, 33,8, 25,7, 22,9, 17,7)
    f.line("L", 11,9, 16,5, 23,3)
    f.line("h", 13,11, 14,8, 18,5)
    f.line("H", 22,4, 21,7, 22,9)
    f.line("H", 27,4, 31,9)
    f.line("h", 8,12, 25,9, 38,10)
    f.line("j", 8,13, 25,10, 41,11)
    f.line("L", 10,13, 22,11)
    f.put(35, 10, "kk jkk .H")
    return f.image


def sele():
    f = Face("282139 595572 968cab cccbd9", "252037 514965 8c8cab e1e4e6", SUN)
    f.coat()
    f.collar()
    for x, y in ((8,38), (11,37), (15,38), (19,41), (32,40), (36,37), (40,39)):
        f.line("a", x,y, x+3,y+5)
        f.line("A", x,y+1, x+2,y+4)
    f.put(23, 41, "..kkk .kJGOk kJGkoOk kGkvkOk kOkkoOk .kOGOk ..kkk")
    f.head(37, 17)
    f.eyes(iris="3")
    f.put(15, 16, ".hhhHHhh hHjjjHHHh hhsddsdsh")
    f.put(29, 16, ".hhHHH hHjjHH hssdss")
    f.put(14, 22, "s.ds444bs .dssbbbs dmfffmd .ssddd..s ...ss..sd .....ds")
    f.put(30, 23, "sbbbs .mff .dds .dsd")
    f.put(21, 27, "..s.....s .smdmmdmds sbdrRRrrds ..bbbbbbrs ..sRprrs ...dssd ...mffd")
    # Frosted hair and a plait tied with violet over the shawl.
    f.fill("k", 7,24, 7,14, 11,8, 20,3, 30,4, 37,8, 41,17, 39,28, 35,22,
           34,17, 29,12, 30,15, 23,11, 18,16, 17,14, 12,20, 13,26)
    f.fill("H", 8,23, 8,14, 12,9, 19,5, 25,4, 34,7, 39,14, 39,23, 36,19,
           34,15, 27,9, 28,13, 23,9, 18,14, 18,11, 10,20)
    f.fill("j", 10,15, 13,9, 22,5, 28,5, 32,8, 23,7, 17,10, 16,9)
    f.line("L", 13,12, 16,8, 22,6)
    f.line("h", 10,21, 11,16, 15,11)
    f.line("j", 24,7, 21,11, 19,13)
    f.line("j", 28,6, 34,10, 37,17)
    f.line("h", 33,8, 37,12, 39,21)
    f.line("j", 10,22, 9,16, 13,11)
    f.put(8, 21, "kHjhHk kjLhjHk kHjHjjk .khjjHk .khhHk")
    for x, y in ((7,25), (8,30), (10,35), (11,40)):
        f.put(x, y, ".kHHhkk kHLjjhHk kjHjHjHk kHhhHjhk .khjjHhk ..khHHk")
    f.put(12, 44, "krrrRk kRpRRk .khjHhk khjLhhk")
    # Goose crook at her other shoulder.
    f.fill("k", 38,47, 42,28, 45,26, 47,27, 47,34, 45,35, 44,39, 43,47)
    f.line("o", 40,47, 43,30, 45,28, 47,29)
    f.line("O", 39,47, 42,32, 44,28, 46,28)
    f.line("G", 41,36, 42,31)
    return f.image


def tam():
    f = Face("381f28 724336 ad7348 e6ad6c", DARK, COOL)
    f.coat()
    f.collar()
    f.fill("2", 18,39, 24,42, 30,39, 28,47, 21,47)
    f.line("4", 18,39, 24,43, 30,39)
    f.line("3", 23,43, 24,47)
    f.head(39, 20)
    # Long nose, drawn cheeks, two days' beard. Looks down.
    f.eyes(False, "t")
    f.put(15, 17, "..hhHHhh .hHjjhHHh hhdmmmmssh ssddmmmds .kkkkkkkb .b4kIk44b ..stk44b")
    f.put(29, 17, "..hhHh .hHjHHh hhddds sdmmms .kkkkkb b4kIk4b .stk4b")
    f.put(15, 24, "ssbbbbss sdffffms .sdmdmd ..sddds ..sddss ...sss..s ....b...s")
    f.put(30, 24, ".sbbs ..md .sdd .sd .s")
    f.put(24, 21, "dmfs .mfs .mfms .mfms .mfFs .mfFs dmFFmd bsdmsb .sbbs")
    f.put(22, 30, "..dmmmfmd .sddmmdmds .bbbbbbbbs ...rrds ..ddssmd ..ffmmmd .dmmsms")
    f.put(20, 33, "b.d .s.b...d...s ..b.d...s.b. ...s..d..s ...d.s..b")
    f.put(9, 15, "kHjjHhk khjHhhk kHHhhk khHhh .hHhh ..hh .kHh ..Hh ...Hh ....hHh ....hh")
    f.put(35, 15, "khHhk hHjHk .hjHk ..hHhk ..hHhk ..hhk ..hhk ..hhk ..hHhk ..hh")
    # Dark felt, faded red band and one of the crows' quills.
    f.fill("k", 7,14, 11,6, 14,3, 21,2, 28,3, 32,2, 36,5, 39,14)
    f.fill("i", 9,13, 12,6, 16,4, 21,3, 28,4, 32,3, 35,6, 37,13)
    f.fill("1", 10,12, 14,5, 18,4, 24,6, 21,8, 24,12)
    f.line("2", 12,10, 15,6, 19,5)
    f.line("k", 22,4, 27,8, 30,8)
    f.fill("r", 9,10, 28,12, 37,11, 37,14, 9,13)
    f.line("R", 10,11, 25,13, 37,12)
    f.fill("k", 2,12, 23,14, 43,13, 44,15, 35,18, 19,17, 7,16, 2,14)
    f.line("2", 3,13, 23,15, 42,14)
    f.line("1", 7,14, 24,16, 39,15)
    f.fill("k", 32,12, 35,6, 44,1, 41,8, 34,13)
    f.fill("1", 34,11, 36,7, 42,3, 40,7, 35,11)
    f.line("3", 33,12, 39,6, 42,3)
    f.line("k", 40,6, 42,5)
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def nan():
    f = Face("16283b 15505b 22897d 76d0a6", "5a2724 a95721 ec9b27 ffe475", COOL)
    # A child's narrower shoulders, round jaw and short nose.
    f.fill("k", 4,47, 8,42, 17,38, 20,32, 30,32, 31,38, 41,43, 44,47)
    f.fill("V", 6,47, 9,43, 17,39, 31,39, 41,44, 43,47)
    f.fill("a", 9,45, 14,41, 18,41, 14,44, 13,47)
    f.fill("s", 18,36, 29,34, 30,39, 25,43, 18,39)
    f.line("4", 15,39, 24,45, 32,39)
    f.line("3", 15,40, 24,46, 32,40)
    f.fill("k", 6,28, 8,13, 19,6, 33,7, 40,16, 41,30, 37,38,
           28,37, 19,36, 10,39, 11,36, 6,37)
    f.fill("h", 7,27, 9,14, 17,8, 33,9, 39,17, 40,31, 37,37, 23,35, 12,37, 13,34, 7,36)
    f.fill("k", 10,24, 14,15, 28,11, 36,17, 38,28, 34,34, 29,38, 22,38, 15,34)
    f.fill("s", 11,24, 15,16, 27,12, 35,18, 37,28, 34,33, 29,37, 22,37, 15,33)
    f.fill("m", 13,24, 16,16, 27,14, 33,18, 35,28, 31,34, 25,36, 18,33)
    f.fill("f", 15,25, 16,16, 25,16, 31,19, 28,23, 24,30, 19,30)
    f.put(14, 20, "..hhHHh .hHHjjhhs hsdffffds .dkkkkkkb .k44kIkkIs .bIIkTTk4s ..s4Tkk4s ...dsssd")
    f.put(29, 20, "..hHHhh .hHjjHh smmdmd .kkkkkb b4kIkk4b sIkTTk4s .sTkk4s ..dssd")
    f.put(24, 25, "..fs .mff .fFFm dmsmds .sbb")
    f.put(15, 27, ".fmmdd .ppppd dpppdm .dsdm")
    f.put(31, 28, "dppp dppd .dd")
    f.put(21, 30, ".d......d .bsmmmmsb ..bIIkIb ...bRRb ...sds ...ffm")
    # Tousled crop and a pair of tufts at the crown.
    f.fill("k", 7,26, 7,16, 12,10, 19,7, 16,3, 21,4, 24,7, 28,3, 34,2, 29,7, 36,10,
           40,17, 41,26, 38,33, 34,18, 32,20, 28,16, 28,20, 22,18, 17,20, 14,26, 13,20)
    f.fill("H", 8,24, 9,14, 15,10, 22,8, 19,5, 24,8, 29,4, 31,4, 27,8, 34,10,
           39,16, 39,28, 34,16, 33,18, 28,14, 27,18, 22,16, 17,19, 13,22, 13,17)
    f.fill("j", 10,18, 13,13, 19,9, 28,8, 34,12, 36,16, 28,12, 24,15, 23,12, 16,14)
    f.line("L", 13,14, 19,10, 24,9, 30,10)
    f.line("L", 25,8, 29,4)
    for x, y in ((12,15), (16,13), (21,11), (26,11), (31,13), (36,16)):
        f.put(x, y, "jL HjL Hjj hHj hHj .hH .h")
    f.put(8, 23, ".jHh jLHh jHhh jHh Hjh Hjjh hjjh hHjh hHjh .hHjh ..hHj ...hjh")
    # Digger's glove, much too large. Bent thumb and a buckled cuff.
    f.ink.update({"l": "#482032", "c": "#883f28", "C": "#c4662d", "B": "#eea954"})
    f.put(30, 31, """
        ........kkk
        .....kkkBCkk.k
        ..kkkBCkCcckBCk.
        .kBCkCckCcckCck
        .kCckCckccckcck
        .kCckcckccckcck
        .kcckcclccclcck
        ..kccccccccccck
        kkkclCBCCCcccck
        kBCCkcccclccclk
        kccCCklllcccclk
        .kcccclccccclk
        ..kccccccclllk
        ...kkkkkkkkkkk
        ...kBBCCGGCcck
        ...kCCcGllGclk
        ...kclllGGlllk
    """)
    return f.image


def build():
    return {draw.__name__: draw() for draw in (farrier, alewife, hob, jenet, corm, sele, tam, nan)}
