"""The king's witness, a river dweller and the last member of a lost party.

Drawn directly on the two native pixel grids. Index 0 is transparent.
The face clears as the looter earns trust. The three spectral palettes
stay cold even in the final portrait. Nothing here emits light.
"""
from PIL import Image, ImageDraw
from bestiary import Creature, tint
from players import NAMES as BACKGROUNDS, frame
from pixel import Sprite, strip
from players import CLOAK, COAT, FAR, FIST, HOOD, JERKIN, KILT, MANE, NEAR, ROBE
from creatures_folk import BAG, BOOTS, BRAID, GIRDLE, PACK, SLEEVE

NAMES = ("whisperer", "whisperer_bronze", "whisperer_lost")

# Thin illuminated edges, a dark hollow under the brow and tattered
# ribbons in place of weight-bearing feet. Colour belongs to the dead.

GLOW = ("0b1224 122337 1f3a5b 375e82 508aab 74b9d1 9bddeb c9f7ff f5ffff",
        "08181f 0f2a32 17404b 256069 438c8a 64bdaf 8de4c8 c4ffe7 f4fffb",
        "101225 1a223b 2d3a5c 465780 677fae 919ed9 bcbff4 dddfff fbfbff")


def spectral(s, era, pose, veil=False):
    col = ramp(GLOW[era])
    pixels = s.image.load()
    dark = Image.new("RGBA", (64, 64))
    out = dark.load()
    bend = pose == 2
    hx, hy = (3 if bend else 0), (12 if bend else int(pose == 1))

    # Begin the winding sheet in the folds of the waist. Each edge curls
    # back on itself before the thin end breaks up in the draught.
    def wisp(points, bright, width):
        for (x0,y0),(x1,y1) in zip(points,points[1:]):
            n=max(abs(x1-x0),abs(y1-y0))
            for i in range(n):
                x=x0+round(i*(x1-x0)/n)
                y=y0+round(i*(y1-y0)/n)
                a=max(0,218-6*(y-34)-max(0,12-x)*10)
                for j in range(width):
                    if 0<x+j<63 and 1<y<63:
                        v=bright if j==0 else max(1,bright-2-j)
                        out[x+j,y]=(*col[v],a if j==0 else a//2)
    if not bend:
        wisp([(22,33),(24,38),(22,43),(16,47),(8,48),(3,45)],4,7)
        wisp([(30,36),(29,43),(23,48),(17,49),(13,48)],5,6)
        wisp([(33,37),(34,42),(31,48),(23,53),(14,54),(10,52)],5,4)
        wisp([(17,35),(16,40),(10,44),(6,44),(3,42)],6,1)
        wisp([(27,35),(28,40),(24,45),(17,48),(12,48),(10,47)],7,2)
        if era == 0:
            wisp([(37,35),(38,42),(36,47),(29,54),(21,57),(13,56),(9,52),(11,50)],6,2)
            wisp([(41,40),(40,47),(36,51),(32,56),(30,60)],5,1)
        elif era == 1:
            wisp([(37,37),(37,44),(32,50),(22,55),(15,55),(7,51),(5,47),(7,43)],6,2)
            wisp([(28,38),(25,46),(16,49),(9,47),(8,45)],6,1)
        else:
            wisp([(35,36),(37,44),(34,49),(25,54),(15,56),(8,55),(5,53)],6,2)
            wisp([(37,43),(37,48),(32,53),(24,57),(22,60)],5,1)
    else:
        wisp([(34,46),(26,51),(19,54),(10,54),(5,51)],7,3)
        wisp([(33,50),(27,55),(22,57),(12,57),(7,54)],6,1)
        wisp([(45,45),(45,51),(39,56),(35,57)],6,2)
    for y in range(1,62):
        for x in range(1,63):
            r,g,b,a = pixels[x,y]
            if not a:
                continue
            noise = (x*147+y*137+x*y*17)%97
            fade = max(0,y-(44 if bend else 34))
            if fade and (fade>16 or noise < max(0,fade-5)*4):
                continue
            edge = any(not pixels[x+dx,y+dy][3] for dx,dy in ((-1,0),(1,0),(0,1),(0,-1)))
            val = min(8,(2*r+3*g+b)//174)
            alpha = 200
            if edge:
                val = 7 if x>31 or y<15 else 5
                if (y+x*3)%23<4:
                    val -= 2
            elif val < 2:
                val = 0
                alpha = 170
            elif val >= 5:
                val = min(8,val+1)
            else:
                val += 1
            if veil and not edge and val < 7:
                alpha = 70 if val<4 else 104
                val = max(1,val-1)
            if edge or val>=7:
                alpha=246
            if 30<=x-hx<=37 and 11<=y-hy<=15:
                val,alpha=0,235
            if 31<=x-hx<=36 and 15<=y-hy<=17 and abs(x-hx-34)<3:
                val,alpha=0,225
            if fade:
                alpha=max(0,alpha-fade*13)
                if alpha < out[x,y][3]:
                    continue
            if alpha:
                out[x,y] = (*col[val],alpha)
    if pose != 3:
        for x in ((31,36) if pose==1 else (36,)):
            out[x+hx,12+hy]=(*col[8],255)
            out[x+hx,13+hy]=(*col[5],215)
    for x,y in [(11,11),(8,15),(50,52),(45,50),(49,47),(9,39),(8,54),(5,34),(25,59)]:
        out[x+pose%2,y+pose%3]=(*col[6],135)
    return Sprite(dark)

def spectral_face(art, era, stage):
    ink = ramp(GLOW[era])
    face = Image.new("RGBA", art.size)
    out = face.load()
    for y in range(96):
        for x in range(96):
            spot = art.getpixel((x,y))
            group, tone = divmod(spot,10)
            # Old clothes and crests are just visible at first. The face
            # gradually fills in, keeping a fleck of light in the sockets.
            level = tone-1
            if group==0 and tone<4:
                level = max(0,tone-2)
            if stage==0:
                level = level//2 if x<54 else level-2
                if x<56 and 28<=y<59 and group==1:
                    level=0 if tone<6 else 1
            elif stage==1:
                level -= 1
                if group==1 and x<42:
                    level -= 1
            if y>62 and (x*147+y*137+x*y*17)%97<(y-62)*(3-stage):
                level -= 2
            out[x,y]=(*ink[max(0,level)],255)
    pen=ImageDraw.Draw(face)
    for x,y,w in [(48,42,5),(65,41,3)]:
        pen.polygon([(x-w,y-1),(x-2,y-2),(x+w,y-2),(x+w,y+1),(x,y+2),(x-3,y+1)],fill=ink[0])
        if stage>0 or x==65:
            pen.line((x,y-1,x,y),fill=ink[8])
            pen.point((x+1,y),fill=ink[6])
    return face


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

# The same shoulders, stance, inked borders and weapon pivots as the
# camp folk. Memories of colour survive in the clothing and metalwork.
PROFILE = """
....11122221
...1123333221
..11334444332
..12333AA2333
..12A1kkkkkk2
..1A21kkkYk23
..1A21kkkk2344
..121111A23k3
...111A23kkk2
....11A2k112
.....11A222
"""
TURN = """
...122333321
..1233444332
.123333333332
.12A221A12A33
.11kkkk1kkkk2
.1AkYkk2kkYk3
.111k1231kk23
..1A233k3323
..11211k1112
...11A11132
....111A21
"""
CIRCLET = """
.............G
............OJG
..........bOGXGo
.......bBaOGXYXGo
......bBaBOGXYXGo
....bBaaBbboGXGoB
...bBaBbboOOGGGOoo
..bBaBoOGGGGooOGGGG
..bBoOGGoobB....oO
.bBoGGoBBbO......G
.bbOOGbbBbo......o
.abObBbbBoG
.BboBbbkBbo
bBaOBbkbBbo
bBbobBkbBoG
bBboBbkbbbO
.baoBbkBbo
.bBOBbkbbo
.bbobbkbOG
..bo.bkb.O
..bG..kb.o
...o...b
"""
BIRD = """
......G
.....OJGo
...oOOOGG....OO
..oOGooGGO..OGJGo
.OOo.OoOGOoOGokGGOO
.o..O...oOGGGGOo
...o..oOGJOoOGo
...oOGGGOoooOo
..oGo..oooooo
..o.....O..O
"""
KNEE = """
....................wWWllWWw
...........1111...wWllLLlllWw
.....K11112A22111wWllWWllWwwWw
....K122A221111KKwWlWwWllWWwwWw
.WwK1122211KKKKKwwWWwwWlWWwwwWw
.WlWw111KKKkwWWWWwWWwWlWWwwwWw
.WllWWwwwwWlllLLllWwwwwwwwWlWw
.lLLllllllWWWWWWWWwwk....wWlWw
wWlWWWWWWWwwwwwwwwwwk....wWlWWw
.Wwwwwwww...............wWlLLlWw
.......................wwWWWWWWwww
"""

def figure(era, pose):
    f = Creature()
    put = f.stamp
    down, speaking, watching = pose == 2, pose == 1, pose == 3
    x = 3 if down else 0
    y = 12 if down else int(speaking)
    primary = ("bBaA", "wrRL", "qQhj")[era]

    def cloth(s):
        return tint(s, "bBaA", primary)

    def skin(s):
        return tint(s, "fdDH", "1A34")

    if era != 1:
        put(8+x, 15+y, cloth(CLOAK))
    if era == 2:
        put(6+x, 11+y, PACK)
    if down:
        put(12, 49, KNEE)
    else:
        put(14, 37, BOOTS)
    if era != 2:
        put(17+x, 35+y, cloth("\n".join(COAT.strip().splitlines()[:12]) if down else COAT))

    # A hand holding an office staff, a bronze bird, or the hilt of a
    # snapped sword. The speaking pose brings the memory towards the face.
    hand = 28+y if speaking else 30+y
    put(36+x, 18+y, skin(FAR))
    if era == 0:
        f.stroke("koOGw", (49+x, 14+y), (48+x, 59))
        put(43+x, 4+y, """
            ......G
            .....OGo
            ....OGXGo
            ...OGXYXGo
            ..OGGXYXGOo
            ...oOGXGOo
            ..O.ooGoo.G
            ..G..OGO..o
            ..o.oGJGo.G
            ..G..oOo..o
            .o...OGO
            .G...oGo
        """)
        put(44+x, 25+y, "oGGGGo\n.oOOo\n..oo")
    elif era == 1:
        put(38+x, hand-10, BIRD)
        put(39+x, hand, "wOOOOGGGGGGGo\n.wwwwOOOooo")
    else:
        put(43+x, hand-12, """
            .....4
            ....3421
            ....4321..3
            ....4321123
            ....43123
            ....4321
            ....4321
            ....3321
            G...3321...G
            OGOOOGGOOOGo
            .oooOGXGOoo
            ....oOGo
            .....wW
            .....Ww
            .....wW
            .....Ww
            .....wW
            ....oGGo
            .....OO
        """)
    put(19+x, 16+y, cloth(skin(ROBE if era == 0 else JERKIN)))
    put(20+x, 30+y, KILT if era == 2 else GIRDLE)
    if era == 2:
        put(19+x, 33+y, BAG)
        f.stroke("kwLo", (25+x, 17+y), (37+x, 29+y))
        put(31+x, 22+y, "oOGo\nOGOG\noOOo")
    elif era == 1:
        for i in range(3):
            put(21+x, 19+y+i*3, "oG.........Go\n..OGO....GOo\n.....OGGGo")
        put(29+x, 29+y, "oGOo\nOGJGo\noOGo")
        put(27+x, 36+y, "oGGoOGo\nGGGoOGG\nOooOOoO\nG..G..G\no..O..o")
    else:
        put(22+x, 17+y, "GGo...........OGG\noOGGo.......oGGOo\n..oOGGo...oGGOo\n....oOGGOGGOo\n......oGJGo\n......OGXGO\n.......oGo")
        put(26+x, 35+y, "oGbBBboG\nOGbBaboG\noGbBabOG\noObBaboO\n.oBBBbO\n..oGGo")
    put(11+x, 17+y, skin(NEAR) if era == 1 else cloth(SLEEVE))
    if era == 0:
        put(10+x, 17+y, ".oOGGGGGGOo\noGGGOGGOOGGo\nOooOGXXGOooO\no..oOGGo...o\n...bboobb")
        put(9+x, 38+y, "wIFFFFFIIw\nwIIiiIiiIw\nwIIiiiIIIw\nwIiIIiiIIw\nwIIiiiiIIw\nwIFFFFFIIw\n.oOGGGGOo\n...oXGo")
    put(43+x, hand, skin(FIST))
    put(27+x, 7+y, TURN if speaking or watching else PROFILE)
    if era == 0:
        put(19+x, 1+y, CIRCLET)
    elif era == 1:
        put(17+x, 4+y, MANE)
        put(19+x, 12+y, BRAID)
        put(23+x, 11+y, BRAID)
        put(24+x, 8+y, "....oOGGGGOo\n.oOGGGOooOGGGOo\noGOoo.....oOGo\nGo\no..OG\nG.GJGo\no.OGGo\n...oO")
        put(16+x, 18+y, "oOGGo\nOooOGGo\n...oOOG\n......o")
    else:
        put(21+x, 3+y, cloth(HOOD))
        put(28+x, 8+y, "....iIFFFFi\n..iiIIFRIiI\n.iIIiiRr\n.....rR\n.....r")
        put(15+x, 18+y, "qQhjjhhQq\nQhjhQhQq\nQhQQq\nqqq")
    if era == 0:
        put(27+x, 15+y, """
            .1A22kkkk2
            .12A311111
            ..123A2221
            ..1A233A21
            ...12A2A21
            ....1212A1
            .....1A11
            ......12
            .......1
        """)
    elif era == 1:
        put(23+x, 4+y, "..vVvVvvVvvv\n.vVvVvVvvVvVv\nvVvvVvVvvvVvVv\n.GvGvGvGvGvGvG")
        put(17+x, 12+y, BRAID)
        put(15+x, 14+y, BRAID)
        put(29+x, 15+y, ".12AA1112\n..12A222\n...1121")
    else:
        put(28+x, 15+y, "1A222kkk1\n112111121\n.1212111\n..11111")
    if watching:
        put(30+x, 12+y, "kkkkkkkkk\n.kkk2kkk\n..12k12\n...kkk\n...kkk\n....k")
    return spectral(f.sprite(), era, pose, veil=not speaking)


def creatures():
    frames = ("idle", "idle2", "attack", "dead")
    return {name: dict(size=64, **{key: figure(i, n) for n, key in enumerate(frames)})
            for i, name in enumerate(NAMES)}


def fallen():
    # Keep Background::ALL order. A blank character uses the lost
    # adventurer. The renderer adds the weapon that was actually held.
    return strip([spectral(frame(name, 0, bare=True).sprite(), 2, 0, True)
                  for name in BACKGROUNDS if name != "wanderer"])


def build():
    sheets = {}
    for i,name in enumerate(NAMES):
        sheet = Image.new("RGBA", (288,96))
        face = portrait(i)
        for j in range(3):
            sheet.paste(spectral_face(face.im, i, j), (96*j,0))
        sheets[f"portraits/{name}.png"] = sheet
    sheets["player/whisperer_fallen.png"] = fallen()
    return sheets


if __name__ == "__main__":
    # A proof at integer zoom, plus the same files the regular build writes.
    from build import ART
    from creatures import frames_for
    proof = Image.new("RGB",(576,600),"#101619")
    for n,(name,entry) in enumerate(creatures().items()):
        row = strip(frames_for(entry))
        row.save(ART / "creatures" / (name+".png"))
        proof.paste(row,(8,332+86*n),row)
    for n,(path,sheet) in enumerate(build().items()):
        sheet.save(ART / path)
        if path.startswith("portraits/"):
            proof.paste(sheet,(0,n*99))
    proof.crop((0,0,288,581)).resize((576,1162),Image.Resampling.NEAREST).save("build/proof.png")
