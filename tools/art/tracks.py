"""What animals leave on the ground and what is set there for them.

surface/tracks.png  32 by 32 a frame, five prints across and the eight
                    ways they can point down, from north by east: the split
                    hoof of a deer or a boar, the great one of an elk, the
                    pad of a fox, of a wolf, and of a bear.
surface/snare.png   32 by 32 a frame: a snare set, one sprung, and the same
                    two under the cursor.
surface/withy.png   32 by 32 a frame: a willow trap in the water with nothing
                    in it, twice with a fish in it, and the same three under
                    the cursor.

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


def withy(stir, bright):
    im = Image.new("RGBA", (64, 64))
    d = ImageDraw.Draw(im)
    wood, dark = ((150, 118, 74), (74, 56, 38)) if not bright else ((214, 178, 116), (110, 84, 54))
    under = lambda c, a=200: tuple(int(v * .72 + w * .28) for v, w in zip(c, (40, 78, 92))) + (a,)
    lean = (0, 0, 1, -1)[stir] if stir else 0
    # The body of it lies under the water, mouth to the left.
    d.ellipse((6, 27, 60, 57), fill=(14, 26, 34, 90))
    ribs = [(10, 13), (17, 10), (24, 9), (31, 9), (38, 8), (45, 6), (51, 4)]
    for y in range(-2, 3):
        d.line([(x, 42 + y * h / 2.2 + lean) for x, h in ribs] + [(56, 42 + lean)], fill=under(dark), width=3)
        d.line([(x, 41 + y * h / 2.2 + lean) for x, h in ribs] + [(56, 41 + lean)], fill=under(wood), width=1)
    for x, h in ribs:
        d.arc((x - 3, 42 - h + lean, x + 3, 42 + h + lean), 90, 270, fill=under(wood, 230), width=2)
    d.ellipse((6, 30 + lean, 14, 54 + lean), outline=under(wood, 240), width=2)
    if stir:                                                   # silver through the rods
        at = 28 if stir == 1 else 33
        d.ellipse((at - 9, 38, at + 9, 46), fill=(158, 178, 180, 235))
        d.polygon([(at + 8, 42), (at + 14, 37), (at + 14, 47)], fill=(130, 152, 158, 235))
        d.point((at - 6, 41), fill=(20, 24, 28))
    # The peg and the cord stand out of it.
    d.line((52, 40, 52, 12), fill="#1a1412", width=6)
    d.line((52, 39, 52, 13), fill=wood, width=3)
    d.line((53, 38, 53, 14), fill=dark, width=1)
    d.line([(51, 24), (44, 31), (40, 36)], fill=(196, 176, 130), width=2)
    ring = (176, 206, 212, 150)
    d.arc((44, 35, 60, 43), 20, 200, fill=ring, width=1)
    if stir:
        d.arc((10 - stir, 26, 50 + stir, 56), 200, 330, fill=ring, width=2)
        d.arc((16, 31, 44, 52), 210 + 20 * stir, 320, fill=ring, width=1)
    return im.resize((32, 32), Image.BOX)


def build():
    fish = Image.new("RGBA", (192, 32))
    for n in range(6):
        fish.paste(withy(n % 3, n > 2), (32 * n, 0))
    traps = Image.new("RGBA", (128, 32))
    for n in range(4):
        traps.paste(snare(n % 2 == 1, n > 1), (32 * n, 0))
    return {"surface/tracks.png": turned(), "surface/snare.png": traps,
            "surface/withy.png": fish}
