"""The three rite strips. Each mark is one pixel on the 64 px actor grid."""

from PIL import Image, ImageDraw

SIDE = 64
GRAVEFIRE = ('#050d11', '#14312e', '#396854', '#77a685', '#b6cba3', '#e6e9c4')
BLACK_SUN = ('#07060b', '#191325', '#473457', '#886996', '#c0a9c5', '#e8dcca')
BLOODTHORN = ('#10090c', '#3d0e18', '#761e2f', '#ad473c', '#d58961', '#ebcc9d')


class Frame:
    def __init__(self, palette):
        self.palette = palette
        self.image = Image.new("RGBA", (SIDE, SIDE))
        self.draw = ImageDraw.Draw(self.image)

    def dot(self, x, y, ink):
        self.draw.point((x, y), self.palette[ink])

    def rect(self, x, y, width, height, ink):
        self.draw.rectangle((x, y, x + width - 1, y + height - 1), self.palette[ink])

    def mark(self, x, y, rows, flip=False):
        for j, row in enumerate(rows):
            for i, ink in enumerate(row[::-1] if flip else row):
                if ink != '.':
                    self.dot(x + i, y + j, int(ink))

    def trace(self, x, y, points, ink=2):
        self.draw.line([(x + dx, y + dy) for dx, dy in points], self.palette[ink])


# A dark gap under the brow and a falling jaw suggest a face for a few frames.
WISP = [
    '....2332....',
    '..2344432...',
    '.233333432..',
    '12322223342.',
    '12211122234.',
    '12100011223.',
    '.2100001023.',
    '.1200501033.',
    '..1210123203',
    '...222343034',
    '....0122344.',
    '......033.3.',
]

SMOKE = [
    ['...........1..2.......',
     '.....1......11222..23.',
     '......2........1322233',
     '.......12....223332122',
     '........22223322111112',
     '..1..22221111111100101',
     '......11...11100000001',
     '.........11111..112212',
     '......1122....12221223',
     '...122.......22....112',
     '............1........1'],
    ['................1......',
     '..............22.......',
     '.......1.......22..233.',
     '........2221....3322233',
     '....22...12222222211123',
     '.......1222112111100012',
     '.....122111111100000011',
     '...12....11122211000121',
     '........222...112222233',
     '......11.........122212',
     '................2....12'],
    ['..................2....',
     '.................12....',
     '............2.....221.2',
     '..........1..22...13223',
     '......22211112222332113',
     '........122222211100002',
     '....1111111111000000011',
     '....22...11111221100112',
     '.........11222..1122232',
     '.......122..........113',
     '.....12..............12']]

CINDER = [
    ['...2....', '...22...', '....32..', '..2.232.', '.221133.', '.231012.', '..2332..'],
    ['..2.....', '...2.2..', '...321..', '.2..232.', '.231014.', '.232113.', '..2233..'],
    ['....1...', '...2....', '...23...', '..1.232.', '..32123.', '.230013.', '..22332.']]

# A dark coin, barely lit on one edge. The light is confined to the rim.
MOON = [
    '.....2222.....',
    '...22111233...',
    '..2100000134..',
    '.210000000134.',
    '.100000000023.',
    '11000000000134',
    '10000000000024',
    '10000000000023',
    '11000000000133',
    '.100000000023.',
    '.21000000013..',
    '..2100000123..',
    '...22111122...',
    '.....1222.....']

BARB = [
    '......2..................',
    '......32.................',
    '.......431..........23...',
    '........242.........343..',
    '.........341......23443..',
    '....11....232..11223134..',
    '.11222222233443322211244.',
    '..11110011112211112233345',
    '....01110000000011222223.',
    '.......11111222112232....',
    '...........143211220.....',
    '..........1341121........',
    '..........24.11..........',
    '.........14..............',
    '.........3...............']

HOOK = [
    '......5...',
    '......43..',
    '......342.',
    '.......432',
    '.......132',
    '.......132',
    '......1211',
    '......131.',
    '...4.131..',
    '...32321..',
    '...1321...',
    '...232....',
    '..131.....',
    '.132......',
    '131.......',
    '22........']


def wisp(frame, x, y, j):
    frame.mark(x - 24, y - 6, SMOKE[j % 3])
    frame.mark(x - 5, y - 6, WISP)
    if j % 3 != 1:
        frame.mark(x + 1, y + 6, ['.22232', '...1.'])
    else:
        frame.mark(x, y + 6, ['12....', '..2332'])
    frame.dot(x - 29, y - 4 + j % 3, 3)
    frame.dot(x - 32, y - 3 + j % 3, 2)
    if j % 2 == 0:
        frame.dot(x - 23, y + 5, 3)
    frame.dot(x - 12, y - 8 + j % 2, 3)


def grave(frame, t, x, y):
    if 1 <= t < 4:
        frame.mark(x - 2, y - 2, ['.2.', '.32', '232', '.1.'])
    if 4 <= t < 8:
        frame.mark(x - 4, y - 5, CINDER[t % 3])
    if 8 <= t < 20:
        wisp(frame, x, y, t)
    if 20 <= t <= 30:
        k = t - 20
        # The flame runs up the blade side of the mail, then dies in flecks.
        if k < 4:
            frame.mark(x - 5, y - 6 - k, WISP)
        for i, (dx, delay) in enumerate([(-10, 1), (-4, 0), (2, 2), (7, 1)]):
            a = k - delay
            if a < 0 or a > 7:
                continue
            qx = x + dx + [-1, 0, 1, 1, 0, -1, 0, 1][a]
            qy = y + 6 - a * 2 + (i % 2) * 2
            if a < 5:
                frame.mark(qx - 4, qy - 7, CINDER[(i + k) % 3], i % 2)
                if a < 4:
                    frame.mark(qx - 3, qy - 1, ['123332', '.2332.', '..12..'])
                if a in (1, 2, 3):
                    frame.mark(qx - 2, qy - 11, ['.2.', '.12', '..2', '..3', '..1'], i % 2)
            else:
                frame.mark(qx - 1, qy - 6, ['2..', '..3', '.21'] if a == 5 else ['..2', '...', '.1.'])
        for i in range(6):
            if k < i or k > i + 4:
                continue
            frame.dot(x - 12 + 4 * i - (k - i) // 2, y - 6 - (k - i) * 3, 3 if k - i <= 2 else 2)


def moon(frame, x, y, t):
    frame.mark(x - 7, y - 7, MOON)
    frame.mark(x - 2, y - 6, [
        '32.....',
        '..32...',
        '...43..',
        '....43.',
        '....341',
        '.....42',
        '.....32',
        '....23.',
        '....32.',
        '...21..',
    ])
    if t % 5 < 3:
        frame.dot(x + 2, y - 3, 5)
    frame.trace(x, y, [(-9, 0), (-9, -3), (-7, -5)], 3)
    frame.dot(x - 5, y - 7, 3)
    frame.trace(x, y, [(6, -6), (7, -4), (8, -1)], 2)
    frame.trace(x, y, [(-3, 7), (0, 7), (2, 6)], 2)
    frame.dot(x + 6, y + 5, 3)


def eclipse(frame, t, x, y):
    if 1 <= t < 4:
        frame.trace(x, y, [(0, -t), (0, t)], 3)
        frame.dot(x, y, 5)
    if 4 <= t <= 6:
        frame.mark(x - 3, y - 4, [
            '..233..',
            '.20013.',
            '2100024',
            '1000014',
            '1000013',
            '2100023',
            '.20012.',
            '..122..',
        ])
    if 7 <= t < 20:
        moon(frame, x, y, t)
        if t >= 9:
            # Tiny breaks in the trail, like dry charcoal.
            frame.mark(x - 21, y - 3, [
                '............11',
                '....111.111110',
                '...21110000000',
                '.1110010000000',
                '...22111001111',
                '......1122211.',
                '............22',
            ])
            for i in range(6):
                off = ((i * 7 + t * 3) % 23)
                frame.dot(x - 14 - off, y + (1 if i % 2 else -1) * (1 + off // 7), 2 + (i % 3 == 0))
            frame.trace(x, y, [(-16, -4), (-13, -3), (-9, -3)], 3)
            frame.dot(x - 26, y - 3, 3)
    if 20 <= t < 31:
        k = t - 20
        width = [4, 6, 9, 10, 9, 7, 5, 3, 1, 0, 0][k]
        h = [6, 10, 13, 16, 17, 16, 15, 12, 10, 6, 2][k]
        for j in range(-h, h + 1):
            # Two stepped, irregular edges pinch shut at the breastbone.
            s = j // 5 + [0, 0, 1, 1, 0, 0, -1][(j + 21) // 2 % 7]
            v = max(0, round(width * (1 - abs(j/h))**1.65))
            frame.rect(x + s - v, y + j, 2 * v + 1, 1, 0)
            if j < 0 or abs(j) % 7 < 5:
                frame.dot(x + s - v - 1, y + j, 3 if k < 7 else 2)
            if j > -6:
                frame.dot(x + s + v + 1, y + j, 4 if k < 6 else 3)
            if v >= 4 and j % 4 != 3:
                frame.dot(x + s + v, y + j, 2)
            if v >= 5 and j < 4:
                frame.dot(x + s - v - 2, y + j, 2)
        if k < 6:
            for a in range(3):
                frame.mark(x - 14 + a * 3, y + 1 - a * 5, ['.2', '2.', '1.'])
                frame.mark(x + 12 - a * 3, y - 4 + a * 5, ['.2', '2.', '1.'], True)
        if k in [2, 3, 4, 5]:
            # Single cold glint, no radiant burst.
            frame.mark(x - 1, y - 2, ['..2', '.23', '245', '32.', '2..'])
        if k >= 5:
            for i in range(5):
                frame.dot(x + (-1 if i % 2 else 1) * (12 - k), y - 13 + i * 5 - (k - 5), 2 if k > 7 else 3)


def thorn(frame, t, x, y):
    if 1 <= t < 4:
        frame.mark(x - 1, y - 2, ['.3.', '.32', '232', '.1.'])
    if 4 <= t < 8:
        frame.mark(x - 3, y - 5, [
            '...2...',
            '...32..',
            '..233..',
            '.23232.',
            '.24113.',
            '.23112.',
            '..232..',
            '...1...',
        ])
        if t >= 6:
            frame.trace(x, y, [(0, 1), (4, 1), (7, 0)], 4)
    if 8 <= t < 20:
        frame.mark(x - 17, y - 7, BARB)
        frame.mark(x - 10, y - 6, ['5...', '.43.', '..32', '...3'])
        frame.mark(x - 8, y + 3, ['..32', '.43.', '5...'])
        frame.trace(x, y, [(0, 1), (3, 0), (6, 0)], 4)
        # One tether breaks into short, dark drops.
        for i in range(3):
            off = 17 + (i * 7 + t * 4) % 19
            w = 4 - i
            frame.rect(x - off - w, y + i - 1, w, 1, 2 if i == 0 else 3)
        if t % 2:
            frame.dot(x - 7, y + 6, 4)
        frame.dot(x + 3, y - 5, 5)
    if 20 <= t < 31:
        k = t - 20
        if k < 2:
            frame.mark(x - 14 + k, y - 7, BARB)
        for side in (-1, 1):
            # Two crooked spines pull tight on the breastplate.
            sx = x + (-13 if side == -1 else 2)
            a = min(15, max(0, (k + 1) * 4))
            b = max(0, (k - 5) * 3)
            if a > b:
                frame.mark(sx, y + 8 - (a - 1), HOOK[16 - a:16 - b], side == -1)
            if 1 <= k <= 6:
                oy = y + 3 - (k - 1) * 2
                frame.trace(x, oy, [(2 * side, 4), (8 * side, 1), (12 * side, -4)], 2)
                frame.mark(x + (10 if side == 1 else -14), oy - 8, [
                    '.4..',
                    '.32.',
                    '.232',
                    '..22',
                    '..21',
                ], side == -1)
        if 1 <= k < 7:
            frame.trace(x, y, [(-3, 7), (-1, 4), (0, 0), (-1, -6), (1, -10)], 2)
            frame.trace(x, y, [(2, 8), (2, 2), (4, 0), (6, 0)], 3)
        for i in range(6):
            a = k - i % 4
            if 0 <= a <= 6:
                qx = x + [-4, 3, -7, 7, -1, 5][i] + (1 if i % 2 else -1) * a
                qy = y + 2 + [-4, 3, -6, 6, -3, 1][i] + a * a // 2
                frame.rect(qx, qy, 1, 1 + (i % 2), 3 if a < 4 else 2)


def strip(palette, draw):
    # Gather (0..7), travel (8..19), contact (20..30) and clear (31).
    # Make room for the full tail behind the travelling head.
    sheet = Image.new("RGBA", (SIDE * 32, SIDE))
    for tick in range(32):
        frame = Frame(palette)
        draw(frame, tick, 40 if 8 <= tick < 20 else 32, 32)
        sheet.paste(frame.image, (SIDE * tick, 0))
    return sheet


def build():
    return {
        "magic/gravefire.png": strip(GRAVEFIRE, grave),
        "magic/black_sun.png": strip(BLACK_SUN, eclipse),
        "magic/bloodthorn.png": strip(BLOODTHORN, thorn),
    }
