"""The buyer at the pavilion. A garnet in the same setting as her sister's."""

from PIL import Image, ImageDraw

# Ink and violet-black hair, wine-red silk, hammered gold, skin and cosmetics.
PALETTE = {
    'k': '130f22', 'v': '211835', 'V': '322645', 'a': '4b395a', 'A': '75516b',
    'r': '390e28', 's': '5f102a', 'R': '88132d', 'p': 'b41836', 'P': 'dc2c43',
    'l': 'f45859', 'L': 'ff9173',
    'o': '653229', 'g': 'ab602e', 'G': 'e19a43', 'y': 'ffd57a', 'Y': 'fff5c3',
    'w': '512038', 'd': '764059', 'D': 'a26376', 't': 'b77c80',
    'i': 'd99b93', 'I': 'edbca8', 'f': 'ffddc6', 'F': 'fff1d2',
    'b': '533958', 'B': '84516c', 'u': '73596e', 'U': 'd0afbb',
    'c': '215179', 'C': '51bdcd', 'X': 'aaffff', '4': 'ffffff',
    'm': '6b1535', 'M': '922141', 'e': 'ce4656', 'E': 'ff9085',
}


def portrait(veiled):
    image = Image.new("RGBA", (96, 96))
    draw = ImageDraw.Draw(image)

    def paint(c):
        return '#' + PALETTE[c]

    def fill(c, *xy):
        draw.polygon(xy, fill=paint(c))

    def line(c, *xy):
        draw.line(xy, fill=paint(c))

    def stamp(x, y, rows):
        for j, row in enumerate(rows.strip().split()):
            for i, c in enumerate(row):
                if c != '.':
                    draw.point((x+i, y+j), paint(c))

    # The hood is a single deep arch. Silk on the lit edge breaks into
    # long facets where the folds run down over the shoulders.
    fill('k', 0,95, 0,87, 6,79, 16,74, 11,67, 13,57, 16,44, 18,32,
         22,21, 28,13, 36,7, 45,4, 53,4, 62,7, 70,12, 76,19, 80,28,
         82,42, 86,55, 88,68, 84,74, 93,81, 95,87, 95,95)
    fill('r', 12,67, 15,53, 19,32, 24,20, 33,11, 42,6, 53,5, 65,10,
         75,20, 80,36, 82,47, 87,66, 83,73, 71,60, 68,40, 29,33, 25,63, 18,74)
    fill('s', 13,61, 20,30, 25,19, 33,11, 43,6, 53,5, 63,9, 73,17,
         78,28, 79,48, 86,61, 75,52, 70,29, 59,16, 43,17, 26,35, 18,57)
    fill('R', 17,47, 20,30, 25,19, 35,10, 46,5, 54,6, 67,12, 73,19,
         76,30, 65,19, 54,14, 41,17, 29,25)
    fill('p', 19,41, 22,26, 29,16, 39,9, 49,6, 56,7, 65,12, 49,10,
         35,17, 27,26)
    fill('P', 22,29, 26,20, 34,13, 45,7, 53,6, 40,12, 30,21)
    line('l', 24,22, 30,16, 39,10, 45,8)
    line('L', 32,14, 37,11)
    line('p', 68,14, 75,22, 78,33)
    fill('p', 13,64, 15,53, 21,41, 19,51)
    line('l', 14,57, 19,44)
    fill('R', 82,49, 86,57, 87,66, 84,58)
    fill('k', 16,72, 26,39, 31,24, 42,16, 56,13, 65,18, 74,41,
         82,70, 72,83, 29,82)
    # Neck, clavicles, and the light falling under the chin.
    fill('w', 38,50, 62,49, 63,69, 72,76, 80,82, 77,95, 18,95,
         22,79, 33,73, 38,67)
    fill('d', 40,58, 60,54, 60,72, 68,77, 74,93, 30,95, 25,81, 37,74)
    fill('t', 40,62, 49,70, 56,68, 62,63, 61,74, 67,78, 64,95,
         36,95, 32,81, 39,75)
    fill('I', 41,65, 45,69, 47,82, 43,78)
    fill('i', 58,72, 62,67, 62,76, 65,79, 56,87)
    fill('I', 36,79, 48,90, 50,87, 63,79, 59,95, 36,95)
    fill('f', 37,83, 46,92, 40,90)
    line('t', 52,90, 60,85, 67,83)
    # Fine black hair seen through the hood.
    fill('v', 23,66, 26,42, 31,28, 42,16, 56,14, 66,21, 71,40,
         75,64, 71,79, 64,74, 68,62, 60,51, 35,53, 33,73, 26,82)
    fill('V', 25,61, 28,37, 34,26, 45,17, 54,16, 46,23, 33,35)
    fill('a', 31,32, 37,24, 48,17, 39,25)
    fill('V', 52,16, 60,17, 66,24, 70,40, 63,28)
    line('a', 57,18, 62,21, 65,26)
    # Let the light fall to one side of a centred, tapered jaw.
    fill('w', 29,38, 35,28, 43,24, 56,21, 64,26, 68,38, 67,48, 65,54,
         62,58, 54,65, 51,67, 46,67, 43,65, 35,58, 32,54, 30,48)
    fill('D', 30,38, 35,28, 46,25, 57,22, 63,26, 67,36, 66,48, 64,54,
         61,58, 53,65, 51,66, 46,66, 44,65, 36,58, 33,54, 31,48)
    fill('t', 32,39, 36,29, 45,25, 56,23, 63,28, 66,37, 65,48, 63,54,
         60,58, 52,65, 46,65, 37,57, 34,52)
    fill('i', 33,39, 40,30, 49,27, 57,24, 62,28, 65,35, 63,42,
         65,47, 62,54, 60,57, 52,64, 46,64, 39,57, 36,49)
    fill('I', 35,36, 43,30, 54,27, 61,30, 64,36, 58,40, 49,44, 42,39)
    fill('f', 39,34, 46,30, 58,30, 54,36, 49,40, 46,36)
    fill('I', 34,44, 44,44, 48,41, 53,41, 61,45, 64,48,
         58,51, 56,58, 52,63, 46,63, 42,58, 38,49)
    fill('f', 35,46, 42,46, 47,44, 46,48, 41,51)
    fill('f', 43,51, 47,50, 50,52, 46,55, 42,54)
    fill('f', 45,61, 52,61, 51,63, 47,63)
    fill('i', 53,44, 58,44, 63,46, 56,50)
    fill('f', 55,45, 64,45, 59,48)
    fill('t', 34,49, 40,52, 42,56, 38,54)
    line('D', 36,51, 39,54)
    # Low angled brows, plum shadow, heavy lashes, then a point of light
    # on each iris. The gaze is directed sideways under the low upper lid.
    stamp(32, 34, """
        ...wvvwwb...................bwwwv
        ..bi.wwvvvww..............wwvvw.t
        ........dbvkkww........wwkkvbdi
        ..........iddwb........bwdt
    """)
    stamp(31, 38, """
        ...dBBBBdd.................dBBBBd
        ..buvVVVvubd.............dbuVVVvub
        .v.wbDdttDdbb...........bDdttDdBw.v
        .vkkvkkkkvvubb.........bbuvvkkkkvk
        ..vvkkkkkkkkvb.........bvkkkkkkkkv
        ...VvU4kkcuUkkb.......bkU4kkcuUvk
        ....vUUccCffUVv.......vUfUccCfUV
        .....bbCCCuuub.........buCCCubb
        .......tdDDti...........itDDdt
    """)
    # Nose, philtrum and a dark cupid's bow.
    stamp(45, 41, """
        .fIitd
        .fIitD
        .fIitt
        .fIiit
        .fIfIt
        .fIfIit
        .fIfIitt
        .IfFFIttd
        .iitiiDdD
        tDwtiDwd
        ..tDDti
        ...ifti
        ..ifIti
    """)
    stamp(42, 54, """
        .....td.td
        ...dMmMmMMmi
        .dmMMMMMMMmmwd
        .wwwwwwwkwkwd
        ..dMeEEEeMMd
        ....dMMMMdt
        .....tDDti
    """)
    line('F', 48,46, 48,47)
    line('F', 41,47, 43,47)
    # A beauty spot below the outside corner of the eye.
    stamp(63, 48, "w")
    # A garnet hangs from the brow chain just above the nose.
    line('o', 34,28, 38,30, 48,28, 50,28, 59,29, 63,27)
    line('G', 34,27, 38,29, 49,27, 58,28, 62,26)
    line('y', 37,29, 42,28)
    line('g', 49,18, 48,25)
    line('y', 48,19, 48,24)
    stamp(43, 21, """
        .....o
        ....gYo
        ....GYg
        ...gyGGo
        ..GYorkGo
        .gYrpPlwGo
        oGrrP4PsrGo
        .ywrPsRrkG
        ..GwrRrkg
        ...Gkrok
        ....ygk
        .....g
        .....Y
    """)
    # Velvet, stray locks, amber teardrop earrings.
    for mirror in (False, True):
        def side(*xy):
            return tuple(95-x if mirror and i % 2 == 0 else x for i, x in enumerate(xy))
        def cloth(c, *xy):
            fill(c, *side(*xy))
        def trim(c, *xy):
            line(c, *side(*xy))
        cloth('k', 10,81, 25,49, 31,35, 29,53, 35,64, 34,72, 26,81, 28,94)
        cloth('v', 17,79, 24,52, 29,41, 28,53, 32,65, 27,73, 26,84)
        cloth('V', 19,73, 26,48, 25,58, 28,65, 24,68)
        trim('a', 26,52, 26,58, 28,62)
        cloth('v', 31,49, 33,55, 37,63, 35,69, 34,63)
        trim('V', 32,55, 35,61, 36,65)
        x = 26 if not mirror else 66
        stamp(x, 50, """
            .Gg
            oYGo
            .og
            .G
            .y
            .g
            .G
            .Y
            .g
            .G
            gYo
            yPrg
            GPrg
            .Go
            .Y
        """)
        cloth('s', 1,95, 1,87, 8,79, 18,74, 26,57, 22,69, 23,75, 35,88, 39,95)
        cloth('R', 1,93, 4,85, 16,77, 23,66, 20,76, 35,94, 21,88)
        cloth('p', 2,89, 8,81, 17,77, 25,87, 16,82)
        cloth('P' if not mirror else 'R', 4,86, 11,80, 16,79, 13,81)
        cloth('r', 9,95, 15,87, 32,95)
        cloth('k', 13,95, 19,91, 29,95)
        cloth('s', 14,72, 21,46, 28,32, 34,25, 30,35, 24,45, 21,66, 18,73)
        cloth('R', 13,66, 21,41, 29,30, 38,21, 28,35, 20,50)
        cloth('p', 16,61, 23,41, 31,29, 22,45)
        trim('k', 19,74, 22,60, 25,46, 31,32, 37,25, 47,19)
        trim('g', 17,72, 21,58, 24,45, 30,31, 36,24, 47,18)
        trim('y' if not mirror else 'G', 18,72, 22,58, 25,45, 31,31, 37,24, 47,18)
        trim('p', 15,69, 19,56, 22,44, 29,30, 36,22, 47,16)
        trim('L' if not mirror else 'P', 21,46, 25,37, 30,29, 38,21, 46,17)
        for x,y in ((19,61),(21,54),(22,49),(25,40),(28,34),(33,27),(39,22),(45,19)):
            x = 95-x if mirror else x
            stamp(x-1, y-1, ".Y.\nyGg\n.o.")
        # A pleat of silk runs into the shoulder.
        cloth('r', 0,95, 1,88, 8,81, 19,76, 25,88, 9,85)
        cloth('R', 1,92, 3,85, 15,79, 19,80, 31,94, 17,85, 9,85)
        cloth('p', 3,88, 7,83, 16,79, 24,87, 16,82)
        trim('P', 4,86, 15,80, 21,84)
        trim('l' if not mirror else 'P', 9,83, 14,81)
        cloth('s', 2,95, 12,88, 20,86, 33,95, 17,90)
        trim('R', 9,91, 17,88, 29,94)
        # An open gold-edged neckline.
        cloth('r', 17,74, 21,68, 34,82, 44,95, 33,95)
        cloth('s', 20,73, 22,72, 37,90, 38,95)
        trim('G', 22,69, 28,74, 38,85, 45,95)
        trim('y', 23,69, 29,74, 39,85, 46,95)
        trim('P', 22,72, 31,82, 41,94)
        trim('l', 24,75, 29,81)
    # A chased gold collar under the shadow of the chin.
    fill('k', 36,68, 48,72, 61,68, 62,76, 49,83, 35,76)
    fill('o', 37,69, 49,73, 60,69, 60,75, 49,81, 36,75)
    for x in range(37, 61, 3):
        y = 73 - abs(49-x)//3
        line('g', x, y, x, y+5)
        line('G', x+1, y, x+1, y+5)
        line('y', x+1, y+1, x+1, y+3)
    line('G', 36,69, 48,73, 61,69)
    line('y', 35,76, 49,82, 62,76)
    stamp(43, 74, """
        ......g
        .....yYo
        ....yYYGg
        ...YGokoyG
        ..yYkrRrkgG
        .gYwrP4Prkyg
        GYkrPlPsrkoyg
        .GokpPRsrkgG
        ..GkrpRskoG
        ...GwrRkoy
        ....ygkoy
        .....yGg
        ......G
        ......y
    """)
    if veiled:
        # Draw this last so the linen conceals both mouth and throat.
        fill('k', 28,44, 34,48, 50,47, 67,48, 71,44, 76,76, 54,95,
             33,83, 23,69)
        fill('s', 29,46, 36,49, 50,48, 68,49, 70,47, 74,74, 54,94,
             35,82, 24,69)
        fill('R', 29,48, 40,51, 53,50, 65,51, 46,57, 35,55)
        fill('p', 31,49, 52,49, 64,50, 45,53)
        line('l', 31,48, 38,49, 51,48, 59,49)
        fill('R', 30,51, 39,57, 54,60, 71,51, 62,60, 46,65, 29,59)
        fill('p', 29,56, 50,62, 62,59, 49,64, 31,59)
        line('P', 30,56, 43,61, 48,62)
        fill('R', 26,65, 36,68, 57,67, 68,61, 55,72, 44,74)
        fill('p', 28,66, 41,69, 51,69, 40,71)
        fill('r', 35,77, 47,77, 62,71, 72,59, 66,73, 48,83)
        fill('R', 43,84, 55,83, 72,71, 55,89)
        line('G', 24,69, 35,82, 54,94, 74,74)
        line('y', 28,73, 36,82, 47,89)
        fill('s', 44,54, 51,50, 62,51, 67,49, 63,53, 55,55)
        fill('R', 33,50, 49,49, 58,50, 46,51, 42,54)
        line('P', 34,50, 49,49, 61,50)
        line('l', 40,49, 52,48)
        fill('r', 27,61, 38,66, 44,66, 36,65, 27,58)
        line('P', 32,67, 41,69, 46,69)
        line('p', 61,70, 67,66, 70,62)
        line('R', 52,75, 58,73, 66,68)
        line('p', 62,81, 68,78, 71,74)
    return image


def build():
    return {
        "portraits/ysveth.png": portrait(False),
        "portraits/ysveth_veiled.png": portrait(True),
    }
