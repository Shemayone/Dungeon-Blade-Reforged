"""New-style speakers outside the original camp set, on the same 48px grid.

    python3 tools/art/heroic_speakers.py [--preview speakers.png]
"""
import argparse
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

import heroic_homes
import heroic_village
from heroic_portraits import ASH, COOL, OUT, WARM, Face


def odrun():
    f = Face("412033 87412d ca7541 fdc96a", "323049 666581 adaec6 f4ecdb", COOL)
    f.coat()
    f.collar()
    # The folded edge of her linen coat and the red binding inside.
    f.fill("1", 10,34, 15,33, 25,42, 34,33, 39,34, 30,47, 21,47)
    f.fill("3", 11,34, 15,34, 23,41, 20,43)
    f.line("4", 12,34, 15,34, 21,39)
    f.line("R", 14,33, 24,41, 32,34)
    f.fill("3", 19,47, 32,35, 38,34, 26,47)
    f.line("4", 20,46, 33,35, 36,35)
    f.line("2", 25,44, 32,38, 35,37)
    f.head(36, 16)
    f.eyes(False, "T")
    # One brow lifted, one eye narrowed. Windburn at her temples.
    f.put(14, 15, "..hhHHhh .hHjjjHHh hhssmmdsbh ..dffffmds")
    f.put(29, 16, "..hhh .hHjHH hhsmdh .dmmd")
    f.put(14, 20, "sbhkkkkkkb .sb4IkIk4s .sdbbTkkbs .dmdmddds s.ffmmm")
    f.put(30, 20, "bhkkkb bkIk4b .Tkkb .ddds")
    f.put(20, 13, "..ddddddmd .fffffffmd .mdmmmmd")
    f.put(16, 25, "d....d..s .d..s..dd ..ss..ffd ..s..ffm ...sbbbbbbr ....dmppprs .....ddsdd")
    f.put(30, 26, "ds .ds .ds .ss")
    # Silver crop, the fringe swept almost to the ear.
    f.fill("k", 7,20, 7,13, 11,7, 19,3, 29,3, 36,7, 39,13, 37,22,
           34,15, 33,11, 24,11, 18,13, 14,18, 13,23, 10,20)
    f.fill("H", 8,19, 8,13, 12,7, 20,4, 29,4, 35,7, 38,13, 37,18,
           34,11, 32,9, 18,12, 12,20)
    f.fill("j", 9,16, 12,9, 19,5, 28,4, 34,7, 25,6, 21,9, 23,6, 15,11)
    f.line("L", 13,9, 19,6, 24,5)
    f.line("L", 26,5, 23,7, 20,10)
    f.line("j", 30,6, 26,9, 30,8, 33,9)
    f.line("L", 32,6, 36,10, 37,13)
    f.line("h", 10,19, 13,13, 20,8)
    f.line("j", 13,16, 18,11, 17,14)
    f.line("h", 32,8, 36,13, 36,17)
    f.put(10, 25, ".bk kGk kOk .k")
    # A bent stem, fire in the bowl, a wisp lifting off it.
    f.line("k", 28,29, 36,32, 41,32)
    f.line("k", 28,31, 36,34, 41,34)
    f.line("O", 28,30, 36,33, 41,33)
    f.put(37, 26, ".kkkkkk kGJOOROk kOrrRRok .kGJOok .kOOook .kGOok .kOok .kook ..kk")
    f.put(39, 16, "..2 .2 ..3 ...2 ....2 ...3 ..2 ..2 ...3")
    return f.image


def vergevil():
    f = Face("10263b 225150 489359 aed957", "612436 ad4e22 f39826 ffe379", WARM)
    f.coat()
    # Mail rings, sword belt and a green mantle pinned on one side.
    f.fill("k", 11,36, 34,36, 36,47, 10,47)
    for row in range(4):
        for x in range(12 + row % 2 * 2, 33, 4):
            f.put(x, 37+3*row, "23.1 .11")
    f.line("k", 12,37, 31,47)
    f.fill("o", 13,34, 34,46, 34,47, 30,47, 13,38)
    f.line("O", 15,36, 33,46)
    f.fill("k", 1,43, 6,36, 14,33, 19,34, 12,47, 1,47)
    f.fill("V", 2,43, 7,36, 13,34, 17,35, 11,47, 3,47)
    f.fill("a", 3,42, 7,37, 15,34, 10,38, 8,42, 9,38)
    f.line("A", 5,40, 8,37, 13,35)
    f.jewel(12, 40)
    f.head(36, 15)
    f.eyes(False, "t", -1)
    f.put(15, 16, ".hhhhh hHjjjHhh ..mdsshhhb ..ffffmmds")
    f.put(29, 16, "...hh .hhHjH hHssm hdmff")
    f.put(16, 23, ".dmfmmmmd ..ffmd ..mds")
    # Short, forked golden beard around a crooked smile.
    f.fill("k", 13,21, 17,26, 22,29, 25,27, 29,27, 32,28, 36,23,
           36,31, 31,38, 27,40, 25,39, 23,40, 17,36, 13,30)
    f.fill("h", 14,24, 21,30, 27,28, 32,29, 35,25, 35,31, 30,37,
           27,39, 25,38, 23,39, 17,35, 14,29)
    f.fill("H", 15,26, 22,31, 28,32, 35,27, 32,34, 28,37, 27,34, 24,38, 17,33)
    f.put(18, 27, """
        .....hhHHhhh
        ...hHjLjjHhjHHh
        ..hLjHhhhhhhjjHh
        .hjjhbkk4IkkbhHh
        .jHhh.sddds..hHh
        .hH..hhHHhh..h
        ..j..HjjjjH..H
        ...jHjLLjjHjH
        ....jjLjHjj
        ....HjH.Hj
    """)
    f.line("j", 15,27, 16,30, 19,33)
    f.line("L", 16,29, 18,31)
    # Parted hair with a widow's peak, a loose lock over his brow.
    f.fill("k", 7,19, 8,12, 12,6, 21,2, 30,3, 36,7, 39,14, 37,23,
           34,15, 32,10, 28,14, 25,11, 19,10, 14,15, 13,21, 10,19)
    f.fill("H", 8,18, 10,11, 13,7, 21,3, 30,4, 35,7, 38,14, 37,19,
           33,10, 31,8, 28,13, 24,9, 18,9, 12,16, 12,19)
    f.fill("j", 10,14, 14,7, 21,4, 28,4, 24,8, 22,6, 16,9, 17,7)
    f.line("L", 13,10, 16,7, 22,5, 25,5)
    f.line("L", 19,9, 23,6)
    f.line("j", 28,5, 25,8, 28,11, 30,7)
    f.line("L", 29,5, 27,8, 28,9)
    f.line("j", 31,6, 35,10, 37,14)
    f.line("h", 11,17, 15,12, 15,14)
    f.put(19, 8, "...jj ..jLH .jLH hLH hH h")
    return f.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)


def chamberlain():
    f = Face("22172e 4b2040 933450 de5a56", ASH, COOL)
    f.coat()
    f.fill("k", 12,31, 33,31, 37,39, 30,47, 17,47, 10,38)
    f.fill("v", 13,33, 32,33, 35,39, 29,46, 17,46, 12,38)
    f.line("a", 13,33, 16,39, 25,42, 32,40, 34,37)
    f.line("V", 15,39, 19,45, 28,47)
    # Gold chain of office over dark wine velvet.
    for x,y in ((7,38),(11,40),(15,42),(19,43),(30,43),(34,42),(38,40),(42,39)):
        f.put(x, y, ".kk. kJGk kOok .kk")
    f.put(22, 42, "..kkkkk .kGJGGOk kGJoorGOk kGOrRroOk kGOrproOk kOGoooGok")
    f.head(38, 19)
    f.eyes(False, "2", 0)
    # Long bridge, pinched mouth and heavily hooded eyes.
    f.put(15, 16, "hhhhh hHjjHHhh .ddssbhhh .mffmdssb .ssddsssb .bkkkIkkb ..s4bkk4s ...dssbs ..mdmmd")
    f.put(29, 16, "...hhh ..hHjH .hbssd hsdmff bssddd bkkIkk .4kk4s ..sbs")
    f.put(24, 19, ".dfms .dfms .dfms .dfms ..fFs ..fFms ..mFfs .dmFfmd .sdmmds .bbssb")
    f.put(20, 26, "md..d .sd..d .sd..s ..s...dd ..sdmddmmm ..sbbbbbbbb ..dsmmddds ...dssssd ....dffm")
    f.line("s", 32,27, 34,31, 33,32)
    f.line("d", 17,15, 20,14, 30,14)
    # Close-cropped steel grey, thinning over the temples.
    f.fill("k", 9,19, 10,11, 15,6, 21,4, 30,4, 36,8, 38,13, 37,21,
           35,18, 34,12, 28,10, 21,10, 16,12, 14,21, 12,23)
    f.fill("H", 10,18, 11,12, 16,6, 22,5, 30,5, 35,9, 37,13, 37,17,
           34,11, 29,9, 21,9, 15,11, 13,20)
    f.fill("j", 12,14, 13,10, 19,6, 29,5, 33,8, 23,7, 18,8)
    f.line("L", 14,10, 19,7, 26,6)
    f.line("j", 12,17, 14,12)
    for x in (18, 22, 26, 30):
        f.line("H", x,6, x-1,8)
    f.put(18, 11, ".mmmmffmfffmm ..ddmmmmmmdd ...ffffffff")
    return f.image


def build():
    return {**heroic_homes.build(), **heroic_village.build(),
            "odrun": odrun(), "vergevil": vergevil(), "chamberlain": chamberlain()}


def preview(faces, path):
    names = ("Idony Fallow", "Osk", "Merrin Sluice", "Bryde Tarn", "Quill", "Gorm Pike",
             "Edric Pask", "Ibb Wintle", "Hob Tarrant", "Jenet Tarrant", "Corm Addy",
             "Sele Addy", "Tam Reddle", "Nan Reddle", "Odrun", "Vergevil", "Hamon Threlk")
    sheet = Image.new("RGB", (1056, 644), "#171421")
    d = ImageDraw.Draw(sheet)
    font = ImageFont.load_default(size=17)
    for i, (name, face) in enumerate(zip(names, faces.values(), strict=True)):
        x = 14 + (i % 6)*174 + (87 if i >= 12 else 0)
        y = 12 + (i // 6)*212
        d.rectangle((x-1,y-1,x+160,y+160), fill="#3e1326", outline="#ae7649")
        d.ellipse((x+4,y+4,x+156,y+156), fill="#832c3e")
        sheet.paste(face.resize((144,144), Image.Resampling.NEAREST), (x+8,y+16),
                    face.getchannel("A").resize((144,144), Image.Resampling.NEAREST))
        d.text((x+80,y+178), name, anchor="mm", fill="#ffdfaa", font=font)
    sheet.save(path)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", type=Path)
    args = parser.parse_args()
    faces = build()
    if args.preview:
        preview(faces, args.preview)
    else:
        OUT.mkdir(exist_ok=True, parents=True)
        for key, face in faces.items():
            face.save(OUT / f"{key}.png")
