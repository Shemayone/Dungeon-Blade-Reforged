"""Finished palisade and timber props in the new style.

    python3 tools/art/camp_timber.py

Six 64-pixel frames for Art::camp_thing. The log colours and the width of
a stake follow the work in progress in camp_ground.py.
"""

import math

from camp_life import shadow
from village_art import Art, BLUE, INK, IRON, LINEN, ROOT, STONE, WOOD, strip


def post(a, x, top, bottom, r, pointed=False):
    """A peeled trunk with a split side and either a cut end or a point."""
    shoulder = top + (r + 4 if pointed else 0)
    a.box(x - r, shoulder, 2 * r + 1, bottom - shoulder + 1, WOOD[4], INK)
    for dx in range(1 - r, r):
        value = 5 - round(4 * ((dx + r * .38) / (r * 1.4)) ** 2)
        a.line(x + dx, shoulder + 1, x + dx, bottom - 1, c=WOOD[value])
        if dx == 2 - r:
            a.line(x + dx, shoulder + 1, x + dx, bottom - 4, c=WOOD[7])
        y = a.r.randint(shoulder + 1, bottom - 5)
        a.line(x + dx, y, x + dx, min(y + a.r.randint(3, 13), bottom - 1),
               c=WOOD[value + a.r.choice((-1, 1))])
    if bottom - shoulder >= 30:
        y = a.r.randrange(shoulder + 6, bottom - 4)
        a.line(x, y - 4, x + 1, y + 3, c=WOOD[3])
        a.oval(x, y, 1, 2, WOOD[3], WOOD[4])
        a.dot(x, y, INK)
    if pointed:
        tip = x + a.r.choice((-1, 0, 1))
        a.poly([(x - r, shoulder), (tip, top), (x + r, shoulder),
                (x - 1, shoulder + 2)], WOOD[6], INK)
        a.poly([(x - r + 1, shoulder), (tip, top + 2), (x - 1, shoulder + 1)], WOOD[8])
        a.line(tip, top + 3, x + r - 1, shoulder, c=WOOD[4])
    else:
        a.oval(x, top, r, 2, WOOD[8], INK)
        a.line(x - 1, top, x + 1, top, c=WOOD[5])


def rail(a, start, end, y):
    """Timber with a strip of light along its worn upper edge."""
    a.box(start, y, end - start + 1, 8, WOOD[3], INK)
    a.box(start + 1, y + 1, end - start - 1, 4, WOOD[5])
    a.line(start + 1, y + 1, end - 1, y + 1, c=WOOD[8])
    a.line(start + 4, y + 3, start + 15, y + 3, c=WOOD[6])
    a.line(end - 17, y + 4, end - 7, y + 4, c=WOOD[3])


def binding(a, x, y):
    for i in range(-3, 4, 3):
        a.line(x + i - 1, y + 8, x + i + 1, y - 1, c=INK, t=3)
        a.line(x + i - 1, y + 7, x + i + 1, y, c=LINEN[4], t=2)
        a.line(x + i + 1, y, x + i, y + 3, c=LINEN[6])


def palisade(corner=False):
    a = Art(64, 64, 12 if corner else 16)
    a.box(0, 48, 64, 14, (14, 10, 18, 110))
    posts = (5, 16, 26, 37, 48, 59)
    for x, y in zip(posts, (11, 6, 9, 13, 7, 10)):
        post(a, x, y, 57 + a.r.randrange(3), 5, True)
    rail(a, -2, 65, 34)
    for x in posts:
        a.oval(x, 38, 1, 1, IRON[4], INK)
        a.dot(x, 37, IRON[6])
    if corner:
        post(a, 32, 1, 63, 9, True)
        for y in (22, 38):
            a.box(22, y, 21, 6, IRON[3], INK)
            a.line(23, y + 1, 41, y + 1, c=IRON[5])
            for x in (26, 37):
                a.dot(x, y + 3, IRON[7])
    else:
        for x in (16, 48):
            binding(a, x, 34)
    return a


def palisade_down():
    """Each point overlaps the trunk behind it. The sequence repeats at 64."""
    a = Art(64, 64, 5)
    a.box(28, 0, 24, 64, (14, 10, 18, 95))
    for x, top in ((32, -15), (33, 1), (31, 16), (32, 34), (32, 49)):
        post(a, x, top, top + 26, 9, True)
    return a


def bench():
    """Trestle feet and the forgotten pewter cup."""
    a = Art(64, 64, 40)
    shadow(a, 34, 54, 28, 5)
    for x in (15, 48):
        for dx in (-5, 5):
            a.line(x, 42, x + dx, 55, c=INK, t=7)
            a.line(x, 43, x + dx, 55, c=WOOD[4], t=5)
            a.line(x - 1, 43, x + dx - 1, 54, c=WOOD[7])
    rail(a, 4, 59, 38)
    a.poly([(4, 38), (8, 32), (55, 32), (59, 38)], WOOD[6], INK)
    a.line(8, 33, 55, 33, c=WOOD[8])
    a.line(29, 35, 44, 35, c=WOOD[4])
    for x in (14, 49):
        a.oval(x, 42, 1, 1, IRON[5], INK)
    a.oval(22, 31, 4, 3, None, IRON[5])
    a.box(14, 26, 9, 11, IRON[4], INK)
    a.line(16, 28, 16, 34, c=IRON[7])
    a.oval(18, 26, 4, 2, IRON[2], IRON[6])
    return a


def hitch():
    """A looped halter over a trough."""
    a = Art(64, 64, 2)
    shadow(a, 32, 57, 30, 5)
    for x in (10, 53):
        post(a, x, 19, 58, 4)
    rail(a, 1, 62, 25)
    for x in (10, 53):
        binding(a, x, 25)
    a.line(21, 31, 21, 37, c=INK, t=4)
    a.line(21, 29, 21, 37, c=LINEN[5], t=2)
    a.pen.arc((20, 27, 38, 46), 0, 180, INK, 4)
    a.pen.arc((21, 28, 37, 45), 0, 180, LINEN[5], 2)
    a.line(37, 28, 40, 35, 39, 41, c=INK, t=4)
    a.line(37, 28, 40, 35, 39, 41, c=LINEN[4], t=2)
    binding(a, 35, 25)
    a.box(16, 47, 32, 12, WOOD[4], INK)
    a.box(17, 48, 30, 4, BLUE[3])
    a.line(20, 50, 29, 50, c=BLUE[7])
    a.line(37, 49, 40, 49, c=BLUE[6])
    a.line(17, 52, 46, 52, c=WOOD[7])
    for x in (19, 42):
        a.box(x, 52, 3, 7, IRON[4], INK)
        a.dot(x + 1, 54, IRON[7])
    return a


def well():
    """Stone curb, oak windlass and the bucket on its rope."""
    def rim(i, w, h):
        t = i * math.tau / 14
        return round(32 + w * math.cos(t)), round(41 + h * math.sin(t))

    a = Art(64, 64, 12)
    shadow(a, 33, 55, 29, 7)
    for x in (10, 53):
        post(a, x, 8, 49, 4)
    rail(a, 3, 60, 4)
    for x in (10, 53):
        a.oval(x, 8, 1, 1, IRON[5], INK)
    a.oval(32, 50, 25, 10, STONE[2], INK)
    a.box(7, 40, 51, 11, STONE[2])
    for row in (0, 1):
        for i in range(6):
            t = (i + .5) * math.pi / 6
            x, y = 32 + 22 * math.cos(t), 44 + 4 * row + 8 * math.sin(t)
            a.oval(x, y, 6 * math.sin(t) + 1, 3, STONE[3 + (i + row) % 2], STONE[1])
    a.oval(32, 41, 25, 10, STONE[1], INK)
    a.oval(32, 42, 16, 6, BLUE[1])
    a.line(22, 44, 29, 44, c=BLUE[5])
    a.line(37, 45, 40, 45, c=BLUE[3])
    for i in range(14):
        stones = [rim(i, 25, 10), rim(i + 1, 25, 10), rim(i + 1, 17, 6), rim(i, 17, 6)]
        a.poly(stones, STONE[5 + i % 2], INK)
        a.pen.line(stones[:2], STONE[7] if i > 6 else STONE[2])
    rail(a, 4, 61, 15)
    a.box(58, 17, 4, 12, IRON[4], INK)
    a.box(55, 25, 9, 4, WOOD[7], INK)
    binding(a, 32, 15)
    a.line(32, 22, 32, 32, c=LINEN[5], t=2)
    a.pen.arc((25, 25, 39, 40), 180, 360, IRON[6], 2)
    a.poly([(24, 32), (40, 32), (38, 43), (26, 43)], WOOD[4], INK)
    a.line(27, 33, 28, 41, c=WOOD[7], t=2)
    for y in (34, 40):
        a.line(26, y, 38, y, c=IRON[5])
    return a


def build():
    return strip([palisade(), palisade_down(), palisade(True), bench(), well(), hitch()])


if __name__ == "__main__":
    build().save(ROOT / "godot/art/heroic/timber.png")
