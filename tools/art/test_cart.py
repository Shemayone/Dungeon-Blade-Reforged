"""Visual contracts of the cart ride shared by both art styles."""

import unittest

from PIL import Image, ImageChops

from build import ART, EXTRA_MODULES
import cart


class CartTest(unittest.TestCase):
    def test_six_full_bleed_frames_in_playback_order(self):
        self.assertIn("cart", EXTRA_MODULES)
        path = "heroic/cart.png"
        with Image.open(ART / path) as stored:
            self.assertEqual(stored.size, (400, 720))
            self.assertEqual(stored.convert("RGBA").getchannel("A").getextrema(), (255, 255))
            self.assertIsNone(ImageChops.difference(stored, cart.build()[path]).getbbox())
            for n in range(6):
                with self.subTest(frame=n):
                    cel = stored.crop((0, 120*n, 400, 120*(n+1)))
                    self.assertIsNone(ImageChops.difference(cel, cart.frame(n)).getbbox())

    def test_moving_feet_and_spokes_against_a_fixed_horizon(self):
        frames = [cart.frame(n) for n in range(6)]

        def variations(box):
            return len({f.crop(box).tobytes() for f in frames})

        self.assertEqual(variations((200, 0, 248, 32)), 1)
        self.assertEqual(variations((212, 74, 274, 81)), 6)
        # Compare the wheel in isolation because the road moves behind it.
        # A spoke passes its neighbour every third frame.
        for radius in (19, 20):
            poses = []
            for n in range(6):
                blank = Image.new("RGB", (42, 42))
                cart.wheel(cart.Ink(blank, 21, 21), radius, n)
                poses.append(blank.tobytes())
            self.assertEqual(len(set(poses)), 3)
            self.assertEqual(poses[:3], poses[3:])


if __name__ == "__main__":
    unittest.main()
