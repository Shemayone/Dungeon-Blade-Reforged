"""Risen dead and constructs: ghouls, bog bodies, wights, the masked dead,
the barrow lord, the bone heap, the lich's hand and the stone warden.

Each sprite is put together from small parts, back to front, on a 32-wide
grid. A part is text in the shared palette; `layer` gives it its own dark
outline before it goes down, so a limb drawn over the body stays readable.
`render` turns the grid back into the text rows creatures.py expects.
"""

from __future__ import annotations

W = 32
H = 30          # drawing rows; feet stand on row 28, the outline takes row 29
GLOW = set("xXyz")   # spirit glow never gets an ink outline


def canvas(h: int = H) -> list[list[str]]:
    return [["."] * W for _ in range(h)]


def _rows(text: str) -> list[str]:
    rows = [r.strip() for r in text.strip("\n").splitlines()]
    return [r for r in rows if r]


def layer(g, text: str, x: int, y: int, outline: bool = True, ink: str = "k") -> None:
    """Draws a part at (x, y). `.` is see-through, `_` clears a pixel."""
    rows = _rows(text)
    if outline:
        solid = {(x + i, y + j) for j, r in enumerate(rows) for i, c in enumerate(r)
                 if c not in "._" and c not in GLOW}
        for (px, py) in solid:
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nx, ny = px + dx, py + dy
                if (nx, ny) not in solid and 0 <= nx < W and 0 <= ny < len(g):
                    g[ny][nx] = ink
    for j, r in enumerate(rows):
        for i, c in enumerate(r):
            if c == ".":
                continue
            if 0 <= x + i < W and 0 <= y + j < len(g):
                g[y + j][x + i] = "." if c == "_" else c


def lying(text: str) -> str:
    """Turns a rendered standing figure a quarter clockwise: head to the
    right, feet to the left, ready to `layer` (without a new outline)."""
    rows = [r for r in text.splitlines() if set(r) != {"."}]
    cols = [i for i in range(W) if any(i < len(r) and r[i] != "." for r in rows)]
    rows = [r.ljust(W, ".")[cols[0]:cols[-1] + 1] for r in rows]
    return "\n".join("".join(rows[len(rows) - 1 - j][i] for j in range(len(rows)))
                     for i in range(len(rows[0])))


def render(g) -> str:
    rows = ["".join(r) for r in g]
    while rows and set(rows[0]) == {"."}:
        rows.pop(0)
    while rows and set(rows[-1]) == {"."}:
        rows.pop()
    rows.append("." * W)
    assert len(rows) <= 32, len(rows)
    return "\n".join(rows)


# ---------------------------------------------------------------- ghoul

GHOUL_BACK_ARM = """
99.....
999....
.99....
.99....
.999...
..99...
..99...
..999..
..999..
.99999.
.i.i.i.
.i.i.i.
"""

GHOUL_BACK_LEG = """
999....
.999...
..999..
...99..
..999..
.999...
.99....
.99....
.9999i.
"""

GHOUL_TORSO = """
....iiS.....
...iSSSSSS..
..iSSSSSSSSS
..S999S99SSS
.iSSSSSSSSS.
.S999S99SS..
iSSSSSSSS...
SS999S9S....
SSSSS99.....
9SSSS.......
.9SS9.......
"""

GHOUL_FRONT_LEG = """
SSS....
.SSS...
..SSS..
...SS..
..SS9..
.SS9...
.SS....
.SS....
.SSSSI.
"""

GHOUL_HEAD = """
.99SS...
9SSSSSS.
9SSS9gS.
9SSSSSSS
.9SSkJkJ
..9YYYYk
..9JkJk.
...99...
"""

GHOUL_FRONT_ARM = """
SS......
SSS.....
.SS.....
.SS9....
..SS....
..SS....
..9SS...
...SS...
...SS...
...SS...
...SSS..
..SSSSS.
..I.I.I.
..I.I.I.
"""

GHOUL_ARM_STRIKE = """
.............I.I
SS.........SSSI.I
SSS.....SSSSS9.I
.SSSSSSSSS9.I.I.
..SSSS999.......
"""


GHOUL_DEAD = """
...........................
.......................99..
.....iiSi.............9SS9.
..99SSSSSSSS99.......9SSSS9
.9SS999S999SSS9.....9SSS9gS9
9SSSSSSSSSSSSSSS9SSSSSSSSSSS
9SS9999SSSSS99SSSSS99SSkJkJ.
.99SSSS99999..9SSSSI.I99YYk.
...9999........999..I.I.9JkJ
"""


def _ghoul_dead() -> str:
    g = canvas()
    layer(g, GHOUL_DEAD, 2, 20)
    return render(g)


def _ghoul(attack: bool = False) -> str:
    g = canvas()
    layer(g, GHOUL_BACK_ARM, 13 if not attack else 12, 12)
    layer(g, GHOUL_BACK_LEG, 5, 20)
    layer(g, GHOUL_TORSO, 6, 8)
    layer(g, GHOUL_FRONT_LEG, 8, 20)
    if attack:
        layer(g, GHOUL_HEAD, 20, 8)
        layer(g, GHOUL_ARM_STRIKE, 14, 13)
    else:
        layer(g, GHOUL_HEAD, 17, 8)
        layer(g, GHOUL_FRONT_ARM, 15, 12)
    return render(g)


# ---------------------------------------------------------------- bog dead

BOG_POOL = """
..........77777777..........
......7777KKKKKKKK7777......
...777KKKK00000000KKKK777...
..7KKK0000000000000000KKK7..
.7KK00000000000000000000KK7.
..7KKK0000000000000000KKK7..
...777KKKK00000000KKKK777...
......7777KKKKKKKK7777......
"""

BOG_HEAD = """
.qjjjq.
qjjmmlj
jlmmnml
jlNmmNl
.lmmmlj
.lKKKl.
..lll..
"""

BOG_BODY = """
...jlll......
.llmmmmmlll..
lmmnmmmmmmml.
lmmmlmmmm9ml.
lmllmmlllmml.
lm9lmmmmmmml.
.lmlmlllmml..
.lmmmmmm9ml..
.lmllmmmmml..
..lmmm9mml...
..lmmmmmml...
"""

BOG_WEED = """
.qq.......q..
j..j.....j...
j..g.....g...
g.....j......
......j......
.j....g......
.g...........
"""

BOG_ARM = """
mmmmmmmmm..
lllllllmmn.
.j..j..lmlm
.j..g...l.l
.g.........
"""

BOG_BACK_ARM = """
llllllll9.
99lllll9ll
.9.j...9.9
...g......
"""

BOG_ARM_RAISED = """
........n.n
.......mmnm
......mmml.
....mmmlj..
.mmmmlj.g..
mllj..g....
.j.........
.g.........
"""

BOG_FRONT_WATER = """
7...........7
.77.......77.
...7777777...
"""

BOG_SUNK = """
..........v...........
.....v.......v........
..........qj..........
.......nmlj.g.........
......mn.mlj..........
.....m...lmj.q........
.........jlmq.j.......
"""


def _bog(raised: bool = False, drip: int = 0) -> str:
    g = canvas()
    dx = 1 if raised else 0
    layer(g, BOG_POOL, 2, 21, outline=False)
    layer(g, BOG_BACK_ARM, 18 + dx, 13 if raised else 15)
    layer(g, BOG_BODY, 9 + dx, 14)
    layer(g, BOG_HEAD, 11 + dx * 2, 8)
    g[25] = [c if c != "k" else "0" for c in g[25]]
    layer(g, BOG_WEED, 9 + dx, 9 + drip, outline=False)
    if raised:
        layer(g, BOG_ARM_RAISED, 19, 9)
    else:
        layer(g, BOG_ARM, 19, 16)
    layer(g, BOG_FRONT_WATER, 8, 24, outline=False)
    return render(g)


def _bog_dead() -> str:
    g = canvas()
    layer(g, BOG_POOL, 2, 21, outline=False)
    layer(g, BOG_SUNK, 5, 16)
    layer(g, BOG_FRONT_WATER, 9, 23, outline=False)
    return render(g)


# ---------------------------------------------------------------- masked dead

MASK = """
.eEEe...
eEoOOOo.
e=OGGGGO
e=OGGGGO
e=OooGoo
e=OGGGGO
.eoGoGOo
..eoOOo.
...eoo..
"""

MASK_AWAKE = """
.eEEe...
eEoOOOo.
e=OGGGGO
e=OGGGGO
e=ONpGNp
e=OGGGGO
.eoGkGOo
..eoNOo.
...eoo..
"""

MUMMY_TORSO = """
..e====e..
.e======e.
.E=======e
.========e
kkkkkkkkkk
lEEEEEEEEl
kkkkkkkkkk
.E======e.
.=======e.
.E======e.
"""

MUMMY_LEGS = """
.E=====e.
.========
.E======e
.=======e
.E==k===e
..==k==e.
..E=k==e.
..==k==e.
.eEEkEEEe
"""

MUMMY_STRIDE = """
..=====.......
..==e===......
..===e===.....
.====..===....
.===e...===...
.===....=e==..
.==e.....===..
.===......===.
eEEE......eEEe
"""

MUMMY_STRIP = """
E
e
E
"""

MUMMY_ARMS_OUT = """
.........E.
E=E=E=E=E=e
eeeeeeeeeel
"""

MUMMY_ARMS_BACK = """
........ee.
eeeeeeeeeel
.e.e..e....
"""


def _masked(awake: bool = False, strip_y: int = 0) -> str:
    g = canvas()
    if awake:
        layer(g, MUMMY_ARMS_BACK, 17, 11)
        layer(g, MUMMY_STRIDE, 8, 20)
        layer(g, MUMMY_TORSO, 11, 12)
        layer(g, MASK_AWAKE, 15, 4)
        layer(g, MUMMY_ARMS_OUT, 16, 14)
        layer(g, MUMMY_STRIP, 11, 20, outline=False)
    else:
        layer(g, MUMMY_LEGS, 11, 20)
        layer(g, MUMMY_TORSO, 11, 12)
        layer(g, MASK, 13, 4)
        layer(g, MUMMY_STRIP, 11, 18 + strip_y, outline=False)
    return render(g)


# ---------------------------------------------------------------- wight

WIGHT_HEAD = """
..oOGOo.
.oOoRoOo
.e88887.
e8Xy8Xy7
e888887.
e786687.
.78kk87.
.e7887e.
..e77e..
"""

WIGHT_TORSO = """
..1#####1...
.1##bbbb##1.
1##bbBBbb##1
1#cbbBBbbc#1
1##bbBBbb##1
.1#bbBBbb#1.
.1llllOllll.
.1#bbbbbb#1.
.1##bbbb##1.
.1#b#bb#b#..
..b..b..b...
"""

WIGHT_LEGS = """
.1##..##1.
.1#c..##1.
.1##..#c1.
.1##..##1.
.2321.2321
.2321.2321
.2321.2321
1222.12221
"""

WIGHT_BACK_ARM = """
1#.
##1
1#c
##1
1#.
888
.8.
"""

WIGHT_SWORD = """
..4.
..43
..43
..43
..43
..43
..43
..43
..43
..43
..43
OOGOO
..l.
..l.
..O.
"""

WIGHT_FRONT_ARM = """
#1.
##1
c#1
##1
#1.
878
"""

WIGHT_SWORD_UP = """
..........43
.........43.
........43..
.......43...
......43....
.....43.....
....43......
...43.......
O.43........
.OO.........
.lO.........
l..O........
"""


WIGHT_SWORD_FLOOR = """
...........kk......
kkkkkkkkkkkOkkk....
k44444444443OGlOk..
kk3333333333OklkO..
..kkkkkkkkkkOk.kk..
...........kk......
"""

WIGHT_CIRCLET = """
.oOGOo.
oOoRoOo
.ooooo.
"""


def _wight_dead() -> str:
    g = canvas()
    layer(g, WIGHT_BACK_ARM, 8, 12)
    layer(g, WIGHT_LEGS, 10, 21)
    layer(g, WIGHT_TORSO, 9, 11)
    layer(g, WIGHT_HEAD, 12, 3)
    layer(g, "#1.\n##1\nc#1\n##1\n#1.\n878", 20, 12)
    for r in g[3:5]:
        r[12:21] = list("." * 9)
    body = lying(render(g))
    d = canvas()
    layer(d, body, 2, 30 - len(body.splitlines()) - 2, outline=False)
    layer(d, WIGHT_CIRCLET, 24, 25)
    layer(d, WIGHT_SWORD_FLOOR, 4, 24, outline=False)
    return render(d)


def _wight(attack: bool = False) -> str:
    g = canvas()
    layer(g, WIGHT_BACK_ARM, 8, 12)
    layer(g, WIGHT_LEGS, 10, 21)
    layer(g, WIGHT_TORSO, 9, 11)
    layer(g, WIGHT_HEAD, 12 + (1 if attack else 0), 3)
    if attack:
        layer(g, WIGHT_SWORD_UP, 18, 1)
        layer(g, "#1#1\n##1#\n1##8", 18, 11)
    else:
        layer(g, WIGHT_SWORD, 21, 6)
        layer(g, WIGHT_FRONT_ARM, 20, 12)
    return render(g)


# ---------------------------------------------------------------- niche lurker

NICHE = """
.......iIJJJJIi.......
.....iIJJiiiiJJIi.....
....IJIi0000000iIJI...
...IJi0000000000iJI...
...JI000000000000IJ...
..IJJI0000000000IJJI..
..JNNJ0000000000JNNJ..
..IJJI0000000000IJJI..
..iIIi0000000000iIIi..
..iIIi0000000000iIIi..
..IiIi0000000000iIiI..
..iIIi0000000000iIIi..
..IJJI0000000000IJJI..
..JNNJ0000000000JNNJ..
..IJJI0000000000IJJI..
..iIIi0000000000iIIi..
..iIIi0000000000iIIi..
.IJJJJIJJIiIJJIJJJJJI.
IiIJiIJiIJJIiIJJiIIiIJ
"""

LURKER_INSIDE = """
..iIIi....
.iIIIIi...
.IpIIpI...
.iIIIIi...
..iiki....
...i......
.i.i.i....
i.iii.i...
.i.i.i....
...i......
"""

LURKER_ARM_DOWN = """
ii.......
.ii......
..i......
..i......
..ii.....
...i.....
...ii....
....ii...
....iIii.
....I.I.I
....I.I.I
"""

LURKER_ARM_REACH = """
........................J.J
IIIIIIIJ..............IJ...
.......iIIIIIIIIIIIIJIi..J.J
"""

LURKER_ARM_REACH2 = """
......................J.J.
.................JIIIIJ...
IIIIIIIIIIIIIIIIJi.....J.J
"""


def _niche(attack: bool = False) -> str:
    g = canvas()
    layer(g, NICHE, 2, 10)
    if attack:
        layer(g, LURKER_INSIDE, 9, 13, outline=False)
        layer(g, LURKER_ARM_REACH2, 7, 17, outline=False)
        layer(g, LURKER_ARM_REACH, 6, 21, outline=False)
    else:
        layer(g, LURKER_INSIDE, 7, 14, outline=False)
        layer(g, LURKER_ARM_DOWN, 9, 18, outline=False)
        layer(g, "iii\n..ii\n...iiII\n....I.I.I\n....I.I.I", 15, 24)
    return render(g)


BONES_SCATTER = """
.....................iIJJI.....
............IJJI....iJJJJJI....
...iIJ.....JNJNI....INNJNNI....
..iJ.IJIIIJ.IJJI.....IJJJI.....
...IJ........ii...JI..iiki.....
.......JIIIIIIIJ..IJ..........
..IJI.......JI.....IJIIIJI.IJ.
.iJ.IJIIJIJ..JIIIIJ......IJ...
"""


def _scatter() -> str:
    g = canvas()
    layer(g, BONES_SCATTER, 0, 20)
    return render(g)


# ---------------------------------------------------------------- bone heap

HEAP_BASE = """
.........iIiIJIi....iIJi.......
......iIJiIiJIiJIiIJiIJiIi.....
....iIJIiJiIiIJiIJiIiJIiIJi....
..iIJiIiJIiIJiIiJIiIiJiIiJIi...
.iIiJIiIiJIiIiJiIJiIiJIiIiJIi..
iIJiIiJIiIJiIiJIiIJiIiJIiIJiIi.
iiIiJIiiIiJiiIiJIiiIiJIiiIiJIii
"""

SKULL = """
.IJJ.
IJJJJ
JNJNI
IJJJi
.kIk.
"""

SKULL_SMALL = """
IJJ.
NJNI
iJIi
"""

RIBS = """
.IJJJI
IkIkIk
I.I.I.
.IkIkI
"""

ARM_UP = """
J.J
JIJ
.I.
.I.
.J.
.I.
.i.
"""

ARM_FORWARD = """
.......J.
iIJIIJIJ.
.......JJ
"""


HEAP_FALLEN = """
..............................
...iIJI...........IJJ.........
..IJNJN..JI......NJNI...IJI...
..iJJJI..IJIIIJI.iJJi..JNJN...
.iIiIi.IJ.....JI.IJIIJIiJJJi..
iIJiIJIiIJiIiJIiIiJiIJiIiJiIi.
iiIiJiiIiJiIiiJIiIiiJiiIiJIiii
"""


def _heap_dead() -> str:
    g = canvas()
    layer(g, HEAP_FALLEN, 0, 24)
    return render(g)


def _heap(attack: bool = False) -> str:
    g = canvas()
    if attack:
        layer(g, ARM_UP, 8, 11)
        layer(g, ARM_UP, 18, 9)
    else:
        layer(g, ARM_UP, 7, 13)
        layer(g, ARM_UP, 20, 12)
    layer(g, HEAP_BASE, 0, 21)
    layer(g, RIBS, 3, 20)
    layer(g, SKULL_SMALL, 12, 18)
    layer(g, RIBS, 15, 19)
    layer(g, SKULL, 8, 22)
    layer(g, SKULL_SMALL, 21, 22)
    layer(g, SKULL, 24, 18 if not attack else 17)
    layer(g, SKULL_SMALL, 2, 24)
    layer(g, SKULL_SMALL, 16, 24)
    if attack:
        layer(g, ARM_FORWARD, 22, 23)
        layer(g, ARM_FORWARD, 21, 14)
    else:
        layer(g, ARM_FORWARD, 18, 25)
    return render(g)


# ---------------------------------------------------------------- hand of the lich

LICH_HEAD = """
...000...
..0uuu00.
.0uuuuuu0
.0uu0iII0
0uu0IhIh.
0uu0iIIi.
0uuu0iki.
.0uu00i..
..0uu0...
"""

LICH_ROBE = """
....0uuu0.....
...0uuuuUu0...
..0uuu0uuUu0..
..0uu0uuuuqu0.
.0uuu0uuuuqu0.
.0uu0uuuuuuq0.
.0uu0uuquuuq0.
.0uu0uuuuuuqu0
0uuu0uuuuuuuq0
0uu0uuuuquuuq0
0uu0uuuuuuuuq0
0uu0uuuquuuuuq0
0uuu0uuuuuuuuq0
0uuu0uuuuquuuuq0
0u0uu0uu0uuq0uq0
.0.0u.0u.0u.0q.
"""

LICH_STAFF = """
.gHg.
gHyHg
.ghg.
.WkW.
..W..
..w..
..W..
..w..
..W..
..w..
..W..
..w..
..W..
..w..
..W..
..w..
..W..
..w..
..W..
..w..
..W..
..w..
..W..
"""

LICH_STAFF2 = """
..g..
.gHg.
gHyHg
.WkW.
"""

LICH_HAND = """
iIi
IiI
"""

LICH_BOLT = """
.....g.h..
..h.gHg...
.ghHyHHg.h
..h.gHg...
.....g.h..
"""

LICH_DEAD = """
..........................
...........................
..........000..............
.........0uuu0.............
........0uuuuu000..........
....000uuuuuuuuuu00..iII...
..00uuuuuuquuuuuuuu0IjIj...
.0uuuuuquuuuuuquuuuu0iki...
0u0uu0uu0uuq0uuq0uuu00i....
.0.00.00.00.000.00000......
WwWwWwWwWwWwWwWwWwWkWgjg...
"""


def _lich(flicker: bool = False, attack: bool = False) -> str:
    g = canvas()
    if attack:
        layer(g, LICH_STAFF, 22, 2)
        layer(g, LICH_ROBE, 7, 12)
        layer(g, LICH_HEAD, 11, 4)
        layer(g, "iIiI\nIiI.", 17, 13)
        layer(g, LICH_BOLT, 20, 12, outline=False)
    else:
        layer(g, LICH_STAFF, 21, 6)
        if flicker:
            layer(g, "_____\n_____\n_____", 21, 6, outline=False)
            layer(g, LICH_STAFF2, 21, 5)
        layer(g, LICH_ROBE, 6, 12)
        layer(g, LICH_HEAD, 10, 4)
        layer(g, LICH_HAND, 21, 15)
    return render(g)


def _lich_dead() -> str:
    g = canvas()
    layer(g, LICH_DEAD, 2, 18)
    return render(g)


# ---------------------------------------------------------------- stone warden

WARDEN_HELM = """
...677..
..67887.
.6788887
.6788887
66666666
.6757576
.678877.
.6777j6.
..6566..
"""

WARDEN_HELM_WAKE = """
...677..
..67887.
.6788887
.6788887
66666666
.67x7x76
.678877.
.677756.
..6566..
"""

WARDEN_LEG = """
6787
6787
6756
6786
6787
6786
6786
67886
66666
"""

WARDEN_SKIRT = """
67878787878786
67777777777776
.667676j67666.
"""

WARDEN_TORSO = """
678888877776
678888887776
678888877776
678858877776
.6788887776.
.6777777766.
.6666j66666.
"""

WARDEN_PAULDRON = """
.6776
67887
67776
"""

WARDEN_ARM_L = """
678..
6778.
.6778
..677
"""

WARDEN_ARM_R = """
..876
.8776
8776.
776..
"""

WARDEN_HANDS = """
..67..
.6776.
678876
677776
"""

WARDEN_GUARD = """
67777777776
.666666666.
"""

WARDEN_BLADE = """
6886
6886
6886
6886
6886
6886
6886
6886
.66.
"""

WARDEN_ARM_UP = """
......6776
....677876
..677876..
6778776...
6776......
"""

WARDEN_BLADE_SWING = """
.................678
................6887
...............6887.
..............6887.z
.............6887..z
............6887...z
...........6887...z.
..........6887...z..
.........6887..zz...
........6887........
......67777.........
.......656..........
"""

WARDEN_RUBBLE = """
..........6776..................
.........678876.................
........67888876................
.......6666666666....66.........
....67..6757576...678876....67..
...6786.678877.66788887...67786.
..678876.6776.678876678766788876
.6788887j6566.67888876787678876.
.67777766666667777777666677776..
"""


def _warden(wake: bool = False, attack: bool = False) -> str:
    g = canvas()
    layer(g, WARDEN_LEG, 9, 20)
    layer(g, WARDEN_LEG, 17, 20)
    layer(g, WARDEN_SKIRT, 8, 18)
    layer(g, WARDEN_TORSO, 9, 11)
    layer(g, WARDEN_PAULDRON, 5, 10)
    layer(g, WARDEN_ARM_L, 5, 13)
    if attack:
        layer(g, WARDEN_HANDS, 9, 18)
        layer(g, WARDEN_HELM_WAKE, 11, 3)
        layer(g, WARDEN_PAULDRON, 19, 10)
        layer(g, WARDEN_BLADE_SWING, 11, 0)
        layer(g, WARDEN_ARM_UP, 13, 11)
    else:
        layer(g, WARDEN_PAULDRON, 19, 10)
        layer(g, WARDEN_ARM_R, 20, 13)
        layer(g, WARDEN_BLADE, 13, 19)
        layer(g, WARDEN_GUARD, 10, 17)
        layer(g, WARDEN_HANDS, 12, 13)
        layer(g, WARDEN_HELM_WAKE if wake else WARDEN_HELM, 10, 2)
    return render(g)


def _warden_dead() -> str:
    g = canvas()
    layer(g, WARDEN_RUBBLE, 0, 18)
    return render(g)


# ---------------------------------------------------------------- barrow lord

LORD_CLOAK = """
....rrrrrrrr....
..rrRRRrrrRRrr..
.rRRrrrRRrrrRRr.
.rRrrrRRrrrrRrr.
rRrrrRRrrrrRRrr.
rRrrRRrrjrrRrrr.
rRrrRrrrrrRRrrr.
rrrRRrrrrrRrrrY.
rRrRrrrYrRRrrYr.
rrrRrrrrRRrrrrY.
rRjRrrrrRrrrYrr.
rrrrrrrYrrrYYrY.
YrYrYrYrrYrYrYrY
.Y.YO.Y.YO.Y.YO.
"""

LORD_HELM = """
....G....
...oGo...
...oOo...
..oOGOo..
.o1OGO1o.
.12222221
o1233332o
o1222222o
OGOGOGOGO
o1IIII1o.
o1pIpI1..
.1IIIIi..
.1IkIk1..
..1111...
"""

LORD_BODY = """
..oOGO...OGOo...
.oOGGOo.oOGGOo..
oO1222O#O2221Oo.
.o12332#23321o..
..o1223##2221o..
...1o#OGO#o1....
...1##GRG##1....
...1o#OGO#o1....
...1222O2221....
...OGOGOGOGO....
...1#r#r#r#1....
...1#r#r#r#1....
"""

LORD_LEGS = """
..1221..1221...
..1231..1231...
..1221..1221...
..o12o..o12o...
..1231..1231...
..1221..1221...
.12221.12221...
.11111.11111...
"""

LORD_SWORD = """
...44.
...43.
..443.
..443.
..443.
..443.
..443.
..443.
..443.
..443.
..443.
..443.
..443.
OOGGGOO
..rRr.
..rRr.
..rRr.
...G..
"""

LORD_SWORD_SWING = """
............................44
.........................44433
.....................4444333..
.................44443333.....
.............44443333.........
.........44443333.............
.....O.44443333...............
.....GO333....................
......OO......................
.....rRG......................
....rRr.O.....................
....G.........................
"""


LORD_SWORD_FLOOR = """
....................kk.....
kkkkkkkkkkkkkkkkkkkkOkkk...
k4444444444444444443GkrRrkG
kk333333333333333333OkrRrk.
..kkkkkkkkkkkkkkkkkkGkkkk..
....................kk.....
"""


def _lord_dead() -> str:
    g = canvas(31)
    layer(g, LORD_CLOAK, 4, 12)
    layer(g, LORD_LEGS, 8, 22)
    layer(g, LORD_BODY, 6, 11)
    layer(g, LORD_HELM, 9, 0)
    layer(g, "o1#\n12#\n1O#", 19, 15)
    body = lying(render(g))
    d = canvas()
    rows = body.splitlines()
    layer(d, body, 1, 29 - len(rows), outline=False)
    layer(d, LORD_SWORD_FLOOR, 3, 24, outline=False)
    return render(d)


def _lord(attack: bool = False) -> str:
    g = canvas(31)
    layer(g, LORD_CLOAK, 4, 12)
    layer(g, LORD_LEGS, 8, 22)
    layer(g, LORD_BODY, 6, 11)
    if attack:
        layer(g, LORD_HELM, 10, 0)
        layer(g, LORD_SWORD_SWING, 1, 6)
        layer(g, "o1#\n12#\n1O#", 18, 13)
    else:
        layer(g, LORD_HELM, 9, 0)
        layer(g, LORD_SWORD, 20, 8)
        layer(g, "o1#\n12#\n1O#", 19, 15)
    return render(g)


CREATURES = {
    "ghoul": {"idle": _ghoul(), "attack": _ghoul(attack=True), "dead": _ghoul_dead()},
    "bog_dead": {"idle": _bog(), "idle2": _bog(drip=1), "attack": _bog(raised=True),
                 "dead": _bog_dead()},
    "masked_dead": {"idle": _masked(), "idle2": _masked(strip_y=1), "attack": _masked(awake=True)},
    "wight": {"idle": _wight(), "attack": _wight(attack=True), "dead": _wight_dead()},
    "niche_lurker": {"idle": _niche(), "attack": _niche(attack=True), "dead": _scatter()},
    "barrow_lord": {"idle": _lord(), "attack": _lord(attack=True), "dead": _lord_dead()},
    "bone_heap": {"idle": _heap(), "attack": _heap(attack=True), "dead": _heap_dead()},
    "hand_of_the_lich": {"idle": _lich(), "idle2": _lich(flicker=True),
                         "attack": _lich(attack=True), "dead": _lich_dead()},
    "stone_warden": {"idle": _warden(), "idle2": _warden(wake=True),
                     "attack": _warden(attack=True), "dead": _warden_dead()},
}
