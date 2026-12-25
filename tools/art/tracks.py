"""What animals leave on the ground and what is set there for them.

surface/tracks.png  32 by 32 a frame, five prints across and the eight
                    ways they can point down, from north by east: the split
                    hoof of a deer or a boar, the great one of an elk, the
                    pad of a fox, of a wolf, and of a bear.
surface/snare.png   32 by 32 a frame: a snare set, one sprung, and the same
                    two under the cursor.

Rebuild with `ONLY=tracks python3 tools/art/build.py --extra`.
"""

from PIL import Image, ImageDraw

EARTH, RIM = (34, 26, 18, 165), (150, 134, 98, 80)


def prints():
    sheet = Image.new("RGBA", (16 * 5, 16))
    d = ImageDraw.Draw(sheet)

    def pad(x, y, rx, ry):
        d.ellipse((x - rx, y - ry + 1, x + rx, y + ry + 1), fill=RIM)
        d.ellipse((x - rx, y - ry, x + rx, y + ry), fill=EARTH)

    def hoof(ox, x, y, w, h):
        """Two toes, close at the front."""
        for side in (-1, 1):
            d.polygon([(ox + x + side * .7, y - h), (ox + x + side * w, y - h * .2),
                       (ox + x + side * w, y + h), (ox + x + side * .9, y + h * .8)], fill=EARTH)
        d.point((ox + x - w, y + h + 1), fill=RIM)
        d.point((ox + x + w, y + h + 1), fill=RIM)

    hoof(0, 5, 11, 2, 2.4); hoof(0, 10, 4, 2, 2.4)
    hoof(16, 4, 11, 3, 3.4); hoof(16, 11, 4, 3, 3.4)
    for ox, k in ((32, .7), (48, 1.)):                         # fox, wolf
        for x, y in ((5, 11), (11, 4)):
            pad(ox + x, y + 1.4 * k, 1.8 * k, 1.4 * k)
            for dx, dy in ((-2, -.4), (-.8, -2), (.8, -2), (2, -.4)):
                pad(ox + x + dx * k, y + dy * k, .6 * k, .8 * k)
    pad(64 + 7.5, 10, 4.4, 3)                                  # bear
    for n in range(5):
        x = 64 + 3 + n * 2.2
        pad(x, 5 - (n in (1, 2, 3)), .9, 1.1)
        d.point((x, 2 - (n in (1, 2, 3))), fill=EARTH)
    return sheet


def turned():
    """The prints at twice their size, a row for each way."""
    flat = prints()
    sheet = Image.new("RGBA", (32 * 5, 32 * 8))
    for k in range(5):
        big = flat.crop((16 * k, 0, 16 * k + 16, 16)).resize((192, 192), Image.NEAREST)
        for way in range(8):
            one = big.rotate(-45 * way, Image.NEAREST)
            side = (18, 24, 16, 20, 24)[k]
            one = one.resize((side, side), Image.BOX)
            sheet.paste(one, (32 * k + (32 - side) // 2, 32 * way + (32 - side) // 2))
    return sheet


def snare(sprung, bright):
    im = Image.new("RGBA", (32, 32))
    d = ImageDraw.Draw(im)
    ink, wood, pale, cord = "#1a1412", "#6d4a28", "#9c7240", "#b9a06c"
    if bright:
        wood, pale, cord = "#9a6c3c", "#d0a060", "#f0dca0"
    d.ellipse((4, 26, 28, 31), fill=(13, 17, 22, 80))
    d.line((25, 29, 25, 17), fill=ink, width=4)                # the peg
    d.line((25, 28, 25, 18), fill=wood, width=2)
    d.point((25, 18), fill=pale)
    bow = [(26, 27), (27, 16), (22, 7), (13, 5)] if not sprung else [(26, 27), (27, 14), (26, 4), (22, 0)]
    d.line(bow, fill=ink, width=3)                             # the sapling, bent down
    d.line(bow, fill=pale, width=1)
    if sprung:
        d.line([(22, 0), (20, 10), (21, 16)], fill=cord)
        d.ellipse((19, 15, 23, 20), outline=cord)
    else:
        d.line([(13, 5), (13, 14)], fill=cord)
        d.ellipse((7, 14, 19, 27), outline=ink, width=3)
        d.ellipse((8, 15, 18, 26), outline=cord)
        d.line([(18, 21), (25, 20)], fill=cord)
    for x in (3, 6, 21, 29):
        d.line((x, 30, x + 1, 26), fill="#4f6335")
    return im


def build():
    traps = Image.new("RGBA", (128, 32))
    for n in range(4):
        traps.paste(snare(n % 2 == 1, n > 1), (32 * n, 0))
    return {"surface/tracks.png": turned(), "surface/snare.png": traps}
