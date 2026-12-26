"""The sheets a looter is laid together from, into godot/art/heroic/looter/.

    python3 tools/art/looters_build.py              # all of them
    python3 tools/art/looters_build.py robe hair    # those whose names begin so

One sheet for each plane of each piece (`robe_trunk`), and for each head,
hair, beard and mark. A row is one body, in the order of `BODIES`; what is
the same on all of them has one row. The columns are six idle frames, the
strike and the figure fallen. Skin is drawn in the ramp `skin`, hair in
`hair`, eyes in `EYES` and cloth that comes in colours in `dye`: the game
(`wardrobe.rs`) puts others in their place.

The outline of hair and beards has an alpha of 254. The game leaves it out
where the head is behind it, or it would draw a black line round the face.
"""
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import bodies
import garments
import heroes
import numpy as np
from heroes import Fig, Kit
from PIL import Image

OUT = Path(__file__).resolve().parents[2] / "godot" / "art" / "heroic" / "looter"


def row(fn, *args, outline=""):
    out = Image.new("RGBA", (64 * 8, 64))

    def put(i, f, n=0):
        a = np.asarray(f.done(n)).copy()
        if outline == "soft":
            a[f.edge, 3] = 254
        elif outline == "none":
            a[f.edge] = 0
        out.paste(Image.fromarray(a), (64 * i, 0))

    for strike in (False, True):
        heroes.KIT = Kit(strike=strike)
        f = Fig(3)
        fn(f, *args)
        heroes.KIT = Kit()
        if strike:
            put(6, f)
        else:
            for n in range(6):
                put(n, f, n)
            put(7, f.lie())
    return out


def on_each(fn):
    rows = [row(fn, b) for b in bodies.BODIES]
    if all(r.tobytes() == rows[0].tobytes() for r in rows):
        rows = rows[:1]
    out = Image.new("RGBA", (rows[0].width, 64 * len(rows)))
    for i, r in enumerate(rows):
        out.paste(r, (0, 64 * i))
    return out


def jobs():
    yield "skin_trunk", ("each", bodies.trunk)
    yield "skin_arms", ("each", bodies.arms)
    for face in bodies.MEN + bodies.WOMEN:
        yield f"face_{face}", ("one", bodies.head, "", face, "skin", bodies.EYES)
    for hair in bodies.HAIRS:
        yield f"hair_{hair}", ("one", bodies.hair, "soft", hair)
        yield f"hair_{hair}_back", ("one", bodies.hair_back, "", hair)
    for beard in bodies.BEARDS:
        yield f"beard_{beard}", ("one", bodies.beard, "soft", beard, "hair")
    for mark in bodies.MARKS:
        yield f"mark_{mark}", ("one", bodies.mark, "none", mark)
    for kind, planes in garments.WEAR.items():
        for plane in planes:
            yield f"{kind}_{plane}", ("wear", kind, plane)


def make(job):
    name, (how, fn, *rest) = job
    if how == "each":
        im = on_each(fn)
    elif how == "wear":
        im = on_each(garments.WEAR[fn][rest[0]])
    else:
        outline, *args = rest
        im = row(fn, *args, outline=outline)
    if im.getbbox() is None:
        return name, False
    im.save(OUT / f"{name}.png")
    return name, True


def main(only):
    OUT.mkdir(parents=True, exist_ok=True)
    todo = [j for j in jobs() if not only or any(j[0].startswith(o) for o in only)]
    with ProcessPoolExecutor() as pool:
        for name, drawn in pool.map(make, todo):
            print(name if drawn else f"{name}: nothing on it", flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
