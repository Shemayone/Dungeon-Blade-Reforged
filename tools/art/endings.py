"""The four ending pictures, one for each world after the story.

Run python3 tools/art/endings.py. Writes godot/art/endings/<key>.png, 240 by
80 physical pixels, drawn at twice that size on the ending screen. The inks
are the opening pictures' own, so the first picture and the last match.
"""

from pathlib import Path

from opening import Picture

OUT = Path(__file__).resolve().parents[2] / "godot" / "art" / "endings"
W, H = 240, 80


def sky(pic, bands):
    """Bands of sky from the top, each eased into the next with a row of
    checkerboard."""
    y = 0
    for i, (ink, height) in enumerate(bands):
        pic.shape(ink, 0, y, W - 1, y, W - 1, y + height, 0, y + height)
        if i + 1 < len(bands):
            nxt = bands[i + 1][0]
            for x in range(0, W, 2):
                pic.dot(nxt, x + (y % 2), y + height - 1)
        y += height


def moor(pic, top, ink, back_ink, seed=0):
    """Two banks of moor: a far one in back_ink, a near one in ink, from
    the line `top` down."""
    far = [(0, top - 6)]
    for x in range(0, W + 20, 20):
        far.append((x, top - 6 - ((x * 7 + seed) % 5)))
    far += [(W - 1, H - 1), (0, H - 1)]
    pic.shape(back_ink, *[c for p in far for c in p])
    near = [(0, top)]
    for x in range(0, W + 16, 16):
        near.append((x, top - ((x * 13 + seed) % 4)))
    near += [(W - 1, H - 1), (0, H - 1)]
    pic.shape(ink, *[c for p in near for c in p])


def barrow(pic, x, y, w, h, ink, rim):
    """A long mound seen from the side, with a lit rim on top."""
    pts = []
    for i in range(0, 17):
        t = i / 16
        pts.append((x + int(w * t), y - int(h * (1 - (2 * t - 1) ** 2))))
    pic.shape(ink, *[c for p in pts for c in p], x + w, y, x, y)
    pic.line(rim, *[c for p in pts[3:14] for c in p])


def stone(pic, x, y, h, ink, lit):
    pic.shape(ink, x, y, x + 1, y - h, x + 4, y - h - 1, x + 5, y)
    pic.line(lit, x + 1, y - h + 1, x + 1, y - 1)


def figure(pic, x, y, body, head, crown=None, gown=False):
    """A small standing figure, eight pixels tall, its feet at y."""
    if gown:
        pic.shape(body, x - 2, y, x, y - 6, x + 1, y - 6, x + 3, y)
    else:
        pic.shape(body, x - 1, y - 6, x + 2, y - 6, x + 2, y - 2, x - 1, y - 2)
        pic.line(body, x - 1, y - 2, x - 1, y)
        pic.line(body, x + 2, y - 2, x + 2, y)
    pic.shape(head, x, y - 9, x + 1, y - 9, x + 1, y - 7, x, y - 7)
    if crown:
        pic.dot(crown, x - 1, y - 10)
        pic.dot(crown, x + 2, y - 10)
        pic.line(crown, x, y - 10, x + 1, y - 10)


def stars(pic, ink, count, seed, below):
    for i in range(count):
        x = (i * 73 + seed * 31) % W
        y = (i * 37 + seed * 17) % below
        pic.dot(ink, x, y)


def quiet_moor():
    """Dawn over the moor: the sun up behind the barrows, the princess
    and the looter on the trail home, the camp's smoke going straight up."""
    pic = Picture(W, H, "v")
    sky(pic, [("V", 14), ("A", 12), ("d", 10), ("D", 8), ("G", 18), ("J", 18)])
    # The sun, half risen.
    for r, ink in ((14, "G"), (10, "J"), (7, "I")):
        pic.pen.ellipse((150 - r, 52 - r, 150 + r, 52 + r), fill="#" + {
            "G": "ffda79", "J": "fff1af", "I": "fcf7db"}[ink])
    moor(pic, 54, "t", "T", 3)
    for x, w, h in ((10, 40, 9), (64, 30, 6), (176, 50, 11)):
        barrow(pic, x, 54, w, h, "t", "a")
    for x in (118, 124, 131):
        stone(pic, x, 54, 6, "k", "B")
    # The trail, and the two on it.
    pic.shape("s", 96, 79, 104, 79, 116, 62, 112, 62)
    figure(pic, 110, 66, "s", "F")
    figure(pic, 115, 65, "4", "J", crown="G", gown=True)
    # The camp's smoke, far off and straight up.
    pic.shape("b", 214, 58, 222, 58, 220, 54, 216, 54)
    for i, y in enumerate(range(52, 30, -3)):
        pic.dot("3", 218 + (i % 2), y)
    return pic


def last_of_the_line():
    """Night over a town of stolen stone: a wall, lit windows, and on the
    hill above it a long barrow with a crown laid on it."""
    pic = Picture(W, H, "k")
    sky(pic, [("k", 20), ("v", 24), ("1", 36)])
    stars(pic, "3", 40, 2, 36)
    moor(pic, 58, "v", "1", 5)
    # The barrow on the hill, and the crown on it.
    barrow(pic, 24, 44, 60, 12, "v", "2")
    pic.shape("D", 50, 32, 51, 29, 53, 31, 55, 28, 57, 31, 59, 29, 60, 32)
    pic.line("G", 51, 32, 59, 32)
    # The town: a palisade, roofs, a tower, windows lit.
    for x in range(100, 238, 3):
        pic.shape("b", x, 66, x + 2, 66, x + 2, 58 - (x % 2), x + 1, 56 - (x % 2), x, 58)
    roofs = ((108, 52, 18), (130, 48, 22), (156, 54, 14), (176, 46, 26), (206, 52, 20))
    for x, y, w in roofs:
        pic.shape("V", x, 66, x, y + 5, x + w // 2, y, x + w, y + 5, x + w, 66)
        pic.line("A", x, y + 5, x + w // 2, y, x + w, y + 5)
        for wx in range(x + 3, x + w - 2, 6):
            pic.dot("D", wx, y + 9)
            pic.dot("G", wx, y + 10)
    pic.shape("1", 196, 66, 196, 34, 202, 30, 208, 34, 208, 66)
    pic.dot("G", 201, 40)
    pic.dot("G", 202, 40)
    pic.shape("b", 0, 66, W - 1, 66, W - 1, H - 1, 0, H - 1)
    # A road of torches out to the barrows.
    for i in range(6):
        pic.dot("p", 96 - i * 14, 70 + i * 2)
        pic.dot("D", 96 - i * 14, 69 + i * 2)
    return pic


def two_queens():
    """A red moon over the moor; two crowned figures on the hill, one in
    white and one in red; the dead below them bowed on the moor."""
    pic = Picture(W, H, "k")
    sky(pic, [("k", 18), ("w", 22), ("v", 40)])
    stars(pic, "A", 24, 5, 30)
    pic.pen.ellipse((156, 4, 200, 48), fill="#772033")
    pic.pen.ellipse((160, 8, 196, 44), fill="#b23330")
    pic.pen.ellipse((168, 14, 180, 26), fill="#772033")
    moor(pic, 60, "v", "w", 7)
    # The hill they stand on.
    barrow(pic, 84, 60, 72, 14, "k", "r")
    figure(pic, 114, 46, "4", "I", crown="G", gown=True)
    figure(pic, 124, 46, "R", "F", crown="G", gown=True)
    # The blood-bound, bowed: bent backs on the moor.
    for i, x in enumerate((20, 38, 56, 70, 164, 182, 200, 218)):
        y = 68 + (i % 3)
        pic.shape("r", x, y, x + 2, y - 4, x + 6, y - 5, x + 7, y)
        pic.dot("F", x + 7, y - 3)
    return pic


def new_serpent():
    """The moor at night, the barrows open, the dead walking out of them,
    and in the cloud above a coil and one red eye."""
    pic = Picture(W, H, "k")
    sky(pic, [("k", 24), ("v", 20), ("1", 36)])
    # The coil in the cloud.
    for r, ink in ((30, "v"), (24, "1"), (18, "v"), (12, "1")):
        pic.pen.arc((120 - r * 2, 2, 120 + r * 2, 2 + r * 2), 180, 360,
                    fill={"v": "#201931", "1": "#292b46"}[ink], width=3)
    pic.shape("r", 150, 18, 160, 15, 166, 18, 160, 21)
    pic.shape("p", 156, 17, 160, 16, 162, 18, 158, 19)
    pic.dot("J", 159, 17)
    moor(pic, 56, "v", "1", 11)
    # Open barrows, dark mouths, the dead coming out.
    for x, w, h in ((8, 44, 10), (90, 50, 12), (176, 52, 10)):
        barrow(pic, x, 56, w, h, "v", "2")
        mx = x + w // 2
        pic.shape("k", mx - 3, 56, mx - 3, 50, mx + 3, 50, mx + 3, 56)
    for i, x in enumerate((26, 34, 112, 118, 126, 198, 206, 60, 150)):
        y = 64 + (i * 5) % 12
        figure(pic, x, y, "B", "F")
        pic.dot("X", x, y - 8)
    return pic


SCENES = {
    "quiet_moor": quiet_moor,
    "last_of_the_line": last_of_the_line,
    "two_queens": two_queens,
    "new_serpent": new_serpent,
}


def build():
    return {f"endings/{key}.png": scene().image for key, scene in SCENES.items()}


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for rel, image in build().items():
        image.save(OUT.parent / rel)
        print(rel)
