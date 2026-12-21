"""Low banks of fog and wind-torn threads over the moor."""

from math import sin, pi
from random import Random

from PIL import Image, ImageColor


INK = ['#54646a', '#627378', '#718286', '#7f9091', '#8e9e9c',
       '#9eaca7', '#adbbb2', '#bfc9bc', '#d2d7c7', '#e3e3ce']


def field(rng, width, height, cols, rows):
    """Interpolate across every join, then keep the middle repeat."""
    seeds = Image.new('L', (cols, rows))
    seeds.putdata([rng.randrange(256) for _ in range(cols * rows)])
    wrap = Image.new('L', (3 * cols, 3 * rows))
    for i in range(3):
        for j in range(3):
            wrap.paste(seeds, (i * cols, j * rows))
    return wrap.resize((width, height), Image.Resampling.BICUBIC,
                       (cols, rows, 2 * cols, 2 * rows)).load()


def banks():
    w, h = 768, 512
    r = Random(1717)
    hills = field(r, w, h, 8, 14)
    rolls = field(r, w, h, 16, 29)
    folds = field(r, w, h, 33, 72)
    fray = field(r, w, h, 102, 210)
    gust = field(r, w, h, 11, 12)
    sheet = Image.new('L', (w, h))
    ink = sheet.load()
    for y in range(h):
        for x in range(w):
            # Bend the long banks into one another. Only their edges
            # break up into single pixels, leaving the flats quiet.
            u = (x + (rolls[x, y] - 128) // 9) % w
            v = (y + (gust[x, y] - 128) // 8 + (folds[x, y] - 128) // 27) % h
            shade = (hills[u, v] * .53 + rolls[x, v] * .31
                     + folds[x, y] * .16 + (fray[x, y] - 128) * .085)
            ink[x, y] = max(0, min(8, int(shade / 28 + r.uniform(-.13, .13))))

    # Taper the ends to a point, with gaps where the wind has torn
    # a wisp loose. Catch the light along one edge.
    for _ in range(255):
        x, y = r.randrange(w), r.randrange(h)
        length = r.randint(12, 72)
        lift = r.randint(-5, 5)
        thick = r.choice([1, 1, 2, 3])
        tone = min(9, ink[x, y] + r.choice([1, 2]))
        for i in range(length):
            t = i / length
            a = (x + i - length // 2) % w
            b = y + round(lift * sin(pi * t) + folds[a, y] / 84)
            if r.random() < .08:
                continue
            for j in range(round(thick * sin(pi * t))):
                p = (a, (b + j) % h)
                ink[p] = max(ink[p], tone - min(j, 1))

    sheet.putpalette([c for colour in INK for c in ImageColor.getrgb(colour)])
    return sheet.convert('RGB')


def build():
    return {'surface/mist.png': banks()}
