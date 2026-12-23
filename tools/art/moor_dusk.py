"""The moor in the new style: the drawings of moor.py and growth.py in the
colours of a low sun, brown black in the hollows and old gold on the rises,
and new turf laid in long strokes the way the wind lies.

`python3 tools/art/moor_dusk.py` writes godot/art/heroic/surface.
"""
from pathlib import Path
from random import Random

import numpy as np
from PIL import Image, ImageDraw

import growth
import moor

OUT = Path(__file__).resolve().parents[2] / "godot/art/heroic/surface"

moor.TURF[:] = ["#120f12", "#1c1817", "#28211b", "#352c20", "#433824", "#534628", "#65552d",
                "#7a6633", "#937a3c", "#ae9148", "#caab5b", "#e4c878"]
moor.STONE[:] = ["#0e0b0e", "#1c171b", "#2c2527", "#3e3533", "#53473f", "#6c5c4c", "#8a765c",
                 "#ac9470", "#ceb58a", "#eed8a8"]
moor.SOIL[:] = ["#150f10", "#241815", "#36231a", "#4c3120", "#684427", "#895d32", "#ae7d44"]
moor.WATER[:] = ["#090c13", "#0e141d", "#141e2a", "#1d2c38", "#2b3f48", "#475a5a", "#80816a", "#cbb27c"]
moor.FERN[:] = ["#1d110f", "#331a12", "#512817", "#743a1c", "#9b5122", "#c4722f"]
growth.LEAF[:] = ["#14110f", "#211c14", "#302819", "#43371f", "#5c4b27", "#7c6631", "#a68942"]
growth.RUST[:] = ["#1a0f0e", "#331812", "#552717", "#7c3b1b", "#a55422", "#cb7630", "#eba44c"]
growth.NEEDLE[:] = ["#0c0f12", "#12181a", "#1a2320", "#263026", "#36402c", "#4c5434", "#6d6d40"]
growth.BLACK[:] = ["#110f11", "#1b1817", "#27221c", "#352e22", "#483e2a", "#605233", "#7f6c40"]


def meadow():
    w, h = 640, 512
    r = Random(1982)
    broad, mid, fine = [moor.noise(r, (w, h), s) for s in (150, 46, 14)]
    n = np.array([[4.0 + 1.9 * broad(x, y) + .9 * mid(x, y) + .35 * fine(x, y) for x in range(w)] for y in range(h)])
    yy, xx = np.mgrid[0:h, 0:w]
    grid = np.array([[0, 2], [3, 1]])[yy % 2, xx % 2] / 4 - .4
    near = n + grid * .55                                  # flat washes, their edges broken up
    ink = np.array([growth.rgb(c) for c in moor.TURF], np.uint8)
    im = Image.fromarray(ink[np.clip(near.astype(int), 1, 7)])
    d = ImageDraw.Draw(im)

    def blade(x, y, long, tone):
        """One stroke of bent grass; what crosses an edge comes back in."""
        for ox in (-w, 0, w):
            for oy in (-h, 0, h):
                a, b = x + ox, y + oy
                if -20 < a < w + 20 and -12 < b < h + 12:
                    d.line((a, b, a + long, b - max(1, long // 4)), moor.TURF[tone])

    clumps = sorted((r.randrange(h), r.randrange(w)) for _ in range(1150))
    for y, x in clumps:
        tone = int(n[y, x])
        many = r.randrange(3, 8)
        blade(x - 2, y + 1, many + 4, max(0, tone - 2))
        for i in range(many):
            up = 2 if r.random() < .22 else 1
            blade(x + r.randint(-5, 5), y - r.randint(0, 3), r.randint(3, 8), min(9, max(1, tone + up)))
    for _ in range(34):
        x, y = r.randrange(18, w - 20), r.randrange(12, h - 12)
        pick = r.random()
        if pick < .4:
            moor.heather(d, r, x, y, r.randrange(4, 9), True)
        elif pick < .93:
            for _ in range(r.randrange(1, 4)):
                moor.rock(d, r, x + r.randint(-10, 11), y + r.randint(-4, 4), r.randint(5, 13), r.randint(4, 7), -1, False)
        else:                                              # a skull the frost has lifted
            for j, row in enumerate((".6776.", "677775", "607065", "566654", ".4543.")):
                for i, ch in enumerate(row):
                    if ch != ".":
                        d.point((x + i, y + j), moor.STONE[int(ch)])
            d.line((x - 1, y + 5, x + 6, y + 5), moor.TURF[1])
    return im


def path():
    """Trodden earth, eight tiles that follow on from each other both ways."""
    w, h = 128, 64
    r = Random(77)
    broad, fine = [moor.noise(r, (w, h), k) for k in (30, 7)]
    im = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(im)
    for y in range(h):
        for x in range(w):
            d.point((x, y), moor.SOIL[max(1, min(4, int(2.9 + broad(x, y) + .7 * fine(x, y) + r.uniform(-.3, .3))))])
    for _ in range(70):
        x, y, n = r.randrange(2, w - 8), r.randrange(2, h - 3), r.randrange(1, 5)
        d.line((x, y, x + n, y), moor.SOIL[r.choice([1, 5])])
    for _ in range(12):
        moor.rock(d, r, r.randrange(8, w - 8), r.randrange(8, h - 3), r.randint(4, 8), r.randint(3, 5), -1, False)
    return im


def tint(picture):
    """What moor.py draws in fixed colours: heather, dark as wine."""
    wine = {"#583a48": "#2e161b", "#885464": "#5a2529", "#bb7c80": "#8d4038"}
    a = np.array(picture)
    for old, new in wine.items():
        a[(a[..., :3] == growth.rgb(old)).all(-1), :3] = growth.rgb(new)
    return Image.fromarray(a)


def features():
    """The strip of small things: its greens turned to dry grass, all but
    the signpost and the fires, frames 11 to 13."""
    a = np.array(Image.open(OUT.parents[1] / "surface/features.png").convert("RGBA")).astype(int)
    red, green, blue = a[..., 0], a[..., 1], a[..., 2]
    dry = (green > red) & (green > blue)
    dry[:, 11 * 32:14 * 32] = False
    a[..., 0] = np.where(dry, green * 1.02, red)
    a[..., 1] = np.where(dry, green * .80, green)
    a[..., 2] = np.where(dry, green * .42, blue)
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8))


if __name__ == "__main__":
    moor.meadow = meadow
    OUT.mkdir(parents=True, exist_ok=True)
    extra = {"surface/growth.png": growth.growth(), "surface/path.png": path(), "surface/features.png": features()}
    for name, picture in {**moor.build(), **extra}.items():
        tint(picture).save(OUT / Path(name).name)
