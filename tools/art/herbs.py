"""What is worth picking in the open country (rust wayside.rs).

surface/herbs.png  a strip of 32x32 frames, a plant to each, in the order of
`Plant`: bog herbs, woundwort, vervain, monkshood, and a pine stump bleeding
resin. Each has to be told from the grass round it at a glance, so each has
a colour the moor has not.
"""

from random import Random

from PIL import Image, ImageDraw

from growth import inked
from moor import SOIL, rock

FOOT = 27


def plot(shade=9):
    image = Image.new("RGBA", (32, 32))
    d = ImageDraw.Draw(image)
    d.ellipse((16 - shade, FOOT - 3, 17 + shade, FOOT + 3), fill=(13, 17, 22, 120))
    return image, d


def leaf(d, x, y, u, v, dark, light):
    """A broad leaf from its stem at (x, y) out to its tip."""
    mx, my = (x + u) / 2, (y + v) / 2
    nx, ny = (v - y) * 0.28, (x - u) * 0.28
    d.polygon([(x, y), (mx + nx, my + ny), (u, v), (mx - nx, my - ny)], fill=dark)
    d.line((x, y, u, v), fill=light)


def bog_herbs():
    r = Random(1)
    image, d = plot(11)
    d.ellipse((5, 23, 27, 30), fill="#26343a")
    d.ellipse((8, 21, 25, 28), fill=SOIL[2])
    d.line((9, 29, 14, 29), fill="#6d8b92")
    for x, y, tone in ((9, 13, 0), (23, 14, 0), (13, 8, 1), (20, 8, 1), (16, 12, 1), (7, 19, 0), (25, 20, 0)):
        leaf(d, 16, 24, x, y, ("#64776f", "#84988b")[tone], ("#a9b9a4", "#d3dcc2")[tone])
    for _ in range(4):
        x, y = r.randint(12, 20), r.randint(9, 14)
        d.rectangle((x, y, x + 1, y), fill="#eef0d8")
    return inked(image)


def woundwort():
    image, d = plot()
    for x, top in ((10, 11), (22, 9), (16, 4)):
        d.line((16, 26, x, top), fill="#3f5a33")
        leaf(d, 16, 25, x - 6, 22, "#3d5b33", "#789149")
        leaf(d, 16, 25, x + 6, 21, "#34502f", "#66823f")
        for step in range(5):
            y, wide = top + step * 2, 1 + (step + 1) // 2
            d.line((x - wide, y, x + wide, y), fill=("#7d3d6e", "#a2568a")[step % 2])
            d.point((x - wide, y), fill="#d391b4")
    return inked(image)


def vervain():
    image, d = plot(8)
    for x, top in ((7, 12), (12, 6), (17, 3), (21, 8), (26, 13)):
        mid = (16 + x) // 2
        d.line((16, 26, mid, 17), fill="#4f6c43")
        d.line((mid, 17, x, top), fill="#6c8a55")
        for step in range(3):
            d.rectangle((x - 1, top + step * 3, x, top + step * 3 + 1), fill=("#e6def2", "#b9a9dd", "#8f7dc0")[step])
    for x, y in ((9, 22), (23, 22), (12, 19), (21, 18)):
        leaf(d, 16, 26, x, y, "#48643c", "#87a05c")
    return inked(image)


def monkshood():
    image, d = plot(11)
    rock(d, Random(3), 23, 27, 12, 10, 1)
    for x, top in ((8, 9), (15, 4)):
        d.line((13, 27, x, top), fill="#35503a")
        for step in range(4):
            y, side = top + step * 4, -2 if step % 2 else 1
            d.pieslice((x + side - 2, y - 2, x + side + 3, y + 4), 180, 360, fill="#2f3f9c")
            d.line((x + side - 1, y - 1, x + side + 1, y - 1), fill="#7486dc")
            d.point((x + side + 1, y + 1), fill="#1d2560")
    for x, y in ((4, 23), (20, 22), (9, 20)):
        leaf(d, 13, 27, x, y, "#2f4a35", "#5d7d4c")
    return inked(image)


def stump():
    image, d = plot(12)
    d.polygon([(7, 27), (9, 14), (24, 14), (26, 27), (21, 25), (16, 28), (11, 25)], fill=SOIL[2])
    for x in (11, 14, 19, 22):
        d.line((x, 17, x - 1, 25), fill=SOIL[0 if x > 15 else 4])
    d.ellipse((8, 9, 25, 18), fill="#b98a52")
    d.ellipse((11, 11, 22, 16), outline="#8a5f35")
    d.ellipse((15, 12, 18, 15), fill="#74492a")
    for x, down in ((10, 6), (13, 11), (20, 9), (23, 4)):
        d.line((x, 16, x, 16 + down), fill="#e8942c", width=2)
        d.point((x, 16), fill="#ffe08a")
        d.point((x, 15 + down), fill="#ffd060")
    d.line((13, 10, 18, 10), fill="#e0bb80")
    return inked(image)


def build():
    kinds = [bog_herbs, woundwort, vervain, monkshood, stump]
    sheet = Image.new("RGBA", (32 * len(kinds), 32))
    for n, draw in enumerate(kinds):
        sheet.paste(draw(), (32 * n, 0))
    return {"surface/herbs.png": sheet}
