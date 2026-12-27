"""Writes the people, the creatures and all that is held in a hand as
sheets, into godot/art/heroic. The looters have a builder of their own
(`looters_build.py`).

    python3 tools/art/heroes_build.py            # all of them
    python3 tools/art/heroes_build.py sword      # the sheets of one

`Art::sheet` takes a picture from `art/heroic` before the one of the same
name in `art` while the art style in the options is the new one. The
sheets have the frames of `gear.py`, with one difference: there is only
what looks right (`_d`), and the game mirrors it.
"""
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from PIL import Image

import barrow_dead
import beasts
import company
import folk
import heroes
from heroes import FIST, Kit
from players import NAMES
from sculpt import Fig

ALL = {**heroes.ALL, **folk.ALL, **beasts.ALL, **barrow_dead.ALL, **company.ALL}
FALLEN = {**beasts.FALLEN, **barrow_dead.FALLEN, **company.FALLEN}
ART = Path(__file__).resolve().parents[2] / "godot" / "art"
OUT = ART / "heroic"
HELD = ["sword", "blade", "hungry", "speaking", "greatsword", "dagger", "spear", "pole", "axe", "greataxe",
        "mace", "maul", "pick", "shovel", "crowbar", "bow", "torch", "lamp", "lamp_unlit",
        "shortsword", "longsword", "falchion", "estoc", "pike", "halberd", "javelin", "warhammer", "flail", "staff",
        "hornbow", "longbow", "handbow", "crossbow", "heavybow", "sling", "flame"]
OFF = ["off_shield", "off_torch", "off_lamp", "off_lamp_unlit"]


def strip(frames):
    sheet = Image.new("RGBA", (64 * len(frames), 64))
    for n, frame in enumerate(frames):
        sheet.paste(frame, (64 * n, 0))
    return sheet


def model(name, **kit):
    heroes.KIT = Kit(**kit)
    figure = ALL[name]()
    heroes.KIT = Kit()
    return figure


def gear(kind, strike=False):
    """Something held, alone, with the fist left open round it."""
    heroes.KIT = Kit(strike=strike)
    f = Fig(1)
    if kind.startswith("off_"):
        x, y = (18.4, 40.4) if not strike else (20.6, 41)
        if kind == "off_shield":
            heroes.shield(f, x - 2, y - 1.6)
        elif kind in ("off_lamp", "off_lamp_unlit"):
            heroes.lantern(f, x, y + 1, lit=kind == "off_lamp")
        else:
            f.limb("haft", [(x + 1.4, y + 6, .95), (x - .4, y - 7, .95)], "leather", bias=.06)
            f.limb("wad", [(x - .4, y - 6.4, 1.6), (x - .6, y - 9, 2)], "fur", bias=.05)
            f.art(round(x) - 6, round(y) - 20, heroes.FIRE, heroes.FIRES, "fire", True)
            f.clear(x + .4, y - .4, 2.2, 2.3)
    elif kind == "flame":
        # Over the open hand of one who has learned to call it.
        x, y = heroes.BLOW if strike else FIST
        f.art(round(x) - 4, round(y) - 14, heroes.FIRE, heroes.FIRES, "fire", True)
    else:
        heroes.held(f, kind)
        if kind not in ("lamp", "lamp_unlit"):
            x, y = heroes.BLOW if strike else FIST
            f.clear(x + .3, y, 2.5, 2.4)
    heroes.KIT = Kit()
    return f


def tool(kind):
    name = kind if kind.startswith("off_") else f"held_{kind}"
    rest = gear(kind)
    return {f"player/{name}_d": strip([rest.done(n) for n in range(6)]),
            f"player/{name}_act": strip([gear(kind, True).done(), Image.new("RGBA", (64, 64))])}


def creature(name):
    """Two beats at rest, a blow and the fallen."""
    f = model(name)
    down = FALLEN.get(name, Fig.lie)(f)
    return {f"creatures/{name}": strip([f.done(0), f.done(3), model(name, strike=True).done(), down.done()])}


def spirit(name):
    """A Whisperer: still, speaking, kneeling and watching."""
    return {f"creatures/{name}": strip(company.POSED[name]())}


def work(job):
    make, name = job
    return {k: v for k, v in globals()[make](name).items()}


def save(sheets):
    for path, sheet in sheets.items():
        target = OUT / f"{path}.png"
        target.parent.mkdir(parents=True, exist_ok=True)
        sheet.save(target)


def main(only):
    jobs = [("tool", k) for k in HELD + OFF] + [("creature", n) for n in ALL if n not in NAMES]
    jobs += [("spirit", n) for n in company.POSED]
    jobs = [j for j in jobs if not only or j[1] in only]
    with ProcessPoolExecutor() as pool:
        for sheets in pool.map(work, jobs):
            save(sheets)


if __name__ == "__main__":
    main(sys.argv[1:])
