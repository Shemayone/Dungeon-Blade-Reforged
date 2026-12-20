"""Shared drawing tools for the 64px dungeon figures.

Use the same inks, one-pixel silhouette and ground line as the looters.
Designs are written facing right. The renderer handles facing left.
"""

from players import Figure


def tint(pattern, inks, dyes):
    return pattern.translate(str.maketrans(inks, dyes))


def mirror(pattern):
    rows = pattern.strip().splitlines()
    width = max(len(row.strip()) for row in rows)
    return "\n".join(row.strip().ljust(width, ".")[::-1] for row in rows)


class Creature(Figure):
    def __init__(self):
        super().__init__("")

    def stroke(self, ramp, *points):
        """Draw a jointed bone, blade or thread one pixel at a time.

        A cross section such as 'kFIik' puts a glint on the near edge.
        """
        for (x, y), (u, v) in zip(points, points[1:]):
            dx, dy = u-x, v-y
            steps = max(abs(dx), abs(dy), 1)
            vertical = abs(dy) > abs(dx)
            for i in range(steps+1):
                a, b = x + round(i*dx/steps), y + round(i*dy/steps)
                for j, ink in enumerate(ramp, -(len(ramp)//2)):
                    self.stamp(a + (j if vertical else 0), b + (0 if vertical else j), ink)

    def bone(self, *points, far=False):
        self.stroke("kIiwk" if far else "kFIik", *points)
        for x, y in points:
            self.stamp(x-2, y-2, ".IIi\nIIiiw\n.iww" if far else ".FFi\nFIIiw\n.Iiiw\n..ww")

    def down(self):
        """Lay a disarmed figure on the ground, with the head to the left."""
        pixels = [(x, y, ink) for y, row in enumerate(self.rows)
                  for x, ink in enumerate(row) if ink != "."]
        right = max(x for x, _, _ in pixels)
        top = min(y for _, y, _ in pixels)
        offset = (63 - max(y for _, y, _ in pixels) - top) // 2
        body = Creature()
        for x, y, ink in pixels:
            body.stamp(y+offset, 60-(right-x)//2, tint(ink, "JFG4HDYXpj", "GIO3DdXQRh"))
        return body


def strip_poses(draw):
    """Two idle beats, a strike, and the remains seen on the floor."""
    return dict(size=64, idle=draw(0).sprite(), idle2=draw(1).sprite(),
                attack=draw(2).sprite(), dead=draw(3).sprite())


SKULL = """
....iIIIIIi
..iIFFFFFFIIi
.iIFF444FFFIIi
iIFFFIIIIIIIii
iIFIIiIIIiiiiw
iIIIiiiIIiwwwi
iIIikkkiIikkki
.iiikXkIikXki
.iiIIiiIikIIi
..iIIFIIkkIFIi
...wiiIFFIIIi
....kwIFiFiFi
.....wiIiIiI
"""

RIBS = """
.....iIi....iIIi
..iIFFFIIiiIFFFFIi
.iIFiiiiIIFIIiiiFFIi
iIIiwwkkwIFIkkkwiIFi
IiiIFFFFIFIIFIIIIiwi
iiIFiiwwiFFIkwiiIFIi
.iIiikkkiIFikkkwiIIi
.iiIFFFFIFIIFIIIIii
.iIIiiwwiFFIwwwiIii
..iIkkkkiIFikkkwiI
..iiIFFFIFIIIIIIiw
...iIIiiIFiiwiIIi
....iikwIFikwiIw
.....wkiIFiwkw
.......wiIiw
........IIi
.......iFFii
........iIw
"""

CLAW = """
...iIIiii
.iIFFFIIFIIi
iIIIIii...iIIi
iIIiiIIIi....Ii
.IIii..iIIi...i
.iiIIi...iIi
..i.iIi....Ii
...i..Ii....i
....i..i
"""

# The scattered bones double as a dormant walker's disguise.
def bones():
    f = Creature()
    for x, y, u, v in ((10, 52, 31, 59), (41, 59, 52, 49), (26, 54, 46, 57),
                       (16, 59, 35, 51), (32, 58, 46, 53)):
        f.bone((x, y), (u, v), far=True)
    f.stamp(22, 46, """
        .....iIFFFFi
        ...iIFiiwiIIi
        ..iFFiIFIIiiIIi
        .iFIiFiiIIIiIiIIi
        iIIiFIiFIiIIiIiIIi
        IIiIIiIIiFiIIiIiIIi
        IiIIiIIiIIiIIiIiIIi
        iiIiiIiiIiiIiiIiiIi
        ..i..i..i..i..i..i
    """)
    f.stamp(7, 45, tint(SKULL, "X4", "kF"))
    return f
