"""Dungeon Blade's desktop icon, boot image and five-second lich animation.

Run python3 tools/art/startup.py from the repository root. See godot/art/ART.md
for the Godot icon credit and the atlas layout.
"""

from math import pi, sin
from pathlib import Path
from random import Random

from PIL import Image, ImageChops, ImageColor, ImageDraw, ImageFilter

ink = "#110e1c"
gold = ["#552034", "#963b24", "#dc7026", "#ffb443", "#ffdc78", "#fff6c1"]
bone = ["#39283a", "#6a4850", "#997469", "#c59b79", "#edc998", "#fff3ce"]
steel = ["#24233e", "#424a6d", "#7984a6", "#a8bbd1", "#d8eded", "#ffffee"]
red = ["#480e26", "#8d1330", "#c72335", "#f14036", "#ff8244", "#ffe597"]
aqua = ["#082132", "#0f3e4b", "#146975", "#18bfaf", "#6bffde", "#edfff6"]


def blank(n=64):
    return Image.new("RGBA", (n, n))


def edge(im, n=1):
    out = Image.new("RGBA", im.size, ink)
    out.putalpha(im.getchannel("A").filter(ImageFilter.MaxFilter(2 * n + 1)))
    out.alpha_composite(im)
    return out


def gem(d, x, y, w, h, pal=red):
    a, b, c, e, f, g = pal
    d.polygon([(x, y - h), (x + w, y), (x, y + h), (x - w, y)], a)
    d.polygon([(x, y - h + 1), (x + w - 1, y), (x, y + h - 1), (x - w + 1, y)], c)
    d.polygon([(x, y - h + 1), (x + w - 1, y), (x - w + 1, y)], e)
    d.line([(x - w + 1, y), (x, y - h + 1)], f)
    d.point((x - 1, y - 1), g)
    d.line([(x + w - 1, y), (x, y + h - 1)], b)


def crown(d):
    def p(i, *pts):
        d.polygon(pts, gold[i])

    p(
        1,
        (7, 8),
        (18, 15),
        (16, 5),
        (25, 13),
        (31, 1),
        (38, 13),
        (47, 5),
        (45, 15),
        (56, 8),
        (50, 26),
        (31, 32),
        (13, 26),
    )
    for sign in (-1, 1):

        def side(i, *pts, sign=sign):
            p(i, *[(31 + (x - 31) * sign, y) for x, y in pts])

        side(3, (31, 3), (31, 21), (14, 24), (7, 8), (19, 18), (16, 5), (25, 15))
        side(2, (16, 5), (25, 15), (20, 19))
        side(5, (7, 8), (14, 20), (11, 18))
        side(4, (31, 2), (31, 18), (22, 20))
        side(5, (16, 5), (21, 15), (19, 13))
        side(2, (12, 21), (31, 16), (31, 27), (14, 25))
        side(4, (13, 21), (31, 17), (31, 19), (13, 23))
        side(5, (13, 21), (31, 17), (14, 22))
        side(3, (15, 25), (31, 23), (31, 26))
        gem(d, 31 + sign * 13, 21, 2, 3)
    gem(d, 31, 20, 8, 11, gold)
    gem(d, 31, 20, 5, 8)


def skull():
    im = blank()
    d = ImageDraw.Draw(im)

    def p(i, *pts):
        d.polygon(pts, bone[i])

    p(
        1,
        (11, 22),
        (19, 12),
        (37, 10),
        (50, 19),
        (53, 30),
        (50, 40),
        (52, 46),
        (43, 50),
        (40, 59),
        (31, 61),
        (21, 58),
        (19, 50),
        (11, 46),
        (13, 39),
        (10, 34),
    )
    p(
        3,
        (11, 22),
        (19, 12),
        (37, 10),
        (46, 18),
        (48, 33),
        (46, 42),
        (49, 45),
        (40, 48),
        (37, 55),
        (26, 58),
        (20, 49),
        (12, 45),
        (15, 39),
        (11, 34),
    )
    p(4, (13, 21), (21, 13), (36, 12), (43, 18), (40, 31), (29, 48), (18, 42), (14, 33))
    p(5, (13, 24), (19, 16), (29, 13), (26, 27), (14, 32))
    for side in (-1, 1):

        def part(c, *pts, side=side):
            d.polygon([(31 + side * (x - 31), y) for x, y in pts], c)

        part(bone[0], (11, 28), (20, 24), (30, 33), (28, 42), (22, 45), (14, 39))
        part(ink, (13, 31), (19, 30), (29, 35), (26, 41), (20, 42), (15, 38))
        part(aqua[2], (16, 33), (28, 36), (24, 40), (20, 39))
        part(aqua[4], (16, 33), (27, 36), (23, 38), (20, 37))
        part(aqua[5], (19, 34), (25, 36), (21, 36))
        part(bone[5 if side == -1 else 3], (13, 26), (30, 32), (28, 35), (20, 30), (12, 29))
        part(bone[4 if side == -1 else 2], (14, 40), (23, 45), (29, 44), (25, 51), (19, 47), (12, 45))
        part(bone[5 if side == -1 else 4], (12, 44), (16, 42), (21, 46))
        part(bone[2], (31, 39), (26, 46), (25, 50), (31, 47))
        part(ink, (31, 40), (27, 46), (28, 48), (31, 46))
        part(bone[0], (21, 48), (25, 51), (31, 50), (31, 59), (21, 55))
        for i in range(3):
            x = 31 - side * (2 + i * 4)
            d.line([(x, 50 - i), (x, 56 - i * 2)], bone[4 if side == -1 else 3], 3)
            d.line([(x - 1, 50 - i), (x - 1, 54 - i * 2)], bone[5 if side == -1 else 4])
    crown(d)
    return edge(im, 2)


def ease(a, b, t):
    v = max(0, min(1, (t - a) / (b - a)))
    return v * v * (3 - 2 * v)


def mix(a, b, t):
    return round(a + (b - a) * t)


def tint(a, b, t):
    return tuple(mix(x, y, t) for x, y in zip(ImageColor.getrgb(a), ImageColor.getrgb(b)))


def caption():
    # Letterpress capitals on the same pixel grid as the animated mark.
    im = blank(160)
    d = ImageDraw.Draw(im)
    letters = {
        "G": ("011110", "110011", "110000", "110111", "110011", "110011", "011110"),
        "O": ("011110", "110011", "110011", "110011", "110011", "110011", "011110"),
        "D": ("111110", "110011", "110011", "110011", "110011", "110011", "111110"),
        "T": ("111111", "001100", "001100", "001100", "001100", "001100", "001100"),
    }
    for i, letter in enumerate("GODOT"):
        for y, row in enumerate(letters[letter]):
            for x, bit in enumerate(row):
                if bit == "1":
                    left = 29 + 21 * i + x * 3
                    top = 107 + y * 3
                    d.rectangle(
                        (left, top, left + 2, top + 2),
                        ["#fffffc", "#fffffc", "#fffffc", "#ecf6ff", "#deecff", "#ccdaef", "#adbbd4"][y],
                    )
    # Small inscription and two lozenges.
    glyphs = [
        "10001 11011 10101 10001 10001 10001 10001",
        "01110 10001 10001 11111 10001 10001 10001",
        "11110 10001 10001 10001 10001 10001 11110",
        "11111 10000 10000 11110 10000 10000 11111",
        "111 010 010 010 010 010 111",
        "10001 11001 11001 10101 10011 10011 10001",
    ]
    for left, glyph in zip((55, 63, 71, 79, 91, 97), glyphs):
        for y, row in enumerate(glyph.split()):
            for x, bit in enumerate(row):
                if bit == "1":
                    d.line((left + x, 92 + y, left + x + 1, 92 + y), gold[4])
    for s in (-1, 1):
        d.line((79 + 30 * s, 95, 79 + 49 * s, 95), gold[2])
        gem(d, 79 + 48 * s, 95, 3, 3, gold)
    return im


def mask(t):
    # The tips, temples, cheeks and chin move along matching contours.
    start = [
        (31, 13),
        (28, 13),
        (25, 7),
        (18, 9),
        (18, 15),
        (14, 18),
        (9, 15),
        (4, 22),
        (8, 28),
        (8, 35),
        (8, 42),
        (8, 48),
        (10, 52),
        (13, 55),
        (17, 57),
        (24, 58),
        (31, 58),
    ]
    end = [
        (31, 2),
        (27, 9),
        (25, 14),
        (16, 5),
        (18, 14),
        (15, 14),
        (7, 8),
        (10, 18),
        (11, 27),
        (11, 35),
        (13, 40),
        (11, 46),
        (19, 50),
        (20, 54),
        (21, 58),
        (26, 60),
        (31, 61),
    ]
    a = ease(0.7, 2.4, t)
    if a == 1:
        return skull()
    im = blank()
    d = ImageDraw.Draw(im)
    half = [(mix(x, u, a), mix(y, v, a)) for (x, y), (u, v) in zip(start, end)]
    outline = half + [(62 - x, y) for x, y in reversed(half)]
    line = tint("#ffffff", ink, ease(0.8, 1.9, t))
    d.polygon(outline, tint("#478cbf", bone[4], a))
    d.line(outline, line, 2, joint="curve")
    if a > 0:
        rim = [(x, mix(y, 21, a)) for x, y in half[:9]]
        top = half[:9] + rim[::-1]
        for s in (-1, 1):
            d.polygon([(31 + (x - 31) * s, y) for x, y in top], tint("#478cbf", gold[3], a))
        d.line(outline, line, 2, joint="curve")
    for s in (-1, 1):
        x = 31 + 12 * s
        r = mix(5, 8, a)
        y = mix(34, 36, a)
        d.ellipse((x - r, y - 5, x + r, y + 5), fill=line)
        d.ellipse((x - r + 2, y - 3, x + r - 2, y + 3), fill=tint("#414044", ink, a))
        if a > 0.25:
            d.polygon([(x - 5 * s, y + 1), (x + 6 * s, y - 3), (x + 1 * s, y + 2)], tint(ink, aqua[4], a))
        mouth = [(8, 41), (17, 42), (18, 46), (27, 47), (28, 43), (31, 43)]
        teeth = [(11, 45), (21, 48), (22, 55), (28, 55), (29, 51), (31, 51)]
        d.line(
            [(31 + (mix(x, u, a) - 31) * s, mix(y, v, a)) for (x, y), (u, v) in zip(mouth, teeth)], line, 2
        )
    d.rounded_rectangle((30, 33 + round(8 * a), 32, 39 + round(7 * a)), 1, fill=line)
    # Bring in the facets of the crown and bone as their contours settle.
    return Image.blend(im, skull(), ease(1.48, 2.27, t))


def robes(t):
    im = blank(160)
    d = ImageDraw.Draw(im)
    sway = round(2 * sin(t * 4))
    # High collar, tattered mantle and gold piping, reflected around the spine.
    for sign in (-1, 1):

        def points(pts, sign=sign):
            return [(80 + sign * x, y) for x, y in pts]

        def p(col, *pts):
            d.polygon(points(pts), col)

        def stroke(col, *pts):
            d.line(points(pts), col)

        p(
            ink,
            (0, 55),
            (17, 58),
            (30, 45),
            (54, 36),
            (47, 58),
            (62, 69),
            (69, 101),
            (65, 99),
            (72 + sway, 127),
            (58, 112),
            (63, 136),
            (48, 123),
            (51, 145 + sway),
            (35, 132),
            (31, 148),
            (20, 139),
            (10, 155),
            (0, 148),
        )
        p(aqua[1], (13, 60), (30, 45), (54, 36), (41, 59), (26, 76))
        p(aqua[2], (17, 58), (31, 45), (54, 36), (38, 45), (29, 57))
        stroke(aqua[3], (30, 46), (38, 42), (48, 39))
        p(
            aqua[0],
            (15, 77),
            (47, 57),
            (61, 70),
            (69, 101),
            (64, 97),
            (69 + sway, 121),
            (50, 100),
            (54, 126),
            (32, 103),
            (31, 133),
        )
        p(aqua[1], (31, 74), (49, 60), (59, 68), (65, 89), (58, 80), (61, 97), (46, 76))
        p(aqua[2], (40, 67), (48, 60), (58, 66), (62, 76), (52, 68))
        p(aqua[1], (46, 87), (58, 99), (63, 112), (56, 106))
        p(aqua[0], (5, 76), (30, 64), (21, 102), (16, 140), (8, 121))
        p(aqua[1], (10, 83), (26, 71), (15, 93), (19, 104))
        p(aqua[1], (23, 110), (34, 125), (43, 137 + sway), (34, 124), (32, 117))
        # Bronze gorget and the two shoulder clasps.
        p(gold[1], (3, 76), (45, 56), (52, 60), (32, 75), (7, 85))
        p(gold[3], (9, 75), (45, 56), (49, 58), (28, 72), (10, 80))
        stroke(gold[5], (13, 74), (35, 62), (46, 57))
        stroke(gold[2], (9, 83), (35, 72), (49, 62))
        x = 80 + sign * 40
        gem(d, x, 67, 9, 10, gold)
        gem(d, x, 67, 6, 7, red)
        # Hanging chain.
        for i in range(10):
            x = 80 + sign * (7 + 3 * i)
            y = 88 - round(14 * (i / 10) ** 2)
            d.rectangle((x - 1, y, x + 1, y + 1), gold[1])
            d.point((x, y), gold[4])
    return im


def hands():
    im = blank(160)
    d = ImageDraw.Draw(im)
    # A two-handed blade resting point down.
    d.rectangle((76, 77, 84, 108), ink)
    d.rectangle((78, 77, 82, 108), red[1])
    for y in range(78, 105, 4):
        d.line((78, y, 82, y + 2), gold[2])
    gem(d, 80, 80, 7, 8, gold)
    gem(d, 80, 80, 4, 5)
    for s in (-1, 1):

        def p(col, *pts, s=s):
            d.polygon([(80 + s * x, y) for x, y in pts], col)

        p(steel[0], (0, 104), (9, 104), (7, 140), (0, 158))
        p(steel[2 if s == 1 else 4], (0, 105), (7, 105), (5, 141), (0, 156))
        p(steel[1 if s == 1 else 3], (0, 111), (5, 112), (3, 141), (0, 151))
        p(aqua[2], (0, 113), (1, 117), (0, 144))
        p(gold[1], (0, 100), (15, 103), (26, 99), (23, 106), (0, 111))
        p(gold[3], (0, 102), (17, 103), (26, 99), (19, 106), (0, 108))
        p(gold[5], (5, 102), (17, 103), (26, 99), (20, 103), (15, 104))
        # Sleeves and articulated fingers grip the hilt above the guard.
        y = 86 if s == -1 else 95
        p(
            ink,
            (44, 76),
            (38, y - 4),
            (22, y - 5),
            (7, y - 4),
            (7, y + 6),
            (28, y + 15),
            (46, 120),
            (54, 96),
        )
        p(aqua[1], (47, 85), (33, y + 12), (46, 113), (51, 96), (43, 100))
        p(aqua[2], (50, 91), (40, y + 14), (49, 98))
        p(gold[0], (30, y - 6), (35, y - 3), (28, y + 14), (21, y + 9))
        p(gold[3], (29, y - 6), (32, y - 4), (25, y + 11), (22, y + 9))
        p(bone[1], (24, y - 1), (21, y + 6), (8, y + 4), (7, y - 4))
        for i in range(3):
            h = y - 4 + 3 * i
            j = 8 + i
            p(bone[3], (24 - i, h + 2), (j, h + 2), (j, h), (23 - i, h))
            p(bone[5], (23 - i, h), (j, h), (j, h + 1))
            p(bone[2], (j - 1, h), (2, h - 1), (-3 + i, h + 1), (-3 + i, h + 3), (j - 1, h + 1))
            p(bone[4], (j - 1, h), (2, h - 1), (0, h), (4, h + 1), (j - 1, h + 1))
            p(bone[5], (-2 + i, h + 1), (1, h), (1, h + 1), (-2 + i, h + 2))
        p(bone[4], (20, y - 3), (12, y - 7), (5, y - 7), (8, y - 5), (14, y - 4))
        p(bone[5], (14, y - 7), (8, y - 8), (5, y - 7))
    gem(d, 80, 106, 9, 9, gold)
    gem(d, 80, 106, 6, 6)
    return im


def frame(n, words):
    t = n / 20
    scene = Image.new("RGB", (160, 160))
    # Handfuls of grave-fire climb up either side, leaving the eyes last.
    rng = Random(27)
    for i in range(110):
        x = rng.choice((-1, 1)) * rng.randint(17, 70)
        speed = rng.uniform(8, 28)
        y = round(rng.randrange(160) - t * speed) % 160
        intensity = ease(0.9, 2.4, t) * (1 - ease(3.2, 4.55, t)) * sin(pi * y / 160) * rng.random()
        c = gold[3] if i % 4 == 0 else aqua[4]
        scene.putpixel((round(80 + x + sin(t * 3 + i) * 3), y), tint("#000000", c, intensity))
    if t < 1.6:
        scene = Image.blend(
            scene,
            Image.alpha_composite(scene.convert("RGBA"), words).convert("RGB"),
            1 - ease(0.72, 1.42, t),
        )
    rise = ease(1.02, 2.46, t)
    body = blank(160)
    dy = round(14 * (1 - rise) + 1.4 * sin(t * 4) * rise)
    body.alpha_composite(robes(t), (0, dy))
    body.alpha_composite(hands(), (0, dy + round(10 * (1 - rise))))
    body.putalpha(body.getchannel("A").point(lambda a: round(a * rise)))
    y = mix(23, 8, rise) + round(1.8 * sin(t * 4 + 0.5) * rise)
    body.alpha_composite(mask(t), (49, y))
    # Fade from the hem upwards in small, irregular clusters.
    if t >= 3.1:
        pixels = body.load()
        for v in range(160):
            for u in range(160):
                r, g, b, a = pixels[u, v]
                if not a:
                    continue
                eye = g > 155 and b > r + 30 and 30 <= v - y <= 40 and 64 <= u <= 96
                grain = sin(u * 0.39 + v * 0.27) + sin(u * 0.7 - v * 0.12)
                when = 4.32 if eye else 4.07 - 0.007 * v + grain * 0.06
                pixels[u, v] = (r, g, b, round(a * (1 - ease(when, when + 0.49, t))))
    scene.paste(body, mask=body)
    # A cold glint sweeps the eyes while the cloth and jaw disappear.
    light = Image.new("RGB", scene.size)
    d = ImageDraw.Draw(light)
    strength = ease(1.55, 2.56, t) * (1 - ease(3.93, 4.68, t))
    for sign in (-1, 1):
        cx = 80 + sign * 10
        cy = y + 36
        for r in range(10, 0, -1):
            d.ellipse(
                (cx - r, cy - r, cx + r, cy + r), tint("#000000", "#09dab1", strength * (1 - r / 10) ** 2)
            )
        ray = round(14 * sin(pi * ease(2.28, 3.04, t)))
        if ray:
            d.line((cx - ray, cy, cx + ray, cy), "#238778")
            d.line((cx, cy - ray // 3, cx, cy + ray // 3), "#66ccbb")
    return ImageChops.add(scene, light)


def generate(folder):
    folder.mkdir(exist_ok=True, parents=True)
    words = caption()
    sheet = Image.new("RGB", (1600, 1600))
    for i in range(100):
        sheet.paste(frame(i, words), (i % 10 * 160, i // 10 * 160))
    sheet.save(folder / "lich.png")
    native = Image.new("RGB", (320, 180))
    native.paste(sheet.crop((0, 0, 160, 160)), (80, 10))
    native.save(folder / "boot.png")
    icon = skull().resize((256, 256), Image.Resampling.NEAREST)
    icon.save(folder / "blade.png")
    sizes = [(i, i) for i in (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)]
    icon.save(
        folder / "blade.ico",
        sizes=sizes,
        append_images=[
            skull().resize(size, Image.Resampling.NEAREST if size[0] >= 64 else Image.Resampling.LANCZOS)
            for size in sizes[:-1]
        ],
    )
    return [folder / name for name in ("lich.png", "boot.png", "blade.png", "blade.ico")]


if __name__ == "__main__":
    generate(Path(__file__).resolve().parents[2] / "godot" / "front")
