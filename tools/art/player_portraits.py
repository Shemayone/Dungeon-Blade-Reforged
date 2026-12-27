"""The looter, in the same 48px hand as the people of the camp.

    python3 tools/art/player_portraits.py [--preview atlas.png]

One square per layer. The order in portrait_layers.txt is also read by
figure.rs. Keep the brow and iris on the face so shaven heads have both.
"""
import argparse
from pathlib import Path

from PIL import Image

from heroic_portraits import Face
import portrait_kit
from sculpt import RAMPS

OUT = Path(__file__).resolve().parents[2] / "godot/art/heroic/looter/portraits.png"
ORDER = Path(__file__).with_name("portrait_layers.txt").read_text().split()
SIDE, COLUMNS = 48, 8


def inks(name, indices):
    return " ".join(RAMPS[name][i].tobytes().hex() for i in indices)


class Layer(Face):
    def __init__(self):
        super().__init__(inks("dye", (2, 3, 5, 6)), inks("hair", (2, 3, 4, 5)),
                         inks("skin", range(2, 8)))
        self.ink["e"] = "#3f8fb0"  # EYES in wardrobe.rs
        self.ink["l"] = "#" + inks("hair", [6])


def shoulders(woman, build):
    f = Layer()
    p = f.fill
    n = 16 + woman - build
    a = 48 - n
    edge = 3 - build
    p("k", edge,47, 4,42, 9,39, n,35, n,30, a,30, a,35, 40,39,
      44,42, 47-edge,47)
    p("b", edge+1,47, 5,42, n+1,35, n+1,31, a-1,31, a-1,35, 43,42, 46-edge,47)
    p("d", edge+2,47, 7,41, n+1,36, n+1,32, 24,39, 29,39, 32,36, 41,41, 44,47)
    p("m", 5,46, 8,41, n+1,36, 22,42, 26,44, 34,40, 42,43, 35,44, 30,47,
      25,46, 22,47, 14,44, 10,43)
    p("s", 13,41, 21,42, 26,45, 28,43, 35,41, 28,45, 26,47, 21,44)
    f.line("f", 7,42, 11,40, n,38, 19,40)
    f.line("f", n+1,35, 23,41)
    if build == 1:
        f.line("F", 7,42, 12,40)
        f.put(9,43, "fmmds ffmmmds ...mmds ....mmds")
        f.put(35,42, "mffm .mFFfm ...mfm")
    elif build == 2:
        f.line("s", 9,44, 15,45, 18,47)
        f.line("d", 21,42, 26,44, 33,41)
    return f.image


def head(style):
    f = Layer()
    put = f.put
    chin, jaw = {
        "square": (37, 15), "broad": (36, 14), "gaunt": (37, 19), "hawk": (37, 17),
        "old": (36, 17), "sharp": (35, 19), "soft": (35, 17), "stern": (36, 17),
        "crone": (36, 19), "round": (35, 15),
    }[style]
    f.head(chin, jaw)
    f.eyes(brow=False, iris="e")
    put(19,22, "eke")
    put(31,22, "eke")
    if style in ("soft", "sharp", "round", "stern", "crone"):
        put(14,19, "kk..kkkkk .kkk")
        put(30,19, ".kkkk.k .....k")
    if style in ("old", "crone"):
        put(18,13, "....dddd .ddmmmmmmdd ..mmdddddmm")
        put(15,23, ".sbddssb ..msbbd .d.....d")
        put(30,23, "sdbbs .sds.d")
        put(19,26, "...s ..sf .sf .s s")
        put(29,26, "..s ...b ...s")
        put(22,29, "sbbsbbbs .dbbbds ..mdmd")
        put(15,16, "..kkkkhh .hHjjjHHkk hHHLHHhhh")
        put(29,16, "...kkk .khjjH khHHhH")
        if style == "crone":
            put(16,19, "bssbbbbb")
            put(29,19, "bbbbb")
            put(24,22, "..dfm ..dFf .sdfFm .bbmds ..sbb")
            put(21,29, "srrbrrbr .brRrb .dsdd")
            put(17,26, "bF")
    elif style == "square":
        put(15,16, "..kkkkk khHjjHHkk khhhhHHhhk ......kkh")
        put(29,16, "...kkk .khHHh khhhh")
        put(20,29, ".sbbbbbbbs .sdddsssd ...sbbbs ...dmffmd")
        put(18,25, "..mmd ...ds ....s")
        put(25,18, "sd .b")
    elif style == "gaunt":
        put(15,15, "..kkkk .hjjHHkk hhbbhhhkk .......kk")
        put(29,16, "..kkkk .hHHhh khhs")
        put(15,24, "dsffFf dddmmd .ssds ..ss ..bs ...s")
        put(22,28, ".......sbs bbbbbbbbs .dmdds ...bs")
        put(30,25, "...sd ..ds ..s")
        put(24,33, "mffm")
    elif style == "hawk":
        put(15,16, "khHHHh hHjjjjHHk .kkhhhHHhk .....kkkhk")
        put(29,16, "....kk ..khHHh kkHHHh hhh")
        put(25,20, ".ms .ffs .mfms .mfFs dbmFfm bbsdds .sbbb")
        put(20,29, ".dbbbbbbbbs ..dmmddss ...sbbss ...mffm")
        f.line("s", 18,26, 21,27, 21,29)
    elif style == "broad":
        put(15,16, "khhHHhh .hHjjHHhhk .kkhhhHHhh ......kkk")
        put(29,16, "....kk .khHHH hhHHhh")
        put(23,23, "..mmFmm .dmfffmd sbsmmdsb .bbssbb")
        put(20,28, "b........s .bbbbbbbb .sdddsssd ..sbbbss")
        put(17,26, "smmd .ssf ...s")
    elif style == "soft":
        put(15,16, "..hhHHh .hh...hh h.......h")
        put(29,16, "..hhHh .h...h")
        put(24,24, ".mfFm .sdmd .mbb")
        put(21,28, ".drRrRrd sbrbbbr .dRpRr ...ds")
        put(17,25, "dfm.m. .mdm")
    elif style == "sharp":
        put(15,15, "...hhhh .hHHjjHh hh.....Hh ........hh")
        put(29,15, "....h ..hHHh .hh..h h")
        put(19,28, ".b.....rd ..brrbbr ...dRRr")
        put(15,25, ".mmFff .ddmm ..sd ...s")
        put(19,24, "d..d .sd..d")
        put(31,24, "d.d .d")
    elif style == "round":
        put(15,16, "..hhhh .hjjHHh hh....hh")
        put(29,16, "..hhh .hHHHh h....h")
        put(16,25, "dmmmddm .mfffm .dmmm")
        put(24,24, "dmffm .smds ..bb")
        put(20,28, ".r.....r .brRrRrb ..rIIIr ...RRr")
    elif style == "stern":
        put(15,16, ".hhhhh hHjjHHHhh ....hhHHhh .......hh")
        put(29,16, "....hh ..hHHH hHHhh hh")
        put(22,29, ".rRrRrd rbbbbbr .dmRrd")
        put(17,25, "fmmds .mmmds ....d")
        put(30,26, ".sd .s")
    return f.image


def mark(style):
    f = Layer()
    if style == "scar":
        f.put(18,13, "...dF ...sF ..sF ..sF .bF .d ... .d ... sF sF sF bF")
        f.put(16,26, ".sF .s s")
    elif style == "ink":
        f.put(22,10, "...t ..tut .tt.tt tt.t.tt .tt.tt ..tTt ...t ...t")
        f.put(14,23, "t..t ..ttt ..tuttt ...t.t ....t.t .....t .....t")
        f.put(32,23, "..t .tt tt .t t")
    elif style == "paint":
        f.put(15,12, "...Ttt ..TutT .TutT .Ttt .tt")
        f.put(14,23, ".ttTTtt .tTTuuTT ..tttTuTT ...tt.TuTt .....t.TTt ........tt .........t")
        f.put(30,23, ".tTTtt TuuTt tTTt ttt tt t")
    elif style == "patch":
        f.line("k", 11,18, 19,21, 36,13)
        f.line("i", 11,17, 19,20, 36,12)
        f.put(14,18, """
            ..kkkkkkkk
            .k22211111k
            kk311iii11k
            .k11iiiiikk
            .k1iiiiikk
            ..kiiiikk
            ...kkkkk
        """)
        f.put(15,20, "Go o")
    return f.image

def beard(style):
    f = Layer()
    p = f.fill
    if style == "stubble":
        f.put(14,26, """
            h...................h
            .h.................h
            .hh...............h
            ..h.h.............h
            ...h.............h
            ....h.h.........hh
            .....h.........h
            ......h.h....h.h
            .......hh.h...h
            .........hhhhh
        """)
        return f.image
    if style != "moustache":
        tip = {"short": 38, "full": 43, "forked": 40}[style]
        p("k", 13,24, 17,28, 22,31, 29,31, 35,26, 34,33, 30,tip-1,
          24,tip, 17,tip-4, 14,31)
        p("h", 14,26, 17,29, 22,31, 30,31, 34,28, 33,33, 29,tip-2, 24,tip-1,
          17,tip-6, 15,31)
        p("H", 15,28, 20,31, 24,33, 29,32, 32,30, 29,tip-4, 24,tip-2, 18,tip-6)
        f.put(17,30, "jH .jLHH ..jHj ..HhH")
        f.put(23,32, "hHHHHhh HjjLjHH .jLjHh ..jHHh")
    f.put(17,27, """
        ......hhh.hhhh
        ....hHjjHhHjHHh
        ...hHjLHhhhHHjHh
        ..hHhhbbbbb.hHHh
        .hHh...........hh
    """)
    if style == "moustache":
        f.put(13,28, "kh...kh .Hh.hHh .hjjHh ..hHh")
        f.put(32,28, "...kh .h.Hh .HHh ..h")
    elif style == "full":
        f.put(15,32, """
            kHjHHhhh.HHHjjHHhHhk
            khHjLjjHHHjjLjHhHHhk
            .khHjjHhHjjLjHhHjhhk
            .kHhjHhhHjLjHhHjjhk
            ..kHHhjHjLjHhHjHhhk
            ..khHhHjjjHhHjHhhk
            ...kHhHjjHhHjHhHhk
            ....khHjHhHjHhHhk
            .....khHhHjHhhhk
            ......khhhHhHhk
            .......khhHhhk
            ........kkkhk
            ...........k
        """)
    elif style == "forked":
        f.put(17,34, """
            .khjLjjHHHjLjHhhk
            ..khHjjjHhHjHhjhk
            ..khHjjHhkhHjjHhk
            ...khjHhhkhHjHhhk
            ...khHhhkkkhHhhk
            ...kOJGOk.khHhhk
            ...koOGok.kOGJOk
            ...khHjhk.koOGok
            ..khjHHk..khjHhk
            ..khHhk....khHHhk
            .khhk.......khHhk
            .kk..........kkk
        """)
    return f.image


def hair_back(style):
    f = Layer()
    p = f.fill
    if style == "tail":
        p("k", 20,10, 10,7, 5,11, 5,24, 2,35, 7,32, 5,39, 13,34, 18,22)
        p("h", 17,11, 11,8, 6,12, 6,25, 4,32, 9,29, 7,36, 12,32)
        p("H", 11,9, 7,12, 7,27, 11,18)
        f.line("j", 10,10, 7,13, 7,21)
        f.line("L", 8,12, 7,15)
        f.put(11,7, "kkko oGJGk OGOk oOk")
    else:
        p("k", 12,11, 7,19, 6,32, 2,41, 12,40, 23,46, 45,42, 41,32,
          41,17, 33,9)
        p("h", 12,14, 8,19, 7,33, 4,39, 14,38, 22,41, 43,41, 40,33, 39,18, 30,9)
        p("H", 39,22, 38,32, 41,38, 37,36, 34,30)
        f.line("H", 9,25, 9,33, 7,37)
        if style == "mane":
            p("k", 11,10, 5,13, 2,21, 5,20, 1,32, 5,30, 3,38, 12,29)
            p("H", 11,11, 5,15, 4,19, 7,17, 3,29, 8,24)
            p("k", 36,10, 42,15, 45,23, 42,21, 46,34, 40,32)
            p("h", 39,14, 41,16, 43,21, 41,20, 44,31, 40,28)
    return f.image


def plait(f, x, y):
    for i in range(5):
        f.put(x + i % 2, y + 3*i, """
            kHHhhHhk
            khjjHLHk
            .khjLHhk
            .khHjhhk
        """)
    f.put(x, y+15, ".kOGJGk ..kOok .kHjHhk kHjLHhk khjHhk khHhk khhk k")


def hair(style):
    f = Layer()
    p = f.fill
    l = f.line
    put = f.put
    if style == "ring":
        put(8,10, """
            ....kkk
            ..kkHjk
            .kHjLhk
            .kjLHhk
            kjLHHk
            kHjHhk
            kjHHhk
            kHhhhk
            khh.Hk
            kh.hhk
            ...khk
        """)
        put(34,11, "kk kHhk .kjhk .kLhk .kHHk .kHhk .khhk .khk ..kk")
        return f.image
    if style == "crest":
        p("k", 18,10, 14,4, 17,5, 17,1, 21,3, 25,0, 27,2, 34,1, 32,4, 37,5,
          33,11, 27,15, 22,12)
        p("H", 19,9, 16,6, 20,7, 19,3, 23,6, 25,1, 26,4, 32,2, 30,6, 35,6,
          28,13, 23,11)
        p("j", 21,6, 24,7, 26,4, 26,7, 32,4, 28,8, 31,8, 27,12)
        put(23,6, "..L..L .LlLLL LLjL .jL")
        return f.image

    p("k", 9,20, 9,13, 12,8, 19,4, 30,4, 35,7, 38,13, 37,20,
      35,18, 32,13, 29,12, 19,12, 15,16, 14,22, 12,20)
    p("h", 10,19, 10,14, 13,9, 19,5, 30,5, 35,8, 37,13, 37,18,
      33,12, 29,11, 18,11, 14,16, 13,20)
    p("H", 11,16, 13,10, 20,5, 29,5, 35,9, 36,13, 30,10, 18,10)
    p("j", 12,14, 14,10, 20,6, 27,6, 20,9, 17,9)
    l("L", 15,10, 20,7, 24,7)
    if style == "cropped":
        put(17,5, ".....Hh ..Hh...Hh .h..LHjHh h..L..h...h ..jjh...h")
        put(16,11, "hh.hh.h..hh.h h.......h")
        put(13,16, "HH Hh hh h h")
    elif style in ("braid", "braids", "tail"):
        p("H", 12,14, 16,10, 26,5, 32,7, 27,10, 22,11, 17,13, 14,17)
        l("j", 13,15, 18,11, 26,8, 28,6)
        l("j", 28,8, 32,8, 36,12)
        put(13,8, ".....LjL ..jLlL ...jLLj ..LjL .Llj .jL")
        l("h", 10,17, 13,18, 16,13, 24,11)
        if style != "tail":
            put(8,14, "..khjHk .khLHk .kjHhk khHhk kHhhk khhk khhk khhk khHk kHhk kHhk")
            plait(f, 6, 23)
            if style == "braids":
                plait(f, 35, 22)
            else:
                put(31,10, "hHh .Hjh .hHh ..hh ..h")
                put(16,12, ".jHh jHh Hhk hk hk h")
    elif style in ("bob", "long"):
        end = 32 if style == "bob" else 45
        p("k", 14,7, 9,12, 7,22, 8,end-6, 6,end, 14,end-2,
          18,end-4, 14,25, 15,16, 21,11)
        p("H", 14,8, 10,13, 8,22, 9,end-6, 8,end-2, 14,end-4,
          16,end-5, 12,25, 14,16, 19,11)
        p("k", 33,7, 38,11, 40,end-9, 42,end-1, 35,end-2, 33,end-4,
          36,23, 35,16, 31,12)
        p("H", 34,9, 37,12, 39,end-8, 40,end-3, 36,end-4, 35,end-6,
          37,25, 36,15, 32,12)
        p("H", 10,16, 14,8, 21,4, 30,5, 34,9, 28,9, 19,12, 14,19)
        p("j", 9,23, 10,15, 14,9, 21,5, 27,5, 20,9, 14,14)
        l("L", 10,18, 14,11, 20,7, 24,6)
        put(10,11, "...LlL ..LL .lLj .LL L")
        l("j", 11,21, 11,end-9, 13,end-6)
        l("j", 36,13, 38,22, 38,end-6)
        if style == "bob":
            p("h", 12,15, 19,10, 32,8, 34,14, 25,13, 22,15, 21,13, 15,17)
            p("j", 13,13, 21,8, 31,7, 32,11, 28,10, 22,13, 23,10)
            put(18,9, "LllL.LLL..LL .LL.Llj..Lj ...jLL ....L")
            l("L", 11,25, 12,27)
        else:
            p("h", 12,22, 15,14, 27,8, 22,13, 17,16, 14,24, 18,34, 14,31)
            l("j", 14,17, 17,14, 22,12)
            l("L", 10,29, 12,35, 11,39)
            l("j", 15,29, 17,33, 16,40)
            l("h", 30,8, 34,13, 34,18)
            put(29,8, "jL LLj .jLj ..jj")
    elif style in ("shaggy", "mane"):
        p("k", 8,15, 6,16, 11,7, 18,5, 15,3, 25,3, 32,1, 31,4, 40,7, 36,8,
          40,14, 37,13, 39,19, 35,17, 31,12, 26,15, 27,12, 20,15, 22,12, 14,17)
        p("H", 9,15, 12,8, 20,6, 18,4, 25,4, 30,3, 29,5, 37,7, 33,8, 38,12,
          34,11, 37,16, 31,10, 28,13, 29,10, 22,14, 24,10, 16,15, 17,13)
        p("j", 10,12, 13,8, 22,5, 29,4, 23,7, 32,6, 28,9, 17,10, 20,8)
        put(12,6, "......LLlL..L ...jLlL..jLL ..LLL..LLj .jL..jLj ...LjL")
        l("h", 13,15, 19,10, 24,9)
        put(29,7, "jLjj .HLjL ...jj")
        if style == "mane":
            p("k", 14,11, 8,16, 5,26, 8,24, 5,37, 10,33, 8,44, 16,39, 14,43,
              20,40, 16,33, 13,24, 15,19)
            p("H", 14,12, 9,16, 7,23, 10,21, 7,34, 12,30, 10,41, 16,37, 12,28,
              12,22)
            l("j", 10,30, 12,32, 11,38)
            l("j", 14,11, 10,17, 9,21)
            put(9,14, "..Lj .Ll .L L")
            p("h", 35,15, 39,21, 39,31, 36,28, 40,40, 33,36, 36,37, 34,28, 37,25)
            l("H", 37,19, 38,26)
        else:
            put(9,12, "..hjHhh .hHjjHk khjjHhk kHjHhh hHHhhH hHh.hH hh..hh h...h ....h")
    elif style == "curls":
        for x, y in ((7,19), (6,13), (9,8), (14,5), (21,3), (29,4),
                     (33,9), (34,15), (16,9), (25,8), (10,12), (9,23), (34,22)):
            put(x, y, """
                ..khhhk
                .kHjjHHh
                khjlLjHhk
                hHLjhhjHk
                hLjHh.HHk
                hjHjh.hh
                khHjjHhk
                .khhhhk
            """)
    return f.image


def layers():
    parts = portrait_kit.build()
    for name in ORDER:
        kind, style = name.split("_", 1)
        if kind == "skin":
            sex, build = style.split("_")
            parts[name] = shoulders(sex == "woman", ("lean", "strong", "heavy").index(build))
        elif kind == "face":
            parts[name] = head(style)
        elif kind == "hair":
            parts[name] = hair_back(style[:-5]) if style.endswith("_back") else hair(style)
        elif kind == "beard":
            parts[name] = beard(style)
        elif kind == "mark":
            parts[name] = mark(style)
    if set(parts) != set(ORDER) or len(ORDER) != len(parts):
        raise ValueError("Check portrait_layers.txt against the available art")
    return parts


def atlas():
    parts = layers()
    rows = (len(ORDER) + COLUMNS - 1) // COLUMNS
    sheet = Image.new("RGBA", (COLUMNS * SIDE, rows * SIDE))
    for n, name in enumerate(ORDER):
        cell = parts[name]
        if cell.size != (SIDE, SIDE) or not cell.getbbox():
            raise ValueError(f"Bad portrait layer {name}")
        sheet.paste(cell, (n % COLUMNS * SIDE, n // COLUMNS * SIDE))
    return sheet


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", type=Path, help="Write the atlas to a separate file")
    dest = parser.parse_args().preview or OUT
    dest.parent.mkdir(parents=True, exist_ok=True)
    atlas().save(dest)
