"""What the builders of the sunk tombs left: the ways over a chasm, and the
traps that go on working. Drawn eight times the size and brought down, so
that a chain or a crack one pixel wide keeps its shade.

`spans.png` has four cells of 32 pixels: a way of stone that runs west to
east, one that runs north to south, and the same two of planks. What is not
the way is clear, so that the floors below show past it.

`engines.png` has nineteen: the groove of a swinging blade, the blade on its
way and the blade across; a plate, and the plate gone down; four turns of the
rolling stone; the stone face at rest and with its mouth open; the holes of
the grave fire, and two licks of the fire; a cracked floor; turf that was
laid back, and the steps under it; an arrow; the edge of a chasm.

    python3 tools/art/engines.py              # writes godot/art/obstacles
    python3 tools/art/engines.py --board X    # and a proof sheet at X
"""
import math
import random
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter

OUT = Path(__file__).resolve().parents[2] / "godot" / "art" / "obstacles"
S = 8
N = 32 * S

INK = (22, 19, 22)
STONE = [(58, 54, 58), (84, 79, 80), (112, 106, 102), (142, 135, 126)]
WOOD = [(52, 36, 24), (84, 58, 36), (116, 84, 52), (146, 110, 70)]
STEEL = [(60, 66, 76), (112, 122, 134), (176, 186, 194), (232, 238, 240)]


def cell():
    im = Image.new("RGBA", (N, N))
    return im, ImageDraw.Draw(im)


def px(*v):
    return [tuple(int(a * S) for a in p) for p in v]


def rough(im, seed, much=14):
    """A little unevenness, the same on every run."""
    rng = random.Random(seed)
    n = Image.new("L", (32, 32))
    n.putdata([128 + rng.randint(-much, much) for _ in range(1024)])
    n = n.resize((N, N), Image.NEAREST)
    r, g, b, a = im.split()
    r, g, b = (ImageChops.add(c, n, 1, -128) for c in (r, g, b))
    return Image.merge("RGBA", (r, g, b, a))


def small(im):
    out = im.resize((32, 32), Image.BOX)
    a = out.getchannel("A").point(lambda v: 0 if v < 40 else v)
    out.putalpha(a)
    return out


def span_stone():
    im, d = cell()
    # The underside of it, dark, then the slabs and a lit edge.
    d.rectangle([0, 22 * S, N, 26 * S], fill=INK + (255,))
    d.rectangle([0, 23 * S, N, 25 * S], fill=STONE[0] + (255,))
    d.rectangle([0, 6 * S, N, 22 * S], fill=INK + (255,))
    for x0, x1, tone in ((0, 10, 2), (11, 21, 1), (22, 32, 2)):
        d.rectangle([x0 * S, 7 * S, x1 * S - 1, 22 * S - 1], fill=STONE[tone] + (255,))
        d.rectangle([x0 * S, 7 * S, x1 * S - 1, 8.4 * S], fill=STONE[3] + (255,))
        d.rectangle([x0 * S, 20.6 * S, x1 * S - 1, 22 * S - 1], fill=STONE[0] + (255,))
    d.line(px((3, 12), (6, 15), (5, 19)), fill=STONE[0] + (255,), width=S)
    d.line(px((26, 9), (28, 13)), fill=STONE[0] + (255,), width=S)
    return rough(im, 1)


def span_wood():
    im, d = cell()
    for y in (8, 21):
        d.rectangle([0, y * S, N, (y + 3) * S], fill=INK + (255,))
        d.rectangle([0, (y + .6) * S, N, (y + 2.2) * S], fill=WOOD[1] + (255,))
    rng = random.Random(4)
    x = 0
    for n, wide in enumerate((5, 6, 5, 5, 6, 5)):
        off = rng.uniform(-1, 1)
        if n != 3:
            box = [(x + .4) * S, (6.6 + off) * S, (x + wide - .4) * S, (25 + off) * S]
            d.rectangle(box, fill=INK + (255,))
            box = [(x + 1) * S, (7.4 + off) * S, (x + wide - 1) * S, (24.2 + off) * S]
            d.rectangle(box, fill=WOOD[2 if n % 2 else 3] + (255,))
            d.line(px((x + wide / 2, 9 + off), (x + wide / 2, 22 + off)), fill=WOOD[1] + (255,), width=S // 2)
            for y in (9.4, 22.2):
                d.ellipse([(x + wide / 2 - .5) * S, y * S, (x + wide / 2 + .5) * S, (y + 1) * S], fill=INK + (255,))
        x += wide
    return rough(im, 2, 10)


def turned(im):
    """The same way seen running from north to south."""
    return im.rotate(90)


def groove():
    im, d = cell()
    d.rounded_rectangle([13.6 * S, 1 * S, 18.4 * S, 31 * S], S * 2, fill=INK + (230,))
    d.rounded_rectangle([14.8 * S, 2 * S, 17.2 * S, 30 * S], S, fill=STONE[0] + (255,))
    d.line(px((13.2, 3), (13.2, 29)), fill=STONE[3] + (190,), width=S // 2)
    return im


def blade(across):
    im = groove()
    # Its shadow goes before it.
    y = 16 if across else 5
    shade, sd = cell()
    sd.ellipse([5 * S, (y + 3) * S, 27 * S, (y + 13) * S], fill=(0, 0, 0, 120))
    im.alpha_composite(shade.filter(ImageFilter.GaussianBlur(S * 1.4)))
    d = ImageDraw.Draw(im)
    d.line(px((16, -2), (16, y - 2)), fill=INK + (255,), width=int(2.6 * S))
    d.line(px((16, -2), (16, y - 2)), fill=STEEL[1] + (255,), width=int(1.2 * S))

    def axe(grow, fill):
        top, low, half = y - 4 - grow, y + 7 + grow, 12 + grow
        arc = [(16 + half * math.sin(t), y + (low - y) * math.cos(t)) for t in [math.pi / 2 * k / 12 for k in range(-12, 13)]]
        d.polygon(px(*arc, (16 + 3 + grow, top), (16 - 3 - grow, top)), fill=fill + (255,))

    axe(1, INK)
    axe(0, STEEL[1])
    d.chord([4.6 * S, (y - 7) * S, 27.4 * S, (y + 7) * S], 12, 168, fill=STEEL[2] + (255,))
    d.arc([4.4 * S, (y - 7) * S, 27.6 * S, (y + 7) * S], 8, 172, fill=STEEL[3] + (255,), width=S)
    d.ellipse([14.6 * S, (y - 2.6) * S, 17.4 * S, (y + .2) * S], fill=INK + (255,))
    return im


def plate(down):
    im, d = cell()
    d.rectangle([5 * S, 5 * S, 27 * S, 27 * S], fill=INK + (255,))
    lift = 1.6 if down else 0
    tone = STONE[0] if down else STONE[2]
    d.rectangle([(6 + lift) * S, (6 + lift) * S, 26 * S, 26 * S], fill=tone + (255,))
    if not down:
        d.rectangle([6 * S, 6 * S, 26 * S, 7.2 * S], fill=STONE[3] + (255,))
        d.rectangle([6 * S, 6 * S, 7.2 * S, 26 * S], fill=STONE[3] + (255,))
        d.rectangle([6 * S, 24.6 * S, 26 * S, 26 * S], fill=STONE[1] + (255,))
    d.ellipse([12 * S, 12 * S, 20 * S, 20 * S], outline=STONE[0 if not down else 1] + (255,), width=S)
    return rough(im, 6)


def ball(turn):
    im = Image.new("RGBA", (N, N))
    shade, sd = cell()
    sd.ellipse([2 * S, 21 * S, 31 * S, 32 * S], fill=(0, 0, 0, 150))
    im.alpha_composite(shade.filter(ImageFilter.GaussianBlur(S)))
    d = ImageDraw.Draw(im)
    d.ellipse([1 * S, 0, 31 * S, 30 * S], fill=INK + (255,))
    for n in range(24):
        t = n / 23
        r = 14 * (1 - t * .8)
        x, y = 16 - 4.6 * t, 15 - 5 * t
        c = tuple(int(a + (b - a) * t) for a, b in zip(STONE[0], (156, 148, 138)))
        d.ellipse([(x - r) * S, (y - r) * S, (x + r) * S, (y + r) * S], fill=c + (255,))
    face, fd = cell()
    for a, r, w in ((.4, 6, 2.4), (2.2, 9, 3), (3.6, 5, 2), (4.9, 9.6, 2.6)):
        a += turn * math.pi / 2
        x, y = 16 + r * math.cos(a), 15 + r * math.sin(a)
        fd.ellipse([(x - w) * S, (y - w * .8) * S, (x + w) * S, (y + w * .8) * S], fill=(46, 42, 46, 150))
    a = turn * math.pi / 2
    fd.line(px((16 + 11 * math.cos(a), 15 + 11 * math.sin(a)), (16 + 3 * math.cos(a + 1), 15 + 3 * math.sin(a + 1)),
               (16 - 9 * math.cos(a + .4), 15 - 9 * math.sin(a + .4))), fill=(36, 32, 36, 220), width=S)
    im.alpha_composite(face)
    return rough(im, 10 + turn, 10)


def mask(loose):
    im, d = cell()
    d.ellipse([5 * S, 2 * S, 27 * S, 30 * S], fill=INK + (255,))
    d.ellipse([6.4 * S, 3.4 * S, 25.6 * S, 28.6 * S], fill=STONE[1] + (255,))
    d.ellipse([7.4 * S, 4 * S, 23 * S, 22 * S], fill=STONE[2] + (255,))
    for x in (11.6, 20.4):
        d.ellipse([(x - 2.6) * S, 10 * S, (x + 2.6) * S, 14 * S], fill=INK + (255,))
        d.arc([(x - 3.4) * S, 7.4 * S, (x + 3.4) * S, 14 * S], 190, 350, fill=STONE[3] + (255,), width=S)
    d.polygon(px((16, 11), (13.8, 17.6), (18.2, 17.6)), fill=STONE[3] + (255,))
    d.ellipse([11 * S, 18.6 * S, 21 * S, 27 * S], fill=INK + (255,))
    if loose:
        d.ellipse([13.4 * S, 20.4 * S, 18.6 * S, 25.4 * S], fill=STEEL[1] + (255,))
        d.ellipse([14.8 * S, 21.6 * S, 17.2 * S, 24.2 * S], fill=STEEL[3] + (255,))
    else:
        d.arc([11 * S, 18.6 * S, 21 * S, 27 * S], 0, 180, fill=STONE[3] + (255,), width=S)
    return rough(im, 14)


HOLES = [(x, y) for x in (7, 13, 19, 25) for y in (8, 16, 24)]


def vents(lick):
    im = Image.new("RGBA", (N, N))
    soot, sd = cell()
    for x, y in HOLES:
        sd.ellipse([(x - 3.6) * S, (y - 3) * S, (x + 3.6) * S, (y + 3) * S], fill=(16, 14, 20, 150))
    im.alpha_composite(soot.filter(ImageFilter.GaussianBlur(S)))
    d = ImageDraw.Draw(im)
    for x, y in HOLES:
        d.ellipse([(x - 1.4) * S, (y - 1.1) * S, (x + 1.4) * S, (y + 1.1) * S], fill=INK + (255,))
        d.arc([(x - 1.6) * S, (y - 1.3) * S, (x + 1.6) * S, (y + 1.5) * S], 20, 160, fill=STONE[2] + (255,), width=S // 2)
    if lick is None:
        return im
    rng = random.Random(30 + lick)
    glow, gd = cell()
    gd.ellipse([1 * S, 1 * S, 31 * S, 31 * S], fill=(60, 120, 230, 110))
    im.alpha_composite(glow.filter(ImageFilter.GaussianBlur(S * 3)))
    d = ImageDraw.Draw(im)
    for x, y in sorted(HOLES, key=lambda p: p[1]):
        tall = rng.uniform(8, 13)
        lean = rng.uniform(-2.4, 2.4)
        for grow, c in ((2.8, (44, 84, 200, 210)), (1.8, (96, 160, 240, 235)), (.9, (226, 244, 255, 255))):
            h = tall * (.5 + grow * .18)
            d.polygon(px((x - grow, y), (x + lean * .4 - grow * .5, y - h * .55), (x + lean, y - h),
                         (x + lean * .3 + grow * .7, y - h * .5), (x + grow, y)), fill=c)
    return im


def cracked():
    im, d = cell()
    lines = [((16, 0), (14, 7), (18, 13), (13, 19), (17, 26), (15, 32)), ((18, 13), (25, 11), (32, 14)),
             ((13, 19), (7, 17), (0, 21)), ((17, 26), (24, 25), (28, 32)), ((14, 7), (8, 6), (5, 0))]
    for pts in lines:
        d.line(px(*[(x + .8, y + .8) for x, y in pts]), fill=(190, 182, 170, 150), width=S)
        d.line(px(*pts), fill=INK + (255,), width=int(1.5 * S))
    return im


def turf(dug):
    im, d = cell()
    if not dug:
        # Sods cut and laid back, a little sunk: the seams wander, and only
        # here and there does the grass stand greener.
        rnd = random.Random(5)
        glow, gd = cell()
        gd.polygon(px((4, 7), (13, 4), (27, 6), (29, 17), (26, 27), (12, 29), (3, 24)), fill=(18, 26, 12, 96))
        for _ in range(16):
            x, y, r = rnd.uniform(6, 26), rnd.uniform(7, 26), rnd.uniform(1.4, 3.2)
            gd.ellipse([(x - r) * S, (y - r * .7) * S, (x + r) * S, (y + r * .7) * S], fill=(88, 120, 52, 70))
        im.alpha_composite(glow.filter(ImageFilter.GaussianBlur(S * .7)))
        d = ImageDraw.Draw(im)
        seams = [
            ((4, 8), (13, 5), (27, 7)), ((27, 7), (28.5, 17), (26, 27)), ((4, 8), (3.4, 17), (5, 25)),
            ((5, 25), (13, 28), (26, 27)), ((13, 5), (12, 13), (14, 18), (13, 28)), ((3.6, 16), (9, 17), (14, 16)),
            ((14, 18), (21, 16), (28, 18)), ((21, 6), (20, 12), (21, 16)),
        ]
        for seam in seams:
            for (ax, ay), (bx, by) in zip(seam, seam[1:]):
                n = 7
                for k in range(n):
                    if rnd.random() < .2:
                        continue
                    a, b = k / n, (k + 1) / n
                    j = rnd.uniform(-.5, .5)
                    d.line(px((ax + (bx - ax) * a, ay + (by - ay) * a + j), (ax + (bx - ax) * b, ay + (by - ay) * b + j)),
                           fill=(30, 30, 18, 215), width=int(1.1 * S))
        return im
    d.rectangle([2 * S, 1 * S, 30 * S, 31 * S], fill=(64, 46, 30, 255))
    d.rectangle([5 * S, 3 * S, 27 * S, 30 * S], fill=INK + (255,))
    for n in range(5):
        c = tuple(int(v * (1 - n * .19)) for v in STONE[2])
        y = 25 - n * 5
        d.rectangle([(6 + n * .7) * S, y * S, (26 - n * .7) * S, (y + 3.8) * S], fill=c + (255,))
        d.rectangle([(6 + n * .7) * S, y * S, (26 - n * .7) * S, (y + .9) * S], fill=tuple(min(255, v + 26) for v in c) + (255,))
    return rough(im, 21, 12)


def arrow():
    im, d = cell()
    d.line(px((4, 16), (25, 16)), fill=INK + (255,), width=int(2.6 * S))
    d.line(px((4, 16), (25, 16)), fill=WOOD[3] + (255,), width=int(1.2 * S))
    d.polygon(px((24, 12.6), (31, 16), (24, 19.4)), fill=INK + (255,))
    d.polygon(px((25, 14), (29.4, 16), (25, 18)), fill=STEEL[2] + (255,))
    for y in (13, 19):
        d.polygon(px((1, y), (8, y), (9.4, 16), (3.4, 16)), fill=(196, 188, 172, 255))
    return im


def lip():
    """The cut face under a northern edge: courses of stone going down into
    the dark."""
    im, d = cell()
    for y in range(32):
        a = int(255 * max(0, 1 - y / 26) ** .8)
        c = STONE[1] if (y // 5) % 2 == 0 else STONE[0]
        c = tuple(int(v * (1 - y / 40)) for v in c)
        d.rectangle([0, y * S, N, (y + 1) * S], fill=c + (a,))
        if y % 5 == 4:
            d.rectangle([0, y * S, N, (y + 1) * S], fill=INK + (a,))
    for y, xs in ((0, (9, 25)), (5, (1, 17)), (10, (9, 25)), (15, (1, 17))):
        for x in xs:
            d.rectangle([x * S, y * S, (x + 1) * S, (y + 4) * S], fill=INK + (int(255 * (1 - y / 26)),))
    return rough(im, 8, 8)


def main(args):
    stone, wood = small(span_stone()), small(span_wood())
    sheets = {
        "spans": [stone, turned(stone), wood, turned(wood)],
        "engines": [small(i) for i in (
            groove(), blade(False), blade(True), plate(False), plate(True),
            ball(0), ball(1), ball(2), ball(3), mask(False), mask(True),
            vents(None), vents(0), vents(1), cracked(), turf(False), turf(True), arrow(), lip())],
    }
    made = {}
    for name, cells in sheets.items():
        out = Image.new("RGBA", (32 * len(cells), 32))
        for n, one in enumerate(cells):
            out.paste(one, (32 * n, 0))
        made[name] = out
        if "--dry" not in args:
            out.save(OUT / f"{name}.png")
    if "--board" in args:
        proof = Image.new("RGBA", (32 * 10, 32 * 3), "#6a655f")
        proof.alpha_composite(made["spans"], (0, 0))
        proof.alpha_composite(made["engines"].crop((0, 0, 320, 32)), (0, 32))
        proof.alpha_composite(made["engines"].crop((320, 0, 608, 32)), (0, 64))
        proof.resize((1280, 384), Image.NEAREST).save(args[args.index("--board") + 1])


if __name__ == "__main__":
    main(sys.argv[1:])
