"""Writes the looters of `heroes.py` as sheets, into godot/art/heroic.

    python3 tools/art/heroes_build.py            # all of them
    python3 tools/art/heroes_build.py ranger     # one looter's own sheets

`Art::sheet` takes a picture from `art/heroic` before the one of the same
name in `art` while the art style in the options is the new one. The
sheets have the frames of `players.py` and `gear.py`, with two
differences. There is only the figure that looks right (`_d`); the game
mirrors it. And armour and helms are cut to each looter:
`player/<look>_armour_mail_d.png` is what mail changes in that figure.
"""
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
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
        "mace", "maul", "pick", "shovel", "crowbar", "bow", "torch", "lamp",
        "shortsword", "longsword", "falchion", "estoc", "pike", "halberd", "javelin", "warhammer", "flail", "staff",
        "hornbow", "longbow", "handbow", "crossbow", "heavybow", "sling"]
OFF = ["off_shield", "off_torch", "off_lamp"]
WORN = {"armour_leather": dict(armour="leather"), "armour_mail": dict(armour="mail"),
        "helm_cap": dict(helm="cap"), "helm_coif": dict(helm="coif"),
        "helm_lamp": dict(helm="lamp"), "helm_hood": dict(helm="hood"), "helm_crown": dict(helm="crown")}
# What each strikes with when nothing says otherwise.
ARMS = {"barbarian": "greataxe", "warrior": "spear", "knight": "sword", "thief": "dagger", "ranger": "bow",
        "wanderer": "pole", "gravedigger": "shovel"}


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
        elif kind == "off_lamp":
            heroes.lantern(f, x, y + 1)
        else:
            f.limb("haft", [(x + 1.4, y + 6, .95), (x - .4, y - 7, .95)], "leather", bias=.06)
            f.limb("wad", [(x - .4, y - 6.4, 1.6), (x - .6, y - 9, 2)], "fur", bias=.05)
            f.art(round(x) - 6, round(y) - 20, heroes.FIRE, heroes.FIRES, "fire", True)
            f.clear(x + .4, y - .4, 2.2, 2.3)
    else:
        heroes.held(f, kind)
        if kind != "lamp":
            x, y = heroes.BLOW if strike else FIST
            f.clear(x + .3, y, 2.5, 2.4)
    heroes.KIT = Kit()
    return f


def over(dressed, bare):
    """What must be laid over `bare` to have `dressed`."""
    a, b = np.asarray(dressed).copy(), np.asarray(bare)
    a[(a == b).all(2)] = 0
    return Image.fromarray(a, "RGBA")


def looter(name):
    out = {}
    rest, blow = model(name, own=False), model(name, own=False, strike=True)
    down = rest.lie().done()
    bare, struck = [rest.done(n) for n in range(6)], blow.done()
    own = model(name)
    out[f"{name}_d"] = strip([own.done(n) for n in range(6)])
    out[f"{name}_bare_d"] = strip(bare)
    out[f"{name}_bare_act"] = strip([struck, down])
    if name in ARMS:
        armed = struck.copy()
        armed.alpha_composite(gear(ARMS[name], True).done())
    else:
        armed = model(name, strike=True).done()
    out[f"{name}_act"] = strip([armed, down])
    empty = Image.new("RGBA", (64, 64))
    for piece, kit in WORN.items():
        f, g = model(name, own=False, **kit), model(name, own=False, strike=True, **kit)
        out[f"{name}_{piece}_d"] = strip([over(f.done(n), bare[n]) for n in range(6)])
        out[f"{name}_{piece}_act"] = strip([over(g.done(), struck), empty])
    return {f"player/{k}": v for k, v in out.items()}


def tool(kind):
    name = kind if kind.startswith("off_") else f"held_{kind}"
    rest = gear(kind)
    return {f"player/{name}_d": strip([rest.done(n) for n in range(6)]),
            f"player/{name}_act": strip([gear(kind, True).done(), Image.new("RGBA", (64, 64))])}


def seated(name):
    """At a table: the figure to the hips, on a log, its legs before it."""
    own, legs = model(name), Fig(3)
    cloth, boot = SEATS[name]
    base = Fig(2)
    base.limb("log", [(16, 50, 7.4), (38, 51, 7.4)], "leather", bias=-.10)
    base.lump("end", 37, 51, 5.4, 7, "fur", bias=.05)
    base.lump("ring", 37.4, 51, 3, 4.2, "leather", bias=.1)
    for part, y, b in (("far", 44, -.06), ("near", 46.6, .03)):
        d = 3 if part == "far" else 0
        legs.limb(part, [(28 + d, y, 4.6), (37 + d, y - .6, 4), (43.4 + d, y + .6, 3.2)], cloth, bias=b)
        legs.limb(part, [(43.4 + d, y + .6, 3.2), (43.6 + d, y + 6, 2.9), (43 + d, 57.4 - d / 2, 2)], boot, (part,), bias=b)
        heroes.shoe(legs, part + "f", 43 + d, 58.4 - d / 2, boot, b, 6)
    log, front = base.done(), legs.done()
    out = []
    for n in (0, 3):
        p = log.copy()
        p.alpha_composite(own.done(n).crop((0, 0, 64, 40)), (0, 5))
        p.alpha_composite(front)
        out.append(p)
    return {f"camp/seated_{name}": strip(out)}


SEATS = {"thief": ("leather", "black"), "ranger": ("moss", "leather"), "warrior": ("black", "gold"), "knight": ("iron", "iron"),
         "barbarian": ("skin", "fur"), "mage": ("violet", "leather"), "sorcerer": ("violet", "black"),
         "gravedigger": ("leather", "black"), "necromancer": ("black", "black"), "wanderer": ("bone", "black")}


def shared():
    """The sheets that hold every looter: at the camp's counters and in
    its beds, and as ghosts. Drawn from the bare figures already saved."""
    import grubstake
    from pixel import Sprite
    from whisperers import spectral

    def bare(name, n=0):
        with Image.open(OUT / f"player/{name}_bare_d.png") as sheet:
            return sheet.convert("RGBA").crop((64 * n, 0, 64 * n + 64, 64))

    guests = []
    for name in NAMES:
        head = Image.new("RGBA", (64, 64))
        top = 9 if name == "thief" else 0
        head.alpha_composite(bare(name).crop((21, top, 43, top + 20)), (21, 5))
        for activity in ("mug", "skin", "sleep"):
            for beat in range(2):
                guests.append(grubstake.customer(name, activity, beat, head if activity == "sleep" else bare(name, 3 * beat)))
    ghosts = [spectral(Sprite(bare(name)), 2, 0, True).image for name in NAMES if name != "wanderer"]
    return {"camp/customers": strip(guests), "player/whisperer_fallen": strip(ghosts)}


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
    jobs = [("looter", n) for n in NAMES] + [("tool", k) for k in HELD + OFF] + [("creature", n) for n in ALL if n not in NAMES]
    jobs += [("spirit", n) for n in company.POSED]
    jobs += [("seated", n) for n in NAMES]
    jobs = [j for j in jobs if not only or j[1] in only]
    with ProcessPoolExecutor() as pool:
        for sheets in pool.map(work, jobs):
            save(sheets)
    save(shared())


if __name__ == "__main__":
    main(sys.argv[1:])
