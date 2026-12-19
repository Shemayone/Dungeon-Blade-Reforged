"""Interface art: equipment slot frames with every label.

The original UI_slots strip has labels for the old slot list (hand, head,
body, back, hand, sheath, 2 body, feet). This makes ui/slots.png in the
current EquipSlot order, plus a belt slot, in the same frame and lettering:

    0 blank, 1 main hand, 2 head, 3 body, 4 bag, 5 off hand, 6 trinket,
    7 legs, 8 feet, 9 belt
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image

INK = (0, 0, 0, 255)

# Three pixels wide lowercase letters, 9 rows: 2 ascender rows, 5 body
# rows, 2 descender rows.
GLYPHS = {
    "a": ["...", "...", "###", "..#", "###", "#.#", "###", "...", "..."],
    "b": ["#..", "#..", "###", "#.#", "#.#", "#.#", "###", "...", "..."],
    "d": ["..#", "..#", "###", "#.#", "#.#", "#.#", "###", "...", "..."],
    "e": ["...", "...", "###", "#.#", "###", "#..", "###", "...", "..."],
    "f": [".##", ".#.", "###", ".#.", ".#.", ".#.", ".#.", "...", "..."],
    "g": ["...", "...", "###", "#.#", "#.#", "#.#", "###", "..#", "###"],
    "h": ["#..", "#..", "###", "#.#", "#.#", "#.#", "#.#", "...", "..."],
    "i": ["...", "#", "...", "#", "#", "#", "#", "...", "..."],
    "k": ["#..", "#..", "#.#", "#.#", "##.", "#.#", "#.#", "...", "..."],
    "l": ["#", "#", "#", "#", "#", "#", "#", "...", "..."],
    "n": ["...", "...", "###", "#.#", "#.#", "#.#", "#.#", "...", "..."],
    "o": ["...", "...", "###", "#.#", "#.#", "#.#", "###", "...", "..."],
    "r": ["..", "..", "##", "#.", "#.", "#.", "#.", "..", ".."],
    "s": ["...", "...", "###", "#..", "###", "..#", "###", "...", "..."],
    "t": [".#.", ".#.", "###", ".#.", ".#.", ".#.", ".##", "...", "..."],
    "y": ["...", "...", "#.#", "#.#", "#.#", "#.#", "###", "..#", "###"],
}

LABELS = [None, "hand", "head", "body", "bag", "hand", "trinket", "legs", "feet", "belt"]

ART = Path(__file__).resolve().parent.parent.parent / "godot" / "art"


def draw_word(img: Image.Image, word: str, top: int) -> None:
    px = img.load()
    widths = [max(len(r.rstrip(".")) for r in GLYPHS[ch]) for ch in word]
    total = sum(widths) + len(word) - 1
    x = (img.width - total + 1) // 2
    for ch, w in zip(word, widths):
        for dy, row in enumerate(GLYPHS[ch]):
            for dx, c in enumerate(row):
                if c == "#":
                    px[x + dx, top + dy] = INK
        x += w + 1


def build() -> dict[str, Image.Image]:
    original = Image.open(ART / "UI_slots.png").convert("RGBA")
    blank = original.crop((0, 0, 32, 32))
    frames = []
    for label in LABELS:
        f = blank.copy()
        if label:
            draw_word(f, label, 11)
        frames.append(f)
    out = Image.new("RGBA", (32 * len(frames), 32), (0, 0, 0, 0))
    for i, f in enumerate(frames):
        out.alpha_composite(f, (32 * i, 0))
    return {"ui/slots.png": out, "ui/dialog.png": dialog_frame(), "ui/pointer.png": sword_pointer()}


def dialog_frame():
    """Nine-patch. A blue-steel rail passes under the four brass clasps."""
    corner = """
        .oOOGGGOo...
        oGJJJJJGOWoo
        OJoooooOGoWO
        GJoO3GooOoWL
        GJo3JRooOowK
        GJoGRrooOoWK
        OJooooooOoWO
        oGGOOOOOooWO
        .oOOOOoooowK
        .oOoooooowWK
        .WWWWWWWwWW1
        .oOLKKO0KK1K
    """
    palette = dict(K="0a0a0a", w="292220", W="71422c", o="95522c", O="b9742c",
                   G="e6ab51", J="ffe9ba", r="971733", R="ff453d", L="fff2bc",
                   **{"0": "0a0a0a", "1": "283d3b", "2": "5b736e",
                      "3": "a6b2a1", "4": "f0ddba"})
    rail = ("K1", "34", "21", "K1", "21", "KK")
    tile = Image.new("RGBA", (32, 32), "#0a0a0a")
    px = tile.load()

    def ink(x, y, mark):
        if mark == ".":
            return
        color = bytes.fromhex(palette[mark])
        for i in (x, 31 - x):
            for j in (y, 31 - y):
                px[i, j] = (*color, 255)

    for i, pair in enumerate(rail):
        for j in range(16):
            ink(i, j, pair[j % 2])
            ink(j, i, pair[j % 2])
    for y, row in enumerate(corner.strip().splitlines()):
        for x, mark in enumerate(row.strip()):
            ink(x, y, mark)
    return tile.resize((64, 64), Image.Resampling.NEAREST)


def sword_pointer():
    from pixel import Sprite
    return Sprite.parse("""
        ........oG
        .........GO
        .........OG
        .G......oO44444444444444443
        GJOwwWwOGJ4333333333333333344
        OGwWWwWwGO42222222222222223
        .o......oG2
        ........OG
        ........o
    """, {"J": (255, 249, 191, 255)}).image
