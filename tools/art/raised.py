"""What a looter puts up in the open country, for `surface/raised.png`:
frames of 64 by 56 whose foot is the bottom of the tile they stand on. The
fire is the one of `surface/features.png`.

Rebuild with `ONLY=raised python3 tools/art/build.py --extra`.
"""

from random import Random

from PIL import Image, ImageDraw

SIZE = (64, 56)
INK = "#1a1412"


def lean_to(bright=False):
    """Poles against a ridge pole, heaped with branches and moss."""
    r = Random(77)
    image = Image.new("RGBA", SIZE)
    d = ImageDraw.Draw(image)
    d.ellipse((4, 44, 62, 55), fill=(13, 17, 22, 90))
    # The dry dark under it, and what is spread there to lie on.
    d.polygon([(14, 50), (24, 12), (56, 16), (58, 50)], fill="#15110f")
    d.polygon([(18, 51), (22, 42), (55, 42), (57, 51)], fill="#4a3b22", outline=INK)
    for _ in range(70):
        x, y = r.randint(20, 54), r.randint(43, 50)
        d.line((x, y, x + r.randint(-3, 3), y), fill=r.choice(["#6d5a30", "#8a7440", "#5a4a28"]))
    # The slope: one course of branches over the next.
    for row in range(9):
        y = 12 + row * 4
        left, right = 23 - row * 2.2, 57 - row * 2.9
        for n in range(20):
            x = left + (right - left) * n / 19 + r.uniform(-1, 1)
            green = r.choice(["#24402a", "#31542f", "#3f6b37", "#547a3d", "#6a5a34"])
            d.line((x, y, x - r.randint(2, 5), y + r.randint(5, 8)), fill=INK, width=3)
            d.line((x, y - 1, x - r.randint(1, 4), y + r.randint(4, 6)), fill=green, width=2)
    for _ in range(26):
        t = r.random()
        x, y = 22 - t * 16 + r.uniform(0, 30), 13 + t * 32
        d.point((x, y), fill="#a7b85a")
    # The poles that hold it up.
    for x, y, u, v in ((56, 14, 60, 52), (24, 11, 58, 14), (24, 10, 20, 15)):
        d.line((x, y, u, v), fill=INK, width=4)
        d.line((x, y - 1, u, v - 1), fill="#82552d", width=2)
        d.point((x, y - 1), fill="#c9a564")
    if bright:
        px = image.load()
        for y in range(SIZE[1]):
            for x in range(SIZE[0]):
                p = px[x, y]
                if p[3] == 255:
                    px[x, y] = (*(min(255, int(c * 1.25)) for c in p[:3]), 255)
    return image


FRAMES = [lean_to]


def build():
    sheet = Image.new("RGBA", (SIZE[0] * 2, SIZE[1] * len(FRAMES)))
    for n, draw in enumerate(FRAMES):
        for k in range(2):
            sheet.paste(draw(k == 1), (k * SIZE[0], n * SIZE[1]))
    return {"surface/raised.png": sheet}
