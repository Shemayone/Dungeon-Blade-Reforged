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


# Cloth in the moor's earth and slate colours. The same nine steps from
# crevice to sun catch the small clusters of light on worn sailcloth.
CLOTH = [tuple(tuple(bytes.fromhex(c))+(255,) for c in row.split()) for row in (
    "21181d 392326 57332a 74412b 905731 a4703d be8a4c d9a960 f3ce88",
    "221c23 433235 5d4840 79604e 92795e a89071 c7b28a e4d1aa f6e5bb",
    "121420 212233 303348 3f4358 535970 686e82 888fa0 aab1b9 d0d5cf",
    "20161d 341f26 502a28 6f362e 8b4832 a65c39 be7746 d49059 edb77b",
    "210f1b 3f1520 621c25 80232a 9c2d2b b83d2b cd5231 e5763b f3a358",
    "10171e 192630 203a42 234c50 2e5d60 427774 5d9183 83aa93 afc4a0",
    "211e28 35313c 544748 6f5f55 85775f a99a7c cbbb96 e8d5af f5e2c1",
    "1f1923 30252c 463639 5a4841 6e594b 876f56 9d896b b6a386 d7c4a0",
    "0d1523 14263e 16365c 1b4474 285889 356ba1 508bb8 7db2cd b1d5e0")]
BLUE = CLOTH[-1]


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
        self.oval(x,y-6,2,3,OAK,INK)
        self.box(x-4,y-5,9,11,"#e97c25",INK)
        self.box(x-2,y-4,5,8,GOLD)
        self.box(x-1,y-2,3,5,"#fffee3")
        self.box(x-5,y-6,11,3,OAK,INK)
        self.box(x-5,y+4,11,3,WOOD,INK)
        self.box(x-2,y+5,4,1,GOLD)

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
        """Straight down on a ridge tent. Paint cloth grain in small runs,
        with two sloping panels laced across the middle of the footprint."""
        from math import sin, pi
        from moor import noise
        w, h = self.w, self.h
        r = random.Random(17*w + 113*h + dye)
        grain = noise(r, (w,h), 9)
        p = CLOTH[dye]
        mid = h//2
        # Narrow at the ends. Curves between guy lines interrupt the outline.
        inset = min(9, h//5)
        gap = max(1, h//40)
        bays = max(3,round((w-2*inset)/24))
        step = (w-2*inset)/bays
        pixels = self.image.load()
        for x in range(3,w-3):
            along = (x-inset)/step
            sag = sin(pi*along)**2
            top = 3 + round(sag*gap)
            edge = min(x,w-1-x)
            end = max(0,(inset-edge)/max(1,inset-3))
            top += round(end*(mid-4))
            for y in range(top,h-top):
                north = y < mid
                slope = abs(y-mid)/max(mid-4,1)
                # The shade is deepest near the ground and the tied corners.
                u = along + .08*sin(x*.32)*slope + .04*sin(y*.16)
                fold = 1.1*sin(2*pi*u) + .47*sin(4*pi*u)
                tone = (6.4 if north else 4.4) - slope*1.6 - end*2.7
                tone += fold*(.38+slope*.58) + grain(x,y)*1.45
                tone += .27*sin(x*1.6+y*.12) + r.uniform(-.45,.45)
                if edge < inset+3:
                    tone -= 1.4*abs(sin(y*.54+x*.16))
                pal = BLUE if dye==6 and inset+6 <= x <= inset+16 else p
                c = pal[max(1,min(8,round(tone)))]
                if y==top or y==h-top-1:
                    c = p[0]
                elif y==top+1 or y==h-top-3:
                    c = pal[6 if north else 2]
                pixels[x,y] = c
        # Bind the long edges and draw the radial creases under each rope.
        for n in range(bays+1):
            x = round(inset+n*step)
            for sy in (-1,1):
                y = 4 if sy<0 else h-5
                t = -sy
                bright = 7 if sy<0 else 5
                for dx in (-6, -3, 3, 6):
                    if (n==0 and dx<0) or (n==bays and dx>0):
                        continue
                    v = y + t*r.randint(max(3,h//10),max(4,h//4))
                    self.line([(x,y),(x+dx,v)],p[bright-4])
                    self.line([(x+1,y),(x+dx+1,v)],p[bright])
                sx = -1 if n==0 else 1 if n==bays else 0
                offset = 0 if sx else r.choice([-1,1,2])
                self.line([(x,y),(x+offset,mid)],p[bright-4])
                self.line([(x+1,y),(x+offset+1,mid)],p[bright])
                for v in range(7,mid-2,4):
                    self.box(x+round(offset*v/mid)-1,y+t*(v-4),2,1,p[bright+1])
                # Wooden stake seen end-on and the short guy stretched to it.
                ex,ey = x+sx*(inset-2),y+sy*3
                self.line([(x,y),(ex,ey)],p[0],3)
                self.line([(x,y),(ex,ey)],"#c3a26d")
                self.box(ex-1,ey-1,3,3,"#aa8152",INK)
                self.box(ex-1,ey-1,1,1,"#e8c884")
        self.line([(3,mid+1),(w-4,mid+1)],p[1],3)
        self.line([(4,mid),(w-5,mid)],p[5],2)
        self.line([(4,mid-1),(w-5,mid-1)],p[8])
        for x in range(6,w-5,5):
            self.line([(x,mid-2),(x+2,mid+2)],p[2])
            self.line([(x+1,mid-2),(x+3,mid+2)],p[7])
        for x in (4,w-5):
            self.oval(x,mid,3,3,p[1],INK)
            self.oval(x,mid,2,2,"#a37750","#503328")
            self.box(x-1,mid-1,2,1,"#edd99a")
        # A patch stitched over a tear, irregular wear at its corners.
        for _ in range((h*w)//5500 if mid>17 else 0):
            x = r.randrange(22,w-20)
            y = r.randrange(7,mid-10)
            self.box(x,y,10,7,p[4],p[2])
            for i in range(1,10,3):
                self.box(x+i,y,1,2,p[7])
                self.box(x+i,y+6,1,1,p[6])
        if flap is not None:
            self.flap(flap,span,p[7],p[4])

    def flap(self, x, span, hi=GOLD, lit=OAK):
        """The tied-back hem, two ties and the mat just under the roof edge."""
        h = self.h
        a, b = x+2,x+span*32-3
        self.box(a,h-9,b-a+1,9,"#38232a",INK)
        self.box(a+2,h-7,b-a-3,6,"#77503a")
        for u in range(a+3,b-1,4):
            self.box(u,h-7,1,6,"#533429")
            self.box(u+1,h-6,1,4,"#be8151")
        self.box(a-1,h-12,b-a+3,6,lit,INK)
        self.box(a,h-11,b-a,1,hi)
        self.box(a+1,h-8,b-a-2,1,"#492e31")
        for u in (a+3,b-5):
            self.box(u,h-13,3,8,WOOD,INK)
            self.box(u+1,h-12,1,5,"#c79556")
        if h>40:
            self.oval(a-7,h-8,4,4,WOOD,INK)
            self.oval(a-7,h-8,2,2,GOLD,OAK)
            self.box(a-8,h-9,2,2,IVORY)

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
    p = Paint(32,32,kind+10)
    p.oval(16,25,14,5,(15,10,23,145))
    if kind in (0,5):
        # A straw tick with a rolled pillow, bed straps and folded blanket.
        p.box(5,2,22,28,BARK,INK,2)
        p.box(7,4,18,24,"#a27453")
        p.box(8,4,16,8,"#ecd197",WOOD)
        p.box(9,5,11,2,IVORY)
        p.line([(10,8),(13,9),(17,8),(21,9)],"#c08860")
        col,mid,bright = (("#183946","#246274","#68b3b0") if kind==5 else
                          ("#562133","#973337","#e16b39"))
        p.box(6,11,19,17,col,INK)
        p.box(7,12,16,13,mid)
        p.box(8,13,2,10,bright)
        p.line([(11,13),(10,22),(14,24),(21,22)],col)
        p.box(6,12,19,4,col,INK)
        p.box(7,13,15,1,bright)
        for x in range(8,23,3):
            p.box(x,25,1,2,GOLD)
        p.box(6,20,19,2,BARK)
        p.box(19,20,3,2,GOLD)
    elif kind == 1:
        # Riveted leather with rolled bedding and two belt pouches.
        p.box(6,8,21,20,WOOD,INK,2)
        p.box(8,9,16,9,"#bc6937",BARK)
        p.box(4,4,25,7,"#947554",INK)
        p.box(6,5,20,2,"#e3bf7a")
        p.oval(6,7,3,3,WOOD,INK)
        p.oval(6,7,1,1,GOLD)
        for x in (10,21):
            p.box(x,4,3,13,WOOD,BARK)
            p.box(x,11,3,3,GOLD,BARK)
            p.box(x-4,17,10,10,"#6b3830",INK)
            p.box(x-3,18,8,4,"#bf723f",BARK)
            p.box(x,20,2,2,GOLD)
    elif kind == 2:
        p.box(3,10,26,17,BARK,INK,2)
        p.boards(5,15,22,10,5)
        p.box(3,7,26,9,WOOD,INK)
        p.box(5,8,22,2,"#de9851")
        p.box(4,12,24,2,"#633235")
        for x in (6,22):
            p.box(x,7,4,19,SLATE,INK)
            p.box(x+1,8,2,16,IRON)
            for y in (8,13,18,23):
                p.box(x+1,y,2,1,IVORY if y<14 else SLATE)
        p.box(12,13,8,8,OAK,INK)
        p.box(13,14,6,5,GOLD)
        p.box(15,15,2,4,INK)
    elif kind == 3:
        p.boards(4,10,24,15,6,True)
        p.rack(16,16)
        p.line([(8,6),(11,4),(14,5)],IVORY)
        p.line([(19,7),(22,5),(26,6)],IVORY)
    else:
        p.box(3,8,26,20,BARK,INK,2)
        p.boards(3,5,26,20,7)
        p.box(6,8,11,13,"#b1804c",BARK)
        p.box(7,8,9,11,"#efcc86")
        for y in (10,13,15):
            p.box(9,y,p.r(4)+2,1,WOOD)
        p.cup(22,16)
        p.oval(16,18,2,2,RED,INK)
        p.box(15,17,2,1,GOLD)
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
            p.flap(door*32, 1)
        else:
            p.canvas(dye, None if badge or phase else door*32)
            if badge and not phase:
                p.flap(door*32, 1, CLOTH[dye][7], CLOTH[dye][4])
            if phase == 1:
                p.frame()
                p.flap(door*32, 1)
        if badge:
            # Copper-edged shield over the seam. Each trade has a distinct device.
            p.pen.polygon([(67,27),(93,27),(92,47),(80,56),(68,47)],INK)
            p.pen.polygon([(69,28),(91,28),(90,46),(80,54),(70,46)],OAK)
            p.pen.polygon([(70,30),(90,30),(89,45),(80,52),(71,45)],"#422035")
            p.line([(69,28),(91,28)],GOLD)
            for x in (71,88):
                p.box(x,26,2,6,BARK)
                p.box(x,27,1,3,IVORY)
            if badge == "healer":
                p.box(78,33,5,15,IVORY)
                p.box(73,38,15,5,IVORY)
                p.box(79,35,2,10,"#b7b789")
                p.box(76,39,9,2,"#b7b789")
            if badge == "smith":
                p.pen.polygon([(71,35),(89,35),(87,40),(83,41),(83,44),
                               (86,46),(75,46),(78,43),(78,40),(73,38)],IRON)
                p.box(71,35,18,2,IVORY)
                p.box(76,45,9,1,"#e7d4be")
                for x,y in ((74,32),(78,31),(84,33)):
                    p.box(x,y,1,2,GOLD)
            if badge == "buyer":
                p.pen.polygon([(71,39),(77,35),(83,35),(89,39),(81,44),(79,44)],GOLD)
                p.oval(80,39,3,4,INK)
                p.box(80,37,1,4,RED)
                p.box(81,37,1,1,IVORY)
                for x in (75,80,85):
                    p.box(x,45-abs(80-x)//2,1,3,OAK)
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
            p.canvas(4)
            # Crossed pennant strings across the alehouse roof.
            for sign in (-1,1):
                for x in range(0,230,18):
                    u = 256+sign*x
                    y = 110+x*2//3
                    p.line([(u,y),(u+sign*18,y+12)],GOLD)
                    p.pen.polygon([(u,y+1),(u+sign*15,y+11),(u+sign*6,y+21)],
                                  (OAK,IVORY,TEAL)[(x//18)%3], BARK)
            if phase == 1:
                p.boards(2, 294, 507, 24)
            if phase == 2:
                p.frame()
            p.flap(224, 2)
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
            p.flap(96, 1)
        else:
            p.floor(3, 96, boards=phase > 0)
            for x in (7, 140):
                p.boards(x, 12, 75, 38)
                p.boards(x, 110, 75, 35)
            if phase:
                p.frame()
                p.flap(96, 1)
    elif site == "post":
        p.boards(0, 0, 128, 32)
        for i in (9, 26, 62, 85, 107):
            y = 5+p.r(6)
            p.box(i+2, y+1, 13, 18, BARK)
            p.box(i, y, 13, 17, IVORY if i%2 else "#ecbc76", BARK)
            p.box(i+5,y-1,3,3,IRON,INK)
            for j in range(4, 15, 3):
                p.box(i+2, y+j, p.r(5)+4, 1, WOOD)
            p.oval(i+9,y+13,2,2,RED,BARK)
            p.box(i+8,y+12,1,1,GOLD)
        p.lantern(51, 15)
    elif site == "hut":
        p.shingles(5)
        for _ in range(300):
            x, y = p.r(184), p.r(124)
            p.box(x, y, p.r(8)+1, 2, ("#274545", "#677958", "#8d965c")[p.r(3)])
        p.flap(64, 1)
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
            for x in range(15,150,22):
                y = 39 + abs(80-x)//2
                p.pen.polygon([(x-6,y),(x+6,y),(x,y+10)],IVORY,BARK)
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


def customer(name, activity, beat, figure=None):
    """Unarmed looters at the counter, by the well and under blankets.
    `figure` is a bare looter, or the head on its pillow, drawn elsewhere."""
    import players
    p = Paint(64, 64)
    if activity == "sleep":
        # Leave the pillow and bedstead visible around the shoulders.
        f = players.Figure(name)
        # Helmets and the sorcerer's circlet stay by the bed.
        hair = {"knight": "mage", "warrior": "gravedigger", "sorcerer": "barbarian"}
        players.head(f, hair.get(name, name), 0, 5)
        p.image.alpha_composite(figure or f.sprite().image)
        p.line([(33, 17), (37, 17)], INK, 2)
        y = 25 - 2*beat
        edge, wool, fold = (("#183946", "#246274", "#68b3b0") if name == "barbarian"
                            else ("#542138", "#ac4136", "#eb864a"))
        p.box(13, y, 35, 54-y, edge, INK, 2)
        p.box(15, y+1, 28, 48-y, wool)
        p.line([(18, y+7), (18, 45), (24, 47)], fold, 2)
        p.line([(35, y+5), (30, 42), (38, 45)], edge, 3)
        p.box(13, y-2, 35, 7, edge, INK, 2)
        p.box(16, y, 26, 2, fold)
        for x in range(17, 44, 5):
            p.box(x, 49, 2, 3, GOLD)
        # Fold one hand over the hem.
        p.oval(22, y+1, 5, 4, WOOD, INK)
        p.box(19, y-1, 6, 2, "#dfa265")
        return p.image

    p.image.alpha_composite(figure or players.frame(name, 2*beat, bare=True).sprite().image)
    if activity == "mug":
        # Staves, iron bands, froth. Raise the mug from waist to lip.
        x, y = 47 - 4*beat, 27 - 10*beat
        p.line([(43, 31), (x+4, y)], INK, 9)
        p.line([(43, 31), (x+4, y)], WOOD, 5)
        p.box(x, y-4, 12, 12, OAK, INK, 2)
        p.box(x+3, y-1, 6, 6, BARK)
        p.box(x-8, y-6, 16, 16, WOOD, INK, 2)
        for n in (-5, -1, 3):
            p.box(x+n, y-4, 2, 12, OAK)
        for n in (-4, 5):
            p.box(x-7, y+n, 14, 2, IRON)
        p.oval(x, y-6, 8, 3, GOLD, INK)
        for n in (-5, -1, 4):
            p.oval(x+n, y-7, 3, 2, IVORY)
        p.box(x-5, y-6, 3, 5, IVORY)
        p.oval(x+8, y+3, 3, 4, "#d28752", INK)
    else:
        # The leather bladder swells beneath the open neck.
        x, y = 50, 37 - beat
        p.oval(x, y, 9 + beat, 10 + beat, WOOD, INK)
        p.oval(x, y, 7 + beat, 8 + beat, OAK, BARK)
        p.oval(x-3, y-2, 2, 4, "#eeb968")
        p.box(x-4, y-15, 9, 8, WOOD, INK)
        p.box(x-5, y-14, 11, 3, GOLD)
        p.box(x-2, y-4, 5, 3, BARK)
        p.line([(44, 30), (41, 38), (44, 45), (47, 45)], GOLD, 2)
        for i in range(2):
            p.box(x-1+i*3, y-21+3*((i+beat)%2), 3, 3, "#ace4ef")
    return p.image


def customers():
    import players
    return strip(customer(name, activity, beat) for name in players.NAMES
                 for activity in ("mug", "skin", "sleep") for beat in range(2))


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
    result["camp/customers.png"] = customers()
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
                 "knight", "sorcerer", "necromancer", "wanderer", "warrior"):
        result[f"camp/seated_{name}.png"] = strip(patron(name, n) for n in range(2))
    result["camp/grass.png"] = strip(moor(n) for n in range(24))
    result["camp/path.png"] = strip(moor(n, n%16) for n in range(64))
    result["camp/glow.png"] = glow()
    return result
