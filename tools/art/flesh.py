"""Round bodies drawn a pixel at a time, for a creature larger than a tile.

The other creatures are typed as text. A beast of 96 pixels is mostly long
round limbs, so here a limb is a line of points with a width at each, lit
from above and to the left and cut down to the few inks of a ramp.
"""

from __future__ import annotations

import math

import numpy as np
from PIL import Image, ImageDraw

LIGHT = np.array((-0.42, -0.74, 0.52))
LIGHT = LIGHT / np.linalg.norm(LIGHT)


def rgb(text: str) -> tuple[int, int, int]:
    return tuple(int(text[i:i + 2], 16) for i in (1, 3, 5))


def curve(points, step=0.25):
    """A smooth line through `points`, each (x, y, half width): the places
    along it, their widths, and how far along each is, in pixels."""
    p = np.array(points, float)
    p = np.vstack((2 * p[0] - p[1], p, 2 * p[-1] - p[-2]))
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        n = max(2, int(np.hypot(*(c - b)[:2]) / step))
        for t in np.arange(n) / n:
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t
                              + (3 * b - a - 3 * c + d) * t ** 3))
    out.append(p[-2])
    out = np.array(out)
    along = np.concatenate(((0,), np.cumsum(np.hypot(*np.diff(out[:, :2], axis=0).T))))
    return out[:, :2], np.maximum(out[:, 2], 0.3), along


class Flesh:
    def __init__(self, size: int, ink: str):
        self.size = size
        self.ink = rgb(ink)
        self.colour = np.zeros((size, size, 4), np.uint8)
        # What was painted last on each pixel, so that a limb can grow out
        # of a body without a line between them.
        self.part = np.full((size, size), "", object)

    def put(self, x, y, colour, part=None):
        x, y = int(x), int(y)
        if 0 <= x < self.size and 0 <= y < self.size:
            self.colour[y, x] = (*colour, 255)
            if part is not None:
                self.part[y, x] = part

    def outline(self, mask, joins=()):
        """The silhouette of a new part, in ink, but not over what it
        grows out of."""
        wide = mask.copy()
        wide[1:] |= mask[:-1]
        wide[:-1] |= mask[1:]
        wide[:, 1:] |= mask[:, :-1]
        wide[:, :-1] |= mask[:, 1:]
        for y, x in zip(*np.nonzero(wide & ~mask)):
            if self.part[y, x] not in joins:
                self.put(x, y, self.ink, "ink")

    def tube(self, name, points, ramp, joins=(), skin=None, bias=0.0):
        """A limb. `ramp` runs dark to light. `skin(s, u, tone)` may change
        the tone at `s` pixels along and `u` across, -1 to 1, or give a
        colour of its own."""
        inks = [rgb(c) for c in ramp]
        line, wide, along = curve(points)
        ys, xs = np.mgrid[0:self.size, 0:self.size]
        dx = xs[..., None] - line[None, None, :, 0]
        dy = ys[..., None] - line[None, None, :, 1]
        off = np.sqrt(dx * dx + dy * dy)
        near = (off / wide).argmin(axis=2)
        far = np.take_along_axis(off, near[..., None], 2)[..., 0] / wide[near]
        mask = far <= 1.0
        self.outline(mask, joins)
        heading = np.gradient(line, axis=0)
        heading /= np.maximum(np.hypot(*heading.T), 1e-6)[:, None]
        for y, x in zip(*np.nonzero(mask)):
            i = near[y, x]
            ex, ey = x - line[i, 0], y - line[i, 1]
            d = min(1.0, far[y, x])
            across = (heading[i, 0] * ey - heading[i, 1] * ex) / wide[i]
            length = math.hypot(ex, ey) or 1.0
            normal = np.array((ex / length * d, ey / length * d, math.sqrt(1 - d * d)))
            tone = 0.18 + 0.86 * max(0.0, float(normal @ LIGHT)) + bias
            if skin:
                tone = skin(along[i], across, tone)
            if isinstance(tone, tuple):
                self.put(x, y, tone, name)
            else:
                k = min(len(inks) - 1, max(0, int(tone * len(inks))))
                self.put(x, y, inks[k], name)

    def shape(self, name, corners, ramp, tone, joins=(), outline=True):
        """A flat piece. `tone(x, y)` shades it, from 0 to 1."""
        k = 4
        big = Image.new("L", (self.size * k, self.size * k))
        ImageDraw.Draw(big).polygon([((x + .5) * k, (y + .5) * k) for x, y in corners], fill=255)
        mask = np.asarray(big.resize((self.size, self.size), Image.BOX)) >= 120
        if outline:
            self.outline(mask, joins)
        inks = [rgb(c) for c in ramp]
        for y, x in zip(*np.nonzero(mask)):
            t = tone(x, y)
            if isinstance(t, tuple):
                self.put(x, y, t, name)
            else:
                self.put(x, y, inks[min(len(inks) - 1, max(0, int(t * len(inks))))], name)
        return mask

    def image(self) -> Image.Image:
        return Image.fromarray(self.colour, "RGBA")
