"""Pictures for the pack and the floor of what is worn in layers: each piece
as `garments.py` puts it on a body, with nobody in it.

The model is finer than the picture, so a small thing is looked at closer
instead of being made larger."""
import heroes
import numpy as np
from bodies import BY_NAME
from garments import WEAR
from PIL import Image
from pixel import Sprite
from sculpt import K, M, RAMPS, X, Y, Fig

# The cells each takes in a pack, and the part of the figure to look at
# where that is not all of it.
NEAR_ARM = (6, 14, 27, 50)
NEAR_LEG = (8, 34, 30, 64)
WORN = {
    "wool_tunic": (2, 2), "padded_jack": (2, 2), "hide_vest": (2, 2), "robe": (2, 2),
    "studded_coat": (2, 2), "scale_coat": (2, 3), "mail_hauberk": (2, 3), "cuirass": (2, 3),
    "breastplate": (2, 3), "wool_cloak": (2, 2), "dark_cloak": (2, 2), "fur_cloak": (2, 2),
    "surcoat": (2, 2), "leather_bracers": (1, 1, NEAR_ARM), "armguards": (1, 1, NEAR_ARM),
    "mail_mittens": (1, 1, NEAR_ARM), "gauntlets": (1, 1, NEAR_ARM), "wool_trousers": (2, 2),
    "hide_kilt": (1, 1), "greaves": (2, 2), "leg_plates": (2, 2), "fur_boots": (1, 1, NEAR_LEG),
    "nailed_boots": (1, 1, NEAR_LEG), "felt_hat": (1, 1), "wool_hood": (1, 1), "wolf_hood": (1, 1),
    "skullcap": (1, 1), "nasal_helm": (2, 2), "horned_helm": (2, 2), "crested_helm": (2, 2),
    "great_helm": (2, 2),
}
# What has a hole for a neck.
COLLAR = ("wool_tunic", "padded_jack", "robe", "studded_coat", "scale_coat", "mail_hauberk", "cuirass",
          "breastplate", "surcoat")
PLANES = ("back", "trunk", "arms", "front", "head")


def model(kind, part):
    heroes.KIT = heroes.Kit()
    f = Fig(3)
    for plane in PLANES:
        if plane in WEAR[kind]:
            WEAR[kind][plane](f, BY_NAME["man_strong"])
    if kind in COLLAR:
        # Nobody's neck fills it: open to the lining at the back.
        f.mat[(Y < 16.4) & (abs(X - 32) < 5.6)] = -1
        f.lump("lining", 32, 16.6, 5.6, 2.5, "umber", bias=-.5, gain=.2)
    if part:
        x0, y0, x1, y1 = (v * K for v in part)
        out = np.ones((M, M), bool)
        out[y0:y1, x0:x1] = False
        f.mat[out] = -1
    return f


def picture(kind, width, height, part=None):
    """The piece as large as `width` by `height` pixels have room for."""
    f = model(kind, part)
    rows, cols = np.nonzero((f.mat >= 0).any(1))[0], np.nonzero((f.mat >= 0).any(0))[0]
    x0, x1, y0, y1 = cols[0], cols[-1] + 1, rows[0], rows[-1] + 1
    zoom = min((width - 2) * K / (x1 - x0), (height - 2) * K / (y1 - y0), 1.7)
    grid = (np.arange(M) - M / 2 + .5) / zoom
    row = np.floor(grid + (y0 + y1) / 2).astype(int)
    col = np.floor(grid + (x0 + x1) / 2).astype(int)
    ok = ((row >= 0) & (row < M))[:, None] & ((col >= 0) & (col < M))[None]
    at = np.ix_(np.clip(row, 0, M - 1), np.clip(col, 0, M - 1))
    for name in ("mat", "tone", "part", "raw"):
        setattr(f, name, getattr(f, name)[at])
    f.mat[~ok] = -1
    a = np.asarray(f.done()).copy()
    # Undyed: the game swaps the ramp for the colour of the piece.
    for old, new in zip(RAMPS["dye"], RAMPS["wool"]):
        a[(a[..., :3] == old).all(2), :3] = new
    im = Image.fromarray(a)
    box = im.getbbox()
    im = im.crop(box)
    if im.width > width or im.height > height:      # the outline of a tight fit
        left, top = (im.width - width + 1) // 2, (im.height - height + 1) // 2
        im = im.crop((max(0, left), max(0, top), max(0, left) + min(im.width, width), max(0, top) + min(im.height, height)))
    return im


def pictures():
    """(slug, for the pack, for the floor) of each."""
    for kind, (w, h, *part) in WORN.items():
        part = part[0] if part else None
        pack = Sprite(picture(kind, 16 * w, 16 * h, part))
        floor = Sprite(picture(kind, min(16 * w, 28), min(16 * h, 28), part))
        yield kind, (16 * w, 16 * h), pack, floor
