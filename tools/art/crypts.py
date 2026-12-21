"""Original 32 px crypt kits. Each nine-column atlas contains a room,
loose masonry and fittings, a gate, then six three-cell burial emblems.
Run directly for the comparison plates, or ONLY=crypts via build.py.
"""
from math import cos, sin, pi
from random import Random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / 'godot/art'
KINDS = ('cairn', 'barrow', 'great_barrow')
NAMES = ('The Root Cairn', 'The Shield Hall', 'The Sun Vault')
INK = '#100f16'
GOLD = ['#493023', '#82502b', '#be8041', '#e8b960', '#ffe6a4']
RED = ['#361a23', '#67262a', '#9e382e', '#d8643b']
STONE = [
    ['#1b171b', '#2b2221', '#3e312b', '#514139', '#6a5646', '#82705a', '#a28c6b', '#bca57b', '#dac795'],
    ['#12141f', '#1d202c', '#2a2d39', '#383b46', '#484b55', '#5b6067', '#767b7c', '#9a9890', '#ccc3a9'],
    ['#0c161b', '#122426', '#1a3132', '#22403f', '#335553', '#4b6d65', '#66877b', '#97a88d', '#dbcf9a'],
]
CLAY = ['#1e1719', '#2b211e', '#392b24', '#49352b', '#5a4232', '#735439', '#866746', '#a98552', '#d5b66a']
MOSS = ['#282d23', '#42452b', '#666337', '#887c40', '#b49a54']


def empty(w=32, h=32):
    return Image.new('RGBA', (w, h))


def line(d, points, color, width=1):
    d.line(points, color, width, joint='curve')


def block(d, r, box, p, k, chip=2):
    """Chisel the corners and bevel the top-left edge of one stone."""
    x, y, a, b = box
    n = min(r.randint(1, chip), (a-x)//3, (b-y)//3)
    q = [(x+n, y), (a-n, y), (a, y+n), (a, b-n), (a-n, b), (x+n, b), (x, b-n), (x, y+n)]
    d.polygon(q, p[k])
    line(d, q[2:7], p[max(0, k-2)])
    line(d, q[6:]+q[:2], p[k+1])
    if a-x > 5:
        line(d, (x+n+1, y, a-n-2, y), p[k+2])
    for _ in range((b-y)*(a-x)//16):
        u, v = r.randint(x+1, a-1), r.randint(y+1, b-1)
        line(d, (u, v, min(a-1, u+r.randrange(3)), v), p[k+r.choice([-1, 0, 1])])


def rubble(d, r, x, y, w, h, p, k):
    d.ellipse((x-w//2-1, y-h//2, x+w, y+1), p[0])
    block(d, r, (x-w//2, y-h, x+w//2, y), p, k)


def fissure(d, r, x, y, l, p):
    for _ in range(l):
        u, v = x+r.randint(-2, 2), y+r.randint(1, 4)
        line(d, (x+1, y, u+1, v), p[5])
        line(d, (x, y, u, v), p[1])
        x, y = u, v


def root(d, r, x, y, n):
    for j in range(n):
        u, v = x+r.randrange(-4, 5), y+r.randint(3, 6)
        line(d, (x, y+1, u, v+1), CLAY[0], 3 if j < n//2 else 1)
        line(d, (x, y, u, v), CLAY[3], 2 if j < n//2 else 1)
        line(d, (x-1, y, u-1, v), CLAY[5])
        if j == n//2:
            line(d, (x, y, x+5, y+3, x+7, y+8), CLAY[2])
        x, y = u, v


def floor(kind, seed, soil=False):
    r = Random(247+kind*211+seed+soil*97)
    p = CLAY if soil else STONE[kind]
    im = Image.new('RGBA', (32, 32), p[3] if soil else p[1])
    d = ImageDraw.Draw(im)
    if kind == 0:
        # Clay shows between the flags, even on the stone paths.
        im.paste(LOAM[3], (0, 0, 32, 32))
        for _ in range(150):
            x, y = r.randrange(32), r.randrange(32)
            line(d, (x, y, x+r.randint(0, 4), y), LOAM[r.choice([2, 3, 4, 4, 5])])
        if not soil:
            for x, y in [(10, 12), (23, 24)]:
                x += r.randint(-3, 3)
                y += r.randint(-2, 2)
                face = [(x-8, y), (x-7, y-6), (x+r.randint(-5, 3), y-9), (x+8, y-7),
                      (x+9, y-2), (x+4, y+1), (x-5, y+2)]
                d.polygon(face, SCHIST[r.choice([3, 3, 4])], LOAM[2])
                line(d, face[1:4], SCHIST[5])
        for _ in range(15):
            x, y = r.randrange(32), r.randrange(32)
            line(d, (x, y, x+r.randrange(3), y), r.choice([SCHIST[4], LOAM[2], LOAM[5]]))
        return im
    if soil:
        for i in range(165):
            x, y = r.randrange(32), r.randrange(32)
            line(d, (x, y, x+r.randint(1, 5), y), p[r.choice([2, 3, 3, 4, 4, 5])])
        for i in range(r.randint(2, 5)):
            x, y = r.randrange(32), r.randrange(32)
            rubble(d, r, x, y, r.randint(2, 5), 2, STONE[kind], r.randint(2, 4))
    elif kind == 1:
        for y in (0, 16):
            mid = r.choice([10, 16, 22, 32])
            block(d, r, (0, y, mid-1, y+15), p, r.choice([3, 4]))
            if mid < 32:
                block(d, r, (mid, y, 31, y+15), p, 3)
    else:
        block(d, r, (0, 0, 31, 31), p, r.choice([2, 3, 3]), 5)
        for i in range(2):
            x, y = r.randrange(-6, 20), r.randint(3, 22)
            line(d, (x, y, x+9, y-4, x+14, y-4, x+27, y-11), p[4])
        for x, y in [(0, 0), (31, 31), (0, 31), (31, 0)]:
            d.polygon([(x, y), (abs(x-3), y), (x, abs(y-3))], GOLD[1])
    if seed%4 == 2:
        fissure(d, r, r.randrange(6, 23), 0, 6, p)
    return im


def band(d, x, y, w, kind):
    p = STONE[kind]
    dark, high = (GOLD[1], GOLD[3]) if kind == 2 else (p[2], p[6])
    d.rectangle((x, y, x+w-1, y+5), p[1])
    for k in range(x+3, x+w, 8):
        line(d, [(k-3, y+3), (k, y+1), (k+3, y+3), (k, y+5), (k-3, y+3)], dark)
        line(d, [(k-3, y+3), (k, y+1), (k+2, y+2)], high)
    line(d, (x, y, x+w-1, y), high)


def wall(kind, seed):
    p = STONE[kind]
    r = Random(601+seed+22*kind)
    im = Image.new('RGBA', (32, 32), p[0])
    d = ImageDraw.Draw(im)
    if kind:
        for x in (0, 16):
            block(d, r, (x, 3, x+15, 29), p, r.randint(3, 4), 3)
            for u in (x+4, x+10):
                line(d, (u, 10, u, 23), p[1])
                line(d, (u+1, 10, u+1, 22), p[5])
        block(d, r, (-2, 0, 33, 5), p, 3)
        band(d, 0, 4, 32, kind)
        if seed%2:
            fissure(d, r, 19, 10, 5, p)
    block(d, r, (-2, 26, 33, 31), p, 3)
    if kind == 2:
        line(d, (0, 28, 31, 28), GOLD[2])
    return im


def upright(d, r, x, y, w, h, kind):
    p = STONE[kind]
    l = x-w//2
    d.rectangle((l-1, y-h, x+w//2+2, y+1), p[0])
    block(d, r, (l, y-h, l+w, y), p, 4, 4)
    if kind:
        for a in range(l+3, l+w-1, 4):
            line(d, (a, y-h+5, a, y-3), p[2])
            line(d, (a+1, y-h+4, a+1, y-4), p[6])
        for b in (y-h, y-5):
            block(d, r, (l-2, b, l+w+2, b+5), p, 4)
            if kind == 2:
                line(d, (l, b+2, l+w, b+2), GOLD[3])
    else:
        fissure(d, r, l+w//3, y-h+2, h//6, p)
        for _ in range(4):
            rubble(d, r, x+r.randint(-5, 5), y, r.randint(4, 8), 4, p, 3)


def motif(d, x, y, k, col, lit):
    """Six reliefs in rank order. Sized for a single wall stone."""
    def stroke(points, c=col, w=1):
        line(d, [(x+u, y+v) for u, v in points], c, w)
    if k == 0:  # barley
        stroke([(0, 8), (0, -7)], lit)
        for i in range(-5, 4, 3):
            for side in (-1, 1):
                stroke([(0, i+2), (4*side, i-1)], col, 2)
    if k == 1:  # a roof and hearth
        stroke([(-6, 5), (-6, -1), (0, -6), (6, -1), (6, 5), (-6, 5)], col, 2)
        stroke([(-8, 0), (0, -7), (8, 0)], lit)
        stroke([(-1, 4), (-1, 0), (1, 0), (1, 4)], lit)
    if k == 2:  # crossed blades
        for a in (-1, 1):
            stroke([(7*a, -7), (-6*a, 6)], col, 2)
            stroke([(0, 3), (-4*a, 0)], lit, 2)
        d.ellipse((x-3, y-3, x+3, y+3), lit, INK)
        d.point((x, y), INK)
    if k == 3:  # sun wheel
        for a in range(8):
            u, v = cos(pi*a/4), sin(pi*a/4)
            stroke([(round(u*4), round(v*4)), (round(u*8), round(v*8))], col, 2)
        d.ellipse((x-4, y-4, x+4, y+4), lit, INK)
        d.ellipse((x-2, y-2, x+2, y+2), INK)
    if k == 4:  # stag
        for a in (-1, 1):
            stroke([(0, 6), (2*a, 0), (6*a, -2), (7*a, -7)], col, 2)
            stroke([(4*a, -1), (3*a, -6)], lit)
            stroke([(5*a, -3), (8*a, -4)], col)
        stroke([(0, 0), (0, 6)], lit, 2)
    if k == 5:
        d.polygon([(x-7, y-5), (x-3, y), (x, y-8), (x+3, y), (x+7, y-5), (x+5, y+4), (x-5, y+4)], col)
        stroke([(-5, 6), (5, 6)], lit, 2)
        stroke([(0, -3), (0, 2)], lit, 2)


def emblem(kind, k):
    if kind == 0:
        return burial_circle(k)
    p = STONE[kind]
    im = empty(96, 96)
    d = ImageDraw.Draw(im)
    r = Random(252+kind)
    cx = cy = 48
    outer = [33, 38, 44][kind]
    def arc(radius, color, width=1):
        d.ellipse((cx-radius, cy-radius, cx+radius, cy+radius), outline=color, width=width)
    def pt(i, radius):
        return round(cx+cos(i*pi/16)*radius), round(cy+sin(i*pi/16)*radius)
    dark = p[0]
    accent = [p[6], '#a96944', '#ce9951'][kind]
    for i in range(32):
        rad = outer+(r.randint(-2, 2) if kind == 0 else 0)
        q = [pt(i, rad), pt(i+1, rad), pt(i+1, rad-6), pt(i, rad-6)]
        d.polygon(q, p[r.choice([3, 4, 5])], dark)
        line(d, q[:2], p[6])
        if i%4 == 0:
            line(d, (pt(i+.5, rad-1), pt(i+.5, rad-5)), accent, 2)
    if kind:
        arc(outer-8, dark, 3)
        arc(outer-9, accent)
        for i in range(8):
            q = [pt(i*4, outer-10), pt(i*4+2, 16), pt(i*4+4, outer-10)]
            line(d, q, dark, 3)
            line(d, q, accent)
    arc(15, dark, 4)
    arc(14, accent)
    d.ellipse((36, 36, 60, 60), p[2], p[4])
    motif(d, 48, 48, k, accent, p[7] if kind < 2 else GOLD[3])
    return im


def steps(kind, up):
    if kind == 0:
        return earth_steps(up)
    im = floor(kind, 1)
    d = ImageDraw.Draw(im)
    p = STONE[kind]
    r = Random(72)
    d.rectangle((3, 1, 28, 30), INK)
    for i in range(6):
        y = 2+i*5
        a = i if up else 5-i
        d.rectangle((6, y, 25, y+3), p[2+a//2])
        line(d, (6, y, 25, y), p[4+a//2])
        for _ in range(4):
            d.point((r.randint(7, 24), y+1), p[3])
    for x in (2, 26):
        block(d, r, (x, 0, x+4, 30), p, 4)
    for y in [10, 16]:
        v = -1 if up else 1
        line(d, [(11, y+2), (16, y+2+4*v), (21, y+2)], INK, 4)
        line(d, [(11, y+2), (16, y+2+4*v), (21, y+2)], '#e5dd9d' if up else '#f69555', 2)
    return im


def drape(d, x, y, kind):
    cloth = RED if kind == 1 else ['#15232a', '#1a3940', '#23625c', '#4d9283']
    d.polygon([(x-7, y), (x+8, y), (x+6, y+22), (x, y+27), (x-7, y+22)], cloth[1], INK)
    for i in (-5, -2, 3, 5):
        line(d, (x+i, y+1, x+i, y+21), cloth[2 if i%2 else 0], 2)
    line(d, [(x-6, y+20), (x, y+25), (x+6, y+20)], GOLD[2])
    line(d, (x-9, y, x+9, y), GOLD[3], 2)
    motif(d, x, y+11, 2 if kind == 1 else 3, GOLD[2], GOLD[4])


def gateway(kind):
    """Three sizes of facade. The changing threshold is always centred."""
    im = empty(160, 96)
    d = ImageDraw.Draw(im)
    p = STONE[kind]
    r = Random(38+kind)
    w = (38, 47, 75)[kind]
    high = (48, 58, 81)[kind]
    d.polygon([(80-w, 82), (61, 99-high), (99, 99-high), (80+w, 82), (108, 95), (53, 95)], p[0])
    for a in (-1, 1):
        for i in range(0, w-17, 6):
            x = 80+a*(w-i-3)
            h = 10+i*34//w
            rubble(d, r, x, 85, 12, h, p, 4)
            for _ in range(4):
                rubble(d, r, x+r.randint(-5, 5), r.randint(86, 92), r.randint(4, 8), r.randint(3, 6), p, 3)
        if kind == 2:
            for i in [3, 2, 1]:
                x = 80+a*(25+10*i)
                upright(d, r, x, 84, 10, 57-i*6, kind)
            drape(d, 80+a*47, 49, kind)
        upright(d, r, 80+a*18, 91, 14, high-7, kind)
        if kind == 1:
            drape(d, 80+a*33, 54, kind)
    x = 80
    if kind == 0:
        for x in (61, 99):
            boulder(d, r, x, 92, 18, 40, 5)
            boulder(d, r, x-5, 94, 12, 10, 3)
        boulder(d, r, 80, 63, 61, 17, 5)
        for i in range(13):
            boulder(d, r, r.randrange(54, 107), r.randint(46, 51), r.randint(6, 14), 7, 3)
        for i in (57, 100):
            tendril(d, r, i, 48, -1, 3, 7, 2)
    elif kind == 1:
        block(d, r, (47, 37, 113, 58), p, 4)
        band(d, 49, 52, 62, 1)
        for i in [58, 102]:
            d.ellipse((i-6, 40, i+6, 51), RED[1], GOLD[2])
            d.ellipse((i-2, 44, i+2, 48), GOLD[3], INK)
        motif(d, x, 46, 2, GOLD[2], GOLD[4])
    else:
        d.polygon([(22, 39), (80, 9), (138, 39)], p[2], INK)
        for i in (1, 5, 10):
            line(d, [(24+i, 39), (80, 10+i//2), (136-i, 39)], GOLD[2] if i == 5 else p[5], 2)
        block(d, r, (19, 37, 141, 44), p, 4)
        band(d, 20, 39, 120, 2)
        block(d, r, (54, 45, 106, 59), p, 3)
        band(d, 56, 49, 48, 2)
        d.ellipse((67, 18, 93, 44), p[1], GOLD[2], 2)
        motif(d, x, 31, 3, GOLD[2], GOLD[4])
    d.rectangle((70, 63, 89, 87), INK)
    return im


def urn(kind):
    if kind == 0:
        return beaker()
    im = empty()
    d = ImageDraw.Draw(im)
    p = [CLAY, RED, STONE[2]][kind]
    if kind == 1:
        p = RED+['#d98953', '#f5b873']
    d.ellipse((4, 24, 29, 30), (8, 5, 12, 175))
    for a in (5, 20):
        d.ellipse((a, 11, a+6, 19), outline=INK, width=3)
        d.ellipse((a+1, 12, a+5, 18), outline=GOLD[2])
    d.polygon([(11, 6), (20, 6), (20, 10), (25, 13), (24, 21), (20, 27), (11, 27), (7, 21), (6, 13), (11, 10)], p[2], INK)
    d.polygon([(12, 9), (18, 9), (20, 14), (18, 23), (14, 26), (10, 22), (8, 14)], p[3])
    line(d, [(13, 11), (10, 14), (11, 19)], p[5], 2)
    for y, w in [(6, 6), (9, 5), (14, 9), (20, 8), (26, 5)]:
        line(d, (16-w, y, 15+w, y), GOLD[1], 2)
        line(d, (16-w, y, 13+w, y), GOLD[3])
    d.ellipse((11, 3, 20, 7), p[4], INK)
    d.rectangle((14, 1, 17, 3), GOLD[3], INK)
    line(d, [(11, 16), (14, 18), (17, 16), (20, 18), (22, 16)], GOLD[2])
    return im


def tomb(kind, opened):
    if kind == 0:
        return cist(opened)
    p = STONE[kind]
    r = Random(474)
    im = empty()
    d = ImageDraw.Draw(im)
    d.ellipse((0, 18, 31, 29), (6, 5, 11, 166))
    block(d, r, (2, 11, 29, 25), p, 4)
    block(d, r, (1, 6, 30, 20), p, 6)
    for x in (4, 22):
        d.rectangle((x, 19, x+4, 24), p[2])
        d.line((x, 19, x, 23), GOLD[2] if kind else p[5])
    if opened:
        d.rectangle((4, 9, 27, 17), p[1], p[3])
        d.ellipse((6, 11, 12, 16), '#baa579')
        d.point([(8, 14), (10, 14)], INK)
        line(d, (14, 12, 24, 15), '#9d8760', 2)
    else:
        d.rectangle((4, 8, 27, 17), p[4], p[2])
        d.ellipse((5, 9, 11, 15), p[7], p[2])
        d.polygon([(11, 9), (26, 11), (26, 14), (11, 16)], p[6], p[3])
        line(d, (13, 10, 16, 14, 19, 10), p[3])
        line(d, (11, 8, 11, 17), GOLD[2] if kind else p[5])
    return im


def door(kind, opened):
    im = empty()
    d = ImageDraw.Draw(im)
    p = STONE[kind]
    r = Random(739)
    if not opened:
        d.rectangle((5, 4, 26, 30), INK)
        for x in range(6, 26, 4):
            block(d, r, (x, 5, x+3, 29), CLAY, 3)
        for v in (9, 23):
            d.rectangle((6, v, 25, v+2), p[2], p[0])
            d.point([(8, v+1), (21, v+1), (24, v+1)], GOLD[3])
        d.ellipse((17, 13, 22, 18), outline=GOLD[3], width=2)
    else:
        block(d, r, (6, 6, 10, 30), CLAY, 4)
    for x in (2, 26):
        block(d, r, (x, 3, x+4, 31), p, 4)
    block(d, r, (1, 0, 31, 6), p, 5)
    return im


def chamber(kind):
    """Continuous angled masonry for the nine-cell grave in the reference."""
    if kind == 0:
        return earthen_grave()
    r = Random(209+kind)
    p = STONE[kind]
    im = empty(288, 288)
    d = ImageDraw.Draw(im)
    # The north and south necks fit the stamp's single-file passages.
    poly = [(128, 0), (159, 0), (159, 43), (192, 43), (272, 121), (272, 163),
          (192, 243), (159, 243), (159, 287), (128, 287), (128, 243), (96, 243),
          (15, 163), (15, 121), (96, 43), (128, 43)]
    paving = empty(288, 288)
    for j in range(9):
        for i in range(9):
            paving.paste(floor(kind, r.randrange(8), kind == 0), (i*32, j*32))
    mask = Image.new('L', im.size)
    ImageDraw.Draw(mask).polygon(poly, 255)
    im.paste(paving, (0, 0), mask)
    # A recessed octagonal processional border, two layers of cut stone.
    rim = [(96, 60), (191, 60), (251, 120), (251, 166), (191, 226), (96, 226), (36, 166), (36, 120), (96, 60)]
    line(d, rim, p[1], 9)
    line(d, rim, p[5], 6)
    line(d, rim, p[3], 4)
    if kind:
        line(d, rim, GOLD[2] if kind == 2 else '#884635')
    for a, b in zip(rim, rim[1:]):
        dx, dy = b[0]-a[0], b[1]-a[1]
        n = max(abs(dx), abs(dy))//8
        for i in range(n):
            x, y = a[0]+i*dx//n, a[1]+i*dy//n
            d.ellipse((x-2, y-2, x+2, y+2), p[1])
            d.point((x, y), GOLD[3] if kind == 2 else p[6])
    for x in (130, 154):
        line(d, (x, 183, x, 246), p[1], 3)
        line(d, (x, 183, x, 246), p[5])
    # Cast shadow, facing stones, and a broken cap course on each face.
    for a, b in [(poly[i], poly[(i+1)%16]) for i in (2, 3, 4, 5, 6, 10, 11, 12, 13, 14)]:
        dx, dy = b[0]-a[0], b[1]-a[1]
        n = max(1, round(max(abs(dx), abs(dy))/(9+kind*4)))
        def point(i, z):
            mag = max(abs(dx), abs(dy))
            return (round(a[0]+i*dx/n+dy/mag*z), round(a[1]+i*dy/n-dx/mag*z))
        for i in range(n):
            def face(z, t):
                return [point(i, z), point(i+1, z), point(i+1, t), point(i, t)]
            d.polygon(face(2, -11), p[1], INK)
            d.polygon(face(9, -7), p[r.randint(3, 5)], p[0])
            line(d, face(8, -5)[2:], p[2], 2)
            line(d, (point(i, 5), point(i, -4)), p[6])
            d.polygon(face(13, 4), p[3], INK)
            line(d, (point(i, 5), point(i+1, 5)), p[6])
            for _ in range(8):
                x, y = point(i+r.random(), r.randint(-3, 12))
                d.point((x, y), p[r.randint(1, 6)])
            if kind == 2:
                line(d, (point(i, 2), point(i+1, 2)), GOLD[2], 2)
    # Close the mitres where the diagonal courses meet the straight walls.
    for x, y in [(15, 121), (15, 163), (272, 121), (272, 163), (96, 43), (191, 43), (96, 243), (191, 243)]:
        block(d, r, (x-10, y-9, x+10, y+8), p, 4, 5)
        block(d, r, (x-7, y-7, x+7, y+4), p, 5, 4)
        if kind == 2:
            line(d, [(x, y-6), (x+5, y-1), (x, y+3), (x-5, y-1), (x, y-6)], GOLD[3])
    for x in (120, 167):
        for y in (28, 286):
            upright(d, r, x, y, 13, 30, kind)
    for x, y in [(96, 61), (191, 61), (30, 148), (257, 148), (99, 239), (188, 239)]:
        upright(d, r, x, y, 16, 31 if y < 170 else 22, kind)
        if kind and y < 100:
            drape(d, x, y-19, kind)
    for x, y in [(62, 86), (225, 86), (64, 206), (223, 206)]:
        d.ellipse((x-7, y-7, x+7, y+7), p[1], p[6])
        d.ellipse((x-5, y-5, x+5, y+5), RED[1] if kind == 1 else p[4], GOLD[2] if kind else p[2])
        d.ellipse((x-2, y-2, x+2, y+2), GOLD[3] if kind else p[7], INK)
    return im

# Unmortared cairn. The cut faces are fieldstone, with the mound's
# soil showing through. Even the grave and steps use untrimmed slabs.
SCHIST = ['#191719', '#2c2522', '#453830', '#534a3e', '#6b6051', '#857761', '#a29274', '#c0ad85', '#dbca9f']
LOAM = ['#211a1b', '#31201a', '#412a21', '#533726', '#69492f', '#805936', '#9c7445', '#be9455', '#e3bc75']


def boulder(d, r, x, y, w, h, tone=4, p=SCHIST):
    l = x-w//2
    t = y-h
    a = l+w
    d.ellipse((l-1, y-h//2, a+3, y+2), p[0])
    q = [(l, y-2), (l+r.randint(0, 2), t+h//3), (l+w//4, t+r.randint(0, 2)),
       (x+r.randint(0, w//4), t), (a-1, t+r.randint(1, 3)), (a, y-h//3),
       (a-r.randint(1, 3), y), (l+w//3, y-1)]
    d.polygon(q, p[tone-1], p[0])
    d.polygon([q[1], q[2], q[3], q[4], (x+w//6, t+h//2), (l+2, t+h//2)], p[tone])
    line(d, q[1:4], p[tone+2])
    line(d, [q[4], q[5], q[6]], p[1])
    if w >= 10:
        for i in range(w*h//22):
            d.point((r.randint(l+2, a-2), r.randint(t+2, y-2)), p[r.randint(tone-2, tone+1)])
        if r.random() < .5:
            line(d, [(x+1, t), (x-2, t+h//3), (x+1, t+h//2)], p[1])


def tendril(d, r, x, y, dx, dy, length, width):
    # A few long roots fork into successively thinner rootlets.
    for i in range(length):
        u, v = round(x+dx+r.uniform(-2.2, 2.2)), round(y+dy+r.uniform(-2, 2))
        if width > 1:
            line(d, (x, y+1, u, v+2), LOAM[0], width+1)
        line(d, (x, y, u, v), LOAM[2 if width > 1 else 1], width)
        if width > 1:
            line(d, (x-1, y, u-1, v), LOAM[5])
        if width > 1 and i%3 == 1:
            side = r.choice([-1, 1])
            tendril(d, r, u, v, dx*.55+dy*.65*side, dy*.55-dx*.65*side, 4, width-1)
        x, y = u, v


def earthen_grave():
    im = empty(288, 288)
    d = ImageDraw.Draw(im)
    r = Random(831)
    # Irregular footprints of the packed earth and how it darkens under
    # the overhanging kerb. Keep a single tile clear up the passages.
    for y in range(288):
        for x in range(288):
            u, v = abs(x-144), abs(y-144)
            inset = min(129-u, 103-v, (155-u-v)*.72)
            if inset < 0 and u > 16:
                continue
            worn = sin(x*.085+y*.051)+.64*sin(x*.164-y*.13)+.52*cos(y*.36+x*.08)
            track = max(0, 1-abs(x-141+6*sin(y/19))/25) if y > 140 else 0
            k = 2.3+1.6*max(0, min(1, inset/33))+.51*worn+r.random()*.95+track
            d.point((x, y), LOAM[max(1, min(6, int(k)))])
    for i in range(1100):
        x, y = r.randrange(16, 269), r.randrange(43, 246)
        u, v = abs(x-144), abs(y-144)
        if u+v > 147:
            continue
        if r.random() < .08:
            a = r.randint(2, 5)
            d.polygon([(x, y), (x+1, y-2), (x+a, y-1)], SCHIST[r.choice([1, 2, 4, 5])])
        else:
            line(d, (x, y, x+r.randint(0, 3), y), LOAM[r.choice([2, 3, 4, 5, 6])])
    # Slate flakes knocked loose underfoot. A path has worn between the kerbs.
    for x, y in [(86, 132), (202, 144), (117, 196), (172, 73), (182, 200), (76, 100), (121, 87), (60, 161)]:
        for _ in range(9):
            u, v = x+r.randint(-10, 10), y+r.randint(-6, 6)
            d.ellipse((u, v, u+r.randint(1, 4), v+r.randint(0, 2)), LOAM[r.choice([1, 2, 3, 5, 6])])
    for x, y in [(143, 232), (144, 215), (141, 195), (146, 176)]:
        boulder(d, r, x+r.randrange(-2, 3), y, r.randint(14, 22), r.randint(5, 9), r.randint(3, 4))
    # Three courses of uneven rubble sit under a few much heavier slabs.
    faces = [(163, 44), (193, 44), (270, 121), (270, 164), (191, 242), (163, 242)]
    for flip in [False, True]:
        def reflect(x):
            return 287-x if flip else x
        for a, b in zip(faces, faces[1:]):
            dx, dy = b[0]-a[0], b[1]-a[1]
            dist = (dx*dx+dy*dy)**.5
            for z in [8, 0, -8]:
                t = 0
                while t < dist:
                    w, h = r.randint(7, 17), r.randint(5, 12)
                    drift = z+r.uniform(-3, 3)
                    x = reflect(round(a[0]+(t*dx+dy*drift)/dist))
                    y = round(a[1]+(t*dy-dx*drift)/dist)
                    boulder(d, r, x, y+h//2, w, h, r.choice([3, 3, 4, 5]), r.choice([SCHIST, SCHIST, CLAY]))
                    t += r.uniform(5, 10)
            for _ in range(round(dist*.45)):
                t = r.random()
                z = r.randint(11, 26)
                x = reflect(round(a[0]+dx*t-dy*z/dist))
                y = round(a[1]+dy*t+dx*z/dist)
                if r.random() < .27:
                    boulder(d, r, x, y, 5, 4, 3)
                else:
                    line(d, (x, y, x+r.randint(1, 4), y-1), LOAM[r.choice([1, 2, 5])])
        for x, y, w, h in [(177, 57, 32, 28), (227, 92, 21, 30), (261, 147, 20, 35),
                        (249, 184, 21, 22), (201, 228, 26, 17), (168, 247, 19, 23)]:
            boulder(d, r, reflect(x+r.randint(-5, 5)), y+r.randint(-3, 4), w, h, r.randint(4, 5))
        for y in [0, 244]:
            for i in range(5):
                boulder(d, r, reflect(r.randint(166, 171)), y+9+i*10, r.randint(10, 18), r.randint(9, 14), 4)
    for x, y, dx, dy, n in [(46, 88, 2, 4, 10), (84, 51, 2, 4, 12), (107, 44, -1, 4, 5),
                         (185, 37, -1, 4, 9), (246, 91, -3, 3, 8), (265, 166, -4, -1, 8),
                         (227, 207, -4, -2, 7), (82, 226, 1, -3, 8), (33, 173, 3, -2, 6)]:
        tendril(d, r, x, y, dx, dy, n, 3)
        for _ in range(12):
            u, v = x+r.randint(-12, 10), y+r.randint(-6, 5)
            d.ellipse((u, v, u+r.randint(1, 4), v+1), MOSS[r.choice([0, 1, 1, 2])])
    for x, y in [(102, 61), (178, 53), (69, 75), (218, 88), (32, 133), (246, 188)]:
        for i in range(3):
            u, v = x+r.randint(-6, 6), y+r.randint(-2, 4)
            line(d, (u, v, u+1, v+2), LOAM[1])
            d.point((u, v), SCHIST[6])
    return im


def burial_circle(k):
    # A shallow, imperfect ring of small stones and red ochre on clay.
    im = empty(96, 96)
    d = ImageDraw.Draw(im)
    r = Random(426)
    for i in range(27):
        a = i*2*pi/27
        if i in (0, 10, 19, 20, 21, 25):
            continue
        x = round(47+cos(a)*r.randint(29, 35))
        y = round(48+sin(a)*r.randint(24, 28))
        boulder(d, r, x, y, r.randint(5, 11), r.randint(4, 8), r.choice([3, 4, 4, 5]))
    for _ in range(220):
        a = r.random()*2*pi
        t = r.uniform(12, 21)
        x, y = round(46+t*cos(a)), round(47+t*.75*sin(a))
        d.point((x, y), r.choice(['#894b28', '#a25b2c', '#64311e', '#c18749']))
    motif(d, 46, 46, k, '#442618', '#d58d4c')
    return im


def beaker():
    im = empty()
    d = ImageDraw.Draw(im)
    d.ellipse((5, 21, 28, 30), (11, 6, 9, 180))
    d.polygon([(7, 7), (24, 7), (21, 14), (25, 19), (23, 24), (20, 28), (11, 28), (7, 24), (6, 19), (10, 14)], '#673525', INK)
    d.polygon([(8, 9), (20, 9), (18, 14), (21, 20), (17, 26), (12, 26), (8, 20), (12, 14)], '#a6512f')
    line(d, [(11, 10), (13, 14), (9, 20), (11, 23)], '#d48a4d', 2)
    d.ellipse((6, 4, 25, 11), '#c67a43', INK)
    d.ellipse((8, 5, 23, 9), '#321c19', '#7f422b')
    for y, w in [(12, 6), (15, 6), (18, 8), (23, 7), (25, 5)]:
        line(d, [(16-w, y-1), (13, y), (19, y), (15+w, y-1)], '#4b291f')
    line(d, [(8, 19), (11, 21), (13, 19), (16, 21), (18, 19), (20, 21), (22, 19)], '#e5b67c')
    d.point([(12, 13), (14, 13), (16, 13), (18, 13)], '#f1c186')
    return im


def cist(opened):
    im = empty()
    r = Random(70)
    d = ImageDraw.Draw(im)
    d.ellipse((0, 11, 31, 26), (11, 6, 9, 170))
    d.rectangle((3, 8, 28, 21), INK)
    for y in [11, 23]:
        for x in [9, 22]:
            boulder(d, r, x, y, 14, 6, 5)
    for x in [4, 27]:
        boulder(d, r, x, 21, 6, 13, 5)
    if opened:
        d.ellipse((9, 13, 13, 17), '#bbac8d')
        d.point([(11, 15), (13, 15)], INK)
        line(d, (15, 13, 21, 17), '#cfb37c')
    else:
        boulder(d, r, 16, 20, 26, 14, 6)
        line(d, [(5, 14), (12, 16), (22, 16), (27, 13)], SCHIST[2])
        for x in [11, 16, 21]:
            d.ellipse((x-1, 10, x+1, 13), SCHIST[7])
            d.ellipse((x-1, 10, x+1, 12), SCHIST[2])
    return im


def earth_steps(up):
    im = floor(0, 6, True)
    r = Random(219)
    d = ImageDraw.Draw(im)
    d.ellipse((2, 0, 29, 30), INK)
    for i in range(5):
        tone = (6-i if up else 2+i)
        boulder(d, r, 15+r.randrange(2), 7+i*5, 14+i*2, 6, max(2, tone))
    for x in [4, 28]:
        for y in range(6, 31, 7):
            boulder(d, r, x, y, 6, 7, 3)
    v = -1 if up else 1
    line(d, [(11, 15), (16, 15+v*4), (20, 15)], LOAM[1], 3)
    line(d, [(11, 14), (16, 14+v*4), (20, 14)], '#e2bb79')
    return im


def niche(kind, opened):
    """A recess laid over the wall. The skulls come out with the burial."""
    im = empty()
    d = ImageDraw.Draw(im)
    p = SCHIST if kind == 0 else STONE[kind]
    r = Random(91+kind)
    d.polygon([(3, 22), (5, 10), (10, 7), (24, 7), (28, 13), (28, 23)], INK, p[1])
    if kind == 0:
        for x in [5, 27]:
            boulder(d, r, x, 24, 6, 16, 4)
        boulder(d, r, 16, 10, 26, 6, 5)
        boulder(d, r, 16, 26, 24, 5, 4)
    else:
        for x in [3, 25]:
            block(d, r, (x, 8, x+4, 24), p, 4, 1)
        for y in [6, 21]:
            block(d, r, (2, y, 29, y+4), p, 5, 1)
        line(d, (6, 10, 25, 10), GOLD[2] if kind == 2 else p[3])
    if opened:
        line(d, (10, 18, 21, 20), p[3])
        d.point([(14, 19), (21, 17), (17, 19)], p[5])
    else:
        for x, y in [(12, 15), (20, 16)]:
            d.ellipse((x-3, y-3, x+3, y+3), '#beaa86', '#64543f')
            line(d, (x-1, y+3, x+1, y+3), '#dbc69e', 2)
            line(d, (x-1, y-2, x+1, y-2), '#f1deb2')
            d.point([(x-2, y), (x-1, y), (x+1, y), (x+2, y), (x, y+2)], INK)
    return im


def loose(kind, n):
    p = STONE[kind]
    r = Random(319+kind*113+n)
    if n < 16:
        return floor(kind, n%8, n >= 8)
    if kind == 0 and n < 32:
        im = Image.new('RGBA', (32, 32), LOAM[1])
        d = ImageDraw.Draw(im)
        for y in range(4, 38, 7):
            for x in range(1, 38, 9):
                boulder(d, r, x+r.randint(-3, 3), y, r.randint(8, 15), r.randint(6, 10), r.randint(3, 5))
        if n >= 28 or n%4 == 2:
            boulder(d, r, 16, 30, 17, 28, 5)
        if n%4 != 3:
            tendril(d, r, r.randint(4, 27), 0, 1, 3, 7, 2)
        return im
    if n < 20:
        im = wall(kind, n)
        if n == 18:
            drape(ImageDraw.Draw(im), 16, 2, kind)
        return im
    if n < 24:
        im = wall(kind, n)
        return im.transpose(Image.Transpose.ROTATE_90)
    if n < 28:
        im = wall(kind, n)
        d = ImageDraw.Draw(im)
        for y in [0, 8]:
            block(d, r, (-2, y, 33, y+7), p, 5-y//4)
        d.rectangle((0, 18, 31, 31), p[0])
        return im
    if n < 32:
        im = wall(kind, n)
        upright(ImageDraw.Draw(im), r, 16, 30, 20, 29, kind)
        return im
    if n == 32:
        im = floor(kind, 0)
        if kind == 0:
            boulder(ImageDraw.Draw(im), r, 16, 29, 17, 27, 5)
        else:
            upright(ImageDraw.Draw(im), r, 16, 30, 17, 29, kind)
        return im
    if n in [33, 34]:
        return steps(kind, n == 33)
    if n == 35:
        return floor(kind, 0)
    im = empty()
    d = ImageDraw.Draw(im)
    if n < 40:
        for i in range(8):
            line(d, (0, i, 31, i), (10, 8, 17, 143-i*19))
        return im.rotate(-90*(n-36))
    if n < 44:
        for _ in range(5):
            x, y = r.randint(0, 30), r.randint(5, 27)
            d.polygon([(x, y), (x+1, y-4), (x+4, y-2)], r.choice([CLAY[5], RED[2], CLAY[6]]), CLAY[1])
        fissure(d, r, r.randrange(9, 24), r.randrange(7), 6, p)
    elif n < 48:
        for i in range(3):
            root(d, r, r.randrange(4, 26), 0, r.randrange(2, 6))
    elif n < 52:
        for _ in range(11):
            rubble(d, r, r.randrange(0, 31), r.randint(3, 22), r.randint(3, 9), r.randint(2, 5), p, r.randint(2, 4))
    return im


def kit(kind):
    im = empty(288, 768)
    im.paste(chamber(kind), (0, 0))
    for n in range(52):
        im.paste(loose(kind, n), (n%9*32, (9+n//9)*32))
    im.paste(gateway(kind), (0, 480))
    fittings = [
        (5, 15, urn(kind)),
        (7, 15, tomb(kind, False)), (5, 16, tomb(kind, True)),
        (7, 16, door(kind, False)), (5, 17, door(kind, True)),
        (7, 17, niche(kind, False)), (7, 14, niche(kind, True)),
    ]
    for x, y, obj in fittings:
        for hot in (0, 1):
            tile = obj
            if hot:
                tile = Image.new('RGBA', (32, 32), '#ffce65')
                tile.putalpha(obj.getchannel('A').filter(ImageFilter.MaxFilter(3)))
                tile.alpha_composite(obj)
            im.paste(tile, ((x+hot)*32, y*32))
    for k in range(6):
        im.paste(emblem(kind, k), (k%3*96, 576+k//3*96))
    return im


def build():
    return {f'tiles/crypt_{name}.png': kit(k) for k, name in enumerate(KINDS)}


def piece(kit, x, y, w=1, h=1):
    return kit.crop((x*32, y*32, (x+w)*32, (y+h)*32))


def top_view(k, atlas):
    """Keep the scale of the three footprints and the central path."""
    grass = Image.open(ART/'surface/moor.png').convert('RGBA')
    out = grass.crop((40, 80, 600, 464))
    w, h = [(6, 6), (10, 8), (14, 12)][k]
    x, y = 280-w*16, 328-h*26
    hill = Image.open(ART/'surface'/f'{KINDS[k]}.png')
    one = hill.width//2
    hill = hill.crop((0, 0, one, hill.height)).resize((w*32, h*26), Image.Resampling.NEAREST)
    out.alpha_composite(hill, (x, y))
    out.alpha_composite(piece(atlas, 0, 15, 5, 3), (184, 232))
    out.alpha_composite(Image.open(ART/'surface/thresholds.png').crop((32, 0, 64, 32)), (248, 296))
    out.alpha_composite(Image.open(ART/'surface/approach.png'), (216, 328))
    return out


def room_view(k, atlas):
    im = piece(atlas, 0, 0, 9, 9)
    rank = (0, 2, 5)[k]
    im.alpha_composite(piece(atlas, 3*(rank%3), 18+rank//3*3, 3, 3), (96, 96))
    for x, y, a, b in [(1, 4, 5, 15), (7, 4, 5, 15), (4, 3, 7, 15), (4, 6, 6, 12)]:
        im.alpha_composite(piece(atlas, a, b), (x*32, y*32))
    return im


def plates():
    """A comparison and three printable plates made from the shipped cells."""
    out = ROOT/'docs/play'
    bg = '#0d1013'
    gold = '#e8bd78'
    ink = '#fff0ce'
    low = '#aeb8a9'
    fonts = {}
    book = Image.new('RGB', (1536, 1192), bg)
    d = ImageDraw.Draw(book)
    def label(x, y, msg, size, colour, face='Jersey10'):
        if (face, size) not in fonts:
            fonts[face, size] = ImageFont.truetype(str(ROOT/f'godot/front/{face}.ttf'), size)
        d.text((x, y), msg, font=fonts[face, size], fill=colour, anchor='mm')
    def put(tile, x, y, w, h):
        im = tile.resize((w, h), Image.Resampling.NEAREST)
        book.paste(im, (x, y), im)
    def rule(x, y, w):
        line(d, (x, y, x+w, y), '#65543d')
        d.polygon([(x+w//2-4, y), (x+w//2, y-4), (x+w//2+4, y), (x+w//2, y+4)], gold)
    label(768, 40, 'The Barrow Fields', 62, ink, 'Jacquard24')
    label(768, 82, 'DUNGEON  BLADE  REFORGED     /     ENTRANCE  LEVEL     /     32 PX  TILES', 23, gold)
    for k, name in enumerate(KINDS):
        atlas = Image.open(ART/f'tiles/crypt_{name}.png').convert('RGBA')
        x = 24+k*502
        mid = x+242
        rule(x, 108, 484)
        label(mid, 145, NAMES[k], 43, ink, 'Jacquard24')
        label(mid, 178, ['I    CAIRN    /    1 CHAMBER', 'II    BARROW    /    2 - 3 CHAMBERS', 'III    GREAT BARROW    /    4 - 6 CHAMBERS'][k], 24, gold)
        put(top_view(k, atlas), x, 203, 484, 332)
        d.rectangle((x, 203, x+483, 534), outline='#84714d')
        label(mid, 566, ['Dry stone, roots and clay', 'Slate, iron and red standards', 'Green stone, bronze and gold'][k], 26, low)
        put(room_view(k, atlas), x, 589, 484, 484)
        rule(x, 1091, 484)
        for i, n in enumerate([0, 8, 18, 28, 32, 34]):
            u = x+6+59*i
            put(piece(atlas, n%9, 9+n//9), u, 1114, 54, 54)
        for j in range(2):
            put(piece(atlas, 5+j*2, 15), x+360+59*j, 1114, 54, 54)
        # Native atlas with nearest-neighbour enlargement for inspection.
        atlas.resize((864, 2304), Image.Resampling.NEAREST).save(out/f'kit_{name}.png')
    book.save(out/'crypts.png')


if __name__ == '__main__':
    plates()
