"""Builds every generated sprite into godot/art.

    python3 tools/art/build.py            # write PNGs
    python3 tools/art/build.py --preview  # also write a contact sheet to /tmp

Items: godot/art/items/<slug>.png is the ground sprite (32x32 frames: plain,
highlighted) and godot/art/items/<slug>_inv.png the inventory art at 16
pixels per grid cell. The slug is the item's name with spaces and dashes
turned into underscores, which is how art.rs finds it.
"""

from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from pixel import Sprite, diagonal, fit, ground_frames, strip  # noqa: E402

ROOT = HERE.parent.parent
ART = ROOT / "godot" / "art"
CELL = 16


def item_modules():
    import importlib

    tables = []
    for name, attr in (("items_weapons", "WEAPONS"), ("items_tools", "TOOLS"),
                       ("items_wearables", "WEARABLES"), ("items_loot", "LOOT"),
                       ("items_extra", "EXTRA"), ("items_game", "GAME"), ("items_outdoors", "OUTDOORS"), ("items_wilds", "WILDS"),
                       ("items_grave", "GRAVE"), ("items_artifacts", "ARTIFACTS"),
                       ("items_arms", "ARMS"), ("items_potions", "POTIONS")):
        try:
            table = dict(getattr(importlib.import_module(name), attr))
            table["__module__"] = name
            tables.append(table)
        except ModuleNotFoundError:
            pass
    return tables


def build_item(slug: str, inv_text: str, ground: tuple, size: tuple[int, int] | None):
    inv = Sprite.parse(inv_text)
    if size is None:
        w, h = inv.size
        size = ((w + CELL - 1) // CELL, (h + CELL - 1) // CELL)
    inv = fit(inv, size[0] * CELL, size[1] * CELL)
    if ground[0] == "diag":
        g = diagonal(inv, ground[1], ground[2])
    elif ground[0] == "same":
        g = fit(inv, 32, 32) if inv.size != (32, 32) else inv
    elif ground[0] == "own":
        g = fit(Sprite.parse(ground[1]), 32, 32)
    else:
        raise ValueError(ground)
    return inv, ground_frames(g)


def main() -> None:
    preview = "--preview" in sys.argv
    out_dir = ART / "items"
    out_dir.mkdir(parents=True, exist_ok=True)
    built = []
    only = __import__("os").environ.get("ONLY")
    for table in item_modules():
        for slug, entry in table.items():
            if slug == "__module__":
                continue
            inv_text, ground = entry[0], entry[1]
            size = entry[2] if len(entry) > 2 else None
            inv, frames = build_item(slug, inv_text, ground, size)
            inv.image.save(out_dir / f"{slug}_inv.png")
            strip(frames).save(out_dir / f"{slug}.png")
            if not only or table.get("__module__") == only or slug in only.split(","):
                built.append((slug, inv, frames))
    built += build_makes(out_dir, only)
    built += build_worn(out_dir, only)
    print(f"{len(built)} items")

    if preview:
        write_preview(built)


def build_makes(out_dir, only=None):
    """One picture per make for items made in copper, bronze, silver or
    gold, so gold coins never look like silver ones."""
    from items_grave import GRAVE, GRAVE_MAKES
    from items_loot import CLAY_FOR_COPPER, LOOT, MAKES, METALS

    all_loot = LOOT | GRAVE

    built = []
    for slug, source in (MAKES | GRAVE_MAKES).items():
        inv_text, ground = all_loot[slug][0], all_loot[slug][1]
        size = all_loot[slug][2] if len(all_loot[slug]) > 2 else None
        keys = METALS[source]
        for make in ("copper", "bronze", "silver", "gold"):
            metal = "clay" if make == "copper" and slug in CLAY_FOR_COPPER else make
            swap = str.maketrans(dict(zip(keys, METALS[metal])))
            g = (ground[0], ground[1].translate(swap)) if ground[0] == "own" else ground
            inv, frames = build_item(slug, inv_text.translate(swap), g, size)
            inv.image.save(out_dir / f"{slug}_{make}_inv.png")
            strip(frames).save(out_dir / f"{slug}_{make}.png")
            if not only or slug in only.split(","):
                built.append((f"{slug}_{make}", inv, frames))
    return built


def build_worn(out_dir, only=None):
    """What is worn in layers, cut from the model of the figure."""
    from items_worn import pictures

    built = []
    for slug, size, pack, floor in pictures():
        inv, frames = fit(pack, *size), ground_frames(fit(floor, 32, 32))
        inv.image.save(out_dir / f"{slug}_inv.png")
        strip(frames).save(out_dir / f"{slug}.png")
        if not only or only == "items_worn" or slug in only.split(","):
            built.append((slug, inv, frames))
    return built


def write_preview(built) -> None:
    scale = int(__import__("os").environ.get("SCALE", "3"))
    floor = (90, 90, 95, 255)
    grass = (84, 98, 34, 255)
    col_w = 32 * 3 * scale + 64 * scale + 16
    cols = int(__import__("os").environ.get("COLS", "5"))
    row_h = 64 * scale + 16
    rows = (len(built) + cols - 1) // cols
    sheet = Image.new("RGBA", (cols * col_w, rows * row_h), (40, 30, 30, 255))
    for n, (slug, inv, frames) in enumerate(built):
        x0 = (n % cols) * col_w + 8
        y0 = (n // cols) * row_h + 8
        for i, (f, bg) in enumerate(((frames[0], floor), (frames[0], grass), (frames[1], floor))):
            tile = Image.new("RGBA", (32, 32), bg)
            tile.alpha_composite(f.image)
            sheet.alpha_composite(tile.resize((32 * scale, 32 * scale), Image.NEAREST),
                                  (x0 + i * 32 * scale, y0))
        bg = Image.new("RGBA", inv.size, (70, 40, 40, 255))
        bg.alpha_composite(inv.image)
        w, h = inv.size
        s = scale if h <= 64 else scale
        sheet.alpha_composite(bg.resize((w * s, h * s), Image.NEAREST),
                              (x0 + 96 * scale + 8, y0))
    sheet.save("/tmp/look/items.png")
    print("preview: /tmp/look/items.png")





CREATURE_MODULES = ("creatures_anchor", "creatures_vermin", "creatures_dead", "creatures_barrow", "creatures_hired",
                    "creatures_spirits", "creatures_living", "creatures_folk",
                    "creatures_sorceress")


def build_creatures(only: str | None = None, preview: bool = False) -> None:
    import importlib

    from creatures import frames_for

    out_dir = ART / "creatures"
    out_dir.mkdir(parents=True, exist_ok=True)
    built = []
    for name in CREATURE_MODULES:
        try:
            mod = importlib.import_module(name)
        except ModuleNotFoundError:
            continue
        for slug, entry in mod.CREATURES.items():
            frames = frames_for(entry)
            strip(frames).save(out_dir / f"{slug}.png")
            if not only or only == name or slug in only.split(","):
                built.append((slug, frames))
    print(f"{len(built)} creatures")
    if preview and built:
        scale = int(__import__("os").environ.get("SCALE", "3"))
        floor = (90, 90, 95, 255)
        cols = int(__import__("os").environ.get("COLS", "3"))
        size = max(f[0].size[0] for _, f in built)
        cw = size * 4 * scale + 24
        ch = size * scale + 12
        rows = (len(built) + cols - 1) // cols
        sheet = Image.new("RGBA", (cols * cw, rows * ch), (40, 30, 30, 255))
        for n, (slug, frames) in enumerate(built):
            x0 = (n % cols) * cw + 6
            y0 = (n // cols) * ch + 6
            for i, f in enumerate(frames):
                w, h = f.size
                tile = Image.new("RGBA", (w, h), floor)
                tile.alpha_composite(f.image)
                sheet.alpha_composite(tile.resize((w * scale, h * scale), Image.NEAREST),
                                      (x0 + i * size * scale, y0))
        path = __import__("os").environ.get("PREVIEW_OUT", "/tmp/look/creatures.png")
        sheet.save(path)
        print("preview:", path)


if __name__ == "__main__" and "--creatures" in sys.argv:
    build_creatures(__import__("os").environ.get("ONLY"), "--preview" in sys.argv)


# Modules with a build() that returns {path under godot/art: PIL image}.
EXTRA_MODULES = ("structures_tomb", "structures_obstacles", "structures_extra", "tiles_districts",
                 "surface_camp", "moor", "growth", "undergrowth", "worn", "raised", "tracks", "boards", "birds", "clouds", "spots", "herbs", "landmarks", "crypts", "remains", "ui_art", "pack_gear", "petr_barrows", "players", "gear", "portraits", "grubstake",
                 "endings", "magic", "maelis_portrait", "ysveth_portrait", "king_portrait", "camp_portraits", "whisperers",
                 "camp_guests", "vergevil", "odrun", "blade", "below", "gate", "sought", "country", "road_portraits", "wyrm_portrait", "wyrm_sheet", "wyrm_hall", "mist", "status", "diggers", "cart")


def build_extra(only: str | None = None) -> list[Path]:
    import importlib

    written = []
    if only in (None, "startup"):
        import startup

        written.extend(startup.generate(ROOT / "godot" / "front"))
    for name in EXTRA_MODULES:
        if only and only != name:
            continue
        try:
            mod = importlib.import_module(name)
        except ModuleNotFoundError:
            continue
        for rel, image in mod.build().items():
            path = ART / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            if isinstance(image, str):
                path.write_text(image)
            else:
                image.save(path)
            written.append(path)
    print(f"{len(written)} extra sheets")
    return written


if __name__ == "__main__" and "--extra" in sys.argv:
    build_extra(__import__("os").environ.get("ONLY"))

if __name__ == "__main__" and "--creatures" not in sys.argv and "--extra" not in sys.argv:
    main()
    build_creatures()
    build_extra()
