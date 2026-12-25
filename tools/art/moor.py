"""Wind-cut turf, three sizes of burial hill and their stone portals.

The moor repeats only after a whole patch of country. Each hill is one
painting, sampled a tile at a time by the game. The six changing states
of the entrance fit inside its central square.
"""
from math import cos, sin, pi
from random import Random

from PIL import Image, ImageDraw

# Blue-black shadows, grey green turf and the last of the summer gold.
TURF = ['#182528', '#243331', '#303f35', '#3b4937', '#485438', '#57613c',
        '#686d40', '#7b7a46', '#8e8b50', '#a69859', '#bcac66', '#d2bd75']
STONE = ['#161a20', '#28282b', '#393637', '#494643', '#5b5850', '#736d5d',
         '#8e856e', '#aba081', '#c4b897', '#e3d3a5']
SOIL = ['#211d21', '#352925', '#49352b', '#604532', '#815c3b', '#a07a4e', '#c19c64']


def noise(rng, size, step):
    """Tileable value noise. Stretch in the direction of the wind."""
    w, h = size
    nx, ny = max(2, w // step), max(2, h * 2 // step)
    grid = [[rng.uniform(-1, 1) for _ in range(nx)] for _ in range(ny)]
    def sample(x, y):
        u, v = x * nx / w, y * ny / h
        i, j = int(u), int(v)
        a, b = grid[j % ny], grid[(j + 1) % ny]
        p, q = i % nx, (i + 1) % nx
        f, g = u - i, v - j
        return (a[p]*(1-f)+a[q]*f)*(1-g) + (b[p]*(1-f)+b[q]*f)*g
    return sample


def tuft(d, r, x, y, tone, height=3):
    d.line((x-2, y, x+3, y), TURF[max(0, tone-2)])
    for i in range(-2, 3):
        h = r.randint(1, height)
        d.line((x+i, y-1, x+i+h//2, y-h), TURF[min(11, tone+r.randrange(3))])


def heather(d, r, x, y, size, gold=False):
    flowers = ('#83432b', '#c17d38', '#eab95d') if gold else ('#583a48', '#885464', '#bb7c80')
    for _ in range(size):
        u, v = x+r.randint(-size, size), y+r.randint(-size//3, size//3)
        tuft(d, r, u, v, r.randint(1, 4), 5)
        for _ in range(3):
            a, b = u+r.randint(-1, 3), v-r.randint(2, 5)
            d.line((a, b, a+1, b), flowers[r.randrange(3)])


def rock(d, r, x, y, w, h, light=0, moss=True):
    """A broken slab in three planes. The baseline is at y."""
    def s(i):
        return STONE[max(1, min(9, i+light))]
    l, b, t = x-w//2, x+w//2, y-h
    p = [(l, y-1), (l+1, t+h//3), (l+w//4, t+1), (l+w//2, t),
         (b-1, t+h//5), (b, y-2), (x+w//5, y)]
    d.ellipse((l-1, y-h//4, b+w//3, y+1), '#1f2423')
    d.polygon(p, s(4), STONE[0])
    d.polygon([p[3], p[4], (b-1, y-2), (x+w//6, y-1), (x+w//4, t+h//3)], s(2))
    d.polygon([p[1], p[2], p[3], (b-2, t+h//5), (x, t+h//3)], s(6))
    d.line([p[1], p[2], p[3]], s(8))
    if w >= 8:
        d.line((x, t+h//3, x-2, t+h//2, x-1, t+2*h//3), s(2))
        for _ in range(w*h//13):
            a, c = r.randint(l+2, b-2), r.randint(t+1, y-1)
            d.point((a, c), s(r.choice([2, 3, 5, 6])))
        if moss:
            for _ in range(w//2):
                a, c = r.randint(l+1, x+1), r.randint(t, t+h//3)
                d.line((a, c, a+1, c), TURF[r.randrange(4, 9)])


def meadow():
    size = (640, 512)
    r = Random(112)
    im = Image.new("RGB", size)
    d = ImageDraw.Draw(im)
    broad, fine, small = [noise(r, size, s) for s in (100, 25, 7)]
    for y in range(size[1]):
        for x in range(size[0]):
            n = 4.9 + 1.5*broad(x, y) + .72*fine(x, y) + .6*small(x, y) + .5*r.random()
            d.point((x, y), TURF[int(n)])
    for _ in range(4900):
        x, y = r.randrange(size[0]), r.randrange(size[1])
        tone = int(4.5 + 1.5*broad(x, y))
        if r.random() < .32:
            tuft(d, r, x, y, tone, r.randint(2, 5))
        else:
            d.line((x, y, x+r.randrange(4), y), TURF[tone+r.choice([-1, 2])])
    for _ in range(76):
        x, y = r.randrange(15, 625), r.randrange(10, 501)
        if r.random() < .46:
            heather(d, r, x, y, r.randrange(4, 11), r.random() < .45)
        else:
            for _ in range(r.randrange(2, 6)):
                rock(d, r, x+r.randint(-9, 10), y+r.randint(-4, 4), r.randint(3, 7), 3, -1)
    return im


def crown():
    """A low circular scarp under the great barrows. The original turf
    shows through the summit. Breaks in the stone follow old footpaths."""
    side = 1536
    center = side // 2
    radius = side * .465
    out = Image.new("RGBA", (side, side))
    d = ImageDraw.Draw(out)
    r = Random(29411)
    broad, fine = [noise(r, out.size, step) for step in (96, 27)]
    palette = [tuple(bytes.fromhex(tone[1:])) for tone in TURF]

    def contour(x, y):
        u, v = (x-center)/radius, (y-center)/radius
        n = broad(x, y) + .36*fine(x, y)
        height = (u*u + v*v)**.5 + n*.028
        return height, n, -(u+v)*.7

    for y in range(side):
        for x in range(side):
            height, n, facing = contour(x, y)
            if height > 1.055:
                continue
            # A bright inner lip, three cuts of sod and the shadow
            # under the foot. The south-eastern slope is much darker.
            bank = min(1., max(0., (height-.73)*7))
            tone = 7.3 + n*1.5 + facing - bank*(3.3 - facing*2.7)
            if .793 < height < .814 or .892 < height < .901:
                tone += 1.3
            if .818 < height < .837 or .903 < height < .918:
                tone -= 1.45
            if height > .97:
                tone -= 2.2
            strength = min(1., .42 + bank*.61, (1.055-height)*20)
            t = max(0, min(11, int(tone + r.uniform(-.75, .75))))
            d.point((x, y), palette[t]+(int(255*strength),))

    for _ in range(16500):
        a = r.random()*2*pi
        dist = radius*r.uniform(.65, 1.01)
        x, y = round(center+cos(a)*dist), round(center+sin(a)*dist)
        height, n, facing = contour(x, y)
        tone = int(max(2, min(8, 6+n+facing*2 - 3*(height > .86))))
        if r.random() < .35:
            tuft(d, r, x, y, tone, 3)
        else:
            d.line((x, y, x+r.randint(1, 5), y-1), TURF[tone+r.choice([-1, 1])])

    # Broken courses of kerb stones. The gaps are still walkable.
    for k in range(440):
        a = 2*pi*k/440
        if abs(sin(a*4)) < .18 or r.random() < .27:
            continue
        dist = radius*(.955+.009*cos(13*a)+.014*sin(7*a))
        x, y = round(center+cos(a)*dist), round(center+sin(a)*dist)
        shade = round(-cos(a)-sin(a))
        for _ in range(r.randint(1, 4)):
            rock(d, r, x+r.randint(-6, 6), y+r.randint(-4, 5),
                 r.randint(5, 12), r.randint(3, 8), shade)
        if k % 5 == 0:
            heather(d, r, x+6, y+5, r.randint(4, 8), k % 3 == 0)
    return out


def old_road():
    """Broken paving on worn earth. N, E, S, W are bits 0..3.
    End fragments trail off into loose stones and heather."""
    sheet = Image.new("RGBA", (32*16*3, 32))
    for frame in range(48):
        tile = Image.new("RGBA", (32, 32))
        d = ImageDraw.Draw(tile)
        mask, wear = frame % 16, frame // 16
        r = Random(737+frame)

        def distance(x, y):
            u, v = x-15.5, y-15.5
            dx = abs(u) if mask & (1 if v < 0 else 4) else 32
            dy = abs(v) if mask & (8 if u < 0 else 2) else 32
            return min((u*u+v*v)**.5, dx, dy)

        # Mossy wheel ruts broken by coarse, pale flags.
        for y in range(32):
            for x in range(32):
                dist = distance(x, y)
                edge = 10 + r.randrange(-3, 4)
                if dist < edge and r.random() > .04*wear:
                    shade = r.choices([2, 3, 4, 5], [2, 6, 4, 1])[0]
                    colour = SOIL[shade] if dist < 8 else TURF[shade]
                    d.point((x, y), tuple(bytes.fromhex(colour[1:]))+(r.randrange(120, 210),))
        for y in range(-2, 36, 6):
            for x in range(-4+(y//6 % 2)*4, 38, 9):
                if distance(x, y) > r.randint(6, 10) or r.random() < .11+.16*wear:
                    continue
                u, v = x+r.randint(-1, 0), y+r.randint(0, 1)
                w, h = r.randint(3, 4), r.randint(1, 2)
                tone = r.choice([4, 5, 5, 6])
                slab = [(u-w, v-h+1), (u-w+1, v-h), (u+w-1, v-h),
                        (u+w, v+h-1), (u+w-1, v+h), (u-w+1, v+h)]
                d.polygon([(a+1, b+1) for a,b in slab], STONE[1])
                d.polygon(slab, STONE[tone])
                d.line(slab[:3], STONE[tone+2])
                if r.random() < .4:
                    d.line((u, v-h, u+2, v+h), STONE[3])
        for _ in range(34):
            x, y = r.randrange(32), r.randrange(32)
            if 7 < distance(x, y) < 14:
                if r.random() < .28:
                    tuft(d, r, x, y, r.randrange(3, 6))
                else:
                    d.line((x, y, x+r.randrange(3), y), STONE[r.choice([3, 4, 6, 7])])
        sheet.paste(tile, (frame*32, 0))
    return sheet


def hill(w, h, style, variant):
    """The bank has an uneven boss and a low skirt of exposed rock.
    A squarer foot keeps the corner stones over the impassable cells."""
    r = Random(860+w+style+512*variant)
    out = Image.new("RGBA", (w, h))
    d = ImageDraw.Draw(out)
    slow, fast, grit = [noise(r, out.size, step) for step in (48, 16, 5)]
    power = 2.25 + w / 320 + .21*variant
    def radius(u, v):
        return (abs(u)**power + abs(v)**power)**(1/power)
    def face(x, y):
        u, v = (2*x/w-1), (2*y/h-1)
        n = slow(x, y) + .5*fast(x, y) + .23*grit(x, y)
        distance = radius(u, v) + n*.043
        # The crown is set back. Low light strikes the western shoulder.
        slope = radius(u+.19-.12*variant, v+.27)
        tone = 9.1 - 4.7*slope**2 - 1.15*(u+v) + n*1.65
        return distance, max(1, min(10, int(tone)))
    for y in range(h):
        for x in range(w):
            a, shade = face(x, y)
            if a < .94:
                if a > .83:
                    shade = max(0, shade-2)
                if a > .865 and y > h*.35:
                    color = SOIL[r.randrange(1, 4)]
                else:
                    color = TURF[shade]
                d.point((x, y), color)
            elif a < 1:
                d.point((x, y), (13, 19, 23, int((1-a)*2700)))
    # Eroded ledges and outcrops.
    for _ in range(w//9):
        x, y = r.randrange(w), r.randrange(h)
        if face(x, y)[0] < .67:
            continue
        for _ in range(r.randrange(4, 12)):
            x += r.randrange(-6, 8)
            y += r.randrange(-3, 5)
            if 0 < x < w and 0 < y < h and .57 < face(x, y)[0] < .89:
                rock(d, r, x, y, r.randint(5, 14), r.randint(4, 8), -2)
    # A broken kerb of boulders. Alternate high uprights with flat
    # stone to keep the silhouette low against the much taller doorway.
    count = int((w+h)*1.5 / (10+style*2))
    edge = []
    for i in range(count):
        theta = i*2*pi/count
        u, v = cos(theta), sin(theta)
        k = (.935+r.uniform(-.017, .017))/radius(u, v)
        edge.append((int((1+v*k)*h/2), int((1+u*k)*w/2), i))
    for y, x, i in sorted(edge):
        height = r.randint(6, 13)
        if style and i % 7 == 1:
            height += 9+style*6
        rock(d, r, x, max(y, height+1), r.randint(11, 18)+style*2, height, r.choice([-1, 0, 0]))
        for _ in range(3):
            rock(d, r, x+r.randrange(-9, 9), y+r.randint(0, 3), r.randint(4, 8), r.randint(3, 5), -1)
        tuft(d, r, x-6, y+1, 4, 6)
    for _ in range(w*h//38):
        x, y = r.randrange(w), r.randrange(h)
        a, t = face(x, y)
        if a < .86:
            tuft(d, r, x, y, max(1, t-1), r.choice([2, 2, 3, 5]))
    for _ in range(w//7):
        x, y = r.randrange(w), r.randrange(h)
        if .43 < face(x, y)[0] < .94:
            heather(d, r, x, y, r.randint(5, 13), style == 0)
    # Crown of a cairn, a broken pair of uprights, a great stone circle.
    cx, cy = int(w*(.48+.08*variant)), int(h*(.39-.08*variant))
    if style == 0:
        for i in range(5-variant):
            for j in range(i+1):
                rock(d, r, cx+10*j-5*i, cy+i*5-17, r.randint(10, 17), r.randint(8, 11))
    else:
        n = 2+variant if style == 1 else 13-variant*4
        for i in range(n):
            x = cx+int(w*.21*cos(2*pi*i/n))
            y = cy+int(h*.17*sin(2*pi*i/n))
            high = r.randint(21, 43)
            d.polygon([(x-7, y), (x+7, y), (x+high, y+high//3), (x+high-13, y+high//3)], TURF[4])
            rock(d, r, x, y, 14, high, 1)
            rock(d, r, x-6, y+2, 9, 8)
            tuft(d, r, x, y+1, 5, 5)
    return out


def portal():
    """Orthostats flank a heavy, spiral-cut lintel. The return walls
    climb out of the turf and frame a single walkable square."""
    r = Random(17)
    im = Image.new('RGBA', (96, 64))
    d = ImageDraw.Draw(im)
    d.polygon([(0, 51), (10, 34), (32, 18), (63, 18), (92, 40),
               (95, 55), (71, 62), (19, 62)], SOIL[1])
    for side in (-1, 1):
        for i in range(4):
            x = 48+side*(42-i*7)
            y = 52+i*2
            rock(d, r, x, y, 14, 11+7*i, -1)
            rock(d, r, x, y+3, 10, 6)
            tuft(d, r, x-4, y+3, 4, 5)
        rock(d, r, 48+side*17, 58, 15, 41, 1)
        x = 48+side*17
        d.line((x, 30, x-2, 53), STONE[2], 2)
        d.line((x+1, 30, x-1, 52), STONE[7])
        for y in (34, 41, 48):
            d.line((x-4, y-2, x+3, y+2), STONE[2])
    rock(d, r, 48, 26, 58, 16, 1)
    d.line((23, 25, 73, 25), STONE[1], 2)
    d.line((26, 24, 64, 24), STONE[6])
    for x in (34, 48, 62):
        for off, col in [(1, STONE[8]), (0, STONE[2])]:
            d.line([(x+3, 22+off), (x+4, 18+off), (x+1, 15+off), (x-3, 16+off),
                    (x-4, 20+off), (x-2, 22+off), (x+1, 21+off), (x+1, 18+off), (x-1, 19+off)], col)
    for x in range(22, 75, 3):
        tuft(d, r, x, r.randint(9, 13), r.randint(3, 6), r.randint(3, 7))
    heather(d, r, 26, 11, 6)
    heather(d, r, 78, 57, 7, True)
    d.rectangle((38, 27, 57, 56), '#100e15')
    return im


def thresholds():
    im = Image.new('RGBA', (6*32, 32))
    for i in range(6):
        r = Random(229+i)
        frame = Image.new('RGBA', (32, 32))
        d = ImageDraw.Draw(frame)
        # Receding stone steps into cold darkness.
        d.rectangle((6, 0, 25, 24), '#0b0a0f')
        for k in range(4):
            y = 13+k*4
            d.rectangle((8-k, y, 23+k, y+3), STONE[k//2+1])
            d.line((8-k, y, 23+k, y), STONE[k+2])
        if i == 1:
            rock(d, r, 16, 26, 21, 26, 0)
            d.polygon([(16, 4), (22, 11), (16, 18), (10, 11)], STONE[2], STONE[7])
            d.polygon([(16, 6), (19, 11), (16, 16), (13, 11)], '#b87139')
            d.line((16, 9, 16, 13), '#efc77a')
        elif i == 2:
            for y in range(4, 31):
                for x in range(32):
                    if y > abs(x-15)*1.3+r.randrange(5):
                        d.point((x, y), SOIL[r.randrange(2, 6)])
            for _ in range(17):
                x = r.randrange(4, 28)
                tuft(d, r, x, r.randint(11, 19)+abs(x-16), r.randint(3, 5), 4)
        elif i == 3:
            # Smashed capstone and a discarded skull.
            rock(d, r, 24, 28, 12, 12, 0, False)
            d.ellipse((2, 21, 9, 26), STONE[8], STONE[2])
            d.rectangle((4, 25, 7, 27), STONE[7])
            d.point([(4, 24), (5, 24), (7, 24), (6, 26)], STONE[1])
        elif i == 4:
            for y in range(8, 32, 5):
                for x in range(4, 32, 8):
                    rock(d, r, x+r.randrange(-2, 3), y, r.randint(9, 15), 9, -1)
        elif i == 5:
            for x in [3, 5, 26, 29]:
                rock(d, r, x, 29, 8, 6, -1)
                tuft(d, r, x, 31, 4)
        im.paste(frame, (i*32, 0))
    return im


def approach():
    r = Random(19)
    im = Image.new('RGBA', (96, 64))
    d = ImageDraw.Draw(im)
    for y in range(64):
        for x in range(96):
            if r.random() < 1.25 - abs(x-48+sin(y/12)*5)/27 - y/62:
                d.point((x, y), SOIL[r.randrange(2, 6)])
    for i in range(5):
        x, y = 47+r.randint(-5, 6), i*8+4
        rock(d, r, x, y, r.randint(11, 19), r.randint(4, 6), -1)
    for x in (23, 71):
        for _ in range(7):
            rock(d, r, x+r.randint(-7, 7), r.randint(6, 26), r.randint(5, 10), 5, -1)
        heather(d, r, x, 11, 7)
    return im


def scenery():
    """Three dead thorns, a blackthorn thicket, and the two way stones."""
    strip = Image.new("RGBA", (6*32, 32))
    r = Random(999)
    for i in range(6):
        im = Image.new("RGBA", (32, 32))
        d = ImageDraw.Draw(im)
        d.ellipse((4, 23, 30, 30), (13, 16, 23, 156))
        if i < 3:
            def twig(start, end, width, n):
                x, y = end
                d.line([start, end], '#201b22', width+2)
                d.line([start, end], SOIL[3], width)
                if width > 1:
                    d.line([(start[0]-width//2, start[1]), (x-width//2, y)], SOIL[5])
                if n:
                    for side in (-1, 1):
                        nx = min(31, max(0, x+side*r.randint(2, 8)))
                        ny = max(0, y-r.randint(2, 6))
                        twig((x, y), (nx, ny), max(1, width-2), n-1)
            middle = (r.randint(12, 19), 17)
            twig((16, 27), middle, 5, 0)
            for x in (8, 15, 23):
                twig(middle, (x, r.randint(9, 14)), 3, 2)
            for x in (8, 13, 22):
                d.line([(15, 23), (x, 28)], SOIL[2], 2)
                d.line([(14, 23), (x-1, 28)], SOIL[4])
        elif i == 3:
            for x in (9, 16, 23):
                d.line([(16, 26), (x, 11), (x+3, 5)], SOIL[1], 2)
                for _ in range(23):
                    u, v = x+r.randint(-5, 5), r.randint(10, 23)
                    d.ellipse((u-3, v-3, u+2, v+1), TURF[r.randrange(4)])
                    d.line((u-2, v-2, u+1, v-2), TURF[r.randint(4, 7)])
                    if r.random() < .18:
                        d.point((u, v), '#dfac83')
        else:
            rock(d, r, 16, 26, 15, 25, 1)
            if i == 5:
                for a in range(3):
                    d.ellipse((9+a, 9+a, 18-a, 18-a), outline=STONE[2+a%2*5])
        for x in (8, 23):
            rock(d, r, x, 27, 8, 5, -1)
            tuft(d, r, x+3, 28, 4, 5)
        strip.paste(im, (32*i, 0))
    return strip


GROUND = ['heather', 'bracken', 'sedge', 'scree', 'high_turf', 'peat',
          'bog', 'shallow', 'deep', 'plough', 'rock']
WATER = ['#0f1a22', '#152631', '#1b3340', '#24424e', '#31545d', '#456d70', '#6d928c', '#a3bdb0']
FERN = ['#2a2019', '#3f2b1c', '#5a3a20', '#784d26', '#94652f', '#b0813e']


def ground_patch(kind):
    """Four by four tiles of one kind of ground, joining on every side."""
    side = 128
    r = Random(4100+GROUND.index(kind))
    im = Image.new("RGB", (side*3, side*3))
    # Drawn nine times over with the same dice, so that what crosses one
    # edge comes back in at the other.
    n1, n2 = noise(r, (side, side), 32), noise(r, (side, side), 9)
    dice = r.randrange(1 << 30)
    d = ImageDraw.Draw(im)
    tones = {'heather': TURF[1:6], 'bracken': FERN[:4], 'sedge': TURF[2:8],
             'scree': STONE[2:4]+TURF[4:6]+STONE[5:6], 'high_turf': TURF[4:9], 'peat': SOIL[:4],
             'plough': SOIL[1:5], 'rock': STONE[1:5],
             'bog': SOIL[:2]+TURF[:3], 'shallow': WATER[2:6], 'deep': WATER[:4]}[kind]
    q = Random(dice)
    grit = [[q.uniform(-.7, .7) for _ in range(side)] for _ in range(side)]
    for y in range(side*3):
        for x in range(side*3):
            u, v = x % side, y % side
            t = len(tones)/2 + (1.1*sin(v*pi/4+1.3*n1(u, v)) if kind == 'plough' else .7*n1(u, v)) + .4*n1(u, v) + .8*n2(u, v) + grit[v][u]
            d.point((x, y), tones[max(0, min(len(tones)-1, int(t)))])
    marks = Random(dice+1)
    things = []
    count = {'heather': 95, 'bracken': 120, 'sedge': 150, 'scree': 62, 'high_turf': 210,
             'peat': 40, 'plough': 150, 'rock': 90, 'bog': 70, 'shallow': 60, 'deep': 26}[kind]
    for _ in range(count):
        things.append((marks.randrange(side), marks.randrange(side), marks.randrange(1 << 30)))
    for y, x, die in sorted((y, x, die) for x, y, die in things):
        for oy in (0, side, 2*side):
            for ox in (0, side, 2*side):
                m = Random(die)
                a, b = x+ox, y+oy
                if kind == 'heather':
                    heather(d, m, a, b, m.randint(2, 4))
                elif kind == 'bracken':
                    for k in range(-2, 3):
                        tone = FERN[m.randint(2, 5)]
                        d.line((a, b, a+k*3, b-4+abs(k)), tone)
                        d.point((a+k*3, b-3+abs(k)), FERN[5])
                elif kind == 'sedge':
                    tuft(d, m, a, b, m.randint(4, 8), 7)
                elif kind == 'scree':
                    rock(d, m, a, b, m.randint(4, 11), m.randint(3, 6), m.choice([-1, 0, 0]))
                elif kind == 'high_turf':
                    d.line((a, b, a+m.randint(2, 6), b-1), TURF[m.randint(6, 10)])
                elif kind == 'peat':
                    d.line((a, b, a+m.randint(3, 9), b), SOIL[m.choice([0, 3, 4])])
                elif kind == 'plough':
                    # Clods, and the green of what was sown.
                    b = b//8*8+2
                    k = a+m.randint(1, 4)
                    d.line((a, b, k, b), SOIL[m.choice([3, 4, 4, 5])])
                    d.line((a, b+1, k, b+1), SOIL[m.choice([1, 2])])
                    if m.random() < .2:
                        d.line((a, b-1, a+1, b-3), TURF[m.randint(5, 8)])
                elif kind == 'rock':
                    rock(d, m, a, b, m.randint(9, 24), m.randint(6, 13), m.choice([-2, -1, -1, 0]))
                elif kind == 'bog':
                    if m.random() < .45:
                        k = m.randint(3, 7)
                        d.ellipse((a-k, b-k//2, a+k, b+k//2), WATER[1])
                        d.line((a-k+2, b-k//2+1, a+k-3, b-k//2+1), WATER[4])
                    else:
                        tuft(d, m, a, b, m.randint(2, 6), 6)
                else:
                    k = m.randint(3, 8)
                    d.line((a-k, b, a+k, b), WATER[5 if kind == 'shallow' else 3])
                    if m.random() < .4:
                        d.line((a-k//2, b-1, a+k//3, b-1), WATER[6 if kind == 'shallow' else 4])
    return im.crop((side, side, side*2, side*2))


def ground(kinds=None, patch_of=ground_patch):
    """What grows and lies between the mounds, eleven kinds down the sheet.
    Each is sixteen patches of four by four tiles, one for every way the
    same ground goes on: N, E, S, W are bits 0..3, as on the old road. The
    open sides are ragged and let the moor through."""
    side, kinds = 128, kinds or GROUND
    sheet = Image.new("RGBA", (side*4, side*4*len(kinds)))
    for row, kind in enumerate(kinds):
        patch = patch_of(kind)
        wet = kind in ('bog', 'shallow', 'deep')
        for mask in range(16):
            r = Random(977*row+mask)
            rag = [noise(r, (side, side), step) for step in (13, 5)]
            tile = patch.convert("RGBA")
            px = tile.load()
            for y in range(side):
                for x in range(side):
                    u, v = x % 32, y % 32
                    away = [v, 31-u, 31-v, u]
                    left = [away[k] for k in range(4) if not mask >> k & 1]
                    if not left:
                        continue
                    depth = min(left)
                    # Round the corner between two open sides.
                    for a, b in ((0, 1), (1, 2), (2, 3), (3, 0)):
                        if not mask >> a & 1 and not mask >> b & 1:
                            p, q = max(0, 17-away[a]), max(0, 17-away[b])
                            depth = min(depth, 17-(p*p+q*q)**.5)
                    reach = (2.4 if wet else 4.2) + 2.2*rag[0](x, y) + 1.8*rag[1](x, y)
                    if not wet:
                        reach += r.uniform(-2.2, 2.2)
                    if depth < reach:
                        px[x, y] = (0, 0, 0, 0)
                    elif wet and kind != 'deep' and depth < reach+1.6:
                        px[x, y] = tuple(bytes.fromhex(SOIL[1 if kind == 'bog' else 0][1:]))+(255,)
                    elif kind == 'shallow' and depth < reach+2.8:
                        px[x, y] = tuple(bytes.fromhex(WATER[5][1:]))+(255,)
            sheet.paste(tile, (mask % 4*side, row*side*4 + mask//4*side))
    return sheet


def road_patch():
    """Four by four tiles of the old road where it is whole, joining on
    every side: flags in the courses of `old_road`, on worn earth."""
    side = 128
    r = Random(4190)
    im = Image.new("RGBA", (side*3, side*3))
    grit = [[(r.choices([2, 3, 4, 5], [2, 6, 4, 1])[0], r.randrange(120, 210)) for _ in range(side)] for _ in range(side)]
    for y in range(side*3):
        for x in range(side*3):
            tone, thin = grit[y % side][x % side]
            im.putpixel((x, y), tuple(bytes.fromhex(SOIL[tone][1:]))+(thin,))
    d = ImageDraw.Draw(im)
    dice = r.randrange(1 << 30)
    for oy in range(3):
        for ox in range(3):
            m = Random(dice)
            for j in range(21):
                for i in range(14):
                    if m.random() < .16:
                        continue
                    u = ox*side+round(i*side/14)+j % 2*4+m.randint(-1, 0)
                    v = oy*side+round(j*side/21)+m.randint(0, 1)
                    w, h, tone = m.randint(3, 4), m.randint(1, 2), m.choice([4, 5, 5, 6])
                    slab = [(u-w, v-h+1), (u-w+1, v-h), (u+w-1, v-h),
                            (u+w, v+h-1), (u+w-1, v+h), (u-w+1, v+h)]
                    d.polygon([(a+1, b+1) for a, b in slab], STONE[1])
                    d.polygon(slab, STONE[tone])
                    d.line(slab[:3], STONE[tone+2])
                    if m.random() < .3:
                        d.line((u, v-h, u+2, v+h), STONE[3])
    return im.crop((side, side, side*2, side*2))


def road_corners():
    """The fragments of the old road leave a hole of grass where four of
    them meet. Four rows of frames fill it, for the corner of a tile of the
    road that has the road all round it, and four round off the corner of a
    tile beside it."""
    side, frame, over, bend = 128, 48, 8, 15
    patch = road_patch()
    sheet = Image.new("RGBA", (frame*16, frame*8))
    for corner in range(8):
        inside, r = corner < 4, Random(4200+corner)
        rag = noise(r, (side, side), 5)
        for n in range(16):
            tile = Image.new("RGBA", (frame, frame))
            for y in range(frame):
                for x in range(frame):
                    u, v = x-over, y-over
                    away = [v, 31-u, 31-v, u]
                    a, b = away[corner % 4], away[(corner+1) % 4]
                    p = (n % 4*32+u) % side, (n//4*32+v) % side
                    reach = 1.5*rag(*p)+r.uniform(-1.5, 1.5)
                    if inside:
                        full = min(a, b) >= 0 and max(a, b) < 9+reach
                    elif max(a, b) < 0:
                        full = False
                    elif min(a, b) >= 0:
                        full = max(a, b) < bend and ((bend-a)**2+(bend-b)**2)**.5 > bend+reach
                    else:
                        # Over the ragged side of the road, and out.
                        out, along = -min(a, b), max(a, b)
                        full = out > reach+(along-bend)*.8
                    if full:
                        tile.putpixel((x, y), patch.getpixel(p))
            sheet.paste(tile, (n*frame, corner*frame))
    return sheet


def ground_corners(kinds=None, patch_of=ground_patch):
    """What rounds a corner off from the other side: where the same ground
    lies on two sides of a tile that meet, it spills over into the corner
    between them. One row of the sheet for each kind but the rock, four
    corners in it (north-east, south-east, south-west, north-west), and to
    each the sixteen tiles of the patch. A frame is a tile with eight more
    pixels all round, for what it takes up of the ragged sides beside it."""
    side, frame, over, bend = 128, 48, 8, 17
    road, kinds = kinds is None, kinds or GROUND[:-1]
    sheet = Image.new("RGBA", (frame*16, frame*(4*len(kinds)+8*road)))
    if road:
        sheet.paste(road_corners(), (0, frame*4*len(kinds)))
    for row, kind in enumerate(kinds):
        patch = patch_of(kind)
        wet = kind in ('bog', 'shallow', 'deep')
        for corner in range(4):
            r = Random(977*row+16+corner)
            rag = [noise(r, (side, side), step) for step in (13, 5)]
            for n in range(16):
                tile = Image.new("RGBA", (frame, frame))
                px = tile.load()
                for y in range(frame):
                    for x in range(frame):
                        u, v = x-over, y-over
                        away = [v, 31-u, 31-v, u]
                        a, b = away[corner], away[(corner+1) % 4]
                        if a < 0 and b < 0:
                            continue
                        if a >= 0 and b >= 0:
                            if a >= bend or b >= bend:
                                continue
                            depth = ((bend-a)**2+(bend-b)**2)**.5-bend
                        else:
                            # Along the side of the neighbour, and out.
                            out, along = -min(a, b), max(a, b)
                            if along < bend:
                                depth = out+(bend**2+(bend-along)**2)**.5-bend
                            else:
                                depth = out-(along-bend)*.7
                        p = (n % 4*32+u) % side, (n//4*32+v) % side
                        reach = 2.*rag[0](*p)+1.4*rag[1](*p)
                        if not wet:
                            reach += r.uniform(-1.8, 1.8)
                        if depth < reach:
                            continue
                        tone = patch.getpixel(p)
                        if wet and kind != 'deep' and depth < reach+1.6:
                            tone = tuple(bytes.fromhex(SOIL[1 if kind == 'bog' else 0][1:]))
                        elif kind == 'shallow' and depth < reach+2.8:
                            tone = tuple(bytes.fromhex(WATER[5][1:]))
                        px[x, y] = tone+(255,)
                sheet.paste(tile, (n*frame, (row*4+corner)*frame))
    return sheet


def pair(w, h, style):
    out = Image.new("RGBA", (w*2, h))
    for variant in (0, 1):
        out.paste(hill(w, h, style, variant), (w*variant, 0))
    return out


def build():
    return {'surface/moor.png': meadow(),
            'surface/crown.png': crown(),
            'surface/old_road.png': old_road(),
            'surface/ground.png': ground(),
            'surface/ground_corners.png': ground_corners(),
            'surface/landmarks.png': scenery(),
            'surface/cairn.png': pair(192, 192, 0),
            'surface/barrow.png': pair(320, 288, 1),
            'surface/great_barrow.png': pair(512, 448, 2),
            'surface/portal.png': portal(),
            'surface/thresholds.png': thresholds(),
            'surface/approach.png': approach()}
