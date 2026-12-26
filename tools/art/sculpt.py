"""Figures lit like a painted 1980s paperback cover, 64 pixels to a side.

The body is modelled four times finer than it is shown: limbs, muscles
that swell out of them, creases, locks of hair, tufts of fur, hung cloth.
Each block of four by four then becomes one pixel in one ink of a short
ramp, and stray pixels are tidied away. Faces and small metalwork are
placed by hand, a pixel at a time.
"""
import math
import random

import numpy as np
from PIL import Image

N, K = 64, 4
LEAN = (3, 2)                                 # of the shoulders, in a strike
M = N * K
KEY = np.array((0.60, -0.60, 0.53))
KEY = KEY / np.linalg.norm(KEY)
INK = "0e080d"

RAMPS = {
    "skin": "1e0c12 3d181c 662a24 934630 bd6a3c dd965a f3c186 ffe6b8",
    "tan": "190b0f 34151a 552520 7d3c29 a65a35 c98249 e6ae70 fad9a4",
    "pale": "22131f 44283a 6f4654 9c6c6c c4978a e2bfa6 f6dfc6 fff6e6",
    "brown": "14080a 2a1412 45231b 663827 8a5236 b07449 d49d69 f0ca98",
    "dark": "0d0709 1b0f10 2e1a18 472a22 633d2e 83573f a87c5b d0aa84",
    "bone": "18110f 33271f 57452f 806944 aa8f5e cdb585 e8d7ac fbf4d8",
    "leather": "120a0c 241113 3d1f18 5b3221 7e4a2c a36a3c c8925a e6bd85",
    "fur": "0f0a0d 1f1516 35251f 50392b 6f523a 937150 b8966e dcc09a",
    "black": "09070c 110d15 1c1722 2b2431 3f3745 5a5160 7b7380 a8a0a6",
    "red": "16060c 330912 580f1a 821823 ad2a2a d24a33 ec7a4a ffb478",
    "gold": "1f0d0c 432010 704014 a0661e cb922e ebbd4a fbe08a fff8d2",
    "steel": "0f0f17 20212e 363a4c 555c70 7c8496 a7aeb8 d2d6d6 fbf8ec",
    "iron": "0a0910 14131c 23232f 383a49 555866 787c89 a4a8ae d8dad6",
    "hair": "07060c 0d0c16 161626 24263b 383c57 555c7a 7d86a2 b0bacb",
    "auburn": "150708 2d0d0c 4b1710 712716 9b401f c4642f e4934d fbc684",
    "violet": "10071a 220e2c 391843 57265c 7a3a76 a0568c c47e9e e6b2b8",
    "moss": "0a0f0c 141d13 23301c 364827 4f6335 718349 9da769 cfcf98",
    "corpse": "120e18 27202e 41384c 5f5468 81758a a59aa2 cbc2bb eee7d6",
    "bog": "0b0d0c 191d18 2b3125 434932 5e6345 80805b a8a37b d4cba4",
    "stone": "0e0d12 1f1e26 35343e 4f4e59 6c6a74 8c8990 b0aca9 d8d2c6",
    "ghost": "06141a 0c2a32 155058 24807f 45b0a2 7ed8c2 bcf2dc f4fff6",
    "teal": "080f14 11202a 1c3740 2c5557 44796f 6aa089 9cc6a4 d2e8c4",
    "blue": "0a0c18 141a30 202c4e 30457a 47659c 6b8dba 9dbad6 d8e6f0",
    "umber": "140809 26110f 40201a 5e3324 804a30 a56a44 ca9264 eec493",
    "blond": "24100c 4a2412 7c4518 b0742a d6a040 efc767 fbe59a fff9d8",
    "dye": "150a13 310e23 551440 7f1e5c ab2f78 cf5593 ea8ab4 fcc6da",
    "wool": "150e0b 2a1c14 45301f 634730 846142 a68059 c8a57b e6cca6",
    "copper": "1c0806 3d120a 6e210f a03a16 cb5a22 e8843c f7b066 ffdca0",
    "ash": "0f0d12 1f1c23 34303a 4d4852 6d6771 8f8990 b4aeb0 d8d3d0",
    "white": "26232c 47434f 6d6976 95919c b7b4bb d3d1d3 eae8e6 fffdf8",
    "ivory": "1e1418 40302f 6b5449 977a63 bfa384 dfc8a6 f4e6c8 fffbea",
    "hesk": "0b1224 14263f 1f3f63 375e82 508aab 74b9d1 a8e4ee f5ffff",
    "bronzed": "08181f 0f2a32 17404b 256069 438c8a 64bdaf 9debcf f4fffb",
    "lost": "101225 1a223b 2d3a5c 465780 677fae 919ed9 c2c6f6 fbfbff",
}


def rgb(t):
    return tuple(int(t[i:i + 2], 16) for i in (0, 2, 4))


RAMPS = {k: np.array([rgb(c) for c in v.split()], np.uint8) for k, v in RAMPS.items()}
MATS = list(RAMPS)
RAW = len(MATS)
Y, X = np.mgrid[0:M, 0:M].astype(float)
X = (X + .5) / K - .5
Y = (Y + .5) / K - .5


def curve(points, step=.25):
    p = np.array(points, float)
    if len(p) == 1:
        return p
    p = np.vstack((2 * p[0] - p[1], p, 2 * p[-1] - p[-2]))
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        n = max(2, int(np.hypot(*(c - b)[:2]) / step))
        t = (np.arange(n) / n)[:, None]
        out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t
                         + (3 * b - a - 3 * c + d) * t ** 3))
    out.append(p[-2:-1])
    return np.vstack(out)


def resample(points, n):
    c = curve(points)
    s = np.concatenate(((0,), np.cumsum(np.hypot(*np.diff(c[:, :2], axis=0).T))))
    t = np.linspace(0, s[-1], n)
    return np.stack([np.interp(t, s, c[:, k]) for k in range(2)], 1)


def grow(m, n):
    for _ in range(n):
        w = m.copy()
        w[1:] |= m[:-1]
        w[:-1] |= m[1:]
        w[:, 1:] |= m[:, :-1]
        w[:, :-1] |= m[:, 1:]
        m = w
    return m


class Fig:
    def __init__(self, seed=1, fall=.008, mid=31):
        self.mat = np.full((M, M), -1, np.int16)
        self.tone = np.zeros((M, M))
        self.raw = np.zeros((M, M, 3), np.uint8)
        self.part = np.zeros((M, M), np.int32)
        self.glow = np.zeros((N, N), bool)
        self.keep = np.zeros((N, N), bool)
        self.names = {"": 0}
        self.rng = random.Random(seed)
        self.fall = fall * (X - mid)
        self.striking = False                 # leaning into a blow
        self.hole = None                      # where a fist shows through what it holds

    def pid(self, part):
        return self.names.setdefault(part, len(self.names))

    def lay(self, m, t, ramp, part, joins=None, line=3):
        """Paint mask `m`. With `joins` given, a dark line falls on
        whatever lies behind it and is not named there."""
        if joins is not None:
            near = grow(m, line) & ~m & (self.mat >= 0)
            for j in joins:
                near &= self.part != self.pid(j)
            self.tone[near] = np.minimum(self.tone[near], -.05)
        self.mat[m] = MATS.index(ramp)
        self.tone[m] = (t + self.fall)[m] if np.ndim(t) else t + self.fall[m]
        self.part[m] = self.pid(part)

    def light(self, nx, ny, nz, gain=1., bias=0.):
        key = np.maximum(0, nx * KEY[0] + ny * KEY[1] + nz * KEY[2])
        bounce = np.maximum(0, .35 * nx + .85 * ny + .1 * nz)
        return .06 + .92 * gain * key ** 1.15 + .10 * bounce + bias

    def limb(self, part, pts, ramp, joins=(), bias=0., gain=1., line=3):
        c = curve(pts)
        best = np.full((M, M), 9.)
        ex, ey = np.zeros((M, M)), np.zeros((M, M))
        for x, y, w in c:
            w = max(w, .2)
            x0, x1 = max(0, int((x - w) * K)), min(M, int((x + w + 2) * K))
            y0, y1 = max(0, int((y - w) * K)), min(M, int((y + w + 2) * K))
            s = np.s_[y0:y1, x0:x1]
            u, v = (X[s] - x) / w, (Y[s] - y) / w
            d = u * u + v * v
            h = d < best[s]
            best[s][h] = d[h]
            ex[s][h] = u[h]
            ey[s][h] = v[h]
        m = best <= 1
        z = np.sqrt(np.maximum(0, 1 - best))
        self.lay(m, self.light(ex, ey, z, gain, bias), ramp, part, joins, line)
        return m

    def egg(self, x, y, rx, ry, turn):
        c, s = math.cos(turn), math.sin(turn)
        u = ((X - x) * c + (Y - y) * s) / rx
        v = (-(X - x) * s + (Y - y) * c) / ry
        d = u * u + v * v
        return d, u * c - v * s, u * s + v * c, np.sqrt(np.maximum(0, 1 - d))

    def lump(self, part, x, y, rx, ry, ramp, turn=0., joins=(), bias=0., gain=1., line=3):
        d, nx, ny, z = self.egg(x, y, rx, ry, turn)
        self.lay(d <= 1, self.light(nx, ny, z, gain, bias), ramp, part, joins, line)

    def swell(self, part, x, y, rx, ry, turn=0., bias=0., force=1.):
        """A muscle under the skin of `part`: it takes the light of its
        own roundness and melts into the rest at its edge."""
        d, nx, ny, z = self.egg(x, y, rx, ry, turn)
        m = (d <= 1) & (self.part == self.pid(part)) & (self.mat != RAW)
        w = np.minimum(1, z * 1.5) * force
        t = self.light(nx, ny, z, 1., bias) + self.fall
        self.tone[m] = (self.tone * (1 - w) + t * w)[m]

    def stroke(self, pts, amount, w=.45, part=None):
        """Darken (below 0) or lighten along a line."""
        c = curve(pts)
        a = np.zeros((M, M))
        for p in c:
            ww = p[2] if len(p) > 2 else w
            d = np.hypot(X - p[0], Y - p[1]) / max(ww, .1)
            a = np.maximum(a, np.clip(1.4 - d, 0, 1))
        m = (a > 0) & (self.mat >= 0) & (self.mat != RAW)
        if part:
            m &= self.part == self.pid(part)
        self.tone[m] += amount * a[m]

    def shade(self, x, y, rx, ry, amount, turn=0., part=None):
        d, _, _, z = self.egg(x, y, rx, ry, turn)
        m = (d <= 1) & (self.mat >= 0)
        if part:
            m &= self.part == self.pid(part)
        self.tone[m] += (amount * np.minimum(1, z * 1.6))[m]

    def cloth(self, part, a, b, ramp, folds=3., phase=0., deep=.34, bias=0., joins=(), slope=.22,
              hem=None, sway=0., ragged=0., start=.35):
        n, q = 420, 360
        A, B = resample(a, n), resample(b, n)
        t = np.linspace(0, 1, q)
        s = np.linspace(0, 1, n)[:, None]
        P = A[:, None] * (1 - t[None, :, None]) + B[:, None] * t[None, :, None]
        ph = folds * t[None] + phase + sway * s + .10 * np.sin(5 * s + 9 * t[None])
        saw = ph % 1.
        prof = np.where(saw < .68, saw / .68, (1 - saw) / .32)      # a slow rise, a quick drop
        tone = .36 + bias + deep * (prof ** 1.3 * 1.7 - .8) * (start + (1 - start) * s) + slope * (t[None] - .5) - .10 * s
        ix = np.rint((P[..., 0] + .5) * K - .5).astype(int)
        iy = np.rint((P[..., 1] + .5) * K - .5).astype(int)
        ok = (ix >= K) & (ix < M - K) & (iy >= K) & (iy < M - K)
        if ragged:
            cut = 1 - ragged * (.5 + .5 * np.sin(t * folds * 13 + phase * 7)) * (.4 + .6 * np.sin(t * 31) ** 2)
            ok &= s <= cut[None]
        acc, cnt = np.zeros((M, M)), np.zeros((M, M))
        np.add.at(acc, (iy[ok], ix[ok]), np.broadcast_to(tone, ix.shape)[ok])
        np.add.at(cnt, (iy[ok], ix[ok]), 1)
        m = cnt > 0
        full = grow(m, 1)
        m = ~grow(~full, 1)
        acc = np.where(cnt > 0, acc / np.maximum(cnt, 1), .3)
        self.lay(m, acc, ramp, part, joins)
        if hem:
            h = np.zeros((M, M), bool)
            sel = ok & (s > 1 - 1.35 / max(6, np.hypot(*(A[-1] - A[0]))))
            h[iy[sel], ix[sel]] = True
            h = grow(h, 1) & m
            self.lay(h, acc + .22, hem, part)

    def lock(self, part, pts, ramp, bias=0., joins=None, shine=.45, gain=.75):
        """One lock of hair, thick at the root and running to a point,
        with the shine across its middle."""
        c = np.array(pts, float)
        self.limb(part, pts, ramp, joins if joins is not None else (part,), bias=bias, gain=gain, line=1)
        i = len(c) * shine
        p = c[min(len(c) - 1, int(i))]
        self.shade(p[0], p[1], 2.2, 1.6, .22, part=part)

    def fur(self, part, pts, ramp="fur", joins=(), ang=1.4, spread=.35, length=4., w=1.0, bias=0., rows=None):
        """Hide laid in overlapping tufts, the lower ones first, each dark
        at the root and light at the tip."""
        self.limb(part, pts, ramp, joins, bias=bias - .16, gain=.55)
        c = curve(pts, .5)
        tufts = []
        for x, y, r in c:
            for _ in range(1):
                q, d = self.rng.uniform(-1, 1), self.rng.uniform(-1, 1)
                if q * q + d * d < 1:
                    tufts.append((x + q * r, y + d * r, (q - d) / 1.4))
        tufts.sort(key=lambda t: -(t[1] * math.sin(ang) + t[0] * math.cos(ang)))
        for x, y, side in tufts:
            a = ang + self.rng.uniform(-spread, spread) - .25 * side
            L = length * self.rng.uniform(.75, 1.2)
            ex, ey = x + math.cos(a) * L, y + math.sin(a) * L
            t = .26 + .22 * side + bias + self.rng.uniform(-.07, .07)
            n = 7
            for k in range(n):
                g = k / (n - 1)
                px, py = x + (ex - x) * g, y + (ey - y) * g
                ww = w * (1 - g) ** .6 * 1.2 + .15
                m = (X - px) ** 2 + (Y - py) ** 2 <= ww * ww
                self.lay(m, t - .26 + .62 * g, ramp, part)

    def dot(self, x, y, colour, part="dot", glow=False):
        x, y = int(x), int(y)
        if 0 <= x < N and 0 <= y < N:
            s = np.s_[y * K:(y + 1) * K, x * K:(x + 1) * K]
            self.mat[s] = RAW
            self.raw[s] = rgb(colour)
            self.part[s] = self.pid(part)
            self.glow[y, x] = glow

    def art(self, x, y, text, keys, part="art", glow=False):
        for j, line in enumerate(text.strip("\n").splitlines()):
            for i, ch in enumerate(line):
                if ch in keys:
                    self.dot(x + i, y + j, keys[ch], part, glow)

    def poly(self, part, corners, ramp, tone, joins=(), line=3):
        from PIL import ImageDraw
        im = Image.new("L", (M, M))
        ImageDraw.Draw(im).polygon([((x + .5) * K, (y + .5) * K) for x, y in corners], fill=1)
        m = np.asarray(im) > 0
        self.lay(m, tone(X, Y) if callable(tone) else tone, ramp, part, joins, line)

    def blade(self, x0, y0, x1, y1, w=1.6, tip=4., ramp="steel", waist=0.):
        """A straight blade from hilt to point: a bright face, a dark one,
        and the shine broken as on polished steel."""
        L = math.hypot(x1 - x0, y1 - y0)
        ux, uy = (x1 - x0) / L, (y1 - y0) / L
        s = (X - x0) * ux + (Y - y0) * uy
        v = -(X - x0) * uy + (Y - y0) * ux
        if ux * .6 - uy * .6 < 0:
            v = -v
        width = np.minimum(w * (1 + waist * np.sin(s / L * math.pi * 2.2)), np.maximum(0, (L - s) / tip * w)) + .1
        m = (s >= 0) & (s <= L) & (abs(v) <= width)
        shine = .10 * np.sin(s * .8) + .16 * np.exp(-((s - L * .62) / 2.2) ** 2)
        t = np.where(v > .15, .80, .40) + shine - .12 * (1 - s / L)
        self.lay(m, t - self.fall * .7, ramp, "blade", ())

    SWAY = ("cape", "cloak", "mane", "train")

    def breathe(self, n):
        """The model at beat `n` of six: the chest and all above it sink a
        pixel on two of them, and hair, cloak and fire stir."""
        mat, tone, part, raw = (a.copy() for a in (self.mat, self.tone, self.part, self.raw))
        glow = self.glow.copy()
        if n % 6:
            row, col = np.mgrid[0:M, 0:M]
            turn = 2 * math.pi * n / 6
            far = np.clip((25 - X) / 15, 0, 1)
            d = np.rint(K * 1.5 * far * (np.sin(turn + Y * .16) - np.sin(Y * .16))).astype(int)
            src = np.clip(col - d, 0, M - 1)
            sway = [self.names[p] for p in self.SWAY if p in self.names]
            loose = np.isin(self.part, sway) & (self.mat >= 0)
            clear = loose | (self.mat < 0)
            from_ = loose[row, src]
            hit = clear & from_
            gone = loose & ~from_ & (self.mat[row, src] < 0)
            for a, o in ((mat, self.mat), (tone, self.tone), (part, self.part), (raw, self.raw)):
                a[hit] = o[row, src][hit]
            mat[gone] = -1
            if "fire" in self.names:
                fire = self.part == self.names["fire"]
                rows = np.nonzero(fire.any(1))[0]
                top_ = rows[0] // K
                mat[fire] = -1
                glow[:] = False
                for y in range(top_, rows[-1] // K + 1):
                    lick = max(0, 1 - (y - top_) / 7)
                    k = int(round(1.4 * lick * math.sin(turn * 2 + y * .9)))
                    for x in range(1, N - 1):
                        if fire[y * K, x * K] and 0 < x + k < N - 1 and mat[y * K, (x + k) * K] < 0:
                            t = np.s_[y * K:(y + 1) * K, (x + k) * K:(x + k + 1) * K]
                            mat[t], raw[t], part[t] = RAW, self.raw[y * K, x * K], self.names["fire"]
                            glow[y, x + k] = True
        if self.striking:
            # The legs stay. From the hips up the body goes forward and down.
            row, col = np.mgrid[0:M, 0:M]
            s = np.clip((40 - Y) / 17, 0, 1)
            sy = np.clip(row - np.rint(LEAN[1] * K * s).astype(int), 0, M - 1)
            sx = np.clip(col - np.rint(LEAN[0] * K * s).astype(int), 0, M - 1)
            mat, tone, part, raw = (a[sy, sx] for a in (mat, tone, part, raw))
            glow = np.roll(glow, (LEAN[1], LEAN[0]), (0, 1))
        elif n % 6 in (2, 3):
            cut = 36 * K                      # the hips stay, the waist gives
            for a in (mat, tone, part, raw):
                a[K:cut] = a[:cut - K].copy()
            glow[1:36] = glow[:35].copy()
        return mat, tone, part, raw, glow

    def in_hole(self, x, y):
        if not self.hole:
            return False
        a, b, rx, ry = self.hole
        return ((x - a) / (rx + .3)) ** 2 + ((y - b) / (ry + .3)) ** 2 <= 1

    def clear(self, x, y, rx, ry):
        """Leaves room for the fist that holds this."""
        d, *_ = self.egg(x, y, rx, ry, 0)
        self.mat[d <= 1] = -1
        self.hole = (x, y, rx, ry)

    def lie(self):
        """The figure on its back, head to the left, seen from above
        the feet: turned a quarter and pressed flatter."""
        out = Fig()
        out.names = self.names
        row, col = np.mgrid[0:M, 0:M]
        # Where the pixel at (row, col) stood: up the body as it goes left.
        sy = col
        sx = np.rint(M / 2 - (row - 47 * K) / .70).astype(int)
        ok = (sx >= 0) & (sx < M)
        sx = np.clip(sx, 0, M - 1)
        for name in ("mat", "tone", "part", "raw"):
            getattr(out, name)[ok] = getattr(self, name)[sy, sx][ok]
        # The light falls on what is now the upper side.
        out.tone += .10 * np.clip((47 * K - row) / (12 * K), -1, 1) - .04
        return out

    def done(self, n=0, levels=7, small=2):
        """Down to 64. Each block takes the material most of it is made
        of. The tones are smoothed within a part, cut to a few inks, and
        patches of fewer than `small` pixels join their neighbours, so
        that the figure is built of clear shapes. The outline takes the
        darkest ink of what it goes round, not black."""
        B = lambda a: a.reshape(N, K, N, K).transpose(0, 2, 1, 3).reshape(N, N, K * K)
        mat, tone, part, raw, glow = self.breathe(n)
        mat, part = B(mat), B(part)
        tone = .09 + .91 * np.maximum(B(tone), 0) ** .86 - .09 * (B(tone) < 0)
        raw = raw.reshape(N, K, N, K, 3).transpose(0, 2, 1, 3, 4).reshape(N, N, K * K, 3)
        top = np.full((N, N), -1)
        who = np.zeros((N, N), int)
        val = np.zeros((N, N))
        out = np.zeros((N, N, 4), np.uint8)
        for y in range(1, N - 1):
            for x in range(1, N - 1):
                b = mat[y, x]
                if (b >= 0).sum() < 8:
                    continue
                v, c = np.unique(b[b >= 0], return_counts=True)
                k = top[y, x] = v[c.argmax()]
                s = b == k
                pv, pc = np.unique(part[y, x][s], return_counts=True)
                who[y, x] = pv[pc.argmax()]
                if k == RAW:
                    out[y, x, :3] = raw[y, x][s][0]
                else:
                    val[y, x] = tone[y, x][s].mean()
        live = (top >= 0) & (top != RAW)
        soft = val.copy()
        for y, x in zip(*np.nonzero(live)):
            acc = wt = 0
            for j in (-1, 0, 1):
                for i in (-1, 0, 1):
                    if live[y + j, x + i] and top[y + j, x + i] == top[y, x] and who[y + j, x + i] == who[y, x] \
                            and abs(val[y + j, x + i] - val[y, x]) < .13:
                        w = (6, 2, 1)[abs(i) + abs(j)]
                        acc += w * val[y + j, x + i]
                        wt += w
            soft[y, x] = acc / wt
        idx = np.clip((soft * levels).astype(int), 0, levels - 1)
        for _ in range(3):
            seen = np.zeros((N, N), bool)
            for y, x in zip(*np.nonzero(live)):
                if seen[y, x]:
                    continue
                patch, stack = [], [(y, x)]
                seen[y, x] = True
                beside = {}
                while stack:
                    j, i = stack.pop()
                    patch.append((j, i))
                    for q, p in ((j + 1, i), (j - 1, i), (j, i + 1), (j, i - 1)):
                        if not live[q, p] or top[q, p] != top[y, x]:
                            continue
                        if idx[q, p] == idx[y, x]:
                            if not seen[q, p]:
                                seen[q, p] = True
                                stack.append((q, p))
                        else:
                            beside[idx[q, p]] = beside.get(idx[q, p], 0) + 1
                if len(patch) < small and beside:
                    near = min(beside, key=lambda n: (abs(n - idx[y, x]), -beside[n]))
                    for j, i in patch:
                        idx[j, i] = near
        pick = np.rint(np.linspace(0, 7, levels)).astype(int)
        for y, x in zip(*np.nonzero(live)):
            out[y, x, :3] = RAMPS[MATS[top[y, x]]][pick[idx[y, x]]]
        solid = top >= 0
        out[solid, 3] = 255
        # The cold light: one line down the back, on dark stuff only.
        cold = {"black": 3, "iron": 4, "hair": 4}
        for y in range(1, N - 1):
            for x in range(1, 34):
                if live[y, x] and not solid[y, x - 1] and MATS[top[y, x]] in cold and idx[y, x] < 3:
                    out[y, x, :3] = RAMPS["hair"][cold[MATS[top[y, x]]]]
        self.edge = np.zeros((N, N), bool)    # the outline alone
        for y in range(N):
            for x in range(N):
                if solid[y, x] or self.in_hole(x, y - (n % 6 in (2, 3))):
                    continue
                best = None
                for i, j in ((x - 1, y), (x, y + 1), (x + 1, y), (x, y - 1)):
                    if 0 <= i < N and 0 <= j < N and solid[j, i] and not glow[j, i]:
                        c = rgb(INK) if top[j, i] == RAW else RAMPS[MATS[top[j, i]]][0]
                        if best is None or sum(c) > sum(best):
                            best = c
                if best is not None:
                    out[y, x] = (*best, 255)
                    self.edge[y, x] = True
        return Image.fromarray(out, "RGBA")
