"""The title as a painted film title of the 1980s: letters cut like blades,
struck from steel and lit by the forge below. Every letter is drawn here,
none comes from a font. Needs numpy, scipy and Pillow."""
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd

K = 6                                    # drawn six times finer


def rgb(t):
    return tuple(int(t[i:i + 2], 16) for i in (0, 2, 4))


STEEL = [rgb(c) for c in "0f0f1c 20233a 3a4260 5f6d8c 8fa0b6 c3cfd6 f2ecd8 fffdf0".split()]
FIRE = [rgb(c) for c in "1c0a14 450f1c 7d1a20 b8342a e2622e f7a04a ffd98a fff6cf".split()]
GOLD = [rgb(c) for c in "1c0b0d 47200f 7a4315 ad6a1e dc9c38 f7cd63 ffefab fffbe2".split()]
DARK = rgb("0b0710")


def bez(a, b, c, n=14):
    return [((1 - t) ** 2 * a[0] + 2 * (1 - t) * t * b[0] + t * t * c[0],
             (1 - t) ** 2 * a[1] + 2 * (1 - t) * t * b[1] + t * t * c[1]) for t in (i / n for i in range(n + 1))]


# Letters stand on a box 100 high. Each is a list of (shape, 1 to add or 0
# to cut away) and a width.
def stem(x, w, top=0, bot=100, f=8, bl=0):
    """An upright with a narrow waist and points at its corners."""
    m = (top + bot) / 2
    left = bez((x - f, top - 3), (x + 1.5, m), (x - f - bl, bot + 3), 18)
    right = bez((x + w + f, bot + 2), (x + w - 1.5, m), (x + w + f, top - 2), 18)
    return [(left + [(x + w / 2, bot - 2)] + right + [(x + w / 2, top + 3)], 1)]


def arm(x0, x1, y, h, up=0, dn=0, tip=0):
    """A bar that leaves the upright thin and ends in an axe edge."""
    return [([(x0, y - h / 2)] + bez((x0, y - h / 2), (x1 - 10, y - h / 2), (x1 - 2, y - h / 2 - up), 10)
             + [(x1 + tip, y)] + bez((x1 - 2, y + h / 2 + dn), (x1 - 10, y + h / 2), (x0, y + h / 2), 10), 1)]


def bowl(x0, x1, y0, y1, t, thin):
    """A bow bent to a point."""
    m = (y0 + y1) / 2
    out = bez((x0, y0), (x1 - 6, y0 - 2), (x1, m), 16) + bez((x1, m), (x1 - 6, y1 + 2), (x0, y1), 16)
    inn = bez((x0, y0 + thin), (x1 - t - 6, y0 + thin), (x1 - t, m), 16) \
        + bez((x1 - t, m), (x1 - t - 6, y1 - thin), (x0, y1 - thin), 16)
    return [(out, 1), (inn, 0)]


def B():
    return bowl(16, 66, 2, 49, 17, 9) + bowl(16, 74, 44, 98, 19, 10) + stem(9, 17, bl=6), 76


def L():
    return stem(9, 17) + arm(18, 60, 93, 13, 17, 5, 5), 62


def A():
    left = bez((44, -20), (34, 44), (-6, 104)) + [(16, 98), (22, 101)] + bez((24, 98), (38, 50), (49, 22))
    right = bez((44, -20), (66, 40), (92, 104)) + [(70, 98), (60, 103)] + bez((58, 98), (54, 60), (40, 18))
    return [(left, 1), (right, 1), ([(18, 73), (68, 61), (72, 71), (12, 80)], 1)], 86


def D():
    return bowl(16, 82, 1, 99, 20, 11) + stem(9, 17, bl=6), 84


def E(tail=0):
    return stem(9, 17) + arm(18, 66, 6, 12, 5, 16, 3) + arm(18, 54, 48, 11, 9, 9, 3) + arm(18, 72 + tail, 94, 13, 18, 5, 4), 72


def U():
    o = [(4, -2), (30, -2), (26, 6)] + bez((26, 6), (22, 84), (44, 86), 12) + bez((44, 86), (64, 84), (60, 6), 12) \
        + [(55, -2), (82, -2), (77, 6)] + bez((77, 6), (80, 100), (42, 103), 14) + bez((42, 103), (4, 102), (9, 6), 14)
    return [(o, 1)], 82


def N():
    return stem(7, 12, f=7) + stem(66, 12, top=-2, bot=92, f=7) \
        + [([(-2, -4), (25, -3), (80, 84), (79, 112), (72, 104), (16, 20)], 1)], 88


def G():
    o = bez((80, 20), (76, -6), (44, -3), 10) + bez((44, -3), (2, 0), (3, 50)) + bez((3, 50), (4, 104), (46, 103)) \
        + [(78, 100), (80, 56), (87, 50), (52, 49), (60, 57), (61, 86)] + bez((58, 90), (24, 98), (23, 50)) \
        + bez((23, 50), (24, 6), (48, 8), 12) + bez((48, 8), (64, 10), (71, 34), 8)
    return [(o, 1)], 86


def O():
    o = bez((3, 50), (4, 6), (45, -5)) + bez((45, -5), (86, 6), (87, 50)) + bez((87, 50), (86, 94), (45, 105)) \
        + bez((45, 105), (4, 94), (3, 50))
    i = bez((23, 50), (24, 14), (45, 8)) + bez((45, 8), (66, 14), (67, 50)) + bez((67, 50), (66, 86), (45, 92)) \
        + bez((45, 92), (24, 86), (23, 50))
    return [(o, 1), (i, 0)], 90


def word(parts, x, y, h, sx, gap, warp, W, H):
    """One mask a letter, so that each keeps its own bevel."""
    out = []
    for shapes, w in parts:
        im = Image.new("L", (W * K, H * K))
        d = ImageDraw.Draw(im)
        for s, v in shapes:
            q = [warp(x + px * h / 100 * sx, y + py * h / 100) for px, py in s]
            d.polygon([(a * K, b * K) for a, b in q], fill=v)
        out.append(np.asarray(im) > 0)
        x += (w + gap) * h / 100 * sx
    return out, x


TORCH = (165, 30)                        # the looter's flame, from the title's corner
# The loop the title and the picture behind it share. Whatever moves goes
# through a whole number of rounds in it, so the last frame leads into the
# first.
FRAMES = 64


def turn(frame):
    return 2 * np.pi * frame / FRAMES


def flare(frame):
    """How high the torch burns, about -1 to 1."""
    t = turn(frame)
    return .45 * np.sin(2 * t) + .33 * np.sin(3 * t + 1.1) + .22 * np.sin(5 * t + 2.6)


def firelight(xx, yy, nx, ny, flat, frame):
    """The torch in the letters: the edges that face it catch it, and its
    flame runs up their faces as in polished metal, less with distance."""
    t = turn(frame)
    tx, ty = TORCH[0] + 2 * np.sin(2 * t), TORCH[1] - 3 * flare(frame)
    d = np.hypot(tx - xx, ty - yy)
    near = (1 + .24 * flare(frame)) / (1 + (d / 80) ** 2.2)
    edge = np.maximum(0, (nx * (tx - xx) + ny * (ty - yy)) / np.maximum(d, 1)) * flat
    tongue = np.sin(xx * .42 + 1.7 * np.sin(yy * .24 + 3 * t) + .8 * np.sin(yy * .51 + 5 * t))
    return near * (.62 * edge + .50 * np.clip(tongue - .25, 0, 1) * (1 - .5 * flat))


def cut(ms, W, H, y0, y1, ramp, heat, frame=None):
    """Bevelled letters: the sky's cold light strikes the upper faces, the
    forge's the lower ones, more the lower they lie."""
    tone, hot, on = np.zeros((H * K, W * K)), np.zeros((H * K, W * K)), np.zeros((H * K, W * K), bool)
    yy, xx = np.mgrid[0:H * K, 0:W * K] / K
    for m in ms:
        d = nd.distance_transform_edt(m) / K
        gy, gx = np.gradient(nd.gaussian_filter(d, .5 * K))
        n = np.hypot(gx, gy)
        nx, ny = -gx / np.maximum(n, 1e-6), -gy / np.maximum(n, 1e-6)
        flat = np.clip(n * K * 1.4, 0, 1)
        f = np.clip((yy - y0) / (y1 - y0), 0, 1)
        t = .50 + .40 * (nx * -.55 + ny * -.83) * flat - .10 * f
        t += .10 * np.exp(-((f - .16 - .10 * np.sin(xx * .11)) / .10) ** 2)      # a band of sky
        t -= .10 * np.exp(-((f - .52 - .05 * np.sin(xx * .17 + 1)) / .07) ** 2)    # and its dark horizon
        t += .22 * (m & (d < .75) & (ny < -.25))
        if frame is not None:
            t = t - .05 + firelight(xx, yy, nx, ny, flat, frame)
        h = np.clip(ny * flat, 0, 1) * np.clip((f - heat + .35) / .5, 0, 1)
        tone[m], hot[m] = t[m], h[m]
        on |= m

    def small(a):
        return a.reshape(H, K, W, K).mean((1, 3))

    cover = small(on.astype(float))
    c = np.maximum(cover, 1e-6)
    T, F = small(tone * on) / c, small(hot * on) / c
    face = cover > .5
    out = np.zeros((H, W, 3), np.uint8)
    for y, x in zip(*np.nonzero(face)):
        out[y, x] = FIRE[min(7, int((.30 + .55 * F[y, x]) * 8))] if F[y, x] > .34 else ramp[min(7, max(1, int(T[y, x] * 8)))]
    return out, face


def line_through(pts):
    line = []
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        n = max(abs(x1 - x0), abs(y1 - y0), 1)
        line += [(round(x0 + (x1 - x0) * i / n), round(y0 + (y1 - y0) * i / n)) for i in range(n)]
    return line


SUB = {"R": "#####.|.#..##|.#..##|.####.|.#.#..|.#..#.|###..#", "E": "######|.#...#|.#.#..|.###..|.#.#..|.#...#|######",
       "F": "######|.#...#|.#.#..|.###..|.#.#..|.#....|###...", "O": "..##..|.#..#.|#....#|#....#|#....#|.#..#.|..##..",
       "G": "..###.|.#...#|#.....|#..###|#....#|.#...#|..###.", "D": "#####.|.#..##|.#...#|.#...#|.#...#|.#..##|#####."}
BREAK = [(2, 53), (8, 48), (10, 52), (17, 45), (20, 49), (29, 42), (34, 47), (38, 40), (43, 44), (56, 48), (64, 41), (68, 46), (75, 38),
         (79, 44), (88, 42), (93, 36), (97, 42), (104, 35), (110, 41), (117, 34), (121, 39), (128, 33), (132, 38), (139, 30), (150, 35)]


def engraved(out, frame, W):
    """A long sword under the words, with REFORGED cut into its blade."""
    H = out.shape[0]
    y0, tip, root = 64, W - 2, 27
    pix = {}
    for x in range(root, tip + 1):
        half = min(5, (tip - x) * .42)
        for dy in range(-5, 6):
            if abs(dy) <= half:
                v = 6 if dy < -2 else 5 if dy < 1 else 4 if dy < 3 else 3
                v += (1 if (x + dy) % 37 in (3, 4, 5, 6) else 0) + (1 if abs(dy) > half - 1 and dy < 0 else 0)
                pix[x, y0 + 5 + dy] = STEEL[min(7, v)]
    for i, ch in enumerate("REFORGED"):
        for y, row in enumerate(SUB[ch].split("|")):
            for x, v in enumerate(row):
                if v == "#":
                    q = (root + 8 + i * 13 + x, y0 + 2 + y)
                    pix[q] = FIRE[(0, 1, 1, 2, 2, 3, 4)[y] + ((x + i + frame) % 9 == 0)]
    for dy in range(-9, 10):                                     # guard
        for dx in range(3):
            x = root - 3 + dx + (1 if abs(dy) > 6 else 0)
            pix[x, y0 + 5 + dy] = GOLD[(6, 5, 3)[dx] - (dy > 4)]
    for x in range(9, root - 3):                                 # grip
        for dy in range(-2, 3):
            pix[x, y0 + 5 + dy] = FIRE[1 + (dy < 0) + ((x + dy) % 4 == 0)]
    for x in range(2, 10):                                       # pommel
        for dy in range(-4, 5):
            if ((x - 5.5) / 4) ** 2 + (dy / 4.4) ** 2 <= 1:
                pix[x, y0 + 5 + dy] = GOLD[6 if x + dy < 4 else 5 if x + dy < 7 else 3]
    for x, dy in ((5, 0), (6, 0), (5, 1), (6, 1)):
        pix[x, y0 + 5 + dy] = FIRE[5 - dy]
    ring = {(x + i, y + j) for x, y in pix for i in (-1, 0, 1) for j in (-1, 0, 1)}
    for x, y in ring:
        if 0 <= x < W and 0 <= y < H:
            out[y, x] = (*DARK, 255)
    for (x, y), c in pix.items():
        if 0 <= x < W and 0 <= y < H:
            out[y, x] = (*c, 255)


def title(ramp=STEEL, frame=0, W=152, H=76, mended=True, heat=(.75, .5), sword=False, first=None, metals=(GOLD, STEEL), torchlit=False, depth="2a0c17 4a1220"):
    mid = W / 2 - 1

    def bow(x, y):                       # the first word's ends stand taller than its middle
        return x, 3 + (y - 3) * (.80 + .34 * ((x - mid) / mid) ** 2)

    def rise(x, y):                      # and the second word comes up to meet it
        k = ((x - mid) / mid) ** 2
        return x, 60 + (y - 60) * (1.10 - .18 * k) + 1.5 * k

    top, _ = word([D(), U(), N(), G(), E(), O(), N()], 3.5, 3.5, 20, 1.115, 8, bow, W, H)
    low, _ = word([B(), L(), A(), D(), E(8)], 3.5, 27, 33, 1.03, 4, rise, W, H)
    c1, f1 = cut(top, W, H, 1, 25, first or ramp, heat[0], frame if torchlit else None)
    c2, f2 = cut(low, W, H, 22, 61, ramp, heat[1], frame if torchlit else None)
    face = f1 | f2
    col = np.where(f2[..., None], c2, c1)
    out = np.zeros((H, W, 4), np.uint8)
    # The depth of the letters falls away down and to the right, into red dark.
    for d, ink in ((4, DARK), (3, rgb(depth[:6])), (2, rgb(depth[7:])), (1, rgb(depth[:6]))):
        s = np.zeros_like(face)
        s[d:, d // 2:] = face[:H - d, :W - d // 2]
        out[s] = (*ink, 255)
    ring = nd.binary_dilation(out[..., 3] > 0) | nd.binary_dilation(face, np.ones((3, 3)))
    out[(ring & (out[..., 3] == 0)) | (nd.binary_dilation(face) & ~face)] = (*DARK, 255)
    out[face, :3], out[face, 3] = col[face], 255
    # The mended break, still glowing.
    for i, (x, y) in enumerate(line_through(BREAK) if mended else ()):
        if not (0 <= x < W and f2[y, x]):
            continue
        out[y, x, :3] = FIRE[(7, 6, 6, 5)[(i // 3 + frame // 4) % 4]]
        for dy, c in ((-1, FIRE[1]), (1, FIRE[4])):
            if f2[y + dy, x]:
                out[y + dy, x, :3] = c
        if i % 9 == 4 and f2[y + 2, x]:
            out[y + 2, x, :3] = FIRE[3]
    if sword:
        engraved(out, frame, W)
        return Image.fromarray(out, "RGBA")
    # REFORGED between two daggers that point outward.
    y0, step = 67, 12
    x0 = round((W - 8 * step + 6) / 2)
    pix = {}
    for i, ch in enumerate("REFORGED"):
        for y, r in enumerate(SUB[ch].split("|")):
            for x, v in enumerate(r):
                if v == "#":
                    pix[x0 + i * step + x, y0 + y] = metals[0][(7, 6, 5, 5, 4, 3, 3)[y]]
    for s, hx in ((1, x0 - 6), (-1, x0 + 8 * step - 1)):
        for k in range(17):
            x = hx - s * k
            if k < 3:
                pix[x, y0 + 3] = FIRE[3 + k % 2]
            elif k == 3:
                for j in (-2, -1, 0, 1, 2):
                    pix[x, y0 + 3 + j] = GOLD[5 - (j > 0) - (j > 1)]
            else:
                pix[x, y0 + 3] = metals[1][6 if k < 15 else 5]
                if k < 13:
                    pix[x, y0 + 4] = metals[1][3]
    for x, y in pix:
        for i in (-1, 0, 1):
            for j in (-1, 0, 1):
                if 0 <= x + i < W and 0 <= y + j < H:
                    out[y + j, x + i] = (*DARK, 255)
    for (x, y), c in pix.items():
        if 0 <= x < W and 0 <= y < H:
            out[y, x] = (*c, 255)
    return Image.fromarray(out, "RGBA")


BLOOD = [rgb(c) for c in "18060c 3a0a14 6a101c 9c1c20 d0382a f47a34 ffc45c fff2b8".split()]
CHOICES = {
    "mended": dict(),
    "gold": dict(ramp=GOLD, mended=False, heat=(9, 9), metals=(STEEL, GOLD), depth="240a12 3c1016"),
    "fire": dict(ramp=BLOOD, first=BLOOD, mended=False, heat=(.55, .1), torchlit=True, depth="1a0810 34101c"),
    "sword": dict(sword=True, H=78),
}
CHOSEN = "fire"
