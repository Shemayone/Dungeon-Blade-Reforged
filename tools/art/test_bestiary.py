"""Check roster coverage and compare every creature strip with its source."""

import importlib
import re
import unittest

from PIL import Image

from build import ART, CREATURE_MODULES, ROOT
from creatures import frames_for
from pixel import strip


class BestiaryTest(unittest.TestCase):
    def test_strips(self):
        sources = {}
        for module in CREATURE_MODULES:
            sources.update(importlib.import_module(module).CREATURES)

        roster = (ROOT / "data/creatures.ron").read_text(encoding="utf-8")
        names = re.findall(r'^\s*name:\s*"([^"]+)"', roster, re.MULTILINE)
        self.assertTrue(names)
        slugs = {re.sub(r"[- ]", "_", name) for name in names}
        slugs.update(("whisperer", "grave_mold", "blood_sorceress", "princess",
                      "torchbearer", "porter", "digger", "lore_reader", "man_at_arms"))
        self.assertFalse(slugs - sources.keys(), f"Missing figures: {slugs - sources.keys()}")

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
