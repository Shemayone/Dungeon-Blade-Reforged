"""The old way over the marsh: split logs laid side by side on two long
poles, trodden grey, some of them loose or gone.

surface/boards.png  48 by 48 a frame, the tile in the middle of it, since
                    the ends reach over. Across: which sides it goes on to,
                    north 1, east 2, south 4, west 8, added up. Down: four
                    looks, the last with a log missing.

Rebuild with `ONLY=boards python3 tools/art/build.py --extra`.
"""

import math
import random

from PIL import Image, ImageDraw

SIDE, ROOM, FINE = 48, 8, 4
INK = (26, 21, 18, 255)
WOOD = [(112, 97, 78), (100, 87, 71), (123, 109, 88), (91, 81, 69), (108, 101, 87)]
MOSS = (92, 106, 60)
ENDS = {1: (16, 0), 2: (32, 16), 4: (16, 32), 8: (0, 16)}


def legs(mask):
    """The straight pieces the way is made of on a tile."""
    on = [ENDS[b] for b in ENDS if mask & b]
    if len(on) == 2:
        return [(on[0], on[1])]
    if len(on) < 2:
        a = on[0] if on else (0, 16)
        return [(a, (32 - a[0], 32 - a[1]) if not on else
                 (16 + (16 - a[0]) * .5, 16 + (16 - a[1]) * .5))]
    if len(on) == 3:
        across = [(a, b) for a in on for b in on if a < b and (a[0] == b[0] or a[1] == b[1])]
        rest = [a for a in on if a not in across[0]]
        return [(rest[0], (16, 16)), across[0]]
    return [((16, 0), (16, 32)), ((0, 16), (32, 16))]


def tile(mask, look):
    rng = random.Random(mask * 31 + look * 977)
    im = Image.new("RGBA", (SIDE * FINE, SIDE * FINE))
    d = ImageDraw.Draw(im)

    def bar(x, y, dx, dy, half, thick, fill):
        """A piece of wood round a place, along a way."""
        px, py = -dy, dx
        at = [(x + dx * s * half + px * t * thick, y + dy * s * half + py * t * thick)
              for s, t in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        d.polygon([((a + ROOM) * FINE, (b + ROOM) * FINE) for a, b in at], fill=fill)

    for a, b in legs(mask):
        long = math.dist(a, b)
        dx, dy = (b[0] - a[0]) / long, (b[1] - a[1]) / long
        mid = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
        # What it stands in is darker under it.
        bar(mid[0], mid[1] + 2, dx, dy, long / 2 + 1, 11.5, (12, 18, 20, 105))
        for side in (-7, 7):
            bar(mid[0] - dy * side, mid[1] + dx * side, dx, dy, long / 2 + 1, 1.3, INK)
        n = max(2, round(long / 4.6))
        lost = rng.randrange(1, n) if look == 3 and n > 2 else -1
        for k in range(n + 1):
            if k == lost:
                continue
            edge = k in (0, n)
            x, y = a[0] + dx * long * k / n, a[1] + dy * long * k / n
            half = 10.5 if edge else rng.uniform(9, 12)
            # On the edge of a tile half of it belongs to the next one.
            skew = 0 if edge else rng.uniform(-.09, .09)
            wood = WOOD[0] if edge else rng.choice(WOOD)
            ax, ay = -dy + dx * skew, dx + dy * skew
            bar(x, y, ax, ay, half + .5, 2.5, INK)
            bar(x, y, ax, ay, half, 1.75, wood + (255,))
            lit = tuple(min(255, c + 24) for c in wood) + (255,)
            up = -1 if ax > 0 else 1
            bar(x + ay * .9 * up * -1, y - ax * .9 * up * -1, ax, ay, half - .8, .55, lit)
            if not edge and rng.random() < .22:
                s = rng.choice((-1, 1)) * half * .7
                bar(x + ax * s, y + ay * s, ax, ay, 1.4, 1.2, MOSS + (255,))
    small = im.resize((SIDE, SIDE), Image.BOX)
    return small


def build():
    sheet = Image.new("RGBA", (SIDE * 16, SIDE * 4))
    for mask in range(16):
        for look in range(4):
            sheet.paste(tile(mask, look), (SIDE * mask, SIDE * look))
    return {"surface/boards.png": sheet}
