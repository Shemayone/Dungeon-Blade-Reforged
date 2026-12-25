"""Birds that cross the open country, for `surface/birds.png`: seen from
above and a little behind, flying right. 48 by 48 a frame at twice the pixel,
four beats of the wing across; down, the raven, the kite, the heron, the
goose, the small brown ones that go in a crowd, and the owl.

Rebuild with `ONLY=birds python3 tools/art/build.py --extra`.
"""

from PIL import Image, ImageDraw

N = 24                       # pixels a side, before doubling
INK = "#14110f"

# Body, wing, light on the wing, tip of the wing, beak.
RAVEN = ("#26242c", "#1e1c24", "#4a4a5c", "#16141a", "#0f0d12")
KITE = ("#7a4a2c", "#6a3e26", "#b07c48", "#2e2018", "#d8b04c")
HERON = ("#9aa4aa", "#7e8a94", "#c0c8c8", "#333a44", "#d0a040")
GOOSE = ("#8a7c68", "#766a5a", "#b4a68c", "#3c342c", "#d08a3c")
OWL = ("#c8b48c", "#a88c5c", "#e8dcc0", "#6a5438", "#e8dcc0")
SMALL = ("#7c6446", "#6a543a", "#a88c60", "#3a2e22", "#4a3a2a")


def bird(tones, span, chord, neck, tail, beat, forked=False):
    """`beat`: 0 the wings out, 1 up, 2 out, 3 down."""
    body, wing, light, tip, beak = tones
    im = Image.new("RGBA", (N, N))
    d = ImageDraw.Draw(im)
    x, y = N // 2 - 1, N // 2
    reach = {0: 1.0, 1: 0.6, 2: 0.95, 3: 0.72}[beat]
    lift = {0: 0, 1: -2, 2: 0, 3: 1}[beat]
    for side in (-1, 1):
        far = side * span * reach
        # The near wing falls when the far one rises, by the slant of the view.
        end = y + far + lift
        # Forward to the wrist, then swept back to the fingers.
        shape = [(x + chord * .6, y), (x + chord * .9, y + far * .45 + lift * .5), (x, end),
                 (x - chord * .45, end - side), (x - chord * .1, y + far * .5 + lift * .5), (x - chord * .55, y)]
        d.polygon(shape, fill=wing)
        d.line([shape[0], shape[1], shape[2]], fill=light)
        d.line([shape[2], shape[3], (x - chord * .3, end - 2 * side)], fill=tip)
        if span > 6:                                  # feathers at the tip
            d.point((round(x - chord * .8), round(end - 2 * side)), fill=tip)
            d.point((round(x - chord * .7), round(end - 4 * side)), fill=tip)
    d.line([(x - tail, y), (x + chord * .8, y)], fill=body, width=2)
    if forked:
        d.line([(x - tail - 2, y - 2), (x - tail, y)], fill=light)
        d.line([(x - tail - 2, y + 2), (x - tail, y)], fill=light)
    else:
        d.line([(x - tail - 1, y - 1), (x - tail - 1, y + 1)], fill=tip)
    nose = x + round(chord * .8) + neck
    d.line([(x + chord * .8, y), (nose, y)], fill=body, width=1 if neck > 3 else 2)
    if tones is OWL:                              # all head, and no neck
        d.rectangle([nose - 2, y - 2, nose + 1, y + 2], fill=light, outline=body)
        d.point([(nose, y - 1), (nose, y + 1)], fill=INK)
    d.point((nose + 1, y), fill=beak)
    d.point((nose - 1, y - 1), fill=light)
    return im


def build():
    kinds = [(RAVEN, 9, 5, 2, 6, False), (KITE, 11, 5, 1, 7, True), (HERON, 11, 6, 2, 8, False),
             (GOOSE, 8, 4, 5, 4, False), (SMALL, 3, 2, 1, 2, False), (OWL, 10, 6, 0, 3, False)]
    sheet = Image.new("RGBA", (4 * N, len(kinds) * N))
    for j, (tones, span, chord, neck, tail, forked) in enumerate(kinds):
        for beat in range(4):
            sheet.paste(bird(tones, span, chord, neck, tail, beat, forked), (beat * N, j * N))
    big = sheet.resize((sheet.width * 2, sheet.height * 2), Image.NEAREST)
    return {"surface/birds.png": big}
