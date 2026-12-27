"""Check roster coverage and compare every creature strip with its source."""

import importlib
import re
import unittest

from PIL import Image

from build import ART, CREATURE_MODULES, ROOT
from creatures import frames_for
from pixel import strip
from players import NAMES, build as player_sheets
import dog
import wildlife
import wildlife_more


PLOT_MODULES = ("below", "gate", "wyrm_sheet", "odrun", "vergevil")
ANIMALS = ((wildlife.ALL, wildlife.dead), (wildlife_more.ALL, wildlife_more.dead),
           (dog.ALL, lambda name: dog.asleep()))


class BestiaryTest(unittest.TestCase):
    def test_camp_customers(self):
        import grubstake
        art = grubstake.customers()
        with Image.open(ART / "camp/customers.png") as stored:
            self.assertEqual(stored.size, (len(NAMES) * 6 * 64, 64))
            self.assertEqual(stored.convert("RGBA").tobytes(), art.tobytes())

    def test_camp_guests(self):
        import camp_guests
        assets = camp_guests.build()
        self.assertEqual(len(assets), 4)
        for path, art in assets.items():
            with self.subTest(path=path), Image.open(ART / path) as stored:
                self.assertEqual(stored.size, (96, 96) if path.startswith("portraits/") else (256, 64))
                self.assertEqual(stored.convert("RGBA").tobytes(), art.tobytes())

    def test_sisters_portraits(self):
        for module in ("maelis_portrait", "ysveth_portrait"):
            portraits = importlib.import_module(module).build()
            self.assertEqual(len(portraits), 2)
            self.assertEqual(len({p.tobytes() for p in portraits.values()}), 2)
            for path, face in portraits.items():
                with self.subTest(path=path), Image.open(ART / path) as stored:
                    self.assertEqual(stored.size, (96, 96))
                    self.assertEqual(stored.convert("RGBA").tobytes(), face.tobytes())

    def test_king_portrait(self):
        import king_portrait
        for path, face in king_portrait.build().items():
            with self.subTest(path=path), Image.open(ART / path) as stored:
                self.assertEqual(stored.size, (96, 96))
                self.assertEqual(stored.convert("RGBA").tobytes(), face.tobytes())

    def test_whisperer_portraits(self):
        import whisperers
        sheets = whisperers.build()
        fallen = sheets.pop("player/whisperer_fallen.png")
        with Image.open(ART / "player/whisperer_fallen.png") as stored:
            self.assertEqual(stored.size, (9 * 64, 64))
            self.assertEqual(stored.convert("RGBA").tobytes(), fallen.tobytes())
        self.assertEqual(len(sheets), 3)
        for path, face in sheets.items():
            with self.subTest(path=path), Image.open(ART / path) as stored:
                self.assertEqual(stored.size, (288, 96))
                self.assertEqual(stored.convert("RGBA").tobytes(), face.tobytes())
                self.assertEqual(len({face.crop((x, 0, x+96, 96)).tobytes()
                                      for x in (0, 96, 192)}), 3)

    def test_people_of_the_plotlines(self):
        # Drawn whole by their own modules, with what stands round them.
        for module in PLOT_MODULES:
            sheets = importlib.import_module(module).build()
            for path, art in sheets.items():
                with self.subTest(path=path), Image.open(ART / path) as stored:
                    self.assertEqual(stored.size, art.size)
                    self.assertEqual(stored.convert("RGBA").tobytes(), art.tobytes())

    def test_animals(self):
        for animals, fallen in ANIMALS:
            for name in animals:
                path = ART / "creatures" / f"{name}.png"
                with self.subTest(name=name), Image.open(path) as stored:
                    sheet = wildlife.sheet(name, animals, fallen)
                    self.assertEqual(stored.size, (320, 64))
                    self.assertEqual(stored.convert("RGBA").tobytes(), sheet.tobytes())
                    frames = [sheet.crop((x, 0, x + 64, 64)) for x in range(0, 320, 64)]
                    self.assertTrue(all(frame.getbbox() for frame in frames))
                    self.assertEqual(len({frame.tobytes() for frame in frames}), 5)

    def test_strips(self):
        sources = {}
        for module in CREATURE_MODULES:
            sources.update(importlib.import_module(module).CREATURES)

        roster = (ROOT / "data/creatures.ron").read_text(encoding="utf-8")
        names = re.findall(r'^\s*name:\s*"([^"]+)"', roster, re.MULTILINE)
        self.assertTrue(names)
        slugs = {re.sub(r"[- ]", "_", name) for name in names}
        slugs.update(("whisperer", "grave_mold", "blood_sorceress", "princess",
                      "princess_free", "princess_sleeping", "veiled_buyer", "unveiled_buyer",
                      "figurine_collector", "goldsmith",
                      "torchbearer", "porter", "digger", "lore_reader", "man_at_arms"))

        # Art::risen_looter tints the fallen looter's own walk and attack
        # strips. Verify every possible source for that roster entry.
        players = player_sheets()
        for name in NAMES:
            for side, count in (("a", 6), ("d", 6), ("act", 2)):
                path = f"player/{name}_{side}.png"
                with self.subTest(path=path), Image.open(ART / path) as sheet:
                    self.assertEqual(sheet.size, (count * 64, 64))
                    self.assertEqual(sheet.convert("RGBA").tobytes(), players[path].tobytes())
        own = {path.split("/")[1][:-4] for module in PLOT_MODULES
               for path in importlib.import_module(module).build() if path.startswith("creatures/")}
        own.update(name for animals, _ in ANIMALS for name in animals)
        missing = slugs - sources.keys() - own - {"risen_looter"}
        self.assertFalse(missing, f"Missing figures: {missing}")

        for slug, entry in sorted(sources.items()):
            with self.subTest(slug=slug):
                frames = frames_for(entry)
                self.assertEqual(len({f.image.tobytes() for f in frames}), 4)
                for frame in frames:
                    self.assertEqual(frame.size, (64, 64))
                    self.assertIsNotNone(frame.image.getbbox())
                with Image.open(ART / "creatures" / f"{slug}.png") as sheet:
                    self.assertEqual(sheet.size, (256, 64))
                    self.assertEqual(sheet.convert("RGBA").tobytes(), strip(frames).tobytes(),
                                     "Rebuild with python3 tools/art/build.py --creatures")


if __name__ == "__main__":
    unittest.main()
