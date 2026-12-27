"""The last mile to the Grubstake. Six full-bleed cels, top to bottom."""
from math import cos, sin, tau
from random import Random

from PIL import Image, ImageDraw

WIDTH, HEIGHT, FRAMES = 400, 120, 6
INK = "171320"
BROWN = "392032"
RUST = "8f4031"
OCHRE = "ca6b35"
GOLD = "ffbe56"
SUN = "ffedaa"


class Ink:
    """Pixel coordinates relative to a rider, a wheel, or a piece of scenery."""

    def __init__(self, image, x=0, y=0):
        self.image = image
        self.draw = ImageDraw.Draw(image)
        self.x, self.y = x, y

    def at(self, x, y):
        return Ink(self.image, self.x+x, self.y+y)

    def xy(self, points):
        return [(self.x+x, self.y+y) for x, y in zip(points[::2], points[1::2])]

    def fill(self, colour, *points):
        self.draw.polygon(self.xy(points), "#"+colour)

    def line(self, colour, *points, width=1):
        self.draw.line(self.xy(points), "#"+colour, width)

    def dot(self, colour, *points):
        self.draw.point(self.xy(points), "#"+colour)

    def box(self, colour, *points):
        self.draw.rectangle(self.xy(points), "#"+colour)

    def disc(self, colour, x, y, rx, ry):
        self.draw.ellipse((self.x+x-rx, self.y+y-ry, self.x+x+rx, self.y+y+ry), "#"+colour)


def skyline(d):
    # Narrow bands of backlit cloud break the sun into steps near the hills.
    rng = Random(7743)
    for y, shade in enumerate("654368 895072 af5975 d76773 eb7766 fc8e61 ffa35d ffb962 ffce75 ffdc85".split()):
        d.box(shade, 0, y*5, 399, 76)
    for i, c in enumerate(["ffb657", "ffca62", "ffe282", "fff2a3", "fffbd8"]):
        r = (33, 26, 20, 16, 13)[i]
        d.disc(c, 265, 36, r, r)
    for x, y, span in [(0,13,65),(45,6,56),(205,4,36),(327,11,45),(382,18,47)]:
        for i in range(18):
            u = rng.randint(-span, span)
            v = y - rng.randint(0, 7)
            w = rng.randint(5, 25)
            d.disc("f0806a", x+u, v+1, w, 3)
            d.disc("8b4e71", x+u, v-1, w-1, 4)
            d.disc("57395d", x+u-6, v-3, w, 4)
    for i in range(70):
        x, y = rng.randrange(WIDTH), rng.randrange(8, 41)
        if abs(x-265) < 20 and y < 31:
            continue
        d.line(rng.choice(["f99a5c", "ffbc72", "ec745e"]), x, y, x+rng.randrange(3, 32), y)
    for x, y, width in [(226,13,2),(238,18,3),(232,21,2),(244,25,1),(307,21,2),(314,19,1),(300,14,2)]:
        d.line("52364f", x-width-1,y-1, x-1,y, x,y+1, x+1,y-1, x+width,y-2)
    for base, shade in [(39,"d67063"),(45,"ae5861"),(51,"79415c")]:
        edge = [0,70]
        for x in range(0, 414, 6):
            edge.extend((x, base + int(sin(x/24)*4+cos((x-260)/18)*6)+rng.randint(-3,2)))
        d.fill(shade, *edge, 414,70)
    for _ in range(60):
        x = rng.randrange(WIDTH)
        d.line("ea805c", x, rng.randint(50,56), x+rng.randint(2,30), 54)
    # Backlit barrows and distant heather.
    d.fill("724060", 0,42, 15,47, 42,46, 90,56, 168,47, 194,55, 218,54, 248,60,
           291,56, 337,50, 391,49, 400,41, 400,79, 0,79)
    for x in range(0, WIDTH, 4):
        y = 55+round(4*sin(x/27))+rng.randrange(5)
        d.fill("4b3352", x-6,y+7, x-1,y, x+1,y-1, x+5,y+7)
    d.box("573750", 0,62, 399,105)
    d.fill("9c5060", 0,65, 156,69, 227,65, 360,63, 400,66, 400,77, 0,75)
    for i in range(108):
        x, y = rng.randrange(WIDTH), rng.randint(65,74)
        d.line(rng.choice(["c0675d","f18e61","643551"]), x,y, x+rng.randint(2,15),y)
    # A standing stone and a raised lintel west of the cart.
    d.fill("3b2b48", 0,47, 25,47, 40,51, 56,60, 94,64, 101,69, 0,71)
    d.fill("31243c", 2,51, 7,28, 12,25, 16,49, 24,49, 27,33, 32,30, 33,52, 41,57, 14,63)
    d.fill("372942", 3,30, 2,25, 20,23, 33,24, 35,29, 29,31, 10,30)
    d.line("dd7d59", 3,25, 22,23, 33,24, 35,28)
    d.fill("8b4950", 30,32, 32,31, 33,52, 30,44)
    d.line("f89054", 32,32, 33,49, 34,51)
    d.line("bf6557", 12,31, 15,47)
    d.line("ef9164", 0,49, 21,47, 29,49)
    for i in range(44):
        x = rng.randrange(49)
        y = round(47+(x/20)**2)+rng.randrange(10)
        d.line(rng.choice(["52324b","91505b","703b52"]), x,y, x+rng.randrange(2,7),y)
    d.fill("3e2b46", 47,55, 49,39, 52,36, 54,54)
    d.line("ea9555", 52,37, 54,51)


def tent(d, w, h, light, dark):
    d.fill(BROWN, -w-1,2, -w,-4, -4,-h+6, 0,-h-1, w,-4, w,2)
    d.fill(dark, -w,-3, 0,-h, w,-4, w-1,0, -w,0)
    d.fill(light, -w,-4, -4,-h+6, 0,-h, -3,-4)
    d.fill(OCHRE, -4,-1, 0,-h+1, 3,-1)
    d.fill(SUN, -2,-1, 0,-h+5, 1,-1)
    d.line("ffcd77", -w,-4, -5,-h+7, 0,-h)
    d.line("76334a", 0,-h-4, 0,-h)
    d.line("593147", w,-4, w+3,1)
    d.line("593147", -w,-4, -w-3,1)


def grubstake(d, n):
    for x, h in [(322,16),(344,21),(374,24)]:
        for i in range(7):
            age = i*6+n
            u = x-age//2+round(sin(age/3)*2)
            v = 50-h*age//42
            d.disc(("cd675c","ec865d","fdab61")[i//3], u,v, 1+i,1)
    d.fill("39233a", 284,67, 307,58, 331,54, 358,57, 400,53, 400,75, 296,69)
    for x in range(311,399,4):
        y = 51+round(2*cos(x/7))
        d.line("4f3044", x,y, x,y+9, width=2)
        d.dot("f68b46", x-1,y)
    for x, y in [(330,39),(352,32),(387,37)]:
        d.line(BROWN, x,y-3, x,56)
        d.dot(GOLD, x,y-4)
        v = (0,1,1,0,-1,-1)[n]
        d.fill("aa263f", x-1,y-1, x-9,y+v, x-15,y, x-10,y+3+v, x-14,y+5+v, x-1,y+4)
        d.line("fd5c38", x-1,y, x-8,y+1+v)
    for x,y,w,h,top,side in [
        (316,60,11,12,"eda24c","99453b"), (323,58,9,16,"d85d38","7c303d"),
        (334,58,13,15,"eda255","ad573d"), (373,59,15,19,"de784a","793140"),
        (394,59,16,15,"d49a4d","884442"), (352,62,22,25,"f37436","9f2939"),
        (327,65,14,14,"dfaa58","815439"), (380,65,13,14,"d79a4d","944333"),
    ]:
        tent(d.at(x,y),w,h,top,side)
    d.line(SUN, 338,53, 349,43)
    d.fill("412638", 296,62, 318,64, 341,66, 356,63, 393,64, 401,61, 401,78, 296,73)
    rng = Random(453)
    for _ in range(57):
        x = rng.randrange(309,399)
        y = rng.randrange(62,68)
        d.line(rng.choice(["271c30","63293e","955039"]), x,y, x,y+4)
        if rng.randrange(4)==0:
            d.dot(GOLD, x,y)
    for x,y in [(317,61),(346,64),(362,63),(390,64)]:
        d.disc("af4333", x,y,3,2)
        d.disc("f48139", x,y-1,1,1+(n+x)%2)
        d.line(SUN,x,y,x,y-1)
    # The road doubles back as it climbs the last bank.
    d.fill("d3744d", 348,65, 355,65, 342,69, 374,72, 383,75, 370,75, 365,73, 337,71, 336,69)
    d.fill("3b2942", 267,90, 292,73, 340,78, 399,71, 399,94)
    d.fill("fbad62", 365,73, 382,75, 372,78, 337,83, 370,86, 399,89, 399,97, 310,86, 326,81, 367,76)
    d.line("ffc069", 350,66, 338,69, 351,71)
    d.line("ca6745", 374,77, 330,83, 348,86, 396,92, width=2)


def road(d, n):
    d.fill("40293c", 0,68, 109,72, 196,77, 255,72, 300,79, 316,83,
           400,94, 400,120, 0,120)
    d.fill("bd5e49", 0,87, 130,84, 254,89, 306,84, 400,93, 400,114, 0,115)
    d.fill("e78050", 0,100, 107,94, 278,98, 399,93, 399,102, 300,104, 0,110)
    d.fill("ffaf5d", 62,105, 235,100, 364,95, 331,100, 245,102, 62,108)
    # Ground travels under the wheels, using one short repeat in each rut.
    rng = Random(213)
    for i in range(75):
        v = rng.randrange(88,113)
        u = (rng.randrange(24)-4*n)%24
        c = rng.choice(["82404a","eb9656","ffbc66","f98f4e","ab5342"])
        w = rng.randrange(1,11)
        for x in range(u-24,400,24):
            d.line(c, x,v,x+w,v)
    for x,y,a in [(75,103,92), (131,107,105), (203,103,104), (268,104,28)]:
        d.disc("693243", x,y,a,5)
        d.disc("402237", x,y,a-7,3)
    # Pale water seen under the horse, a bright rim of grass in front of it.
    d.fill("cd6856", 199,72, 299,71, 279,82, 200,83)
    for i in range(90):
        x,y = rng.randrange(199,279), rng.randint(71,81)
        d.line(rng.choice(["9e4653","ffc060","ed9055"]), x,y, x+rng.randrange(2,20),y)
    # Tufts of windswept moor grass.
    for i in range(320):
        x = rng.randrange(WIDTH)
        if x < 309:
            y = 81 + rng.randrange(8)
        elif 331 < x < 378:
            continue
        else:
            y = (84 if x < 330 else 90) + rng.randrange(4)
        h = rng.randrange(2,5 if 195 < x < 280 else 8)
        d.fill(rng.choice(["37243b","221e34","6f3246"]), x-1,y, x-4,y-h, x,y-3, x,y-h-1,
               x+2,y, x+5,y-h+1, x+4,y)
        d.dot(rng.choice(["bd6051","ea8654","e68e5d"]), x-3,y-h)
    # Dust behind the wheel catches the first light.
    for i in range(30):
        age = (i+n)%6
        x = rng.randint(35,68)-age*3
        y = rng.randrange(101,108)-age
        d.dot(("ffa44e","ffbc59","ffbc59","ea8957","bc5943","944143")[age],x,y)


def fore(d, n):
    rng = Random(443)
    for i in range(221):
        x = rng.randrange(-8,408)
        y = 116+rng.randrange(-2,6)
        height = rng.randint(2,9)+max(0, 40-min(x,400-x))//3
        v = (0,-1,-1,0,1,1)[n]
        colour = rng.choice(["2d1f36", INK, "382039"])
        d.fill(colour, x-4,120, x-3,y, x-5,y-height//2, x-2,y-2, x-1,y-4,
               x-3+v,y-height, x+1,y-3, x+6,y-height//2, x+3,y, x+7,120)
        if i%5==0:
            d.line(rng.choice(["a34145","ce6a47","863448"]), x-3+v,y-height, x-2,y-height+3)
    for x in [5,17,35,67,324,367,389,402]:
        y = 121-rng.randint(9,24)
        d.line(INK, x+5,119, x,y)
        d.line(INK, x-3,y-3,x,y+1,width=2)
        d.line("ce7549", x-3,y-4,x-2,y-3)


def leg(d, front, far, phase):
    # Heel lift, folded knee and toe roll for a walk. Far legs trail by
    # half a stride. The hind hock points back, the front knee forward.
    knee, ankle, lift = [
        (4,8,0), (1,4,0), (-1,0,0), (-3,-4,0), (-3,-8,2), (6,-3,6)
    ][phase]
    y = (101 if far else 104)-lift
    k = knee+(1 if front else -4)
    h = (84 if front else 85)-(lift//2)
    a = ankle
    if front:
        d.fill(INK, -6,54, 6,54, 5,69, k+3,h, a+2,y-6, a+5,y, a-1,y,
               a-3,y-6, k-2,h, -5,70)
    else:
        d.fill(INK, -9,55, 9,55, 6,67, k+2,h-1, a+2,y-6, a+4,y, a-2,y,
               a-3,y-6, k-3,h, -8,66)
    d.fill("352035" if far else "5c2935", -5,62, 4,63, k+2,h-1, a+1,y-7,
           a-1,y-6, k-1,h, -4,69)
    if far:
        d.line("783840",k+1,h,a+1,y-7)
        d.line("98513c",a+1,y-7,a+2,y-3)
    else:
        d.line("a64834", 4,65, k+2,h-2,k+1,h)
        d.line(OCHRE, k+2,h, a+1,y-8)
        d.fill("a9573a", a-2,y-9,a+1,y-10,a+2,y-4,a-2,y-3)
        d.line("f3ab58", a+1,y-9,a+2,y-5)
    d.line("553041", a-1,y-2,a+3,y-2,a+4,y-1)
    d.dot("f1a355", a+3,y-2)


def horse_head(d):
    # Poll, ears, cheek and blaze, drawn to pivot with the bit.
    d.fill(INK, -17,19, -10,7, -4,2, -7,-7, -3,-5, 0,1, 6,1, 10,-6, 9,4,
           12,7, 13,12, 21,23, 21,28, 17,31, 12,30, 8,25, 1,22, -4,22, -6,18)
    d.fill("7d3333", -12,17,-4,7, 1,4, 8,4, 11,8, 11,12, 19,23, 14,27,
           7,21, -1,20, -4,15)
    d.fill("be5534", -3,14, 3,8, 7,11, 5,17, 0,19, -3,17)
    d.fill("e58641", 0,14, 3,10, 4,15, 2,17, 0,16)
    d.fill("b45234", 5,6, 9,6, 12,12, 18,21, 14,23, 7,18)
    d.fill("e79a54", 9,7,11,8,12,13,18,21,16,24,13,18)
    d.line("ffe38a", 9,7,11,8,12,12,20,23)
    d.line(INK, 6,11,9,10,10,11,9,12,6,12)
    d.dot(SUN,8,11)
    d.line("ffad47", 5,10,8,9)
    d.line("cd6032", -5,-5,-3,0)
    d.line("ffb64a", 6,1,9,-5,9,3)
    d.fill("392034", 12,23,18,21,20,24,18,28,14,29,11,26)
    d.line("854034", 14,24,18,22,20,25)
    d.line(INK, 16,24,18,24,18,25)
    d.line(INK, 13,27,17,28,20,27)
    d.line(OCHRE, 17,29,20,27,20,24)
    d.fill(INK, -4,5,0,1,7,1,11,4,14,9,10,6,7,6,3,8,4,5,-2,7)
    d.line("583047", -1,4,3,2,7,2,11,5)
    d.line("e78b48", 1,1,6,1)
    # Headstall, noseband and brass bit.
    d.line(INK, -2,4,4,14,12,25,17,20, width=3)
    d.line("a15a36", -2,4,4,14,12,25,17,20)
    d.line(GOLD, 13,23,17,20)
    d.line(INK, 4,13, -2,18,-6,18,width=2)
    for x,y in [(4,13),(12,25)]:
        d.disc(INK,x,y,2,2)
        d.disc(GOLD,x,y,1,1)
        d.dot(RUST,x,y)


def horse(d, n):
    lift = (0,-1,0,0,-1,0)[n]
    bob = (0,0,1,0,-1,-1)[n]
    leg(d.at(224,-1),False,True,(n+1)%6)
    leg(d.at(263,-1),True,True,(n+3)%6)
    leg(d.at(220,0),False,False,(n+4)%6)
    leg(d.at(267,0),True,False,n)
    # A heavy bay, black stockings and a dark windblown tail.
    t = d.at(0,lift)
    t.fill(INK, 218,46, 209,46, 205,50, 201,61, 190,69+bob, 197,69,
           188,75+bob, 194,74, 190,78, 201,74+bob, 206,68, 211,54)
    t.line("583044", 211,48, 206,51, 202,65, 193,72+bob)
    t.line("683044", 207,55, 203,68, 195,74+bob)
    t.fill(INK, 210,54, 214,47, 220,44, 242,45, 259,43, 268,36,
           281,27, 291,31, 281,53, 275,61, 272,70, 264,75, 235,74, 219,70, 211,67)
    t.fill("592738", 212,54, 215,48, 222,45, 241,46, 260,45, 283,29, 287,35,
           275,55, 270,69, 264,73, 236,72, 223,67, 214,69)
    t.fill("8a3833", 212,53, 218,47, 226,46, 248,48, 257,45, 269,41, 276,53,
           270,64, 264,69, 248,70, 238,68, 233,63, 225,61, 216,64)
    t.fill("ad4b35", 213,53, 216,49, 223,46, 229,47, 232,53, 229,55, 213,58)
    t.fill("d3713b", 215,52, 220,48, 226,47, 232,50, 223,50)
    t.line(GOLD, 216,47,221,45,230,46)
    t.line(BROWN, 231,50,232,55,230,60,225,65)
    t.fill("ae4732", 232,53, 255,47, 257,58, 252,64, 238,63, 234,60)
    t.fill("d7763b", 240,48, 259,45, 261,49, 244,52, 235,51)
    t.fill("c75b37", 256,60, 262,53, 272,56, 268,64, 262,68)
    t.fill("db7135", 260,46, 275,36+bob, 280,38, 274,54, 267,59)
    t.fill("a23f32", 265,47, 275,38+bob, 273,48, 269,55)
    t.line(GOLD, 275,56,270,66)
    # Mane and forelock follow the head at the crest.
    t.fill(INK, 288,29+bob, 279,26+bob, 271,28, 275,29, 260,34, 267,34, 251,41, 258,41,
           252,46, 264,44, 261,48, 274,40, 271,45, 280,39, 288,38)
    t.line("51304a", 257,44,266,40,273,33,281,30+bob)
    t.line("75363e", 266,35,275,31,282,30+bob)
    t.line("f67c35", 259,38,266,35,271,31,279,28+bob)
    t.line("ffca6c", 271,28,279,26+bob,284,27+bob)
    horse_head(t.at(283,27+bob))
    # Collar and breeching straps, metal studs in the early light.
    for ribbon in [(216,48,213,56,216,62,232,59,256,57),
                   (243,46,246,57,246,72), (250,45,253,56,253,73),
                   (260,44,264,54,275,60,273,64,267,64,257,55,255,46)]:
        t.line(INK,*ribbon,width=4)
        t.line("70393a",*ribbon,width=2)
    t.line("e69e51", 259,44,264,54,274,60)
    t.line("dc9450", 243,46,246,56,246,70)
    t.line("985434", 219,62,232,59,253,57)
    t.line(INK, 169,74,262,60,width=4)
    t.line("ae5434", 169,73,262,59)
    t.line("5e3031", 169,74,262,60)
    for x,y in [(214,60),(246,58),(252,57),(263,60),(273,61)]:
        t.disc(INK,x,y,2,2)
        t.disc(OCHRE,x,y,1,1)
        t.dot(GOLD,x,y-1,x+1,y)
    d.line(INK, 188,44,217,50+lift,255,53+lift,282,51+bob,295,52+bob+lift, width=2)
    d.line("efa24d",188,43,217,49+lift,255,52+lift,282,50+bob,295,51+bob+lift)
    d.line(INK,188,46,226,56+lift,258,58+lift,295,52+bob+lift)


def radnar(d, n):
    # Seated facing the player. The gold band in the long hair and the
    # turquoise stone under his chin also appear in his camp portrait.
    gust = (-1,-1,0,1,1,0)[n]
    d.fill(INK, -19,49, -19,37, -14,30, -10,27, -8,20, -9,9, -6,4,
           0,1, 7,1, 11,4, 14,12,16,23,20,37,24,49)
    d.fill("6a1534", -18,47, -17,37, -9,31, -8,23, 12,24, 21,47)
    d.fill("c52338", -16,44, -15,38, -7,30, 11,25, 16,33, 17,48, 10,39, 9,47)
    d.fill("f45433", 7,27,13,28,17,34, 13,32,14,39, 7,34)
    d.line("ff9c40", 14,28, 17,32,20,39)
    d.fill("481429", -12,22, -9,24, -4,23, 4,25, 13,20, 10,32, -4,39, -10,34)
    d.fill("b21c36", -11,23, -8,25, -5,32, -2,33, 11,23, 8,30, -5,36)
    d.line(GOLD, -10,24, -8,30, -4,35, 10,24)
    d.fill(INK, -9,36, -4,31, 0,36, -4,41)
    d.fill(GOLD, -7,36, -4,32, -1,36, -4,40)
    d.fill("198497", -6,36, -4,33, -2,36, -4,38)
    d.line("a2ffdd",-5,36,-4,34)
    d.fill("672135", -5,20, 5,18, 5,25, -3,30)
    d.fill("e97a47", -3,21, 3,18, 2,24, -3,27)
    # A lit cheek, narrow eye and angular profile in the shadow of the hood.
    d.fill(INK, -10,10, -5,6, 6,5, 9,14, 2,21, -4,25, -8,24, -9,19, -12,18, -10,14)
    d.fill("bc4e39", -9,11, -4,6, 5,7, 5,15, 2,20, -5,24, -8,23, -8,18, -11,18)
    d.fill("f48d4c", -9,11, -6,7, -2,8, -3,12, -9,15)
    d.fill("f9a35a", -10,17, -8,14, -3,14, -4,18, -7,19)
    d.line("ffce7e", -10,17, -9,15)
    d.line("611f28", -9,12, -5,12, -3,11)
    d.line(INK,-9,14, -5,14,-4,13)
    d.dot(SUN,-6,15)
    d.dot("1ac8bc",-8,15)
    d.line("6d2532", -9,18,-7,18)
    d.line(INK,-8,20,-5,20,-4,19)
    d.line("fda966", -7,21,-5,21)
    d.fill("752235", -4,22, 1,17, 1,20, -5,24)
    d.fill("6b1027", -10,12, -8,7, -3,4, 4,2, 9,4, 13,11,
           14,18, 19,25, 13,23, 6,29, 8,21, 4,16, 2,21, -1,14, -3,9)
    d.fill("b52920", -9,10, -6,5, -1,3, 5,2, 10,5,13,13,17,23,12,20, 8,25,8,15,5,8,1,8)
    d.fill("ed4621", -7,8, -2,3, 5,2, 10,6, 12,13, 9,10, 7,7, 1,6)
    d.line("ff8c35", -7,8,-2,4, 5,3, 10,6,12,11)
    d.line(GOLD, -3,3, 3,1, 8,2, 11,5)
    d.line("ffab46", 2,8,5,11,7,17,7,20)
    d.line("f45923", 2,11,3,15,4,17,4,22)
    d.line("fc7330",8,15, 9,22, 6,27)
    d.line(GOLD,12,8,13,15,16,21,20,24)
    d.line("ffb849",-9,11,-4,8,0,8)
    d.dot("7eece2",-3,9,-2,8)
    d.dot(GOLD,1,16,1,17,0,18,2,18)
    d.dot("95ecd8",1,19)
    # The loose end of his collar stirs behind the other shoulder.
    d.fill("c52d36", 9,23, 16,26, 24,23+gust, 22,25+gust, 24,29+gust,
           17,28+gust, 10,32)
    d.line("ff7743",10,24, 16,27, 21,25+gust)
    # One hand resting on the rail, the other open in conversation.
    d.fill(INK, -10,43,-17,44,-21,34,-20,30,-15,28,-12,34)
    d.fill("a72232",-12,41,-17,41,-20,34,-16,31,-14,36)
    d.line("f8492f",-15,31,-14,34,-12,36)
    d.line(GOLD,-20,34,-16,32)
    d.fill(INK,-18,32,-22,30,-22,26,-21,25,-19,27,-19,24,-17,25,-15,30)
    d.fill("db7747",-18,31,-21,29,-21,26,-19,28,-19,25,-16,30)
    d.line(SUN,-21,26,-20,27,-19,27)
    d.line("fcb172",-18,26,-17,28)
    d.fill("8c2030", 5,41,12,34,16,40,13,46, 1,47)
    d.line(GOLD,4,42,6,46)
    d.fill(INK,-2,43, 4,42, 5,47, -4,48,-5,46)
    d.fill("e47d44", -2,44,3,43,4,46,-4,47)
    d.line("ffbd69",-1,44,3,43)


def player(d):
    # Only the back of a hood and a bedroll are seen from this angle.
    d.fill(INK, -21,47,-16,30,-12,24,-15,20,-11,11,-10,5,-2,1,6,1,
           11,5,13,12,12,21,8,25,15,30,21,42,24,48)
    d.fill("1c2a42",-13,20,-9,7,-4,4,6,2,11,7,12,19,8,24,-9,25)
    d.fill("255061",-12,20,-8,9,-7,6,0,2,8,4,11,9,8,16,2,22,-4,24,-1,18,-8,23)
    d.fill("367683", -9,13, -7,7, 1,3,8,4,11,9,10,15,6,20,8,9,4,7,-1,7)
    d.fill(INK, 10,9, 12,8, 12,19, 8,22)
    d.line("6aa28e", -8,9,-4,6,2,4,7,4,10,7)
    d.line("efa458", 2,2,7,3,10,5,12,9,12,12)
    d.fill("233d53",-20,46,-15,31,-12,25,-6,27,7,23,13,30,20,46)
    d.fill("2f6471",-16,32,-11,26,-6,28,8,24,13,28,9,27,-1,31,7,32,-4,36)
    d.line("629186",-11,26,-4,27,6,24)
    d.line("efad5c", 6,24,10,25,14,29)
    d.fill("35737b",11,34,13,30,18,41,12,38,9,42)
    d.line("78ab93",13,31,17,38)
    d.line(GOLD, 16,34,18,39,21,42)
    d.line(INK, -13,26, -5,37,6,44,width=5)
    d.line("733838", -13,26,-5,37,6,44,width=3)
    d.line(OCHRE,-11,26,-5,34)
    d.fill(INK, -20,49, -19,36,-4,37,1,49)
    d.fill("753937",-18,48,-17,36,-6,38,-2,49)
    d.line("bd623b",-16,41,-11,43,-4,41)
    d.box(INK,-20,31,-4,39)
    d.box("916149",-19,32,-5,37)
    d.line("e8a159",-19,32,-5,32)
    d.line(BROWN,-19,36,-5,36)
    d.disc(INK,-5,35,4,4)
    d.disc("d4844b",-5,35,3,3)
    d.disc("603442",-5,35,2,2)
    d.dot(GOLD,-4,35,-5,34)
    for x in [-16,-10]:
        d.line(INK,x,31,x,38,width=2)
        d.dot("da8851",x+1,32)


def digger(d):
    # A worn iron kettle hat and a grey beard.
    d.fill(INK,-11,47,-11,28,-6,23,-7,13,5,9,11,12,11,16,14,19,12,30,9,31,16,47)
    d.fill("895142",-10,36,-8,29,-4,25,7,27,12,46,-10,46)
    d.fill("ce7542",-8,33,-6,28,1,27,8,34, -3,30)
    d.fill("853332",-5,12,8,10,10,17,12,18,8,22,0,21)
    d.fill("e1884e", 4,15,9,14,12,19,8,19,6,17)
    d.line(INK,6,15,9,15)
    d.dot(SUN,8,16)
    d.fill("625263",-7,13,-1,14,1,20,9,19,11,21,12,29,8,26,7,31,-1,24,-6,24)
    d.fill("a49688",0,16,3,20,8,19,11,23,7,22,9,27,4,25,6,28,0,22)
    d.line("fcd680",10,21,11,24,11,27)
    d.line(BROWN,7,22,10,22)
    d.fill(INK,-13,15,-11,11,-8,9,-7,4,-3,1,3,0,8,2,10,6,10,9,14,11,14,13)
    d.fill("474052",-11,13,-8,11,-6,5,-3,3,4,2,8,4,9,9,12,11)
    d.fill("827276",-5,6,0,2,5,2,8,5,8,8,2,9,5,5)
    d.line("ffc16d",3,1,7,3,9,6)
    d.line("bd8656",-7,9,9,8)
    d.line("f0b267",-8,12,4,11,13,11)
    d.line("c28c58",2,3,3,8)
    d.line(INK,-7,31,7,46,width=4)
    d.line("b6583a",-7,30,8,45)
    d.line("533340",-9,37,-3,33,1,37,2,46)
    d.dot(GOLD,-3,34,1,38)
    # Iron spade propped at the back board.
    d = d.at(2,-4)
    d.line(INK, -23,17, -11,62,width=4)
    d.line("ad623f",-23,17,-11,62,width=2)
    d.line("f5a657",-22,17,-10,62)
    d.fill(INK,-28,10,-27,6,-21,2,-16,4,-16,16,-24,19)
    d.fill("5d5364",-27,10,-26,7,-21,4,-17,6,-18,15,-23,17)
    d.fill("83848b",-27,9,-25,6,-21,4,-17,6,-18,12,-20,15,-22,8)
    d.line("ffe08d",-26,7,-22,4,-18,4,-17,6)
    d.line("38273b",-24,9,-21,17,width=2)
    d.line("c9a785",-23,10,-21,15)


def ranger(d):
    # Wren has nodded off against her shoulder.
    d.line(INK,5,-11,-7,-5,-12,5,-13,18,-10,32,2,48,width=3)
    d.line("c67a3e",5,-11,-7,-5,-12,5,-13,18,-10,32,2,48)
    d.line("ffe28a",4,-11,-5,-6,-10,1)
    d.line("ffd48a",5,-11,6,37)
    d.fill("513043",-12,19,-7,14,-4,20,-7,28,-12,29)
    d.line("ea9a47",-10,20,-8,17,-8,24)
    d.fill(INK, -13,44,-12,25,-8,22,-12,12,-10,6,-3,2,4,3,8,8,
           8,15,11,18,10,23,7,24,12,29,15,46)
    d.fill("4b5247",-11,44,-10,28,-6,25,5,26,10,30,14,45)
    d.fill("78773e",-6,26,3,25,10,30,12,39,6,30,1,29,-3,33,-10,34)
    d.line("eea74e",6,27,9,29,12,34)
    d.fill("993f36",-3,12,6,10,8,16,10,18,7,23,0,22)
    d.fill("e3834a",1,15,7,14,9,18,7,22,4,21)
    d.line(INK,3,16,6,17,7,16)
    d.line(BROWN,5,20,7,20)
    d.fill("39233a",-10,20,-11,11,-8,6,-4,4,4,4,8,10,7,14,4,10,0,14,0,22,-5,27,-4,20)
    d.fill("845244",-8,8,-4,4,3,4,7,10,3,8,-1,10,-5,17,-3,9)
    d.line("ffbd56", -3,3,3,3,7,7,8,10)
    d.line("9c6544",-7,19,-6,11,0,7)
    d.fill("7d2c37",-6,23,1,24,9,23,8,26,4,29,-6,27)
    d.line("e05036",-4,24,3,25,8,24)
    d.line("c88c49",6,30,1,36,7,41)
    for x,y in [(-6,29),(-2,33),(3,39)]:
        d.dot("efbf60",x,y)


def driver(d):
    # The carter is wrapped against the cold in a straw bonnet and sheepskin.
    d.fill(INK, -15,47,-12,26,-8,19,-6,9,7,9,8,14,9,17,8,18,8,23,4,24,
           7,30,15,28,17,32,8,37,5,50)
    d.fill("8c3f31", 1,11,6,12,8,16,8,17,6,18,7,22,2,22,-1,18)
    d.fill("d97740",4,13,7,14,8,17,5,16)
    d.line("c57648",4,19,7,19)
    d.line(BROWN,4,20,7,20)
    d.line("dec089",0,16,2,20,6,22,6,24)
    d.line(INK,4,14,7,14)
    d.dot(SUN,6,15)
    d.fill("392136",-7,13,1,13,0,20,5,24,2,26,-7,22)
    d.fill(INK,-15,14,-14,11,-8,8,-7,4,-3,1,4,2,7,7,14,10,14,12)
    d.fill("915132",-12,12,-7,9,-5,4,-2,2,4,3,7,9,13,11)
    d.fill("e89b44",-5,5,-2,2,4,3,6,7,-4,7)
    d.line("fcd37c",-3,2,4,2,7,7,14,10)
    d.line("e9a549",-10,12,6,10,12,10)
    d.line("542838",-6,8,6,7)
    d.fill("864735",-14,45,-11,28,-7,22,3,26,6,31,14,29,15,31,7,35,3,34,4,47)
    d.fill("b75936",-12,35,-8,25,-2,26,6,32,4,34,-5,31)
    d.line("fc9e44",2,27,6,31,12,29)
    d.fill("e59a50",-11,26,-8,21,-4,21,2,25,4,29,-1,27,-4,28,-5,26)
    d.line("ffd278",-7,21,-1,23,2,25)
    d.line("b36a3c",-8,34,-3,41,2,43)
    d.fill("e77c49",13,29,15,27,17,28,16,31,14,31)
    d.dot(GOLD,15,28,16,29)
    d.line(GOLD,11,29,12,33)


def wheel(d, r, n, far=False):
    # Ten spokes, 12 degrees per frame and two spans per cycle.
    # Round off trig noise before snapping a spoke exactly between pixels.
    def snap(value):
        return round(round((r-2)*value, 9))

    ends = []
    for i in range(10):
        angle = tau * (3*i + n%3) / 30
        x, y = snap(cos(angle)), snap(sin(angle))
        ends.append((x, y))
        d.line(INK,0,0,x,y,width=3)
        if not far:
            d.line("b46035",0,0,x,y)
    for radius, colour in [(r,INK),(r-1,"52303a"),(r-2,"984b34"),(r-3,INK)]:
        d.draw.ellipse(d.xy((-radius,-radius,radius,radius)),outline="#"+(INK if far else colour))
    d.disc(INK,0,0,5,5)
    if far:
        return
    d.draw.arc(d.xy((-r+1,-r+1,r-1,r-1)),215,323,fill="#d87942")
    d.draw.arc(d.xy((-r+2,-r+2,r-2,r-2)),290,397,fill="#f0934a")
    d.draw.arc(d.xy((-r+2,-r+2,r-2,r-2)),35,163,fill="#743238")
    for x, y in ends:
        d.dot("f7ad5e" if y<0 else "bc673a",x,y)
    d.disc("a54f32",0,0,4,4)
    d.disc("432338",0,1,4,3)
    d.disc(INK,-1,0,3,3)
    d.disc("6a5260",-1,0,2,2)
    d.line("fcd076",-2,-1,0,-1)


def lantern(d, n):
    # Three bands of firelight reflected in the air behind the wagon.
    for r,alpha in ((16,19),(11,28),(8,46)):
        d.image.paste(
            (255,128,40), (d.x-r,d.y+13-r,d.x+r+1,d.y+14+r),
            halo(r,alpha),
        )
    d.line(INK,9,3,7,-1,0,-1,0,5,width=2)
    d.line("c48546",0,-1,7,-1)
    d.fill(INK, -5,9,0,4,5,9,4,19,-4,19)
    d.box("d97435",-3,10,3,16)
    d.box("ffbd51",-2,11,2,16)
    d.box("fff8ae",-1,11+n%2,1,15)
    d.line("92462a",-2,9,-2,16)
    d.line("9a4f30",2,9,2,16)
    d.line("db9144",-4,9,4,9)
    d.line("734236",-3,17,3,17)
    d.dot(GOLD,0,6,0,18,2,7)


def halo(r, alpha):
    mask = Image.new("L", (2*r+1, 2*r+1))
    ImageDraw.Draw(mask).ellipse((0,0,2*r,2*r),fill=alpha)
    return mask


def wagon(d, n):
    # Black undersides and the two wheels on the far side.
    wheel(d.at(87,85),18,n,True)
    wheel(d.at(172,85),17,n,True)
    d.fill(INK, 52,58, 187,61, 190,81, 169,88, 91,86, 72,90, 62,82)
    d.box("452037",68,78,180,83)
    d.line("8a4632",71,84,184,84)
    t = d.at(0,(0,-1,0,0,0,-1)[n])
    t.box(INK,55,50,189,72)
    t.box("723533",56,51,188,57)
    t.line("c97943",55,51,188,51)
    digger(t.at(61,14))
    ranger(t.at(157,17))
    radnar(t.at(127,8),n)
    player(t.at(91,12))
    driver(t.at(184,16))
    # Broad iron-bound planks. The grain and nail positions stay put.
    t.fill(INK, 46,51,179,51,192,55,189,79,56,79)
    rng = Random(87)
    for i in range(3):
        x,y = 48+3*i,53+8*i
        t.fill(("914130","7b3531","602938")[i], x,y,190,y,188,y+6,x+2,y+6)
        t.line(("d77338","b15536","923f33")[i],x+1,y,x+2,y+6)
        t.line(("eba047","b65b35","96462d")[i],x,y,189,y)
        t.line("452333",x+2,y+6,188,y+6)
        for j in range(35):
            u,v = rng.randrange(x+3,177),rng.randrange(y+1,y+6)
            t.line(rng.choice(["612936","482237","a04a31"]),u,v,u+rng.randrange(2,11),v)
    t.box(INK,46,49,192,52)
    t.line("c9683b",46,50,192,50)
    t.line("874536",47,51,191,51)
    t.line("ffae4f",111,49,140,49)
    for x,dx in [(53,6),(90,2),(119,0),(152,-1),(185,-3)]:
        t.line(INK,x,47,x+dx,78,width=5)
        t.line("513345",x,48,x+dx,77,width=3)
        t.line("926054",x+1,48,x+dx+1,77)
        for i in range(4):
            u=x+round(dx*i/4)
            t.dot("e5a564",u,49+i*8)
            t.dot(INK,u,50+i*8)
    t.box(INK,51,77,191,81)
    t.line("9c4a31",52,78,190,78)
    t.line("673339",53,79,189,79)
    # A coil of rope. A battered round shield hanging against the box.
    for i in range(4):
        t.draw.ellipse(t.xy((98+i,54+i,115-i,74-i)),outline="#"+("28182a","b4703d","542b37","da8c46")[i])
    t.line(INK,107,48,107,60,width=4)
    t.line("c06b34",107,49,107,60,width=2)
    t.line("e2a35c",105,58,109,58)
    for r,col in [(16,INK),(15,"4e3340"),(14,"c07843"),(13,INK),
                  (12,"35435a"),(10,"1f2842")]:
        t.disc(col,134,66,r,r)
    t.fill("a05a33",124,62,132,64,134,55,136,64,145,62,139,68,134,77,129,68)
    t.line("efad51",126,63,131,64,134,57,136,64,143,63)
    t.disc(INK,134,66,5,5)
    t.disc("b87241",134,66,4,4)
    t.disc("5c323a",133,67,3,3)
    t.line("ffc965",133,63,136,63,137,65)
    t.dot(GOLD,134,52,148,66,120,66,134,80,124,56,144,56,124,76,144,76)
    # A roll of olive canvas strapped to the front of the cart bed.
    t.box(INK,155,53,181,64)
    t.box("555138",156,54,180,63)
    t.box("7c693e",156,54,180,58)
    t.line("b89b57",156,55,179,55)
    t.line("352c36",157,60,177,60)
    t.disc(INK,180,58,4,6)
    t.disc("b3874a",180,58,3,5)
    t.disc("594433",180,58,2,3)
    t.line("cba554",180,60,179,59,179,57,180,57)
    for x in (160,173):
        t.line(INK,x,53,x,64,width=4)
        t.line("854634",x,53,x,63,width=2)
        t.line(GOLD,x-1,57,x+1,57)
        t.line("c78c42",x-1,59,x+1,59)
    # Give the driver a grip on the reins level with the bit.
    t.line(INK,188,46,197,43,207,47,width=2)
    t.line(GOLD,197,43,206,46)
    lantern(t.at(42,49),n)
    wheel(d.at(74,88),20,n)
    wheel(d.at(169,89),19,n)


def frame(n):
    d = Ink(Image.new("RGB",(WIDTH,HEIGHT)))
    skyline(d)
    grubstake(d,n)
    road(d,n)
    horse(d,n)
    wagon(d,n)
    fore(d,n)
    return d.image


def build():
    strip = Image.new("RGB",(WIDTH,HEIGHT*FRAMES))
    for n in range(FRAMES):
        strip.paste(frame(n),(0,HEIGHT*n))
    return {"heroic/cart.png": strip}
