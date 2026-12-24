"""The dead in their graves (32 px): open graves with a whole skeleton in
them and the same graves emptied, the pit graves of the Bronze Age, and a
bundle of bones to carry.

`structures/graves.png` is one row of pairs, plain and highlighted, in the
order of FRAMES. The shut graves, and the maze's open sarcophagus and
coffin with their bones in, keep the sheets they had.
Run directly for a contact sheet, or ONLY=remains via build.py.
"""
from random import Random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

from crypts import (INK, LOAM, SCHIST, STONE, GOLD, boulder, cist, empty,
                    line, niche, tomb)

ROOT = Path(__file__).resolve().parents[2]
ART = ROOT / 'godot/art'
FRAMES = ('cist', 'tomb', 'great tomb',
          'cist, empty', 'tomb, empty', 'great tomb, empty',
          'coffin, empty', 'sarcophagus, empty',
          'niche', 'niche in a barrow', 'niche in a great barrow',
          'niche in the maze, empty',
          'pit', 'pit half dug', 'pit open', 'pit, empty')

LIT, BONE, SHADE, DEEP = '#eadfb8', '#cbb98c', '#927d59', '#5b4a37'
CLOTH = ['#3a2f2c', '#5c4a3f', '#836b56', '#ab9272', '#cdb793']


def skull(d, x, y):
    """Five pixels wide, seen from above and a little to the side."""
    d.rectangle((x, y, x+4, y+3), BONE)
    d.point([(x, y), (x+4, y), (x, y+3)], SHADE)
    line(d, (x+1, y, x+3, y), LIT)
    line(d, (x+1, y+1, x+2, y+1), LIT)
    line(d, (x+2, y+4, x+4, y+4), SHADE)
    d.point([(x+1, y+2), (x+3, y+2)], INK)


def lying(d, x, y, long):
    """On the back, head to the left, in a bed `long` pixels by seven."""
    skull(d, x, y+1)
    line(d, (x+5, y+3, x+long-9, y+3), SHADE)
    # Ribs, with the arms straight down on both sides of them.
    for u in range(x+6, x+long-11, 2):
        line(d, (u, y+2, u, y+4), BONE)
        d.point((u, y+2), LIT)
    line(d, (x+6, y+1, x+long-9, y+1), BONE)
    line(d, (x+6, y+5, x+long-9, y+5), SHADE)
    a = x+long-10
    d.rectangle((a, y+2, a+1, y+4), BONE)
    for v, col in ((y+2, LIT), (y+4, BONE)):
        line(d, (a+2, v, x+long-2, v), col)
        d.point([(a+5, v), (x+long-1, v-1)], SHADE)


def bed(im, box, p):
    """The floor of the grave, swept, with a stain where somebody lay."""
    d = ImageDraw.Draw(im)
    x, y, a, b = box
    d.rectangle(box, p[1])
    line(d, (x, y, a, y), INK)
    line(d, (x+3, (y+b)//2+1, a-3, (y+b)//2+1), p[2])
    line(d, (x+5, (y+b)//2+2, a-6, (y+b)//2+2), p[2])
    return d


def grave(kind, full):
    im = cist(True) if kind == 0 else tomb(kind, True)
    if kind == 0:
        d = bed(im, (7, 12, 24, 19), LOAM)
        if full:
            lying(d, 7, 12, 18)
        r = Random(6)
        for x in (9, 16, 23):
            boulder(d, r, x, 23, 9, 5, 5)
    else:
        d = bed(im, (5, 10, 26, 16), STONE[kind])
        if full:
            lying(d, 5, 10, 22)
    return im


def shelf(kind):
    """A niche somebody has gone through: a skull on the stacked bones."""
    im = niche(kind, True)
    d = ImageDraw.Draw(im)
    for n, (a, b) in enumerate([(9, 22), (10, 23), (9, 21)]):
        y = 20-n
        line(d, (a, y, b, y), [SHADE, BONE, SHADE][n])
        d.point([(a, y), (b, y)], LIT)
    skull(d, 13, 13)
    return im


def emptied(name):
    """The old sheet's open grave with the bones taken out of it."""
    im = Image.open(ART/f'structures/{name}.png').convert('RGBA')
    im = im.crop((0, 0, 32, 32) if name == 'sarcophagus_open' else (64, 0, 96, 32))
    px = im.load()
    for y in range(32):
        for x in range(32):
            r, g, b, a = px[x, y]
            warm = r > 125 and g > 115 and b > 80 and r-b > 8
            pale = r > 170 and g > 165
            if a and (warm or pale):
                px[x, y] = (38, 27, 24, 255) if name == 'coffin' else (28, 28, 34, 255)
    return im


def rim(d, r, holes):
    """The oval of kerb stones about a pit, but for the ones dug away."""
    from math import cos, pi, sin
    ring = [(16+round(12.5*cos(n*pi/8)), 17+round(9.5*sin(n*pi/8))) for n in range(16)]
    for n, (x, y) in sorted(enumerate(ring), key=lambda s: s[1][1]):
        if n not in holes:
            boulder(d, r, x, y+3, r.choice([5, 6, 6, 7]), r.choice([4, 5]), r.choice([4, 5]))


def pit(state):
    im = empty()
    d = ImageDraw.Draw(im)
    r = Random(23)
    d.ellipse((2, 7, 30, 30), (10, 7, 8, 150))
    if state < 2:
        d.ellipse((4, 8, 28, 26), LOAM[3], LOAM[1])
        for _ in range(60):
            x, y = r.randint(6, 25), r.randint(10, 24)
            if ((x-16)/11)**2+((y-17)/8)**2 < 1:
                line(d, (x, y, x+r.randrange(3), y), LOAM[r.choice([2, 4, 4, 5])])
        # Cobbles trodden into the earth, each with a lit edge.
        for x, y, w in [(9, 14, 5), (16, 12, 6), (22, 15, 4), (12, 18, 6),
                        (19, 18, 5), (8, 21, 3), (15, 22, 6), (22, 21, 4)]:
            if state == 0 or x > 17:
                d.rectangle((x, y-1, x+w-1, y+1), SCHIST[4])
                line(d, (x, y-1, x+w-2, y-1), SCHIST[6])
                line(d, (x+1, y+2, x+w-1, y+2), LOAM[1])
        if state == 1:
            d.ellipse((6, 11, 18, 23), INK, LOAM[1])
            line(d, (8, 20, 15, 22), LOAM[2])
            d.point([(12, 18), (13, 18), (14, 17)], BONE)
            # What has come out so far lies on the edge.
            d.polygon([(0, 29), (3, 24), (8, 23), (13, 27), (14, 31), (1, 31)], LOAM[3], LOAM[1])
            line(d, (4, 25, 8, 25), LOAM[5])
    else:
        d.ellipse((4, 8, 28, 26), LOAM[0], INK)
        d.ellipse((6, 11, 26, 25), LOAM[1])
        for _ in range(12):
            x, y = r.randint(9, 22), r.randint(14, 22)
            d.point((x, y), LOAM[2])
    rim(d, r, {0: (), 1: (6, 7, 8), 2: (), 3: ()}[state])
    if state == 2:
        crouched(d)
    if state == 3:
        # Stained earth, curled up like whoever lay there.
        line(d, [(10, 14), (9, 18), (12, 21), (18, 20), (20, 16)], LOAM[2], 2)
    return im


def crouched(d):
    """On the side with the knees up to the chin, as the first dead lie:
    the back is a curve on the left, and all the limbs are folded into it."""
    line(d, [(10, 14), (8, 17), (9, 21), (12, 23)], SHADE, 2)
    d.point([(9, 15), (8, 18), (9, 20), (11, 22)], LIT)
    for a, b, u, v in [(11, 15, 14, 16), (10, 17, 14, 18), (10, 19, 13, 20)]:
        line(d, (a, b, u, v), BONE)
    d.rectangle((12, 22, 14, 24), BONE)
    # Hip to knee, knee to heel, and the foot; then the arm to the chin.
    line(d, (15, 22, 22, 16), LIT, 2)
    line(d, (22, 17, 21, 23), BONE, 2)
    line(d, (21, 24, 24, 24), SHADE)
    line(d, (17, 18, 18, 14), SHADE)
    d.point([(17, 13), (19, 13)], BONE)
    d.rectangle((11, 9, 16, 13), INK)
    d.rectangle((11, 9, 15, 12), BONE)
    line(d, (11, 9, 14, 9), LIT)
    line(d, (11, 10, 12, 10), LIT)
    line(d, (13, 13, 15, 13), SHADE)
    d.point([(13, 11), (15, 11)], INK)


def bundle(size):
    """The long bones rolled in a cloth and tied twice, the skull beside."""
    im = empty(32, 32)
    d = ImageDraw.Draw(im)
    for y, col, x in [(9, SHADE, 28), (12, BONE, 30), (15, LIT, 29)]:
        for q in ((2 if y == 12 else 3, y+3, 9, y+2), (22, y, x, y-1)):
            line(d, q, INK, 4)
            line(d, q, col, 2)
        for u, v in ((3, y+3), (x, y-1)):
            d.rectangle((u-1, v-2, u+1, v+2), INK)
            d.rectangle((u-1, v-1, u, v+1), LIT)
    d.polygon([(7, 10), (24, 6), (26, 8), (26, 17), (24, 19), (8, 22), (6, 20), (6, 12)], CLOTH[2], INK)
    d.polygon([(8, 11), (24, 7), (25, 10), (8, 14)], CLOTH[3])
    line(d, (9, 11, 21, 8), CLOTH[4])
    line(d, (8, 18, 24, 15), CLOTH[1])
    line(d, (9, 20, 24, 17), CLOTH[1])
    for x in (12, 20):
        y = 10-(x-12)//4
        line(d, (x, y, x+1, y+11), CLOTH[0], 2)
        line(d, (x, y+1, x+1, y+9), GOLD[2])
    # The skull, on its own in front.
    d.polygon([(10, 19), (12, 17), (18, 17), (20, 19), (20, 24), (18, 26), (18, 29), (12, 29), (12, 26), (10, 24)], BONE, INK)
    d.rectangle((12, 18, 17, 20), LIT)
    d.point([(11, 20), (11, 21)], LIT)
    for x in (12, 16):
        d.rectangle((x, 22, x+2, 24), INK)
    d.point([(15, 25), (15, 26)], INK)
    line(d, (13, 28, 17, 28), SHADE)
    d.point([(14, 28), (16, 28)], INK)
    return im if size == 32 else im.resize((size, size), Image.Resampling.NEAREST)


def lit(im, colour='#ffce65'):
    # The shadow under a thing is no part of its outline.
    solid = im.getchannel('A').point(lambda a: 255 if a > 200 else 0)
    out = Image.new('RGBA', im.size, colour)
    out.putalpha(solid.filter(ImageFilter.MaxFilter(3)))
    if solid.getextrema()[0] == 255:
        # A whole piece of wall has its line on the inside.
        out = im.copy()
        ImageDraw.Draw(out).rectangle((0, 0, 31, 31), outline=colour)
        return out
    base = im.copy()
    base.putalpha(im.getchannel('A').point(lambda a: a if a <= 200 else 0))
    base.alpha_composite(out)
    base.alpha_composite(im)
    return base


def frames():
    return ([grave(k, True) for k in range(3)] + [grave(k, False) for k in range(3)] +
            [emptied('coffin'), emptied('sarcophagus_open')] +
            [shelf(k) for k in range(3)] + [emptied('niche_wall')] + [pit(n) for n in range(4)])


def row(tiles):
    out = Image.new('RGBA', (64*len(tiles), 32))
    for n, tile in enumerate(tiles):
        out.paste(tile, (64*n, 0))
        out.paste(lit(tile), (64*n+32, 0))
    return out


def build():
    small = bundle(26)
    ground = empty()
    ImageDraw.Draw(ground).ellipse((3, 22, 28, 30), (10, 7, 8, 120))
    ground.alpha_composite(small, (3, 3))
    return {'structures/graves.png': row(frames()),
            'items/bundle_of_bones.png': row([ground]),
            'items/bundle_of_bones_inv.png': bundle(32)}


if __name__ == '__main__':
    made = build()
    plate = Image.new('RGBA', (32*8, 32*5), '#3d3331')
    graves = made['structures/graves.png']
    for n in range(16):
        plate.alpha_composite(graves.crop((64*n, 0, 64*n+32, 32)), (n % 8*32, n//8*32))
        plate.alpha_composite(graves.crop((64*n+32, 0, 64*n+64, 32)), (n % 8*32, 64+n//8*32))
    plate.alpha_composite(made['items/bundle_of_bones.png'], (0, 128))
    plate.alpha_composite(made['items/bundle_of_bones_inv.png'], (64, 128))
    plate.resize((32*8*6, 32*5*6), 0).save('/tmp/graves.png')
