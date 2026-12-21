"""The king's witness, a river dweller and the last member of a lost party.

Drawn directly on the two native pixel grids. Index 0 is transparent.
The first two memories have a cold, limited ramp. The third brings back
the warmth in the face. Nothing on these sheets emits light.
"""
from PIL import Image, ImageDraw
from pixel import Sprite

NAMES = ("whisperer", "whisperer_bronze", "whisperer_lost")
NIGHT = "0b1019 151d28 202e38 34474f 4d6468 718884 99aba0 c2c8af efe2c5"
SKIN = ("211923 362332 533136 77443a 9f6147 ce8960 eeb77e f2d395 ffe5aa",
        "211822 391f28 5d3030 743735 984a37 ba653e dd8651 f3ad6b f8ce8a",
        "201727 392530 63323b 834341 ab5c46 d8885d f2a775 fbc78a ffe6b2")
METAL = "281c23 402732 55373b 795043 a96f41 d59642 e7b553 ffe392 fff2bb"
CLOTH = ("0b1222 161932 232546 323b59 445776 627595 8598a9 b4b9b1 e2dabe",
         "150f20 291726 422232 603141 8f4740 ad5a3f c17b51 e5a966 f0ce91",
         "10101c 161e25 202e32 30443f 496450 728265 959879 c4bf92 ddd699")


def ramp(hexes):
    return [tuple(bytes.fromhex(c)) for c in hexes.split()]


class Canvas:
    def __init__(self, size):
        self.im = Image.new("L", (size, size))
        self.d = ImageDraw.Draw(self.im)

    def p(self, col, *xy):
        self.d.polygon(xy, col)

    def l(self, col, *xy):
        self.d.line(xy, col)

    def dot(self, col, x, y, r=0):
        self.d.ellipse((x-r, y-r, x+r, y+r), col) if r else self.d.point((x, y), col)

    def paint(self, era, stage, figure=False):
        night = ramp(NIGHT)
        face = ramp(SKIN[era])
        fabric = ramp(CLOTH[era])
        bronze = ramp(METAL)
        out = Image.new("RGBA", self.im.size)
        for y in range(self.im.height):
            for x in range(self.im.width):
                ix = self.im.getpixel((x, y))
                if not ix:
                    continue
                group, tone = divmod(ix, 10)
                noise = (x*147 + y*137 + x*y*17) % 97
                if figure:
                    alpha = min(255, max(0, (62-y)*13 + noise-53))
                    if y > 45 and noise < (y-45)*2:
                        continue
                    rgb = night[tone-1]
                else:
                    alpha = 255
                    if stage == 2:
                        rgb = (fabric, face, bronze)[group][tone-1]
                    else:
                        # Leave one lit plane on a face still half in stone.
                        rim = x > 53+(y%7)//4 or x < 20
                        value = tone-1
                        if stage == 0:
                            value = value-1 if rim else value//2
                            if x < 56 and 29 <= y < 54 and group==1:
                                value = 0 if tone < 6 else 2
                        if stage == 1 and group == 1 and x < 42:
                            value -= 1
                        rgb = night[max(0, value)]
                        if y > 67 and noise < (y-67)*(2-stage):
                            rgb = night[max(0, value-2)]
                out.putpixel((x,y), (*rgb,alpha))
        return out


def portrait(era):
    c = Canvas(96)
    p,l,d = c.p,c.l,c.dot
    # Faint ring of cut slate behind the head.
    c.d.rectangle((0,0,95,95),1)
    for r,i in [(46,2),(43,3),(41,2),(37,3),(36,2)]:
        d(i,49,47,r)
    for y in range(6,84,7):
        x = (y*113) % 89
        l(3,x,y,x+8,y)
        d(4,x+8,y)
    # Back of the hair or hood, throat and clavicle.
    p(1, 7,92,12,74,19,57,18,40,22,22,32,12,51,8,66,15,74,28,75,54,86,75,93,95)
    p(12,29,77,37,56,60,47,63,69,76,80,53,92)
    p(14,32,72,37,55,43,59,53,72,60,67,51,82)
    l(16,36,60,35,69,44,77)
    # Three-quarter face. Strong plane breaks keep it readable at 1x.
    p(11,28,35,34,21,54,16,65,21,70,31,69,43,71,48,68,55,67,61,60,69,52,68,39,62,32,52,26,50)
    p(14,35,27,56,19,65,25,69,32,68,44,70,48,66,58,66,61,60,67,52,65,41,57,37,50,31,45)
    p(15,38,27,58,20,64,26,67,34,58,39,46,36,40,38,35,34)
    p(16,45,28,55,22,63,27,67,34,59,36,53,34,46,35)
    p(17,54,29,62,26,66,33,58,35)
    p(13,36,42,45,44,50,49,45,51,48,58,39,54)
    p(16,40,45,52,46,56,49,48,53,43,51)
    p(17,44,46,52,46,52,48,48,49)
    p(15,47,52,57,47,63,53,66,57,63,62,58,65,53,63)
    p(16,52,52,60,51,64,55,57,56,52,55)
    p(16,55,60,64,58,65,61,60,65,55,63)
    p(17,58,61,64,60,62,63,58,63)
    p(16,64,43,68,42,69,47,66,51)
    l(18,68,42,69,47,67,51)
    # Sockets, asymmetric eyebrows, wet lower lids.
    p(12,37,37,44,35,53,37,56,41,52,46,44,45)
    p(11,60,39,64,36,69,35,68,41,64,44,61,43)
    l(11,37,38,43,35,52,37,55,39)
    l(14,41,39,46,38,52,40)
    l(13,61,41,65,39,68,39)
    for x,y,w in [(48,42,5),(65,41,3)]:
        l(11,x-w,y-1,x,y-2,x+w,y-1,x+w+1,y)
        l(17,x-w+1,y,x+w-1,y)
        l(12,x,y-1,x,y+1,x+1,y+1,x+1,y-1)
        d(19,x+1,y-1)
        l(13,x-w+1,y+2,x+1,y+2,x+w,y)
        l(16,x-2,y+3,x+1,y+3)
    p(14,56,38,60,41,59,47,64,51,60,52,54,51,57,48)
    p(17,58,39,60,40,63,47,65,49,60,50)
    l(18,60,41,62,47,64,49,61,49)
    l(12,55,51,57,50,59,51,62,51)
    l(13,60,53,61,53)
    # Mouth, ear, chin.
    p(13,50,56,56,54,59,55,62,54,65,56,60,59,55,59)
    l(11,50,56,57,56,60,57,65,56)
    l(16,55,57,58,58,61,58)
    d(18,60,58)
    p(14,34,43,30,39,27,40,30,48,35,51)
    l(16,34,44,31,41,29,41,30,45)
    l(11,32,46,32,44,34,46,33,48)
    if era == 0:
        # Tall stepped court diadem, gold inlays and a broken funerary half-mask.
        p(2,17,48,20,26,25,8,43,3,68,2,67,15,73,28,69,33,53,28,35,35,27,53,23,56)
        p(4,21,39,27,11,45,6,40,25,30,28)
        p(5,28,11,39,9,36,18,25,29)
        for x in range(28,66,6):
            l(23,x,11-(x-28)//6,x-2,22,x+1,26)
        l(26,23,21,28,10,49,5,66,4)
        l(28,30,10,45,6)
        p(24,22,36,32,26,54,18,70,23,73,30,54,25,34,32,25,43)
        l(28,22,35,31,26,54,18,70,23)
        l(26,25,37,36,29,54,23,71,28)
        p(26,48,20,55,8,62,20,56,32)
        p(22,51,20,55,12,59,20,56,27)
        l(29,55,11,51,20,54,23)
        d(8,56,19,1)
        for n in range(4):
            x=22+n*3
            l(24,x,34,x-3,58+n*2)
            for y in range(38,60+n*2,4): d(27,x-(y-34)//7,y)
        p(23,34,33,49,28,56,37,51,36,42,36,37,41,43,46,53,47,42,60,35,52)
        p(26,34,34,49,29,51,33,40,35,37,42,40,46,48,48,43,52,36,48)
        l(29,36,35,47,30,50,33)
        l(28,37,42,40,46,47,48)
        l(21,46,30,44,34,46,36)
        l(22,43,48,40,50,43,52,42,56)
        l(13,65,54,62,52,63,58)
        l(13,50,50,47,54,48,58)
        p(2,3,95,7,77,24,64,35,58,38,65,56,77,66,68,70,62,88,78,95,95)
        for i in range(4):
            y=62+i*5
            l(25,27-i*4,y+1,39,y+11,58,y+17,73+i*3,y+3)
            l(27,30-i*4,y+2,40,y+11,56,y+16)
        p(27,50,83,59,76,68,83,59,94)
        p(3,53,83,59,79,65,83,59,90)
        d(8,59,83,2)
    elif era == 1:
        # Blown hair, ochre, bone comb and amber.
        p(1,1,95,9,69,4,53,14,39,12,28,22,14,42,7,57,10,67,18,70,27,56,24,48,29,39,40,33,36,35,52,27,75,40,92)
        for x in range(8,33,5):
            l(3,x,76,x+5,61,x,47,x+8,26,x+15,19,48,12)
            l(4,x+2,49,x+9,27,x+17,19)
            l(2,x+1,77,x+7,60,x+3,47)
        for x in range(39,59,4):
            l(3,x-12,35,x,19,54,14,61,18,69,27)
        l(4,35,35,46,22,56,19,66,24)
        l(24,24,24,42,28,57,24,69,26)
        for x in range(23,65,5):
            d(27,x,27-abs(42-x)//7,1)
        for n in range(3):
            l(18,20+n*3,15-n*3,31+n*2,31-n)
        p(23,41,46,51,48,45,50,39,49)
        l(25,42,48,47,49)
        l(24,55,31,58,37,60,30)
        for x in range(43,54,3): d(18,x,51+(x%2))
        d(25,31,54,4);d(1,31,54,2);d(28,28,53)
        l(18,31,58,30,65,33,60)
        p(3,0,95,4,82,27,69,51,84,69,68,86,75,95,89,95,95)
        for x in range(3,92,4):
            y=82-abs(50-x)//4+(x*29%7)
            l(5,x-3,y+4,x+2,y-1,x+1,y+4)
            l(2,x,y+9,x+5,y+2)
        for x in range(26,77,4):
            y=88-abs(x-53)*2//3
            d(22,x,y,2);d(27,x,y-1,1)
            if x%3==0: l(18,x,y+1,x+3,y+6,x+2,y+2)
    else:
        # Mended hood, blood-stiff bandage, cropped beard and baldric.
        p(2,3,95,6,73,14,57,11,38,17,23,33,8,58,6,75,17,82,38,78,51,88,77,94,95,70,83,63,67,71,54,72,36,66,26,52,23,40,31,35,42,31,39,28,44,36,62,47,74,47,82)
        p(4,12,60,18,28,37,12,56,9,67,16,48,16,30,29,23,48,24,66)
        p(5,18,32,25,21,39,12,57,10,34,19)
        l(7,14,44,20,29,39,13,51,11)
        l(4,72,19,79,34,77,54,84,73)
        l(6,27,44,34,29,48,20,58,19,68,25)
        p(6,33,32,49,23,65,23,70,32,53,30,35,39)
        l(8,34,33,49,24,64,24,67,27)
        l(5,38,34,52,27,68,29)
        p(13,40,31,45,27,50,29,48,33,45,38,42,35)
        l(12,43,33,45,40,44,46)
        for x in range(38,68,3):
            y=66-abs(x-56)//2
            l(12,x,y-2,x+2,y+2)
            d(14,x+1,y-4)
        l(12,39,52,42,58,53,66,61,67,65,65)
        l(12,50,56,54,54,57,54)
        p(3,0,95,5,74,22,57,36,66,59,73,72,62,86,63,95,90,95,95)
        p(5,6,76,22,60,52,74,32,72,14,76)
        l(7,8,75,21,60,43,71)
        p(2,25,76,56,76,85,66,72,80,43,88)
        l(6,28,76,50,77,74,71)
        p(23,13,95,28,69,39,74,29,95)
        l(26,15,95,29,70,38,74)
        for i in range(5): l(27,21+i*2,93-i*4,24+i*2,93-i*4)
        d(21,60,79,7);d(26,60,78,6);d(23,60,78,4);d(28,58,76,1)
        for i in range(6): l(7,17+i*2,36-i*3,21+i*2,39-i*3)
    # Irregular boundary on the dark side of the cloak.
    for y in range(74,96):
        for x in range(y%4,19,4):
            if (x+y)%3: d(2,x,y)
    return c

def figure(era, pose):
    c = Canvas(64)
    p,l,d = c.p,c.l,c.dot
    # Grounded at y=59. On the third frame the weight sinks onto one knee.
    bend = pose == 2
    x = 33 + 4*bend
    y = (9,12,13)[era] + 10*bend
    hip = y+26
    if bend:
        p(3,22,hip-7,33,hip-6,43,hip-3,46,57,38,57,35,52,29,59,15,58)
        l(7,33,hip-5,43,hip-2,45,54)
        l(5,20,55,33,55,37,51)
    else:
        for xx in (26,35):
            p(4,xx,hip,xx+6,hip,xx+3,56,xx+6,59,xx-1,59)
            l(7,xx+5,hip,xx+3,55,xx+5,58)
    if era == 2:
        # Frayed pack, bedroll, snapped blade.
        p(2,17,y+14,21,y+9,29,y+11,26,y+26,15,y+25)
        p(5,16,y+11,19,y+8,26,y+9,25,y+14,16,y+14)
        l(8,16,y+12,18,y+9,24,y+9)
        l(6,15,y+24,18,y+16,24,y+16,23,y+23)
        l(7,18,y+19,22,y+19)
    hem = 58 if era == 0 else (50 if era==1 else 45)
    if bend:
        hem=54
    p(3,23,y+13,32,y+8,42,y+13,39,hip,43,hem-4,38,hem,35,hem-3,27,hem,25,hem-8,20,hem,14,hem-2,22,hip)
    p(5,25,y+12,34,y+10,41,y+14,36,hip,38,hem-5,32,hem-9,28,hip,23,hem-5,18,hem-4,25,hip)
    l(7,19,hem-6,26,hip,26,y+14,31,y+10)
    l(8,35,y+11,41,y+14,39,hip,42,hem-6)
    if era==0:
        l(7,24,y+14,34,y+19,41,y+14)
        l(8,25,y+12,34,y+16,40,y+12)
        for xx in (28,33,37):
            l(6,xx,hip+1,xx-1,hem-7)
        l(8,22,hip-4,30,hip,39,y+20,37,y+18)
        l(6,43,y+18,41,y+25,31,y+20)
        l(9,33,y+22,38,y+19)
    else:
        l(3,24,y+13,29,hip-6,38,hip-4)
        l(7,24,y+12,30,hip-7,39,hip-5)
        l(7,25,hip,38,hip-2)
        d(8,35,hip-1,1)
        p(4,24,y+14,28,y+16,26,y+23,29,y+31,25,y+32,21,y+23)
        l(7,22,y+16,21,y+23,26,y+31)
        l(8,42,y+17,42,y+23,44,y+30)
        if era==2:
            l(8,27,y+30,33,y+35)
            l(5,25,y+33,30,y+28)
        else:
            for n in range(5): d(8,30+n*2,y+14+n%2)
    if bend:
        l(8,40,y+16,44,40,47,45)
    # A head turned out of profile is the only speaking motion.
    p(2,x-7,y+6,x-5,y,x+1,y-2,x+6,y+1,x+6,y+8,x+3,y+12,x-4,y+11)
    if era==0:
        p(4,x-9,y+15,x-6,y-2,x-1,y-6,x+6,y-7,x+7,y+2,x+1,y+1,x-3,y+6,x-5,y+15)
        l(7,x-7,y+12,x-5,y-2,x+6,y-6)
        l(8,x-6,y+3,x+1,y-1,x+6,y)
        d(9,x+2,y,1)
    if era==1:
        for i in range(4):
            l(3+i%2,x-2-i,y,x-5-i,y+6,19-i,y+10,16+i,y+18,12-i,y+19)
            l(6,x-4-i,y+2,x-9-i,y+8,20-i,y+9)
        l(7,x-5,y+4,x,y+1,x+5,y+2)
        d(9,x-3,y+9,1)
    if era==2:
        p(4,x-8,y+13,x-8,y+4,x-3,y-3,x+3,y-3,x+8,y+2,x+2,y+1,x-3,y+5,x-4,y+12)
        l(7,x-8,y+7,x-5,y+1,x,y-3,x+4,y-3,x+8,y+1)
        l(8,x-3,y+4,x+2,y+2,x+6,y+2)
    if pose in (1,3):
        p(6,x-3,y+4,x+5,y+3,x+4,y+9,x+1,y+11,x-2,y+9)
        l(2,x-3,y+5,x-1,y+6,x+1,y+5,x+4,y+5)
        l(8,x+1,y+6,x+1,y+7)
        l(3,x,y+9,x+2,y+9)
        if pose==3:
            l(1,x-3,y+5,x+4,y+5)
            l(2,x,y+8,x+1,y+11)
        else:
            d(9,x+3,y+5)
    else:
        p(6,x-1,y+4,x+5,y+3,x+7,y+7,x+5,y+7,x+4,y+10,x+1,y+10)
        l(8,x+5,y+4,x+7,y+7,x+5,y+7,x+4,y+10)
        l(2,x+1,y+5,x+4,y+5)
        d(4,x+3,y+8)
    return c.paint(era,0,True)


def creatures():
    return {name:dict(size=64, **{k:Sprite(figure(i,n))
                 for n,k in enumerate(("idle","idle2","attack","dead"))})
            for i,name in enumerate(NAMES)}


def build():
    sheets = {}
    for i,name in enumerate(NAMES):
        sheet = Image.new("RGBA", (288,96))
        face = portrait(i)
        for j in range(3):
            sheet.paste(face.paint(i,j), (96*j,0))
        sheets[f"portraits/{name}.png"] = sheet
    return sheets


if __name__ == "__main__":
    # A proof at integer zoom, plus the same files the regular build writes.
    from build import ART
    from pixel import strip
    from creatures import frames_for
    proof = Image.new("RGB",(576,600),"#101619")
    for n,(name,entry) in enumerate(creatures().items()):
        row = strip(frames_for(entry))
        row.save(ART / "creatures" / (name+".png"))
        proof.paste(row,(8,332+86*n),row)
    for n,(path,sheet) in enumerate(build().items()):
        sheet.save(ART / path)
        proof.paste(sheet,(0,n*99))
    proof.crop((0,0,288,581)).resize((576,1162),Image.Resampling.NEAREST).save("build/proof.png")
