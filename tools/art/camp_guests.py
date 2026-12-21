"""Two 96px portraits and 64px figure strips for the camp guests."""
from PIL import Image, ImageDraw
from pixel import strip
from players import frame, fallen, FACE


def portrait(orc):
    image = Image.new("RGBA", (96, 96))
    d = ImageDraw.Draw(image)
    ink, shadow, steel, glint = "#150f21", "#282039", "#69738e", "#d9e3dd"
    gold, brass, bronze, light = "#ffda79", "#db8b38", "#803d2a", "#fff3c0"
    if orc:
        skin = "383033 545033 7a783d 9b9e46 c3c75e e4df88"
        hair = "100d1c 20182a 36283a 544256 817482"
    else:
        skin = "502333 853632 b4513a db7550 f6a569 ffdb98"
        hair = "330f21 67172a a52e21 e54c20 ff913c"
    a, b, c, e, f, g = ["#"+x for x in skin.split()]
    h, i, j, k, m = ["#"+x for x in hair.split()]

    def fill(t, *xy):
        d.polygon(xy, t)

    def line(t, *xy):
        d.line(xy, t)

    def gem(x, y, r, color):
        fill(ink, x,y-r-2, x+r+2,y, x,y+r+2, x-r-2,y)
        fill(brass, x,y-r, x+r,y, x,y+r, x-r,y)
        fill(color, x,y-r+2, x+r-2,y, x,y+r-2, x-r+2,y)
        line(light, x-r+1,y, x,y-r+1, x+1,y-r+2)

    # A swept-back crown, with the far side of the hair in shadow.
    if orc:
        for x, y in [(38, 9), (50, 8), (57, 12)]:
            d.ellipse((x-9,y-7,x+8,y+12), h)
            for u in range(3, 10, 3):
                line(j, x-8+u,y+4, x+u-6,y-4, x+u-2,y-6)
        fill(ink, 31,16, 54,9, 64,18, 54,22)
        line(gold, 34,14, 53,12, 59,16)
        fill(h, 30,18, 48,13, 61,16, 72,26, 73,47, 68,63, 81,79, 24,72, 22,27)
    else:
        fill(ink, 5,79, 15,59, 12,40, 19,19, 32,8, 49,5, 58,8, 65,7, 77,17,
             82,37, 79,52, 94,76, 80,84, 15,87)
        fill(i, 8,78, 17,55, 14,39, 20,19, 37,9, 67,9, 76,18, 80,43, 76,57, 92,76)
        fill(j, 65,15, 74,20, 77,40, 74,54, 87,73, 72,65)
        line(k, 75,29, 76,41, 73,53, 77,65, 87,74)

    # Neck, high collar, shoulders and clasp.
    fill(ink, 0,95, 4,82, 17,74, 34,68, 34,53, 62,52, 63,67, 87,75, 95,85, 95,95)
    fill(a, 16,83, 35,67, 39,55, 61,54, 62,72, 78,85, 54,95)
    fill(c, 21,79, 35,68, 37,60, 53,70, 61,64, 62,71, 74,84, 49,93)
    fill(e, 32,78, 39,64, 42,75, 48,82, 55,74, 61,66, 65,77, 54,90)
    line(f, 35,75, 39,70, 44,80)
    if orc:
        # Studded blue steel over a quilted leather jack.
        fill("#54283a", 3,95, 10,80, 29,73, 50,87, 67,74, 93,87, 95,95)
        for side in (0, 1):
            def plate(t, *coords):
                fill(t, *[95-v if side and n%2==0 else v for n,v in enumerate(coords)])
            plate(ink, 0,95, 2,81, 13,72, 25,69, 37,77, 43,94, 38,95)
            plate(shadow, 2,94, 4,81, 14,73, 26,71, 37,80, 39,91)
            plate(steel, 5,81, 14,74, 26,72, 36,80, 24,76, 14,78)
            plate(glint, 6,80, 13,74, 25,72, 15,76)
            for n in range(2):
                plate("#45506b", 5,84+7*n, 23,79+7*n, 35,83+7*n, 33,85+7*n, 22,82+7*n)
                plate(brass, 3,88+6*n, 20,83+6*n, 22,84+6*n, 5,89+6*n)
            for x, y in ((9,83),(20,80),(31,83)):
                d.ellipse(((95-x if side else x)-1,y-1,(95-x if side else x)+1,y+1), gold)
        line(gold, 30,72, 42,86, 50,90, 62,80, 65,73)
        gem(50,90,5,"#bd3035")
    else:
        fill("#460e2c", 1,95, 6,81, 19,74, 16,58, 34,66, 51,84, 72,56, 83,54, 76,73, 92,81, 95,95)
        for t, n in [("#9d0e30",0),("#d41834",4),("#f43e3c",8)]:
            fill(t, 3+n,94, 6+n,83, 25,69+n, 44,87+n, 23,79+n)
            fill(t, 55+n,94, 70,71+n, 82,58+n, 73,77+n, 90,83+n, 94,94)
        line(gold, 12,79, 27,72, 49,86, 60,77, 75,58, 82,56)
        line(brass, 7,85, 26,75, 49,89, 61,80, 72,66)
        line(gold, 68,80, 81,77, 91,82)
        gem(51,87,8,"#197687")
        line("#99ffda", 49,86, 51,83, 52,85)
        gem(76,84,4,"#9d0e30")

    # Face planes, brow and lit cheekbones.
    fill(a, 27,36, 34,24, 53,17, 66,25, 70,38, 68,51, 64,60, 56,69, 44,69, 33,60, 28,49)
    fill(c, 29,34, 41,24, 57,20, 65,27, 68,36, 67,50, 63,60, 55,67, 45,67, 35,58)
    fill(e, 31,34, 39,25, 56,21, 64,28, 67,38, 64,48, 65,54, 59,59, 55,65, 45,65, 38,57, 33,48)
    fill(f, 32,37, 41,26, 56,24, 63,29, 65,36, 56,39, 49,42, 42,37)
    fill(g, 35,35, 40,29, 52,26, 59,28, 46,30, 42,34)
    fill(f, 31,44, 44,46, 49,43, 56,46, 65,43, 62,49, 56,53, 55,59, 47,60, 40,53)
    fill(g, 34,46, 41,47, 37,49)
    fill(g, 57,47, 64,45, 59,49)
    fill(b, 31,38, 40,38, 48,41, 45,46, 39,45, 33,43)
    fill(b, 53,41, 60,37, 67,38, 64,43, 58,45, 55,45)
    iris = "#e7ae37" if orc else "#40cfbd"
    for x in (40,60):
        line(ink, x-6,40, x+4,40, x+5,41)
        line(light, x-4,41, x+3,41)
        line(light, x-3,42, x+3,42)
        d.rectangle((x-2,40,x+1,43),ink)
        line(iris, x-1,42, x,42, x,43)
        d.point((x-1,41),"white")
        line(a,x-3,44,x+2,44)
    fill(i, 30,37, 35,34, 40,35, 48,39, 44,39, 36,37)
    fill(h, 53,39, 60,35, 66,35, 68,37, 61,37, 55,40)
    line(c, 49,40, 47,47, 44,51, 48,53, 53,53, 56,51, 54,48)
    line(g, 51,42, 52,49, 50,50, 48,50)
    line(a, 45,51, 48,52, 53,52, 55,51)
    fill(b, 41,57, 47,55, 51,56, 54,55, 59,57, 54,60, 47,60)
    line(ink, 41,57, 48,57, 52,58, 59,57)
    line(f, 48,59, 53,59)
    line(f, 46,63, 51,62, 55,63)
    if orc:
        # Long ears with two gold rings, ivory tusks and ochre spirals.
        for side in (0,1):
            x, s = (29,-1) if side == 0 else (68,1)
            fill(ink, x,41, x+s*8,33, x+s*7,45, x+s*4,53, x,51)
            fill(c, x,42, x+s*7,35, x+s*6,45, x+s*3,52, x,50)
            line(g, x,42, x+s*6,36, x+s*5,43)
            fill(a, x+s,45, x+s*5,40, x+s*3,47, x+s,50)
            for offset in (3,6):
                tx = x+s*offset
                d.ellipse((tx-2,52-offset//2,tx+2,58-offset//2),ink,gold)
            gem(x+s*3,58,4,glint)
            tx = 50+s*8
            fill(a, tx-s*3,58, tx+s,59, tx+2*s,52, tx,53)
            fill(light, tx-s*2,57, tx,58, tx+s,53)
            line(b, 49+s,34, 49+4*s,29, 49+8*s,29, 49+9*s,32, 49+6*s,34, 49+5*s,32, 49+6*s,31)
            line(b, 49+14*s,48, 49+10*s,52, 49+12*s,52)
        line(a, 49,31, 47,34, 50,38, 52,34, 49,31)
        fill(h, 26,42, 22,34, 24,24, 32,16, 47,11, 61,15, 71,23, 73,34, 69,41, 65,29, 51,23, 39,25, 31,31)
        for n in range(6):
            line(k if n%2 else j, 26+n*3,34-n*2, 28+n*3,25-n, 39+n,15)
            line(j, 69-n*3,32-n*2, 66-n*3,22-n, 52-n,14)
        line(brass, 35,21, 41,24, 49,24, 56,22)
        gem(49,25,3,bronze)
    else:
        # Long copper locks around the high collar. A short pointed beard.
        fill(i, 30,43, 37,54, 44,60, 57,61, 64,54, 68,45, 65,61, 54,73, 47,76, 43,71, 33,63)
        fill(j, 31,47, 41,60, 52,64, 62,59, 52,70, 48,73, 38,64)
        line(k, 34,54, 41,62, 44,63, 49,71)
        line(k, 51,64, 50,70, 58,63)
        fill(i, 38,58, 45,53, 51,54, 56,53, 63,58, 53,56, 46,56)
        line(k, 40,56, 46,53, 49,54)
        fill(h, 23,47, 20,30, 25,17, 40,8, 54,8, 64,9, 75,22, 72,45, 67,35, 62,24, 55,21, 45,24, 34,30, 28,44, 35,69, 30,88, 17,74)
        for n, col in enumerate([i,j,k]):
            fill(col, 15+n,70, 22+n,54, 19+n,39, 24+n,23, 34+n,14, 49,9+n, 57,12+n, 43,15+n, 30+n,24, 23+n,39, 26+n,57)
            fill(col, 55+n,15, 62+n,10+n, 71,17+n, 76-n,29, 70,21+n, 62,18+n)
        line(m, 22,40, 26,24, 35,16, 43,13)
        line(m, 28,25, 39,16, 46,14)
        line(i, 22,32, 25,22, 33,15, 41,12)
        line(j, 26,33, 32,23, 44,16, 52,14)
        line(h, 35,25, 47,19, 53,15)
        line(m, 60,14, 63,13, 69,17, 72,22)
        line(i, 64,18, 68,19, 73,26, 74,35)
        line(k, 79,37, 76,52, 80,63)
        for x,y in [(15,48),(21,38),(26,53),(10,59)]:
            fill(i, x,y, x+8,y+15, x+5,y+22, x+10,y+31, x+3,y+26, x,y+18)
            line(k, x+1,y+3, x+5,y+14, x+3,y+22, x+7,y+28)
            line(j, x+3,y+6, x+6,y+14, x+5,y+21, x+7,y+26)
            line(k, x+6,y+18, x+6,y+23, x+8,y+28)
            line(m, x+3,y+8, x+4,y+12)
        line(m, 25,37, 31,26, 43,19, 52,17)
        line(k, 30,34, 36,28, 53,20, 59,15)
        gem(27,45,4,"#238f91")
    return image


def guest(orc, n):
    # Use the same stance, hand and kit as a looter. Re-ink the face,
    # hair, mantle and sleeves before the final outline is applied.
    f = frame("knight" if orc else "sorcerer", n)
    x, y = (3, 2) if n == 6 else (0, -int(n == 2))
    t = str.maketrans("fdDH", "QhjF") if orc else str.maketrans("KvVU", "rRpP")
    for v, row in enumerate(f.rows):
        for u, pixel in enumerate(row):
            if 17+x <= u <= 42+x and v < 16+y:
                row[u] = "."
            else:
                row[u] = pixel.translate(t)
    f.dye = {}
    f.stamp(27+x,7+y,FACE.translate(t))
    if orc:
        f.stamp(23+x,2+y,"""
            ....kk111kk
            ...k12211kkk
            ...k11kkk11k
            ....kOGGook
            ...k11111k1kk
            ..k121k1k1111k
            ..k211k1kkkkkkk
            ..k11kkhjhQjh
            ..j1kkhjQjhhj
            ..hhQhQkkkkk
            ..QhjQhQGkQjG
            ...QOhhhhjhhjj
            ....GQhhQhhjQ
            ....F.QhFkkF
            ......Qhhhj
        """)
    else:
        f.stamp(17+x,4+y,"""
            ..........rrrRRRrr
            ........rrRpppRppRr
            .......rRppLLpRRppRr
            ......rRppLpRrrRrpRr
            .....rRpppRrdfDHHHHd
            .....rRpLRrrdDHHHHHd
            .....rpLRprrdRrrDDrD
            .....rpRrRrfdkkXkdkX
            ....rRRprGrrfdDDDDHD
            ....rRprrOrRrfdddDf
            ...rRpLrrRrRrfrRrrR
            ...rRprRrRprrfrprR
            ..rRprpRrpR...rRR
            .rRprRprrRpr...r
            rRprRpr..rRpr
            rprrRp....rpR
            rr..rRr....rpr
            r...rRp.....r
            ....rrRr
            .....rr
        """)
    return f


def build():
    out = {}
    for orc, name in enumerate(("radnar", "varashi")):
        out["portraits/"+name+".png"] = portrait(orc)
        poses = [guest(orc, n).sprite() for n in (0, 2, 6)]
        poses.append(fallen(guest(orc, 7)))
        out["creatures/"+name+".png"] = strip(poses)
    return out
