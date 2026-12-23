"""The witch king's skull, cut as one relief: a height for every point,
bosses added and hollows taken away, then lit from the torch."""
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter as blur

from easel import K, H, W, X, Y, curve

S = np.s_[0:104 * K, 196 * K:282 * K]


def cap(x, y, a, b, r):
    """A soft ridge from a to b, one in the middle and nothing at r."""
    (ax, ay), (bx, by) = a, b
    L = (bx - ax) ** 2 + (by - ay) ** 2 + 1e-6
    t = np.clip(((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / L, 0, 1)
    d = np.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay)) / r
    return np.exp(-1.6 * d * d)


def pit(x, y, cx, cy, rx, ry, turn=0., hard=5.):
    c, s = np.cos(turn), np.sin(turn)
    u, v = ((x - cx) * c + (y - cy) * s) / rx, (-(x - cx) * s + (y - cy) * c) / ry
    return 1 / (1 + np.exp(hard * (np.hypot(u, v) - 1) * 2))


def outline(points):
    im = Image.new("L", (W * K, H * K))
    c = curve(points + points[:1])
    ImageDraw.Draw(im).polygon([((a + .5) * K, (b + .5) * K) for a, b in c[:, :2]], fill=1)
    return np.asarray(im)[S] > 0


def relief(e, part, m, z, ramp="bone", shade=1., bias=0., edge=0.):
    """Light the heights `z` within `m`."""
    z = blur(z, 1.6)
    gy, gx = np.gradient(z, 1 / K)
    n = np.sqrt(gx * gx + gy * gy + 1)
    nx, ny, nz = -gx / n, -gy / n, 1 / n
    key = np.maximum(0, -.74 * nx + .10 * ny + .665 * nz)
    fire = np.maximum(0, -.10 * nx + .90 * ny + .42 * nz)         # off the gold below
    sunk = np.clip((blur(z, 16) - z) / 6, 0, 1.2)
    t = .03 + (.80 * key ** 1.25 + .20 * fire) * (1 - .62 * sunk) * shade + bias + .035 * np.clip((X[S] - 244) / 14, 0, 1)
    cold = np.maximum(0, .80 * nx - .42 * ny - .30 * nz) * 1.5 * (1 - sunk)
    away = np.clip((blur(m.astype(np.float32), 9) * -2 + 2) - .30, 0, .7) * 1.5      # only along the far edge
    e.lay(S, m, t, cold * away * edge, ramp, part, ())


def tooth(x, y, cx, cy, w, h):
    """How far inside a rounded tooth, 0 to 1."""
    u, v = abs(x - cx) / w, abs(y - cy) / h
    return np.clip(1.25 - (u ** 3 + v ** 4) ** (1 / 3.) * 1.05, 0, 1)


def king_skull(e, ox, oy):
    x, y = X[S] - ox, Y[S] - oy
    f = x + 4                                                     # from the middle of the face, which looks left
    f = np.where(f < 0, f / .86, f / 1.06)
    a = abs(f)
    at = lambda pts: [(px + ox, py + oy) for px, py in pts]
    e.lamp, e.level = (166, 74, 34), 1.

    # --- the lower jaw, hanging
    top_y, y = y, y - np.clip((y - 12) / 14, 0, 1) * 5
    at0, at = at, lambda pts: at0([(px, py + min(1, max(0, (py - 12) / 14)) * 5) for px, py in pts])
    m = outline(at([(-19, 10), (-19, 20), (-17.6, 28), (-13.6, 34.6), (-9.6, 40.4), (-3.6, 42.6), (3, 41.6), (8, 37.6), (14.6, 31.6), (19.4, 24.6), (21.8, 12),
                    (15, 9), (0, 14), (-13, 9)]))
    z = 11 * np.sqrt(np.maximum(0, 1 - (f / 23) ** 2)) + .06 * y
    z += 4.5 * cap(a, y, (17.4, 11), (15.4, 27), 3) + 4.5 * cap(a, y, (15.4, 27), (6.4, 37.6), 3.2)
    z += 4 * cap(a, y, (3.2, 39), (0, 39.4), 3.2) - 2.4 * cap(a, y, (0, 36), (0, 41), 1.0)
    z -= 5 * pit(a, y, 10.6, 31.4, 3, 2.2, -.5, 3)
    e.lay(S, m, 0, 0, "bone", "jaw", None)
    relief(e, "jaw", m, z, shade=.86, bias=-.02, edge=.8)
    # the open mouth
    q = np.maximum(0, 1 - (f / 14.6) ** 2)
    maw = (abs(f) < 14.6) & (y > 14) & (y < 22 + 10.4 * q ** .5) & m
    e.lay(S, maw, .0, 0, "shroud", "maw", None)
    # lower teeth, worn, one lost
    for cx, h in ((-11.2, 2.1), (-8.2, 2.7), (-5, 2.5), (-1.8, 2.9), (4.4, 2.7), (7.5, 3.), (10.6, 2.1)):
        top = 22.4 + 9.2 * np.sqrt(max(0, 1 - (cx / 14.6) ** 2))
        g = tooth(f, y, cx, top - h * .55, 1.55, h)
        relief(e, "fang", g > .22, 4 * g ** .7 - .12 * a, shade=.78, bias=.03)
        e.lay(S, (g > .02) & (g <= .22) & maw, .02, 0, "bone", "maw", None)

    y, at = top_y, at0
    # --- skull and upper jaw
    m = outline(at([(-22, -25), (-25.4, -16), (-25, -7), (-22.4, -1.4), (-23.4, 3.6), (-22.6, 8.6), (-19, 11.6), (-15.8, 15), (-14.6, 20.6), (-9, 23), (-3, 23.6), (4, 23),
                    (9.6, 21), (12.4, 15.6), (18, 12.2), (23.8, 9), (25.4, 3.4), (24.2, -1.6), (27, -8), (27, -17), (23, -25)]))
    z = 20 * np.sqrt(np.maximum(0, 1 - (x / 31) ** 2 - ((y + 5) / 36) ** 2))
    z -= 4.6 * cap(a, y, (22, -11), (20.4, -3), 4)                 # temples
    z += 6.6 * cap(a, y, (3.2, 1.4), (10, -3.4), 2.5) + 6. * cap(a, y, (10, -3.4), (18, -5.4), 2.5)     # the brow
    z += 2.6 * cap(f, y, (0, -5), (0, 1), 2.6)
    z += 2. * pit(a, y, 8, -13, 6.4, 5, 0, 1.6)                    # bosses of the forehead
    z += 4.6 * cap(a, y, (7.4, 13.4), (13.4, 12), 2.5) + 5.4 * cap(a, y, (13.4, 12), (21.4, 5.4), 2.6)    # cheekbones
    z -= 7.5 * cap(a, y, (15.6, 17.6), (10.4, 19.4), 2.8)          # the hollow under them
    z += 4.4 * cap(f, y, (0, 1), (0, 6.6), 1.9)                    # bridge of the nose
    z += 3.2 * cap(f, y, (-6, 18), (6, 18), 4.4)
    z -= 15 * pit(a, y, 10.8, 4.8, 6.6, 5.2, -.14, 3.4)             # sockets
    z -= 6 * pit(a, y, 6.6, 6.4, 2.6, 3, 0, 2.6)
    nose = np.maximum(pit(a, y, 1.7, 13, 1.45, 2.3, .22, 6), pit(f, y, 0, 9.8, 1.15, 2.4, 0, 6))
    z -= 11 * nose
    z += 2.6 * cap(f, y, (0, 13), (0, 15.4), .8)                   # the spine between its halves
    for cx in (-9.4, -6.3, -3.1, 0, 3.1, 6.3, 9.4):                # roots of the teeth
        z += .35 * cap(f, y, (cx, 17), (cx, 21), 1.)
        z -= .3 * cap(f, y, (cx + 1.55, 19.4), (cx + 1.55, 22), .5)
    for pts in ([(3, -19), (5.4, -14), (3.6, -11.4), (7.4, -7)], [(5.4, -14), (10.4, -12)], [(-16, -19), (-14, -14), (-15.6, -11)], [(15.4, 9.4), (13, 12.6), (14, 14.6)]):
        for p, r in zip(pts, pts[1:]):
            z -= 2.2 * cap(f, y, p, r, .75)
    # the dark of the sockets is cast by the brow, so no light at all there
    deep = np.clip(pit(a, y, 10.9, 4.5, 6.4, 4.9, -.14, 5) * 1.2, 0, 1)
    under = np.clip((-y - 14.5) / 5, 0, 1)                         # the crown's shadow
    relief(e, "skull", m, z, edge=np.clip((x - 12) / 6, 0, 1))
    t = e.tone[S]
    t[m] = (t * (1 - .97 * np.maximum(deep, np.clip(nose * 1.1, 0, 1))) * (1 - .55 * under))[m]
    e.rim[S][m] *= (1 - np.maximum(deep, nose))[m]
    # upper teeth, long and bared
    for cx, h in ((-11.4, 2.1), (-8.6, 2.7), (-5.8, 3.1), (-2.9, 3.0), (0, 3.2), (2.9, 2.2), (5.8, 3.3), (11., 2.1)):
        top = 20.4 + 1.9 * (1 - (cx / 12.4) ** 2)
        g = tooth(f, y, cx, top + h * .72, 1.5, h)
        e.lay(S, (g > .0) & (g <= .24), .06, 0, "bone", "skull", None)
        relief(e, "fang", g > .24, 5 * g ** .7 - .14 * a, bias=.10)
