"""Shared outdoor props must keep the frame order and scale used in Godot."""

import unittest

from PIL import Image

import camp_ground
import camp_life
import homes
import village_art


class OutdoorPropsTest(unittest.TestCase):
    def check_strip(self, path, height, frames, refreshed):
        with Image.open(village_art.ROOT / "godot/art" / path) as stored:
            self.assertEqual(stored.size, (64 * len(frames), height))
            for i, frame in enumerate(frames):
                with self.subTest(sheet=path, frame=i):
                    self.assertEqual(frame.size, (64, height))
                    tile = stored.crop((64 * i, 0, 64 * (i + 1), height))
                    self.assertTrue(tile.tobytes() == frame.tobytes(), "Run the art generator")
                    if i in refreshed:
                        left, top, right, bottom = frame.getbbox()
                        self.assertGreater(min(left, top, 64 - right, height - bottom), 0)

    def test_camp(self):
        self.check_strip("camp/clutter.png", 64,
                         [camp_ground.clutter(w).image for w in camp_ground.CLUTTER],
                         {0, 1, 4, 5, 6, 7, 8, 9, 11, 12, 13})
        self.check_strip("camp/works.png", 64,
                         [camp_ground.works(w).image for w in camp_ground.WORKS], {2})
        self.check_strip("camp/life.png", 64,
                         [camp_life.life(w).image for w in camp_life.LIFE], {6, 8, 9, 10})

    def test_yards(self):
        self.check_strip("surface/home_things.png", 72,
                         [homes.thing(ch, n).image for n, ch in enumerate(homes.THINGS, 1)],
                         {0, 5, 7})
        self.check_strip("village/props.png", 72,
                         [village_art.prop(ch, n).image for n, ch in enumerate(village_art.PROPS, 1)],
                         {5})


if __name__ == "__main__":
    unittest.main()
