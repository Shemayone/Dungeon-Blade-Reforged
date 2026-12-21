"""Overhead camp sheets. Rebuild after the looter and creature strips.

Each square occupies 32 pixels. The edge of the canvas is the actual
seam, and the light threshold marks the only place to cross it.
"""
import random
from pathlib import Path
from PIL import Image, ImageDraw

ART = Path(__file__).resolve().parents[2] / "godot/art"
INK, BARK, WOOD, OAK, GOLD, IVORY = (
    "#100e1a", "#452030", "#884135", "#c57442", "#ffda79", "#ffecb9")
TEAL, IRON, RED, SLATE = "#468487", "#a89da0", "#b23330", "#292b46"
DYES = [tuple("#" + a for a in ramp.split()) for ramp in (
    "ffda79 d78b47 985032 562738", "ffecb9 cdb893 97795f 56434a",
    "c0d0dc 8894ae 495273 292b46", "f4a957 c57442 884135 452030",
    "ffda79 df5731 b23330 772033", "9ec8a9 468487 25515c 17303e",
    "ffda79 dac2a0 657590 292b46", "c1b099 968374 615052 392a46")]


def strip(frames):
    frames = list(frames)
    w, h = frames[0].size
    sheet = Image.new("RGBA", (len(frames) * w, h))
    for n, frame in enumerate(frames):
        sheet.paste(frame, (w*n, 0))
    return sheet


class Paint:
    def __init__(self, w, h, seed=10):
        self.w, self.h = w, h
        self.image = Image.new("RGBA", (w, h))
        self.pen = ImageDraw.Draw(self.image)
        self.r = random.Random(seed).randrange

    def box(self, x, y, w, h, color, edge=None, t=1):
        self.pen.rectangle((x, y, x+w-1, y+h-1), color, edge, t)

    def line(self, pts, color, t=1):
        self.pen.line(pts, color, t)

    def oval(self, x, y, a, b, color, edge=None):
        self.pen.ellipse((x-a, y-b, x+a, y+b), color, edge)

    def boards(self, x, y, w, h, step=8, dark=False):
        for j in range(y, y+h, step):
            a = x
            while a < x+w:
                n = min(w+x-a, 36+self.r(68))
                l = min(y+h-j, step)
                shades = ("#663837", "#572e2e", "#723e30") if dark else (WOOD, "#a35334", "#985032")
                self.box(a, j, n, l, shades[self.r(3)], "#3c2027")
                if n > 4 and l > 3:
                    self.box(a+1, j+1, n-2, 1, WOOD if dark else OAK)
                    self.box(a+2, j+2, 1, 1, IRON)
                    for _ in range(n//7):
                        self.box(a+1+self.r(n-4), j+2+self.r(l-3), 3, 1, BARK if self.r(2) else "#b46a43")
                a += n

    def lantern(self, x, y):
        self.box(x-2, y-7, 5, 14, BARK, INK)
        self.box(x-4, y-5, 9, 10, OAK, INK)
        self.box(x-2, y-4, 5, 8, GOLD)
        self.box(x-1, y-3, 2, 5, "#fffee3")

    def cask(self, x, y):
        self.box(x-11, y-10, 23, 21, BARK, INK)
        for i in range(-9, 9, 5):
            self.box(x+i, y-9, 4, 18, WOOD if i < 0 else "#663837")
            self.box(x+i, y-9, 1, 18, OAK)
        for j in (-6, 5):
            self.box(x-12, y+j, 25, 4, SLATE, INK)
            self.box(x-10, y+j+1, 12, 1, IRON)
        self.oval(x, y-10, 11, 4, OAK, INK)
        self.oval(x, y-10, 8, 2, WOOD)
        self.box(x+3, y-11, 2, 2, BARK)

    def canvas(self, dye, flap=None, span=1):
        hi, lit, shade, deep = DYES[dye]
        w, h = self.w, self.h
        a, b, m = w-4, h-4, h//2
        self.box(5, 5, w-5, h-5, "#211825")
        self.box(2, 2, w-4, h-4, shade, INK, 2)
        self.box(4, 4, w-8, m-4, lit)
        for x, sign in ((4, 1), (a, -1)):
            self.pen.polygon([(x, 4), (x+sign*10, m), (x, b)], deep)
            for y, t in ((4, 1), (b, -1)):
                self.line([(x-4*sign, y-4*t), (x+sign*9, y+t*9)], hi)
                self.box(x-2, y-2, 5, 5, WOOD, INK)
                self.box(x-1, y-1, 2, 2, hi)
        for x in range(18, a-9, 24):
            self.line([(x, 4), (x-4, m)], shade, 2)
            self.line([(x+2, 4), (x-2, m)], hi)
            self.line([(x-3, m), (x+4, b)], deep, 2)
            self.line([(x-1, m), (x+6, b)], lit)
            for v, color in ((4, shade), (b, deep)):
                self.pen.polygon([(x+7, v), (x+11, v), (x+6, (m+v*2)//3)], color)
        for _ in range(w*h//70):
            x, y = 6+self.r(w-13), 5+self.r(h-10)
            self.box(x, y, self.r(3)+1, 1, shade if y < m else deep)
        for y in (4, m, b-2):
            self.box(8, y, w-16, 2, hi if y != b-2 else deep)
            for i in range(10, w-8, 7):
                self.box(i, y+1, 3, 1, deep)
        for _ in range(1+w*h//8500):
            x, y = 14+self.r(w-36), 6+self.r(max(m-14, 1))
            self.box(x, y, 11, 8, shade, deep)
            for j in range(1, 11, 3):
                self.box(x+j, y, 1, 2, hi)
                self.box(x+j, y+6, 1, 2, lit)
        if dye == 6:
            self.box(9, 4, 10, h-8, "#25515c")
            self.box(11, 4, 4, h-8, "#6ed5bc")
        if flap is not None:
            self.flap(flap, span, max(m, h-44), hi, lit)

    def flap(self, x, span, y, hi=GOLD, lit=OAK):
        a, b, h = x+2, x+span*32-3, self.h
        self.pen.polygon([(a, h-2), ((a+b)//2, y), (b, h-2)], INK)
        self.line([(a-2, h-3), ((a+b)//2, y), (b+2, h-3)], lit, 3)
        self.line([(a, h-3), ((a+b)//2, y)], hi, 2)
        self.box(a, h-4, b-a+1, 4, OAK, BARK)
        self.box(a+2, h-3, b-a-3, 1, GOLD)
        self.lantern(a-7, h-11)

    def shingles(self, dye):
        hi, lit, shade, deep = DYES[dye]
        w, h = self.w, self.h
        self.box(0, 0, w, h, deep, INK, 3)
        for y in range(4, h-9, 8):
            for x in range(4-(y//8%2)*6, w-5, 12):
                x0 = max(4, x)
                width = min(x+13, w-4)-x0
                c = lit if y < h//2 else shade
                self.box(x0, y, width, 10, c, deep)
                if width > 2:
                    self.box(x0+1, y+1, width-2, 1, hi if y < h//2 else lit)
                if width > 6:
                    self.box(x0+3, y+3, 1, self.r(4)+1, shade if c == lit else lit)
        self.boards(1, h//2-5, w-2, 10, 10)
        self.box(w-49, 7, 28, 29, "#665954", INK, 2)
        self.box(w-46, 9, 22, 23, IRON, SLATE, 2)
        self.box(w-42, 13, 14, 15, INK, BARK, 2)

    def floor(self, dye, door, span=1, boards=False):
        hi, lit, shade, deep = DYES[dye]
        w, h = self.w, self.h
        if boards:
            self.boards(0, 0, w, h, 11, True)
        else:
            self.box(0, 0, w, h, "#784435")
            for _ in range(w*h//14):
                self.box(self.r(w), self.r(h), 1+self.r(4), 1, (BARK, OAK, WOOD)[self.r(3)])
        for x in (0, w-4):
            self.box(x, 0, 4, h, shade, INK)
            self.box(x+1, 1, 1, h-1, lit)
        for y in (0, h-4):
            self.box(0, y, w, 4, shade, INK)
            for x in range(2, w, 13):
                self.box(x, y, 3, 4, deep)
                self.box(x, y, 1, 4, hi)
        self.box(door, h-5, span*32, 5, OAK)
        for x in (door-3, door+32*span-2):
            self.box(x, h-7, 5, 7, lit, BARK)
            self.box(x+1, h-6, 2, 2, hi)

    def rug(self, x, y, w, h, color):
        self.box(x, y, w, h, color, BARK, 2)
        self.box(x+4, y+4, w-8, h-8, color, "#b28853")
        for j in range(y+10, y+h-8, 11):
            for i in range(x+10, x+w-8, 11):
                self.line([(i-2, j), (i, j+2), (i+2, j)], "#b67c44")
        for i in range(x+3, x+w-3, 7):
            self.box(i, y+h-2, 2, 4, "#b28853")

    def cup(self, x, y):
        self.box(x, y-4, 6, 5, WOOD, INK)
        self.box(x-4, y-7, 8, 9, OAK, INK)
        self.box(x-2, y-6, 1, 6, IVORY)
        self.box(x-3, y-7, 6, 2, IVORY)

    def rack(self, x, y):
        self.box(x-13, y-8, 27, 6, WOOD, INK)
        for i in (-6, 5):
            self.line([(x+i+1, y-10), (x+i-2, y+13)], INK, 4)
            self.line([(x+i+1, y-10), (x+i-2, y+12)], OAK, 2)
            self.line([(x+i-5, y-8), (x+i, y-11), (x+i+5, y-9)], INK, 4)
            self.line([(x+i-5, y-9), (x+i, y-12), (x+i+5, y-10)], IRON, 2)

    def frame(self):
        for x in (6, self.w-13):
            self.box(x, 3, 8, self.h-6, WOOD, INK)
            self.box(x+1, 5, 1, self.h-10, OAK)
        for y in (7, self.h//2, self.h-15):
            self.boards(5, y, self.w-10, 8)
            for x in (5, self.w-14):
                self.box(x, y-1, 10, 10, BARK, INK)
                self.box(x+2, y+1, 5, 5, OAK)
                self.box(x+3, y+2, 2, 2, IRON)

def fixture(kind):
    p = Paint(32, 32)
    p.oval(16, 23, 12, 4, "#3b2229")
    if kind in (0, 5):
        p.box(6, 3, 20, 26, WOOD, INK)
        p.box(7, 5, 18, 8, "#ceb589", BARK)
        p.box(9, 6, 13, 2, IVORY)
        p.box(7, 13, 18, 14, TEAL if kind == 5 else "#963930", INK)
        p.box(9, 14, 14, 2, "#7ca9a5" if kind == 5 else OAK)
        p.box(7, 22, 18, 2, SLATE)
    elif kind == 1:
        p.oval(16, 18, 10, 9, "#ad7744", INK)
        p.oval(14, 18, 6, 7, "#cc9850")
        p.box(11, 5, 10, 8, OAK, INK)
        p.box(10, 9, 12, 3, BARK)
        p.line([(11, 15), (10, 19), (11, 21)], GOLD, 2)
        p.box(16, 10, 2, 8, BARK)
    elif kind == 2:
        p.box(4, 7, 24, 19, WOOD, INK, 2)
        p.box(6, 9, 20, 3, OAK)
        p.box(5, 15, 22, 2, INK)
        for i in (7, 21):
            p.box(i, 8, 4, 17, IRON, INK)
        p.box(13, 14, 6, 7, GOLD, INK)
        p.box(15, 17, 2, 2, BARK)
    elif kind == 3:
        p.rack(16, 16)
    else:
        p.boards(3, 5, 26, 22, 7)
        p.cup(20, 15)
        p.box(7, 13, 8, 10, IVORY, BARK)
        p.box(9, 16, 4, 1, WOOD)
    return p.image


def shelter(w, h, door, dye, inside, phase=0, badge=""):
    p = Paint(w*32, h*32, dye)
    if inside:
        p.floor(dye if phase < 2 else 3, door*32, boards=phase == 2)
        if badge:
            p.rug(41, 28, 79, 56, "#663036" if badge == "buyer" else "#365159")
        if badge == "smith":
            p.boards(5, 5, 25, 22)
            p.box(8, 8, 19, 16, INK)
            for _ in range(25):
                p.box(9+p.r(15), 10+p.r(12), 2, 2, (GOLD, RED, OAK)[p.r(3)])
    else:
        if phase == 2:
            p.shingles(2 if badge == "smith" else 3)
            p.flap(door*32, 1, 60)
        else:
            p.canvas(dye, door*32)
            if phase == 1:
                p.frame()
                p.flap(door*32, 1, 56)
        if badge:
            p.box(68, 29, 24, 26, BARK, INK, 2)
            p.box(69, 30, 22, 1, GOLD)
            if badge == "healer":
                p.box(77, 33, 6, 18, IVORY)
                p.box(72, 39, 16, 6, IVORY)
            if badge == "smith":
                p.box(74, 47, 12, 3, IRON)
                p.box(77, 40, 6, 8, IRON)
                p.box(72, 36, 16, 6, IRON)
                p.box(72, 36, 16, 1, IVORY)
            if badge == "buyer":
                p.oval(80, 42, 8, 5, GOLD)
                p.oval(80, 42, 3, 4, INK)
    return p.image


def hall(phase, inside):
    p = Paint(512, 320)
    if not inside:
        if phase == 3:
            p.shingles(3)
            awning = Paint(176, 76)
            awning.canvas(4, 56, 2)
            p.image.alpha_composite(awning.image, (168, 244))
        else:
            p.canvas(4, 224, 2)
            for x in range(12, 500, 48):
                p.box(x, 12, 15, 296, "#913536", BARK)
                p.box(x+3, 13, 3, 292, OAK)
                p.box(x+5, 153, 5, 9, GOLD, BARK)
            if phase == 1:
                p.boards(2, 294, 507, 24)
            if phase == 2:
                p.frame()
            p.flap(224, 2, 270)
        # Hanging tankard above the red awning.
        p.box(230, 211, 52, 48, "#502534", INK, 3)
        p.box(233, 214, 46, 42, None, OAK)
        p.box(261, 229, 10, 14, BARK, GOLD, 3)
        p.box(244, 224, 21, 24, OAK, INK, 2)
        p.box(247, 224, 4, 20, GOLD)
        for x in range(246, 264, 5):
            p.oval(x, 225, 4, 4, IVORY)
        for x in (191, 320):
            p.lantern(x, 290)
        return p.image

    p.floor(3, 224, 2, phase >= 1)
    if phase >= 2:
        for x in (5, 498):
            p.boards(x, 4, 9, 310)
        for x in range(10, 500, 38):
            if 211 < x < 298:
                continue
            p.box(x, 300, 11, 20, BARK, INK)
            p.box(x+2, 301, 7, 3, OAK)
    for x, y, w, h, color in [(215, 99, 82, 214, "#713332"),
                               (60, 99, 125, 88, "#723633"),
                               (323, 99, 120, 88, "#264550"),
                               (87, 190, 130, 89, "#69502c")]:
        p.rug(x, y, w, h, color)
    # Stone firebox around the live hearth sprite.
    p.box(2, 111, 32, 56, BARK, INK, 2)
    for x in (4, 29):
        for y in range(112, 166, 9):
            p.box(x, y, 6, 9, "#ad8367", INK)
    for x in range(4, 32, 8):
        p.box(x, 111, 8, 6, "#ad8367", INK)
    # Back wall, cupboards, bunks and curtains. The public bar is row two.
    p.boards(9, 5, 494, 25, 8, True)
    for i in range(2):
        p.image.alpha_composite(fixture(5 if i else 0), (33+33*i, 30))
    p.box(103, 6, 15, 58, RED, BARK)
    if phase == 3:
        p.boards(118, 4, 10, 60)
    for y in (10, 27):
        p.boards(166, y+1, 166, 6)
        for x in range(169, 329, 13):
            p.box(x+2, y-7, 4, 7, WOOD, INK)
            p.box(x, y-4, 8, 9, (TEAL, OAK, RED)[p.r(3)], INK)
            p.box(x+2, y-3, 1, 4, IVORY)
    for x in (398, 422, 446):
        for y in (20, 48):
            p.cask(x, y)
    p.boards(191, 65, 130, 29, 10)
    p.box(191, 86, 130, 9, WOOD, INK)
    for i in (205, 230, 288, 309):
        p.cup(i, 78)
    for x, y, w in [(82, 127, 72), (339, 127, 72), (127, 223, 68), (323, 249, 88)]:
        p.box(x-2, y+4, w+4, 33, BARK, INK)
        p.boards(x, y, w, 30, 10)
        p.cup(x+7, y+14)
        p.cup(x+w-9, y+22)
        p.lantern(x+w-12, y+3)
    p.box(103, 134, 31, 18, IVORY, BARK)
    p.line([(105, 149), (114, 139), (120, 146), (128, 138)], RED)
    p.oval(126, 141, 2, 2, BARK)
    for x, y in ((146, 233), (156, 239), (164, 232)):
        p.box(x, y, 7, 7, IVORY, BARK)
        p.box(x+3, y+3, 2, 2, INK)
    for x in (22, 47, 444):
        p.rack(x, 239)
    for x in (42, 71):
        p.cask(x, 275)
    for x, y in ((15, 195), (498, 175), (148, 48), (354, 48), (213, 300), (298, 300)):
        p.lantern(x, y)
    return p.image


def building(site, phase=0, inside=False):
    sizes = dict(shop=(160, 96), wagon=(192, 96), hut=(192, 128),
                 post=(128, 32), lodge=(224, 160))
    p = Paint(*sizes[site])
    if site == "lodge":
        if inside:
            p.floor(3, 96, boards=phase > 0)
        elif phase == 2:
            p.shingles(3)
            p.flap(96, 1, 116)
        else:
            p.floor(3, 96, boards=phase > 0)
            for x in (7, 140):
                p.boards(x, 12, 75, 38)
                p.boards(x, 110, 75, 35)
            if phase:
                p.frame()
                p.flap(96, 1, 119)
    elif site == "post":
        p.boards(0, 0, 128, 32)
        for i in (9, 26, 62, 85, 107):
            y = 5+p.r(6)
            p.box(i, y, 13, 17, IVORY, BARK)
            for j in range(4, 15, 4):
                p.box(i+3, y+j, p.r(4)+5, 1, WOOD)
        p.lantern(51, 15)
    elif site == "hut":
        p.shingles(5)
        for _ in range(300):
            x, y = p.r(184), p.r(124)
            p.box(x, y, p.r(8)+1, 2, ("#274545", "#677958", "#8d965c")[p.r(3)])
        p.flap(64, 1, 93)
        p.cask(162, 107)
    elif site == "wagon":
        p.boards(3, 5, 186, 86)
        for x in (36, 148):
            for y in (8, 87):
                p.box(x-16, y-6, 32, 12, WOOD, INK, 2)
                p.box(x-3, y-3, 6, 6, IRON, INK)
        roof = Paint(113, 70)
        roof.canvas(1)
        p.image.alpha_composite(roof.image, (11, 12))
        for x in (138, 165):
            p.cask(x, 32)
            p.image.alpha_composite(fixture(2), (x-15, 45))
    else:
        if phase == 2:
            p.shingles(2)
        else:
            p.canvas(5)
            for x in range(13, 152, 25):
                p.box(x, 4, 10, 81, "#cdb893", BARK)
                p.box(x+1, 39, 8, 37, "#97795f")
            if phase:
                p.frame()
        p.boards(1, 70, 157, 26)
        p.rack(43, 79)
        p.image.alpha_composite(fixture(1), (93, 62))
        p.lantern(139, 74)
    return p.image


def patron(name, pose):
    # The seated pose uses the same head, hands and kit as a standing
    # character. The far boot is turned out, the near leg bent over the seat.
    path = ART / ("creatures/"+name+".png" if name in
                  ("old_digger", "digger", "porter", "rival_looter", "man_at_arms")
                  else "player/"+name+"_a.png")
    p = Paint(64, 64)
    p.oval(27, 47, 18, 13, BARK, INK)
    p.oval(27, 43, 17, 10, WOOD, INK)
    for x, y, c in ((28, 39, SLATE), (19, 42, "#654457")):
        p.line([(x, y), (x+16, y+2), (x+17, y+13), (x+26, y+13)], INK, 11)
        p.line([(x, y), (x+16, y+2), (x+17, y+12)], c, 7)
        p.line([(x+2, y-2), (x+15, y)], IRON, 2)
        p.line([(x+17, y+8), (x+17, y+13), (x+25, y+13)], WOOD, 5)
    with Image.open(path) as src:
        p.image.alpha_composite(src.convert("RGBA").crop((pose*64, 0, pose*64+64, 43)), (-3, 1))
    return p.image


def moor(seed, road=None):
    """Peat and damp clay. The four road bits join adjacent paths."""
    p = Paint(32, 32, seed+355)
    grass = ("#333a35", "#383d34", "#3b4035", "#414336", "#494736")
    dirt = ("#543630", "#583934", "#633f34", "#684436", "#6a493c")
    p.box(0, 0, 32, 32, grass[2])
    for _ in range(38):
        x, y = p.r(40)-5, p.r(40)-5
        p.oval(x, y, 2+p.r(7), 1+p.r(4), grass[p.r(5)])
    for _ in range(155):
        x, y = p.r(32), p.r(32)
        p.box(x, y, 1+p.r(4), 1, (grass+("#263132", "#6d603f"))[p.r(7)])
    for _ in range(3+p.r(6)):
        x, y = 2+p.r(28), 4+p.r(27)
        p.box(x-2, y, 5, 1, "#262b2c")
        for i in (-1, 0, 1):
            p.line([(x+i, y-1), (x+2*i, y-2-p.r(3))], ("#64623c", "#89804a", "#425647")[p.r(3)])
    if road is not None:
        for y in range(32):
            for x in range(32):
                margin = min(v if road & (1 << i) == 0 else 99
                             for i, v in enumerate([y, 31-x, 31-y, x]))
                if margin < 1+p.r(6):
                    continue
                color = dirt[p.r(5)]
                if margin < 6:
                    color = ("#463631", "#41352c", "#553d32")[p.r(3)]
                p.box(x, y, 1, 1, color)
        for _ in range(46):
            x, y = 4+p.r(23), 4+p.r(23)
            p.box(x, y, 1+p.r(4), 1, ("#926043", "#43302e", "#6a4334")[p.r(3)])
    for _ in range(p.r(4)):
        x, y = p.r(28), p.r(30)
        p.box(x, y, 3, 2, "#292326")
        p.box(x, y, 2, 1, "#8c745b")
    return p.image


def market(goldsmith):
    """Oda's and Silas's trade rugs. Keep the middle clear for a 64-pixel buyer."""
    p = Paint(128, 64)
    dark, ground, wool, thread = (
        ("#102531", "#184048", "#27585b", "#4d9080") if goldsmith else
        ("#281732", "#44203d", "#642b4d", "#9e4b64"))
    ochre, straw = "#ac6843", "#e7aa64"
    # Short knotted fringe, with a second thread showing where a tassel twists.
    for y in range(35, 62, 3):
        for x, sign in ((13, -1), (114, 1)):
            end = x+sign*(4+p.r(3))
            p.line([(x, y+1), (end, y+1)], INK, 2)
            p.line([(x, y), (end, y)], ochre)
            p.line([(x, y), (x+sign*2, y)], straw)
    p.box(13, 35, 103, 29, "#1c1523")
    p.box(12, 34, 104, 29, dark, INK)
    p.box(14, 35, 100, 26, ground, ochre)
    p.box(17, 38, 94, 20, wool, dark)
    p.box(19, 40, 90, 16, ground, thread)
    for _ in range(52):
        p.box(21+p.r(85), 41+p.r(14), 2, 1, wool)
    for y in (36, 59):
        for x in range(17, 111, 6):
            p.box(x, y, 4, 1, wool)
            p.box(x+1, y, 2, 1, straw)
    for x in (15, 111):
        for y in range(36, 60, 4):
            p.box(x, y, 2, 2, straw)
    # Stepped lozenges and pairs of hooks picked out in dyed wool.
    for x in (36, 64, 92):
        for dy in range(-6, 7):
            r = 12-2*abs(dy)
            p.box(x-r, 48+dy, r*2+1, 1, thread)
            if r >= 2:
                p.box(x-r+2, 48+dy, r*2-3, 1, wool)
            if r >= 6:
                p.box(x-r+6, 48+dy, r*2-11, 1, dark)
        p.box(x-2, 48, 5, 1, ochre)
        p.box(x, 47, 1, 3, straw)
        for d in (-1, 1):
            for h in (-1, 1):
                p.line([(x+7*d, 48+5*h), (x+11*d, 48+5*h),
                        (x+11*d, 48+3*h), (x+10*d, 48+3*h)], ochre)
    for x in (26, 103):
        p.oval(x, 51, 12, 3, dark)
        p.oval(x, 50, 9, 2, INK)
    if goldsmith:
        _scales_and_casket(p)
    else:
        _amphora_and_idols(p)
    return p.image


def _amphora_and_idols(p):
    # Twin-handled redware jar with a black band and a shallow footed dish.
    for x in (18, 30):
        p.oval(x, 35, 4, 5, OAK, INK)
        p.oval(x, 35, 2, 3, BARK, INK)
    p.box(20, 46, 9, 5, WOOD, INK)
    p.box(21, 49, 5, 1, OAK)
    p.box(21, 29, 7, 9, WOOD, INK)
    p.oval(24, 40, 7, 9, WOOD, INK)
    p.oval(23, 39, 5, 8, OAK)
    p.box(21, 29, 4, 6, OAK)
    p.oval(24, 28, 5, 2, OAK, INK)
    p.box(21, 28, 7, 1, BARK)
    p.box(21, 29, 3, 1, "#f4a957")
    p.line([(19, 38), (20, 36), (22, 34)], "#f4a957", 2)
    p.box(20, 36, 1, 2, GOLD)
    p.line([(20, 43), (21, 45), (23, 46)], "#f4a957")
    p.box(18, 39, 13, 4, BARK)
    p.line([(18, 40), (20, 41), (23, 40), (26, 41), (29, 40)], "#f4a957")
    p.oval(32, 50, 5, 3, WOOD, INK)
    p.oval(32, 48, 6, 2, "#f4a957", INK)
    p.box(28, 48, 9, 1, BARK)
    p.box(29, 49, 3, 1, GOLD)
    p.box(30, 51, 5, 1, OAK)
    # A stone idol and a smaller glazed companion with outstretched arms.
    p.box(97, 46, 17, 6, WOOD, INK)
    p.box(98, 47, 15, 1, OAK)
    p.box(101, 48, 12, 1, BARK)
    p.box(103, 50, 8, 1, BARK)
    for x, y, lo, mid, hi in ((106, 28, "#84513c", "#ce9865", IVORY),
                               (96, 34, "#26505a", TEAL, "#9ec8a9")):
        p.box(x-4, y+14, 9, 4, lo, INK)
        p.box(x-2, y+8, 5, 8, lo, INK)
        p.oval(x, y+8, 5, 3, lo, INK)
        p.oval(x, y+9, 3, 2, INK)
        p.box(x-1, y+6, 3, 5, mid)
        p.box(x-2, y+7, 3, 1, hi)
        p.box(x-3, y+6, 2, 1, mid)
        p.box(x-4, y+7, 1, 2, mid)
        p.box(x-1, y+9, 1, 6, mid)
        p.box(x, y+11, 1, 4, BARK)
        p.box(x-2, y+14, 2, 1, mid)
        p.oval(x, y+3, 3, 3, lo, INK)
        p.box(x-2, y+1, 4, 3, mid)
        p.box(x-2, y+2, 5, 1, BARK)
        p.box(x, y+2, 1, 2, hi)
        p.box(x-1, y+4, 2, 1, mid)
        p.box(x-3, y+15, 5, 1, mid)


def _scales_and_casket(p):
    # Brass balance: chains hang from the beam to two low, cupped pans.
    p.oval(25, 49, 6, 2, WOOD, INK)
    p.box(21, 49, 6, 1, OAK)
    p.box(22, 46, 7, 3, OAK, INK)
    p.box(24, 27, 4, 21, WOOD, INK)
    p.box(25, 28, 1, 18, "#f4a957")
    p.box(23, 45, 5, 1, "#f4a957")
    p.box(24, 34, 3, 1, OAK)
    p.box(16, 30, 19, 3, OAK, INK)
    p.box(17, 31, 5, 1, GOLD)
    p.oval(25, 30, 3, 3, OAK, INK)
    p.oval(25, 30, 1, 1, BARK)
    p.box(24, 28, 2, 1, GOLD)
    for x in (17, 33):
        for dx in (-4, 4):
            p.line([(x, 32), (x+dx, 41)], BARK, 2)
            p.line([(x, 32), (x+dx, 41)], "#db9e59")
        p.oval(x, 42, 4, 3, WOOD, INK)
        p.box(x-5, 40, 11, 3, "#f4a957", INK)
        p.box(x-4, 41, 5, 1, GOLD)
        p.box(x-3, 42, 5, 1, OAK)
        p.box(x-2, 43, 3, 1, "#f4a957")
    # Open rosewood box, garnet lining and a string of gold links.
    p.box(94, 32, 19, 16, WOOD, INK)
    p.box(95, 33, 17, 1, OAK)
    p.box(96, 35, 15, 10, "#70223a", BARK)
    p.box(97, 36, 13, 1, "#993441")
    p.line([(98, 36), (99, 39), (103, 41), (107, 39), (108, 36)], GOLD)
    p.oval(103, 41, 2, 2, "#56c6aa", GOLD)
    p.box(102, 40, 2, 1, IVORY)
    p.box(104, 41, 1, 2, TEAL)
    p.box(93, 43, 21, 9, WOOD, INK)
    p.box(95, 44, 17, 3, BARK)
    p.box(94, 50, 19, 1, BARK)
    for x in (96, 100, 108):
        p.oval(x, 45, 2, 1, WOOD, "#f4a957")
        p.box(x, 44, 2, 1, GOLD)
    p.box(95, 47, 17, 1, OAK)
    for x in (95, 102, 110):
        p.box(x, 47, 2, 4, "#d78b47")
        p.box(x, 47, 1, 2, GOLD)
    p.box(102, 49, 1, 1, INK)


def glow():
    p = Paint(96, 96)
    for r in range(48, 0, -1):
        p.oval(48, 48, r, r, (255, 158, 53, int(98*(1-r/48)**2)))
    return p.image


def build():
    result = {"camp/fittings.png": strip(fixture(i) for i in range(6))}
    result["camp/market.png"] = strip(market(smith) for smith in (False, True))
    for name, w, h, door in (("fly", 3, 1, 1), ("bunk", 3, 2, 1),
                              ("pair", 4, 2, 1), ("crew", 5, 3, 2)):
        result[f"camp/{name}.png"] = strip(
            shelter(w, h, door, i, inside) for i in range(8) for inside in (False, True))
    for name, dye in (("buyer", 4), ("healer", 1), ("smith", 2)):
        result[f"camp/{name}.png"] = strip(
            shelter(5, 3, 2, dye, inside, stage, name)
            for stage in range(1 if name == "buyer" else 3) for inside in (False, True))
    result["camp/inn.png"] = strip(hall(i, inside) for i in range(4) for inside in (False, True))
    result["camp/lodge.png"] = strip(building("lodge", i, inside) for i in range(3) for inside in (False, True))
    result["camp/shop.png"] = strip(building("shop", i) for i in range(3))
    for name in ("wagon", "hut", "post"):
        result["camp/"+name+".png"] = building(name)
    for name in ("old_digger", "digger", "porter", "rival_looter", "man_at_arms",
                 "ranger", "thief", "barbarian", "gravedigger", "mage",
                 "knight", "sorcerer", "wanderer", "warrior"):
        result[f"camp/seated_{name}.png"] = strip(patron(name, n) for n in range(2))
    result["camp/grass.png"] = strip(moor(n) for n in range(24))
    result["camp/path.png"] = strip(moor(n, n%16) for n in range(64))
    result["camp/glow.png"] = glow()
    return result
