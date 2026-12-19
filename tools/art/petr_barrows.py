"""Petr's own barrow chamber art (burrowset*.png, from his Dungeon Blade
Drive folder, 2020), cut into pieces the game can place.

The sources in tools/art/petr_source/ are kept untouched. They are drawn
at 64 pixels per grid cell, like spr_barrows_tileset_2, so the game draws
them at half size into 32 px tiles. Every piece is cut on that 64 px grid:
cell (col, row) of a chamber image is the 64x64 square at (col*64, row*64).

The black backdrop Petr painted around the pieces becomes transparent; the
black outline pixels along the stones are kept.
"""

from __future__ import annotations

from pathlib import Path

import numpy as np
from PIL import Image

SRC = Path(__file__).resolve().parent / "petr_source"
CELL = 64

FLOOR = {(72, 62, 47), (64, 53, 39), (55, 45, 31)}
STRAY = (255, 113, 253)


def _load(name: str) -> np.ndarray:
    return np.array(Image.open(SRC / name).convert("RGBA"))


def _backdrop(px: np.ndarray) -> np.ndarray:
    """Pixels of the painted black backdrop (or already transparent):
    black reached from the image border through black, less a one pixel
    outline kept around everything else."""
    h, w = px.shape[:2]
    black = (px[..., 3] == 0) | ((px[..., :3] == 0).all(-1))
    seen = np.zeros((h, w), bool)
    stack = [(y, x) for x in range(w) for y in (0, h - 1) if black[y, x]]
    stack += [(y, x) for y in range(h) for x in (0, w - 1) if black[y, x]]
    for y, x in stack:
        seen[y, x] = True
    while stack:
        y, x = stack.pop()
        for ny, nx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
            if 0 <= ny < h and 0 <= nx < w and black[ny, nx] and not seen[ny, nx]:
                seen[ny, nx] = True
                stack.append((ny, nx))
    # Keep black that touches a coloured pixel: it is the stones' outline.
    coloured = ~black
    near = np.zeros_like(coloured)
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            near |= np.roll(np.roll(coloured, dy, 0), dx, 1)
    opaque_black = (px[..., 3] > 0) & ((px[..., :3] == 0).all(-1))
    return seen & ~(near & opaque_black)


def _clean(px: np.ndarray) -> np.ndarray:
    out = px.copy()
    out[_backdrop(px)] = (0, 0, 0, 0)
    stray = (out[..., :3] == STRAY).all(-1)
    out[stray] = (0, 0, 0, 0)
    return out


def _labels(px: np.ndarray) -> tuple[np.ndarray, list[tuple[float, float]]]:
    """Labels the opaque pieces (8-connected); returns the label image and
    each label's bounding box (x0, y0, x1, y1), label n at index n - 1."""
    h, w = px.shape[:2]
    solid = px[..., 3] > 0
    lab = np.zeros((h, w), np.int32)
    centres = []
    for sy, sx in zip(*np.nonzero(solid)):
        if lab[sy, sx]:
            continue
        n = len(centres) + 1
        lab[sy, sx] = n
        stack = [(sy, sx)]
        bx0, by0, bx1, by1 = sx, sy, sx, sy
        while stack:
            y, x = stack.pop()
            bx0, by0, bx1, by1 = min(bx0, x), min(by0, y), max(bx1, x), max(by1, y)
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    ny, nx = y + dy, x + dx
                    if 0 <= ny < h and 0 <= nx < w and solid[ny, nx] and not lab[ny, nx]:
                        lab[ny, nx] = n
                        stack.append((ny, nx))
        centres.append((bx0, by0, bx1 + 1, by1 + 1))
    return lab, centres


def _pieces_in(px: np.ndarray, labels, box: tuple[int, int, int, int]) -> np.ndarray:
    """Keeps only the pieces lying inside `box`, give or take half a cell
    of stone overhanging the grid."""
    lab, boxes = labels
    x0, y0, x1, y1 = box
    m = CELL // 2
    keep = [i + 1 for i, (a, b, c, d) in enumerate(boxes)
            if a >= x0 - m and b >= y0 - m and c <= x1 + m and d <= y1 + m]
    out = px.copy()
    out[~np.isin(lab, keep)] = (0, 0, 0, 0)
    return out


def _crop(px: np.ndarray, box: tuple[int, int, int, int]) -> Image.Image:
    x0, y0, x1, y1 = box
    return Image.fromarray(px[y0:y1, x0:x1])


def cell_map(img: Image.Image) -> str:
    """One character per 64 px cell: `.` floor, `#` wall, space for
    nothing. A cell is floor when most of it is floor colour."""
    px = np.array(img)
    rows = []
    for cy in range(0, img.height, CELL):
        row = ""
        for cx in range(0, img.width, CELL):
            c = px[cy:cy + CELL, cx:cx + CELL].reshape(-1, 4)
            solid = c[:, 3] > 0
            floor = sum(tuple(p[:3]) in FLOOR for p in c[solid])
            n = len(c)
            if floor / n > 0.5:
                row += "."
            elif solid.sum() / n > 0.25:
                row += "#"
            else:
                row += " "
        rows.append(row.rstrip())
    return "\n".join(rows) + "\n"


def _strip(frames: list[Image.Image]) -> Image.Image:
    w, h = frames[0].size
    out = Image.new("RGBA", (w * len(frames), h), (0, 0, 0, 0))
    for i, f in enumerate(frames):
        out.alpha_composite(f, (i * w, 0))
    return out


# Each chamber: source sheet, its 64 px grid box, and the chamber whose
# floor plan it shares (the open versions have no floor to measure).
CHAMBERS = {
    "octagon": ("burrowset_pillars.png", (320, 256, 896, 832), None),
    "octagon_open": ("burrowset_pillars_nofloor.png", (320, 256, 896, 832), "octagon"),
    "octagon_passage": ("burrowset1.png", (0, 64, 576, 640), None),
    "hall": ("burrowset_pillars.png", (960, 256, 1536, 576), None),
    "hall_open": ("burrowset_pillars_nofloor.png", (960, 256, 1536, 576), "hall"),
}


def build() -> dict[str, Image.Image]:
    out: dict[str, Image.Image] = {}
    cleaned = {name: _clean(_load(name)) for name in
               ("burrowset1.png", "burrowset_pillars.png", "burrowset_pillars_nofloor.png")}
    labels = {name: _labels(px) for name, px in cleaned.items()}
    for name, (src, box, _) in CHAMBERS.items():
        out[f"chambers/{name}.png"] = _crop(_pieces_in(cleaned[src], labels[src], box), box)

    px = cleaned["burrowset_pillars.png"]
    # The twelve wall-end squares: four across, three down, from (1024, 640).
    ends = [_crop(px, (1024 + c * 128, 640 + r * 128, 1088 + c * 128, 704 + r * 128))
            for r in range(3) for c in range(4)]
    out["chambers/wall_ends.png"] = _strip(ends)
    # Three upright stones, each three cells tall, centred in 64 px frames.
    stones = []
    for x0, x1 in ((849, 883), (911, 947), (977, 1009)):
        piece = _crop(px, (x0, 704, x1, 897))
        frame = Image.new("RGBA", (CELL, 3 * CELL), (0, 0, 0, 0))
        frame.alpha_composite(piece, ((CELL - piece.width) // 2, 0))
        stones.append(frame)
    out["chambers/upright_stones.png"] = _strip(stones)
    # A short run of facing stones, two cells.
    out["chambers/facing_stones.png"] = _crop(px, (1600, 64, 1728, 128))
    # Floor plans, one character per cell.
    for name, (_, _, plan) in CHAMBERS.items():
        out[f"chambers/{name}.txt"] = cell_map(out[f"chambers/{plan or name}.png"])
    return out


if __name__ == "__main__":
    for path, value in build().items():
        if isinstance(value, str):
            print(path)
            print(value)
