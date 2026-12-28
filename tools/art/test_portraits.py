"""Rebuild the camp faces and the looter's portrait layers in memory."""

import unittest

from PIL import Image

import heroic_portraits
import heroic_speakers
import player_portraits
from sculpt import RAMPS


class PortraitTest(unittest.TestCase):
    def test_household_village_and_story_faces(self):
        faces = heroic_speakers.build()
        self.assertEqual(len(faces), 17)
        self.assertEqual(len({face.tobytes() for face in faces.values()}), len(faces))
        for name, face in faces.items():
            path = heroic_portraits.OUT / f"{name}.png"
            with self.subTest(name=name), Image.open(path) as stored:
                self.assertEqual(stored.size, (48, 48))
                self.assertEqual(face.size, (48, 48))
                self.assertEqual(set(face.getchannel("A").tobytes()), {0, 255})
                self.assertEqual(stored.convert("RGBA").tobytes(), face.tobytes())

    def test_camp_faces(self):
        faces = heroic_portraits.build()
        self.assertEqual(len(faces), 11)
        self.assertEqual(len({face.tobytes() for face in faces.values()}), len(faces))
        for name, face in faces.items():
            path = heroic_portraits.OUT / f"{name}.png"
            with self.subTest(name=name), Image.open(path) as stored:
                self.assertEqual(stored.size, (48, 48))
                self.assertIsNotNone(face.getbbox())
                self.assertEqual(stored.convert("RGBA").tobytes(), face.tobytes())

    def test_player_atlas_matches_the_manifest(self):
        order = player_portraits.ORDER
        layers = player_portraits.layers()
        self.assertCountEqual(order, layers.keys())
        sheet = player_portraits.atlas()
        with Image.open(player_portraits.OUT) as stored:
            self.assertEqual(stored.size, (8 * 48, ((len(order) + 7) // 8) * 48))
            self.assertEqual(stored.convert("RGBA").tobytes(), sheet.tobytes())
        seen = {}
        for i, name in enumerate(order):
            with self.subTest(name=name):
                x, y = i % 8 * 48, i // 8 * 48
                cell = sheet.crop((x, y, x + 48, y + 48))
                self.assertIsNotNone(cell.getbbox())
                self.assertEqual(cell.tobytes(), layers[name].tobytes())
                other = seen.setdefault(cell.tobytes(), name)
                self.assertEqual(name, other, f"{name} duplicates {other}")

    def test_player_colours_can_be_changed(self):
        ramps = {name: set(map(tuple, RAMPS[name])) for name in ("skin", "hair", "dye")}
        dyed = {"wool_tunic_trunk", "robe_trunk", "wool_cloak_front", "surcoat_trunk", "wool_hood_head"}
        for name, image in player_portraits.layers().items():
            with self.subTest(name=name):
                colours = {p[:3] for _, p in image.getcolors(48 * 48) if p[3] > 127}
                if name.startswith(("skin_", "face_")):
                    self.assertTrue(colours & ramps["skin"])
                if name.startswith(("hair_", "beard_")):
                    self.assertTrue(colours & ramps["hair"])
                if name in dyed:
                    self.assertTrue(colours & ramps["dye"])
                if name.startswith("face_"):
                    # Each eye needs its own recolourable pixel (wardrobe::EYES).
                    for left, right in ((14, 25), (29, 36)):
                        eye = image.crop((left, 19, right, 24))
                        self.assertIn((0x3f, 0x8f, 0xb0, 255), [p for _, p in eye.getcolors()])


if __name__ == "__main__":
    unittest.main()
