"""An easel for wide pixel pictures: shapes are modelled four times finer
than shown, lit by a warm light with a place in the picture and a cold
one from behind, then brought down to one ink a pixel."""
import math
import random

import numpy as np
from PIL import Image, ImageDraw

W, H, K = 320, 180, 4
RAMPS = {
    "skin": "1a0b12 35151b 5c2424 8a3b2a b85f34 dc8a4c f4bb78 ffe8b4",
    "bone": "14101a 2a232b 4a3d3c 74604c a2875f cbb281 ead9a8 fffbe0",
    "leather": "100a10 22121a 3c1d1f 5c3026 84492e b06f3e d69c5c f0c88c",
    "fur": "0f0b10 201820 382a2a 564234 7a6044 a0835c c8ab7c ecd6a8",
    "red": "14060e 30081a 560e20 861a26 b62c2a dc4c30 f47e42 ffbe72",
    "gold": "1c0c12 421c14 743c16 a8641e d6942c f2c24c ffe68c fffbdc",
    "steel": "0e0f1a 1e2234 343c54 566078 808aa0 aeb6c0 dce0dc fffdf0",
    "hair": "08070f 0e0d1a 17172a 24263e 383c5a 565c7c 8088a2 b4bcc8",
    "shroud": "08080f 0b0f18 101a24 162834 203c46 30545a 4a7472 74988a",
    "stone": "0a0912 100f1c 191a2c 26283e 383a54 50526c 746e80 a09490",
    "ember": "12080f 280a16 4c101c 7c1e20 b03a22 dc6428 f69a3c ffd878",
    "ghost": "0a1c24 12343c 1e5458 2f7c7a 4eaaa0 86d6c4 c4f4e0 f4fff4",
}
rgb = lambda t: tuple(int(t[i:i + 2], 16) for i in (0, 2, 4))
RAMPS = {k: np.array([rgb(c) for c in v.split()], np.uint8) for k, v in RAMPS.items()}
MATS = list(RAMPS)
Y, X = np.mgrid[0:H * K, 0:W * K].astype(np.float32)
X, Y = (X + .5) / K - .5, (Y + .5) / K - .5
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 - .47


def curve(pts, step=.3):
    p = np.array(pts, float)
    p = np.vstack((2 * p[0] - p[1], p, 2 * p[-1] - p[-2]))
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        n = max(2, int(np.hypot(*(c - b)[:2]) / step))
        t = (np.arange(n) / n)[:, None]
        out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    out.append(p[-2:-1])
    return np.vstack(out)


def resample(pts, n):
    c = curve(pts)
    s = np.concatenate(((0,), np.cumsum(np.hypot(*np.diff(c[:, :2], axis=0).T))))
    return np.stack([np.interp(np.linspace(0, s[-1], n), s, c[:, k]) for k in range(2)], 1)


def grow(m, n):
    for _ in range(n):
        w = m.copy()
        w[1:] |= m[:-1]; w[:-1] |= m[1:]; w[:, 1:] |= m[:, :-1]; w[:, :-1] |= m[:, 1:]
        m = w
    return m


class Easel:
    def __init__(self, seed=1):
        S = (H * K, W * K)
        self.mat = np.full(S, -1, np.int8)
        self.tone = np.zeros(S, np.float32)
        self.rim = np.zeros(S, np.float32)
        self.part = np.zeros(S, np.int16)
        self.names = {}
        self.rng = random.Random(seed)
        self.lamp, self.reach, self.level = (172, 44, 36), 90, 1.     # x, y, height; how far; how strong
        self.cold, self.chill = np.array((.62, -.62, -.48)), 1.       # from behind, right and above

    def pid(self, p):
        return self.names.setdefault(p, len(self.names) + 1)

    def win(self, x0, y0, x1, y1):
        return np.s_[max(0, int(y0 * K)):max(0, min(H * K, int((y1 + 1) * K))), max(0, int(x0 * K)):max(0, min(W * K, int((x1 + 1) * K)))]

    def light(self, s, nx, ny, nz, gain=1., bias=0.):
        lx, ly, lz = self.lamp[0] - X[s], self.lamp[1] - Y[s], self.lamp[2]
        d = np.sqrt(lx * lx + ly * ly + lz * lz)
        key = np.maximum(0, (nx * lx + ny * ly + nz * lz) / d)
        fade = self.level / (1 + (d / self.reach) ** 2) * 1.35
        up = np.maximum(0, .9 * ny + .2 * nz)
        t = .05 + gain * fade * key ** 1.1 + .10 * up + bias
        c = np.maximum(0, nx * self.cold[0] + ny * self.cold[1] + nz * self.cold[2])
        return t, c * self.chill * np.clip(1.25 - nz * 1.5, 0, 1)

    def lay(self, s, m, t, r, ramp, part, joins=None, line=3):
        if not m.any():
            return
        if joins is not None:
            y0, x0 = max(0, s[0].start - 4), max(0, s[1].start - 4)
            S = np.s_[y0:s[0].stop + 4, x0:s[1].stop + 4]
            big = np.zeros(self.mat[S].shape, bool)
            big[s[0].start - y0:s[0].start - y0 + m.shape[0], s[1].start - x0:s[1].start - x0 + m.shape[1]] = m
            near = grow(big, line) & ~big
            for j in joins:
                near &= self.part[S] != self.pid(j)
            self.tone[S][near] = np.minimum(self.tone[S][near], .0)
            self.rim[S][near] = 0
        self.mat[s][m] = MATS.index(ramp)
        self.tone[s][m] = t[m] if np.ndim(t) else t
        self.rim[s][m] = r[m] if np.ndim(r) else r
        self.part[s][m] = self.pid(part)

    def limb(self, part, pts, ramp, joins=(), bias=0., gain=1., line=3):
        c = curve(pts)
        r = c[:, 2].max() + 1
        s = self.win(c[:, 0].min() - r, c[:, 1].min() - r, c[:, 0].max() + r, c[:, 1].max() + r)
        x, y = X[s], Y[s]
        if not x.size:
            return
        best, ex, ey = np.full(x.shape, 9., np.float32), np.zeros(x.shape, np.float32), np.zeros(x.shape, np.float32)
        for px, py, w in c:
            w = max(w, .15)
            u, v = (x - px) / w, (y - py) / w
            d = u * u + v * v
            h = d < best
            best[h], ex[h], ey[h] = d[h], u[h], v[h]
        z = np.sqrt(np.maximum(0, 1 - best))
        t, q = self.light(s, ex, ey, z, gain, bias)
        self.lay(s, best <= 1, t, q, ramp, part, joins, line)

    def egg(self, x, y, rx, ry, turn):
        r = max(rx, ry) + 1
        s = self.win(x - r, y - r, x + r, y + r)
        c, n = math.cos(turn), math.sin(turn)
        u = ((X[s] - x) * c + (Y[s] - y) * n) / rx
        v = (-(X[s] - x) * n + (Y[s] - y) * c) / ry
        d = u * u + v * v
        return s, d, u * c - v * n, u * n + v * c, np.sqrt(np.maximum(0, 1 - d))

    def lump(self, part, x, y, rx, ry, ramp, turn=0., joins=(), bias=0., gain=1., line=3):
        s, d, nx, ny, z = self.egg(x, y, rx, ry, turn)
        t, r = self.light(s, nx, ny, z, gain, bias)
        self.lay(s, d <= 1, t, r, ramp, part, joins, line)

    def swell(self, part, x, y, rx, ry, turn=0., bias=0., force=1.):
        s, d, nx, ny, z = self.egg(x, y, rx, ry, turn)
        m = (d <= 1) & (self.part[s] == self.pid(part))
        w = np.minimum(1, z * 1.5) * force
        t, _ = self.light(s, nx, ny, z, 1., bias)
        self.tone[s][m] = (self.tone[s] * (1 - w) + t * w)[m]

    def stroke(self, pts, amount, w=.6, part=None):
        c = curve(pts)
        r = w * 2 + 3
        s = self.win(c[:, 0].min() - r, c[:, 1].min() - r, c[:, 0].max() + r, c[:, 1].max() + r)
        a = np.zeros(X[s].shape, np.float32)
        for p in c:
            ww = p[2] if len(p) > 2 else w
            a = np.maximum(a, np.clip(1.4 - np.hypot(X[s] - p[0], Y[s] - p[1]) / max(ww, .1), 0, 1))
        m = (a > 0) & (self.mat[s] >= 0)
        if part:
            m &= self.part[s] == self.pid(part)
        self.tone[s][m] += amount * a[m]

    def shade(self, x, y, rx, ry, amount, turn=0., part=None):
        s, d, _, _, z = self.egg(x, y, rx, ry, turn)
        m = (d <= 1) & (self.mat[s] >= 0)
        if part:
            m &= self.part[s] == self.pid(part)
        self.tone[s][m] += (amount * np.minimum(1, z * 1.6))[m]

    def mask(self, corners):
        im = Image.new("L", (W * K, H * K))
        ImageDraw.Draw(im).polygon([((x + .5) * K, (y + .5) * K) for x, y in corners], fill=1)
        return np.asarray(im) > 0

    def poly(self, part, corners, ramp, tone, joins=(), line=3, rim=0.):
        s = np.s_[0:H * K, 0:W * K]
        t = tone(X, Y) if callable(tone) else tone
        self.lay(s, self.mask(corners), t, rim, ramp, part, joins, line)

    def cloth(self, part, a, b, ramp, folds=3., phase=0., deep=.34, base=.36, joins=(), sway=0., ragged=0., fade=.1, across=0., rim=.0):
        """Hung cloth between its two edges `a` and `b`, both top to bottom."""
        n, q = 900, 1400
        A, B = resample(a, n), resample(b, n)
        t, s = np.linspace(0, 1, q), np.linspace(0, 1, n)[:, None]
        P = A[:, None] * (1 - t[None, :, None]) + B[:, None] * t[None, :, None]
        ph = folds * t[None] + phase + sway * s + .12 * np.sin(5 * s + 9 * t[None]) + .05 * np.sin(13 * s + 21 * t[None])
        saw = ph % 1.
        prof = np.where(saw < .7, saw / .7, (1 - saw) / .3)
        tone = base + deep * (prof ** 1.4 * 1.7 - .8) * (.4 + .6 * s) - fade * s + across * (t[None] - .5)
        cold = rim * np.where((saw > .71 - .17 * s) & (saw < .72), 1., 0.) * (.25 + .75 * s) * (.75 + .4 * np.sin(s * 9 + ph * 2))
        ix = np.rint((P[..., 0] + .5) * K - .5).astype(int)
        iy = np.rint((P[..., 1] + .5) * K - .5).astype(int)
        ok = (ix >= 0) & (ix < W * K) & (iy >= 0) & (iy < H * K)
        if ragged:
            cut = 1 - ragged * (.5 + .5 * np.sin(t * folds * 11 + phase * 7)) * (.4 + .6 * np.sin(t * 37) ** 2)
            ok &= s <= cut[None]
        S = (H * K, W * K)
        cnt = np.bincount((iy * W * K + ix)[ok], minlength=H * W * K * K).reshape(S)
        acc = np.bincount((iy * W * K + ix)[ok], np.broadcast_to(tone, ix.shape)[ok], H * W * K * K).reshape(S)
        cr = np.bincount((iy * W * K + ix)[ok], np.broadcast_to(cold, ix.shape)[ok], H * W * K * K).reshape(S)
        m = ~grow(~grow(cnt > 0, 2), 2)
        self.lay(np.s_[0:H * K, 0:W * K], m, np.where(cnt > 0, acc / np.maximum(cnt, 1), base),
                 np.where(cnt > 0, cr / np.maximum(cnt, 1), 0), ramp, part, joins)

    def fur(self, part, pts, ramp="fur", joins=(), ang=1.4, spread=.35, length=5., w=1.1, bias=0., n=2):
        self.limb(part, pts, ramp, joins, bias=bias - .1, gain=.6)
        tufts = []
        for x, y, r in curve(pts, .6):
            for _ in range(n):
                q, d = self.rng.uniform(-1, 1), self.rng.uniform(-1, 1)
                if q * q + d * d < 1:
                    tufts.append((x + q * r, y + d * r, q))
        tufts.sort(key=lambda t: -(t[1] * math.sin(ang) + t[0] * math.cos(ang)))
        for x, y, side in tufts:
            a, L = ang + self.rng.uniform(-spread, spread), length * self.rng.uniform(.7, 1.2)
            s = self.win(x - L, y - L, x + L, y + L)
            if not X[s].size:
                continue
            t0, _ = self.light(np.s_[s[0].start:s[0].start + 1, s[1].start:s[1].start + 1], side * .6, -.1, .7)
            t0 = float(t0[0, 0]) + bias + self.rng.uniform(-.07, .07)
            u = (X[s] - x) * math.cos(a) + (Y[s] - y) * math.sin(a)
            v = abs(-(X[s] - x) * math.sin(a) + (Y[s] - y) * math.cos(a))
            g = np.clip(u / L, 0, 1)
            m = (u >= -w * .5) & (u <= L) & (v <= w * (1 - g) ** .6 + .1)
            self.lay(s, m, t0 - .24 + .42 * g, 0, ramp, part)

    def blade(self, part, x0, y0, x1, y1, w, tip, ramp="steel", hi=.86, lo=.36, joins=(), rim=0., fuller=True):
        L = math.hypot(x1 - x0, y1 - y0)
        ux, uy = (x1 - x0) / L, (y1 - y0) / L
        s = self.win(min(x0, x1) - w - 1, min(y0, y1) - w - 1, max(x0, x1) + w + 1, max(y0, y1) + w + 1)
        a = (X[s] - x0) * ux + (Y[s] - y0) * uy
        v = -(X[s] - x0) * uy + (Y[s] - y0) * ux
        if ux * -.5 + uy * .2 > 0:
            v = -v
        wide = np.minimum(w, np.maximum(0, (L - a) / tip * w))
        m = (a >= 0) & (a <= L) & (abs(v) <= wide)
        t = np.where(v < 0, hi, lo) + .12 * np.sin(a * .33 + v * .5)
        t = np.where(abs(v) > wide - .7, t + .16, t)
        if fuller:
            t = np.where((abs(v) < w * .2) & (a < L * .72), .20, t)
        self.lay(s, m, t, rim * (v > 0), ramp, part, joins)

    def down(self, back, small=3):
        """One ink a pixel; `back` is the picture behind, H by W by 3."""
        B = lambda a: a.reshape(H, K, W, K).transpose(0, 2, 1, 3).reshape(H, W, K * K)
        mat, tone, rim, part = map(B, (self.mat, self.tone, self.rim, self.part))
        n = len(MATS)
        votes = np.stack([(mat == k).sum(2) for k in range(n)], 2)
        top = np.where((mat >= 0).sum(2) >= 8, votes.argmax(2), -1)
        same = mat == top[..., None]
        c = np.maximum(same.sum(2), 1)
        val, cold = (tone * same).sum(2) / c, (rim * same).sum(2) / c
        who = np.where(top >= 0, np.median(np.where(same, part, -1), axis=2), -1)
        who = np.where(top >= 0, np.max(np.where(same, part, -1), axis=2), -1)
        live = top >= 0
        acc, wt = 6 * val, np.full((H, W), 6.)
        for j in (-1, 0, 1):
            for i in (-1, 0, 1):
                if i or j:
                    r = lambda a: np.roll(np.roll(a, j, 0), i, 1)
                    ok = (r(who) == who) & (r(top) == top) & (abs(r(val) - val) < .13)
                    g = 2 if abs(i) + abs(j) == 1 else 1
                    acc += g * ok * r(val)
                    wt += g * ok
        val = .02 + .98 * np.maximum(acc / wt, 0) ** .9
        idx = np.clip((val * 8).astype(int), 0, 7)
        for _ in range(2):
            seen = np.zeros((H, W), bool)
            for y, x in zip(*np.nonzero(live)):
                if seen[y, x]:
                    continue
                patch, stack, beside = [], [(y, x)], {}
                seen[y, x] = True
                while stack:
                    j, i = stack.pop()
                    patch.append((j, i))
                    for q, p in ((j + 1, i), (j - 1, i), (j, i + 1), (j, i - 1)):
                        if 0 <= q < H and 0 <= p < W and top[q, p] == top[y, x]:
                            if idx[q, p] == idx[y, x]:
                                if not seen[q, p]:
                                    seen[q, p] = True
                                    stack.append((q, p))
                            else:
                                beside[idx[q, p]] = beside.get(idx[q, p], 0) + 1
                if len(patch) < small and beside:
                    v = min(beside, key=lambda n: (abs(n - idx[y, x]), -beside[n]))
                    for j, i in patch:
                        idx[j, i] = v
        table = np.stack([RAMPS[m] for m in MATS])
        out = np.where(live[..., None], table[np.maximum(top, 0), idx], back)
        g = np.clip((cold * 7).astype(int), 0, 5)
        lit = live & (g >= np.where(top == MATS.index('shroud'), 1, 2)) & (idx < 4)
        return np.where(lit[..., None], RAMPS["ghost"][g], out).astype(np.uint8)
