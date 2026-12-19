"""Tiny pixel-art toolkit for Dungeon Blade's sprites.

Sprites are written as text: one character per pixel, looked up in a
palette. `.` is transparent. The shared palette below keeps every sprite in
the same colours as the original GameMaker art (flat colours, few shades,
a light yellow outline for the highlighted frame).

Run `python3 tools/art/build.py` to regenerate every PNG under godot/art.
"""

from __future__ import annotations

from PIL import Image

RGBA = tuple[int, int, int, int]

# The outline the original sprites use for their highlighted frame.
HIGHLIGHT: RGBA = (255, 251, 204, 255)
SHADOW: RGBA = (0, 0, 0, 70)


def _c(hexstr: str, a: int = 255) -> RGBA:
    h = hexstr.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


PALETTE: dict[str, RGBA] = {
    ".": (0, 0, 0, 0),
    # Outline and ink
    "k": _c("1a1412"),
    "K": _c("3a2c24"),
    # Iron and steel, dark to light
    "1": _c("3c4048"),
    "2": _c("6e747e"),
    "3": _c("a5aab2"),
    "4": _c("dce0e4"),
    # Stone, dark to light
    "5": _c("37373c"),
    "6": _c("5a5a5f"),
    "7": _c("828287"),
    "8": _c("afafb2"),
    # Gold and bronze
    "o": _c("8c5a19"),
    "O": _c("cd9628"),
    "G": _c("fad764"),
    # Copper
    "c": _c("96482a"),
    "C": _c("c8703c"),
    # Bronze
    "%": _c("5f4520"),
    "&": _c("9c7438"),
    "*": _c("c9a564"),
    # Wood
    "w": _c("46301a"),
    "W": _c("734b28"),
    "L": _c("a06e3c"),
    # Leather
    "l": _c("5a371e"),
    "m": _c("82552d"),
    "n": _c("aa7846"),
    # Linen and cloth
    "e": _c("968c73"),
    "E": _c("c8bea0"),
    "F": _c("ebe4cd"),
    # Red
    "r": _c("78191a"),
    "R": _c("b92823"),
    "p": _c("e65a46"),
    # Blue
    "b": _c("1e3278"),
    "B": _c("3c6ec8"),
    "v": _c("96c8fa"),
    # Green
    "q": _c("1e4628"),
    "Q": _c("3c783c"),
    "h": _c("82be5a"),
    # Purple
    "u": _c("461e5a"),
    "U": _c("8246a0"),
    "V": _c("c08ce0"),
    # Clay and pottery
    "t": _c("6e3723"),
    "T": _c("a55a37"),
    "s": _c("cd8c5a"),
    # Bone
    "i": _c("968c6e"),
    "I": _c("cdc3a5"),
    "J": _c("f0ebd7"),
    # Skin
    "f": _c("965f46"),
    "d": _c("c88c69"),
    "D": _c("e6b48c"),
    # Spirit glow (part transparent)
    "x": _c("5a96a5", 200),
    "X": _c("a0dce6", 220),
    "y": _c("e6faff", 235),
    "z": _c("5a96a5", 110),
    # Fire
    "a": _c("e6461e"),
    "A": _c("faaa32"),
    "H": _c("fff096"),
    # Parchment
    "P": _c("dcc896"),
    "M": _c("aa9164"),
    # Pure white and black
    "Z": _c("ffffff"),
    "N": _c("000000"),
    # Dead flesh and deep shadow
    "S": _c("7a8261"),
    "9": _c("4e5640"),
    "0": _c("2d2837"),
    "Y": _c("5a0a0f"),
    # Grave mould and rot
    "g": _c("aac83c"),
    "j": _c("6e8228"),
}


# Keys that draw a two-colour checker, for mail and woven textures.
CHECKERS: dict[str, tuple[str, str]] = {
    "#": ("3", "2"),  # chainmail
    "=": ("E", "e"),  # coarse linen
    "~": ("n", "m"),  # rough leather
}


class Sprite:
    """An RGBA image built from text rows."""

    def __init__(self, image: Image.Image):
        self.image = image

    @classmethod
    def parse(cls, text: str, extra: dict[str, RGBA] | None = None) -> "Sprite":
        pal = dict(PALETTE)
        if extra:
            pal.update(extra)
        rows = [r for r in (line.strip() for line in text.strip("\n").splitlines()) if r]
        width = max(len(r) for r in rows)
        # Rows may leave out trailing transparent pixels.
        rows = [r.ljust(width, ".") for r in rows]
        img = Image.new("RGBA", (width, len(rows)), (0, 0, 0, 0))
        px = img.load()
        for y, row in enumerate(rows):
            for x, ch in enumerate(row):
                if ch in CHECKERS:
                    a, b = CHECKERS[ch]
                    px[x, y] = pal[a] if (x + y) % 2 else pal[b]
                    continue
                if ch not in pal:
                    raise KeyError(f"unknown palette key {ch!r} in row {y}: {row}")
                px[x, y] = pal[ch]
        return cls(img)

    @property
    def size(self) -> tuple[int, int]:
        return self.image.size

    def copy(self) -> "Sprite":
        return Sprite(self.image.copy())

    def flip_x(self) -> "Sprite":
        return Sprite(self.image.transpose(Image.Transpose.FLIP_LEFT_RIGHT))

    def flip_y(self) -> "Sprite":
        return Sprite(self.image.transpose(Image.Transpose.FLIP_TOP_BOTTOM))

    def rot90(self) -> "Sprite":
        """Quarter turn clockwise."""
        return Sprite(self.image.transpose(Image.Transpose.ROTATE_270))

    def rot270(self) -> "Sprite":
        return Sprite(self.image.transpose(Image.Transpose.ROTATE_90))

    def shift(self, dx: int, dy: int) -> "Sprite":
        out = Image.new("RGBA", self.size, (0, 0, 0, 0))
        out.alpha_composite(self.image, (max(dx, 0), max(dy, 0)),
                            (max(-dx, 0), max(-dy, 0)))
        return Sprite(out)

    def recolor(self, mapping: dict[RGBA, RGBA]) -> "Sprite":
        img = self.image.copy()
        px = img.load()
        w, h = img.size
        for y in range(h):
            for x in range(w):
                if px[x, y] in mapping:
                    px[x, y] = mapping[px[x, y]]
        return Sprite(img)

    def recolor_keys(self, mapping: dict[str, str]) -> "Sprite":
        return self.recolor({PALETTE[a]: PALETTE[b] for a, b in mapping.items()})

    def darken(self, factor: float) -> "Sprite":
        img = self.image.copy()
        px = img.load()
        w, h = img.size
        for y in range(h):
            for x in range(w):
                r, g, b, a = px[x, y]
                if a:
                    px[x, y] = (int(r * factor), int(g * factor), int(b * factor), a)
        return Sprite(img)

    def fade(self, alpha: float) -> "Sprite":
        img = self.image.copy()
        px = img.load()
        w, h = img.size
        for y in range(h):
            for x in range(w):
                r, g, b, a = px[x, y]
                if a:
                    px[x, y] = (r, g, b, int(a * alpha))
        return Sprite(img)

    def outlined(self, color: RGBA) -> "Sprite":
        """Adds a one pixel outline (4-neighbour) around opaque pixels."""
        img = self.image
        w, h = img.size
        src = img.load()
        out = img.copy()
        dst = out.load()
        for y in range(h):
            for x in range(w):
                if src[x, y][3] > 40:
                    continue
                for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < w and 0 <= ny < h and src[nx, ny][3] > 40:
                        dst[x, y] = color
                        break
        return Sprite(out)

    def with_shadow(self, dx: int = 1, dy: int = 1, color: RGBA = SHADOW) -> "Sprite":
        """Drops a flat shadow under the sprite, offset down and right."""
        w, h = self.size
        mask = self.image.getchannel("A").point(lambda a: color[3] if a > 40 else 0)
        shadow = Image.new("RGBA", (w, h), color[:3] + (0,))
        shadow.putalpha(mask)
        out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        out.alpha_composite(shadow, (dx, dy), (0, 0, w - dx, h - dy))
        out.alpha_composite(self.image)
        return Sprite(out)

    def on_canvas(self, w: int, h: int, x: int | None = None, y: int | None = None) -> "Sprite":
        """Places the sprite on a bigger transparent canvas, centred by default."""
        sw, sh = self.size
        out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        out.alpha_composite(self.image, ((w - sw) // 2 if x is None else x,
                                         (h - sh) // 2 if y is None else y))
        return Sprite(out)

    def over(self, other: "Sprite", x: int = 0, y: int = 0) -> "Sprite":
        """Draws `other` on top of this sprite at (x, y)."""
        out = self.image.copy()
        out.alpha_composite(other.image, (x, y))
        return Sprite(out)


def fit(sprite: Sprite, w: int, h: int, valign: str = "center") -> Sprite:
    """Puts a sprite on a w x h canvas: centred across, and vertically
    centred, top or bottom aligned."""
    sw, sh = sprite.size
    assert sw <= w and sh <= h, f"{sprite.size} does not fit {(w, h)}"
    y = {"center": (h - sh) // 2, "top": 0, "bottom": h - sh}[valign]
    return sprite.on_canvas(w, h, (w - sw) // 2, y)


def diagonal(sprite: Sprite, axis: int, length: int, size: int = 32) -> Sprite:
    """Lays a vertical item (point up) diagonally on a tile, the way a
    sword or torch lies on the floor in the original art.

    Each row of `sprite` becomes one step along the diagonal from the lower
    left to the upper right; `axis` is the column of the item's spine.
    Rows are resampled to `length` steps, so long items shrink to fit."""
    src = sprite.image.load()
    sw, sh = sprite.size
    # Only keep rows that have something in them.
    used = [y for y in range(sh) if any(src[x, y][3] for x in range(sw))]
    top, bottom = used[0], used[-1]
    span = bottom - top + 1
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    dst = out.load()
    pts = {}
    for i in range(length):
        # Step i = 0 is the butt (bottom row), the last step is the tip.
        row = bottom - min(span - 1, round(i * (span - 1) / max(1, length - 1)))
        for col in range(sw):
            c = src[col, row]
            if not c[3]:
                continue
            k = col - axis
            if k >= 0:
                ox, oy = (k + 1) // 2, k // 2
            else:
                ox, oy = -((-k + 1) // 2), -((-k) // 2)
            pts[(i + ox, -i + oy)] = c
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    w, h = max(xs) - min(xs) + 1, max(ys) - min(ys) + 1
    assert w <= size - 2 and h <= size - 2, f"diagonal item {w}x{h} too big"
    x0 = (size - w) // 2 - min(xs)
    y0 = (size - h) // 2 - min(ys)
    for (x, y), c in pts.items():
        dst[x + x0, y + y0] = c
    return Sprite(out)


def inner_highlight(sprite: Sprite, color: RGBA = HIGHLIGHT) -> Sprite:
    """Highlighted frame for things that fill their tile (chests, walls,
    coffins): the outermost ring of opaque pixels turns light yellow, as on
    the original chest and door sprites."""
    img = sprite.image.copy()
    src = sprite.image.load()
    dst = img.load()
    w, h = img.size
    for y in range(h):
        for x in range(w):
            if src[x, y][3] <= 40:
                continue
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nx, ny = x + dx, y + dy
                if not (0 <= nx < w and 0 <= ny < h) or src[nx, ny][3] <= 40:
                    dst[x, y] = color
                    break
    return Sprite(img)


def states(frames: list[Sprite], inner: bool = True) -> list[Sprite]:
    """Expands one frame per state into (plain, highlighted) pairs, the
    frame order the original structure sprites use."""
    out = []
    for f in frames:
        out.append(f)
        out.append(inner_highlight(f) if inner else f.outlined(HIGHLIGHT))
    return out


def strip(frames: list[Sprite]) -> Image.Image:
    """Lays frames left to right, as the original GameMaker exports do."""
    w, h = frames[0].size
    for f in frames:
        assert f.size == (w, h), f"frame size {f.size} != {(w, h)}"
    out = Image.new("RGBA", (w * len(frames), h), (0, 0, 0, 0))
    for i, f in enumerate(frames):
        out.alpha_composite(f.image, (i * w, 0))
    return out


def ground_frames(sprite: Sprite, shadow: bool = True) -> list[Sprite]:
    """A 32x32 item lying on a tile: plain and highlighted frames."""
    base = sprite.on_canvas(32, 32) if sprite.size != (32, 32) else sprite
    plain = base.with_shadow() if shadow else base
    return [plain, base.outlined(HIGHLIGHT)]


def line(sprite_size: tuple[int, int], points: list[tuple[int, int]], key: str) -> Sprite:
    img = Image.new("RGBA", sprite_size, (0, 0, 0, 0))
    px = img.load()
    for x, y in points:
        px[x, y] = PALETTE[key]
    return Sprite(img)


def diag(x0: int, y0: int, length: int, dx: int = 1, dy: int = -1) -> list[tuple[int, int]]:
    return [(x0 + i * dx, y0 + i * dy) for i in range(length)]
