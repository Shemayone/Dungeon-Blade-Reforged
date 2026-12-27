"""Check the held and off-hand overlays for both art styles."""

import unittest

from PIL import Image, ImageChops

import blade
import gear
import heroes_build
from build import ART


def layers():
    for path, image in (gear.build() | blade.build()).items():
        if path.startswith(("player/held_", "player/off_")):
            yield path, image
    for kind in heroes_build.HELD + heroes_build.OFF:
        for path, image in heroes_build.tool(kind).items():
            yield f"heroic/{path}.png", image


class HeldTest(unittest.TestCase):
    def test_strips_rebuild_and_fit(self):
        checked = set()
        for path, image in layers():
            checked.add(ART / path)
            with self.subTest(path=path), Image.open(ART / path) as stored:
                attack = path.endswith("_act.png")
                self.assertEqual(stored.size, (128 if attack else 384, 64))
                self.assertEqual(stored.convert("RGBA").tobytes(), image.tobytes())
                for x in range(0, stored.width, 64):
                    box = image.crop((x, 0, x + 64, 64)).getbbox()
                    if attack and x == 64:
                        self.assertIsNone(box, "Fallen looters drop their weapons")
                        continue
                    self.assertIsNotNone(box)
                    # Keep one clear pixel outside the outline, even at full reach.
                    self.assertGreater(min(box[0], box[1], 64 - box[2], 64 - box[3]), 0,
                                       f"Frame {x // 64} touches the edge at {box}")
        files = {path for style in (ART, ART / "heroic")
                 for path in (style / "player").glob("*.png")
                 if path.name.startswith(("held_", "off_"))}
        self.assertEqual(checked, files)

    def test_the_lamp_goes_dark_in_either_hand(self):
        for style in (ART, ART / "heroic"):
            for hand in ("held", "off"):
                for side in (("d", "a", "act") if style == ART else ("d", "act")):
                    with self.subTest(style=style.name, hand=hand, side=side):
                        base = style / "player"
                        with Image.open(base / f"{hand}_lamp_{side}.png") as lit, \
                                Image.open(base / f"{hand}_lamp_unlit_{side}.png") as dark:
                            self.assertEqual(lit.getchannel("A").tobytes(), dark.getchannel("A").tobytes())
                            change = ImageChops.subtract(lit.convert("L"), dark.convert("L"))
                            for x in range(0, 64 if side == "act" else 384, 64):
                                # A fist covering the glass used to hide the change on a blow.
                                self.assertIsNotNone(change.crop((x, 0, x + 64, 64)).getbbox())


if __name__ == "__main__":
    unittest.main()
