"""The six story stings of the Barrow Field Suite. Run python3 tools/music/stings.py.

Writes Standard MIDI files (format 1, 480 ticks a quarter) to music/midi:

- mus_unveiled.mid: the veiled buyer shows her face (beat "buyer_unveils").
- mus_act_three.mid: the way down opens and the rite's clock starts
  ("way_down").
- mus_end_quiet_moor.mid, mus_end_last_of_the_line.mid,
  mus_end_two_queens.mid, mus_end_new_serpent.mid: one for each ending.

Each plays once, like The Bronze Standard, and the place's own music comes
back after it. All of them are built on the suite's horn call, G-D-Eb-Bb,
and use only the programs and note ranges the instrument bank subset
holds (see music/midi/README.md), which `RANGES` below checks.
"""

from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "music" / "midi"
TPQ = 480

# General MIDI programs (from 0) the bank subset carries, with the lowest
# and highest note the suite already plays on each.
RANGES = {
    14: (50, 67),   # tubular bells
    42: (41, 67),   # cello
    43: (29, 46),   # contrabass
    44: (58, 71),   # tremolo strings
    45: (41, 58),   # pizzicato strings
    46: (38, 79),   # harp
    47: (36, 48),   # timpani
    48: (48, 86),   # string ensemble
    49: (43, 67),   # slow strings
    52: (40, 70),   # choir aahs
    53: (53, 82),   # voice oohs
    56: (60, 84),   # trumpet
    57: (41, 63),   # trombone
    60: (43, 74),   # french horn
    69: (55, 79),   # english horn
    70: (41, 58),   # bassoon
    73: (62, 84),   # flute
}
DRUMS = (35, 57)

NOTE = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def n(name):
    """A note by name: "G3", "Eb4", "F#2". Middle C is C4 = 60."""
    pitch = NOTE[name[0]]
    rest = name[1:]
    while rest and rest[0] in "b#":
        pitch += -1 if rest[0] == "b" else 1
        rest = rest[1:]
    return 12 * (int(rest) + 1) + pitch


def vlq(value):
    out = [value & 0x7F]
    value >>= 7
    while value:
        out.append(0x80 | (value & 0x7F))
        value >>= 7
    return bytes(reversed(out))


class Part:
    """One instrument on one channel: notes in beats."""

    def __init__(self, name, program, channel, volume=100, pan=64):
        self.name, self.program, self.channel = name, program, channel
        self.volume, self.pan = volume, pan
        self.notes = []  # (start beat, length in beats, note, velocity)

    def play(self, start, length, notes, vel=80):
        for note in notes if isinstance(notes, (list, tuple)) else [notes]:
            key = n(note) if isinstance(note, str) else note
            self.notes.append((start, length, key, vel))
        return self

    def line(self, start, steps, vel=80):
        """A melody: [(note or None for a rest, beats), ...]."""
        t = start
        for note, beats in steps:
            if note is not None:
                self.play(t, beats * 0.95, note, vel)
            t += beats
        return t

    def check(self):
        low, high = DRUMS if self.channel == 9 else RANGES[self.program]
        for _, _, key, _ in self.notes:
            if not low <= key <= high:
                raise ValueError(f"{self.name}: note {key} is outside {low}-{high}")

    def track(self):
        events = []
        for start, length, key, vel in self.notes:
            on = round(start * TPQ)
            events.append((on, 1, bytes([0x90 | self.channel, key, vel])))
            events.append((on + max(1, round(length * TPQ)), 0, bytes([0x80 | self.channel, key, 0])))
        events.sort(key=lambda e: (e[0], e[1]))
        data = b"\x00\xff\x03" + vlq(len(self.name)) + self.name.encode()
        if self.channel != 9:
            data += b"\x00" + bytes([0xC0 | self.channel, self.program])
        data += b"\x00" + bytes([0xB0 | self.channel, 7, self.volume])
        data += b"\x00" + bytes([0xB0 | self.channel, 10, self.pan])
        now = 0
        for tick, _, message in events:
            data += vlq(tick - now) + message
            now = tick
        data += vlq(TPQ) + b"\xff\x2f\x00"
        return data


class Piece:
    def __init__(self, title, tempo, meter=(4, 4)):
        self.title, self.tempo, self.meter = title, tempo, meter
        self.parts = []
        self.channels = iter([0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15])

    def part(self, name, program, volume=100, pan=64):
        channel = 9 if program is None else next(self.channels)
        part = Part(name, program or 0, channel, volume, pan)
        self.parts.append(part)
        return part

    def write(self, path):
        for p in self.parts:
            p.check()
        micro = round(60_000_000 / self.tempo)
        num, den = self.meter
        head = b"\x00\xff\x03" + vlq(len(self.title)) + self.title.encode()
        head += b"\x00\xff\x51\x03" + micro.to_bytes(3, "big")
        head += b"\x00\xff\x58\x04" + bytes([num, {2: 1, 4: 2, 8: 3}[den], 24, 8])
        head += b"\x00\xff\x2f\x00"
        tracks = [head] + [p.track() for p in self.parts]
        data = b"MThd" + (6).to_bytes(4, "big") + (1).to_bytes(2, "big")
        data += len(tracks).to_bytes(2, "big") + TPQ.to_bytes(2, "big")
        for t in tracks:
            data += b"MTrk" + len(t).to_bytes(4, "big") + t
        path.write_bytes(data)


def roll(timp, start, beats, note, vel=70):
    """A timpani roll in sixteenths, swelling."""
    steps = int(beats * 4)
    for i in range(steps):
        timp.play(start + i / 4, 0.25, note, min(127, vel + i * 2))


def unveiled():
    """She lifts the veil. Tremolo strings on G minor, the call in the
    choir a semitone sharp, bells, and the call again where it belongs."""
    p = Piece("The Red Princess", 56)
    trem = p.part("Tremolo strings", 44, 90, 50)
    low = p.part("Contrabass", 43, 100, 70)
    choir = p.part("Choir", 52, 96, 64)
    bells = p.part("Bells", 14, 80, 80)
    horn = p.part("Horn", 60, 100, 40)
    timp = p.part("Timpani", 47, 100, 64)
    for bar, chord in enumerate([["Bb3", "D4", "G4"], ["C4", "Eb4", "Ab4"], ["Bb3", "D4", "G4"],
                                 ["D4", "F#4", "A4"], ["Bb3", "Eb4", "G4"], ["Bb3", "D4", "G4"]]):
        trem.play(bar * 4, 4, chord, 54 + bar * 6)
        low.play(bar * 4, 4, "G1" if bar != 3 else "D2", 80)
    # The call, a semitone sharp: Ab-Eb-E-B.
    choir.line(4, [("Ab3", 1.5), ("Eb4", 0.5), ("E4", 2), ("B3", 3), (None, 1)], 70)
    for t in (8, 10, 12, 14):
        bells.play(t, 2, "G3", 70)
    # And home: G-D-Eb-Bb in the horn, over a roll.
    roll(timp, 14, 2, "G2")
    horn.line(16, [("G3", 1.5), ("D4", 0.5), ("Eb4", 2), ("Bb3", 4)], 96)
    choir.play(16, 8, ["G3", "D4", "G4"], 80)
    trem.play(24, 6, ["Bb3", "D4", "G4"], 60)
    low.play(24, 6, "G1", 70)
    timp.play(24, 1, "G2", 110)
    return p


def act_three():
    """The way down opens: the call in the low brass over a long roll,
    strings climbing a half step at a time, and a door shutting."""
    p = Piece("The Way Down", 60)
    timp = p.part("Timpani", 47, 110, 64)
    bass = p.part("Contrabass", 43, 110, 70)
    bone = p.part("Trombones", 57, 104, 48)
    horn = p.part("Horns", 60, 100, 80)
    strings = p.part("Strings", 48, 96, 64)
    choir = p.part("Choir", 52, 90, 64)
    roll(timp, 0, 4, "G2", 50)
    bass.play(0, 16, "G1", 90)
    bone.line(4, [("G2", 1.5), ("D3", 0.5), ("Eb3", 2), ("Bb2", 4)], 100)
    horn.line(8, [("G3", 1.5), ("D4", 0.5), ("Eb4", 2), ("Bb3", 4)], 100)
    for i, top in enumerate(["G4", "Ab4", "A4", "Bb4", "B4", "C5"]):
        strings.play(8 + i * 2, 2, [n(top) - 12, top], 60 + i * 8)
    choir.play(16, 4, ["G3", "D4", "Eb4"], 90)
    roll(timp, 16, 3, "D2", 60)
    # The door: one blow, all at once, and the low G left sounding.
    for part, notes in ((bone, ["G2", "D3"]), (horn, ["G3", "D4"]), (strings, ["G4", "D5", "G5"]),
                        (choir, ["G3", "D4", "G4"]), (bass, "G1")):
        part.play(20, 6, notes, 112)
    timp.play(20, 1, "G2", 127)
    timp.play(21.5, 1, "G2", 90)
    return p


def end_quiet_moor():
    """Morning: the call turned major in the English horn over harp and
    strings, the flute taking it up, and a last G major chord."""
    p = Piece("The Quiet Moor", 66, (6, 8))
    harp = p.part("Harp", 46, 90, 40)
    cor = p.part("English horn", 69, 100, 64)
    strings = p.part("Slow strings", 49, 84, 64)
    flute = p.part("Flute", 73, 90, 90)
    bass = p.part("Cello", 42, 80, 70)
    chords = [["G3", "B3", "D4"], ["C4", "E4", "G4"], ["E3", "G3", "B3"], ["D3", "F#3", "A3"],
              ["G3", "B3", "D4"], ["C4", "E4", "G4"], ["D3", "F#3", "A3"], ["G3", "B3", "D4"]]
    for bar, chord in enumerate(chords):
        t = bar * 3
        for i, note in enumerate(chord + chord[1:]):
            harp.play(t + i * 0.5, 1.5, note, 64)
        strings.play(t, 3, chord, 56)
        bass.play(t, 3, n(chord[0]) - 12 if n(chord[0]) - 12 >= 41 else chord[0], 60)
    # The call, major and slow: G-D-E-B.
    cor.line(3, [("G4", 1.5), ("D5", 0.5), ("E5", 1), ("B4", 2), ("A4", 1), ("G4", 3)], 84)
    flute.line(15, [("G5", 1.5), ("D5", 0.5), ("E5", 1), ("B5", 2), ("A5", 1), ("G5", 3)], 76)
    strings.play(24, 6, ["G3", "B3", "D4", "G4"], 60)
    harp.play(24, 6, ["G3", "D4", "G4", "B4"], 70)
    bass.play(24, 6, "G2" if n("G2") >= 41 else "G3", 60)
    return p


def end_last_of_the_line():
    """A lament: the call in the cello, bells tolling, the strings in G
    minor and an open fifth at the end, nobody to finish it."""
    p = Piece("The Last of the Line", 50)
    cello = p.part("Cello", 42, 104, 50)
    strings = p.part("Slow strings", 49, 84, 64)
    bells = p.part("Bells", 14, 70, 90)
    bass = p.part("Contrabass", 43, 90, 70)
    voices = p.part("Voices", 53, 70, 64)
    chords = [["G3", "Bb3", "D4"], ["Eb3", "G3", "Bb3"], ["C4", "Eb4", "G4"], ["D3", "F#3", "A3"],
              ["G3", "Bb3", "D4"], ["Eb3", "G3", "C4"], ["D3", "F3", "A3"]]
    for bar, chord in enumerate(chords):
        strings.play(bar * 4, 4, chord, 50 + bar * 3)
        root = n(chord[0]) - 24
        bass.play(bar * 4, 4, root if root >= 29 else root + 12, 70)
    for t in range(0, 28, 4):
        bells.play(t, 3, "G3", 60)
    cello.line(4, [("G3", 1.5), ("D4", 0.5), ("Eb4", 2), ("Bb3", 2), ("A3", 1), ("G3", 1),
                   ("F#3", 2), ("G3", 2), ("D3", 4)], 84)
    voices.play(16, 12, ["G4", "D5"], 50)
    strings.play(28, 8, ["G3", "D4"], 54)
    bass.play(28, 8, "G1", 70)
    bells.play(28, 4, "D4", 50)
    return p


def end_two_queens():
    """Two crowns: trumpets and horns ring the call in E-flat major, the
    choir answers in G minor, and they end together, not quite at peace."""
    p = Piece("Two Queens", 72)
    trumpet = p.part("Trumpets", 56, 104, 40)
    horn = p.part("Horns", 60, 100, 80)
    choir = p.part("Choir", 52, 96, 64)
    strings = p.part("Strings", 48, 90, 64)
    timp = p.part("Timpani", 47, 110, 64)
    bass = p.part("Contrabass", 43, 96, 70)
    trumpet.line(0, [("G4", 1.5), ("D5", 0.5), ("Eb5", 2), ("Bb4", 4)], 110)
    horn.line(4, [("G3", 1.5), ("D4", 0.5), ("Eb4", 2), ("Bb3", 4)], 100)
    for t, chord, root in ((0, ["Eb4", "G4", "Bb4"], "Eb2"), (4, ["Eb4", "G4", "Bb4"], "Eb2"),
                           (8, ["G4", "Bb4", "D5"], "G1"), (12, ["C5", "Eb5", "G5"], "C2"),
                           (16, ["Bb4", "D5", "F5"], "Bb1"), (20, ["Eb4", "G4", "Bb4", "Eb5"], "Eb2")):
        strings.play(t, 4, chord, 70)
        bass.play(t, 4, root, 84)
        timp.play(t, 1, "Eb2" if root.startswith("Eb") else "G2", 100)
    choir.line(8, [("G4", 1.5), ("D4", 0.5), ("Eb4", 2), ("Bb3", 4)], 84)
    trumpet.play(16, 4, ["Bb4", "D5"], 96)
    horn.play(16, 4, ["F4", "Bb4"], 90)
    # Together, and held: E-flat with a G minor shadow in the choir.
    trumpet.play(20, 8, ["G4", "Eb5"], 104)
    horn.play(20, 8, ["Bb3", "Eb4"], 96)
    choir.play(20, 8, ["G3", "D4", "G4"], 76)
    roll(timp, 24, 4, "Eb2", 70)
    return p


def end_new_serpent():
    """Under the hill something new keeps the beat: the call in the
    bassoon, wrong; the choir in seconds; timpani like a heart; and no
    last chord, only the low G left."""
    p = Piece("The New Serpent", 54)
    bassoon = p.part("Bassoon", 70, 104, 40)
    bass = p.part("Contrabass", 43, 110, 70)
    choir = p.part("Choir", 52, 90, 64)
    trem = p.part("Tremolo strings", 44, 80, 90)
    timp = p.part("Timpani", 47, 110, 64)
    pizz = p.part("Pizzicato", 45, 90, 30)
    bass.play(0, 32, "G1", 96)
    for t in range(0, 32, 2):
        timp.play(t, 0.5, "G2", 90)
        timp.play(t + 0.5, 0.5, "G2", 60)
    bassoon.line(4, [("G2", 1.5), ("D3", 0.5), ("Eb3", 2), ("A2", 4), ("Ab2", 4)], 96)
    for t, chord in ((8, ["G3", "Ab3"]), (12, ["Bb3", "C4"]), (16, ["D4", "Eb4"]), (20, ["G3", "Ab3", "D4"])):
        choir.play(t, 4, chord, 70 + (t - 8) * 2)
    for i, note in enumerate(["G3", "Ab3", "G3", "F#3", "G3", "Ab3", "A3", "Bb3"]):
        pizz.play(16 + i, 0.5, note, 80)
    trem.play(16, 12, ["G4", "Ab4"], 50)
    bassoon.play(24, 8, "G2", 70)
    return p


PIECES = {
    "mus_unveiled": unveiled,
    "mus_act_three": act_three,
    "mus_end_quiet_moor": end_quiet_moor,
    "mus_end_last_of_the_line": end_last_of_the_line,
    "mus_end_two_queens": end_two_queens,
    "mus_end_new_serpent": end_new_serpent,
}

if __name__ == "__main__":
    for name, build in PIECES.items():
        build().write(OUT / f"{name}.mid")
        print(f"{name}.mid")
