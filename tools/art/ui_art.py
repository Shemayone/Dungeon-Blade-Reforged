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
    return {"ui/slots.png": out}
