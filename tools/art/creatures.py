"""Creature and character strips.

Each strip has four square frames, facing right:

    0  idle
    1  idle, second beat (breathing, flicker, twitch)
    2  attack
    3  dead: what is left on the floor

Frames not drawn by hand are derived from the idle frame: the second idle
beat drops the upper body by a pixel, the attack leans two pixels forward,
and the dead frame lays the body on its side and darkens it.
Mirror the strip horizontally for a creature facing left.

Entries are dicts with "idle" (required) and optional "idle2", "attack",
"dead" texts or assembled sprites. Frame size defaults to 32.
"""

from __future__ import annotations

from PIL import Image

from pixel import Sprite, fit

FRAMES = ("idle", "idle2", "attack", "dead")


def _bbox(sprite: Sprite):
    return sprite.image.getchannel("A").point(lambda a: 255 if a > 40 else 0).getbbox()


def breathe(base: Sprite) -> Sprite:
    """Drops everything above the waist by one pixel."""
    box = _bbox(base)
    if not box:
        return base.copy()
    top, bottom = box[1], box[3]
    cut = top + (bottom - top) * 55 // 100
    img = base.image.copy()
    w, _ = img.size
    upper = base.image.crop((0, 0, w, cut))
    img.paste((0, 0, 0, 0), (0, 0, w, cut + 1))
    img.paste(base.image.crop((0, cut + 1, w, cut + 2)), (0, cut + 1))
    img.alpha_composite(upper, (0, 1))
    return Sprite(img)


def lunge(base: Sprite) -> Sprite:
    return base.shift(2, 0)


def fallen(base: Sprite) -> Sprite:
    """Lays the creature on its side, feet to the left, on the tile floor."""
    box = _bbox(base)
    body = Sprite(base.image.crop(box)).rot270().darken(0.72)
    w, h = base.size
    bw, bh = body.size
    if bw > w or bh > h:
        body = Sprite(body.image.resize((min(bw, w), min(bh, h)), Image.NEAREST))
        bw, bh = body.size
    return body.on_canvas(w, h, (w - bw) // 2, h - bh - 2)


def frames_for(entry: dict) -> list[Sprite]:
    size = entry.get("size", 32)

    def frame(key):
        art = entry[key]
        sprite = art if isinstance(art, Sprite) else Sprite.parse(art)
        return fit(sprite, size, size, "bottom")

    idle = frame("idle")
    out = [idle]
    for key, derive in (("idle2", breathe), ("attack", lunge), ("dead", fallen)):
        if key in entry:
            out.append(frame(key))
        else:
            out.append(derive(idle))
    return out
