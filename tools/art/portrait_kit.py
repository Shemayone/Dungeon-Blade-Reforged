"""Kit for the portrait atlas. The neck and brow sit under the face and hat respectively."""
from heroic_portraits import DARK, Face
from sculpt import RAMPS


def cloth(material):
    # Four inks per material. Reserve the actual wardrobe ramp for dyed wool.
    shades = " ".join(RAMPS[material][level].tobytes().hex() for level in (2, 4, 5, 6))
    return Face(shades, DARK)


def mantle(f):
    """The cutout inside the collar leaves the looter's neck visible."""
    f.fill("k", 0,47, 0,42, 5,37, 15,33, 25,42, 33,33, 44,38, 47,42, 47,47)
    f.fill("v", 1,47, 1,42, 6,38, 15,34, 25,43, 33,34, 43,39, 46,42, 46,47)
    f.fill("V", 2,47, 2,42, 6,38, 15,35, 18,41, 12,40, 8,42, 6,47)
    f.fill("a", 3,44, 5,40, 9,38, 16,36, 12,39, 6,41)
    f.line("A", 5,40, 8,38, 13,36)
    f.fill("V", 10,47, 14,41, 18,42, 24,47)
    f.line("a", 12,46, 15,42, 19,44)
    f.fill("V", 29,47, 35,37, 42,40, 45,45, 37,41, 35,47)
    f.line("a", 35,37, 42,40, 44,42)
    f.line("a", 14,35, 24,44, 26,44, 34,35)


def tunic(name):
    f = cloth({"linen_tunic": "ivory", "wool_tunic": "dye", "padded_jack": "wool",
               "leather_coat": "leather", "studded_coat": "leather", "robe": "dye",
               "hide_vest": "fur", "surcoat": "dye"}[name])
    mantle(f)
    if name == "padded_jack":
        for x in (4, 10, 16, 33, 39):
            f.line("v", x,41, x+5,47)
            f.line("a", x,42, x+4,47)
            f.line("v", x,47, x+5,41)
    if name == "hide_vest":
        for x, y in ((4,38), (8,35), (13,34), (17,37), (30,37), (35,35), (40,38)):
            f.put(x, y, "..kkk .kAaaV kAaAVv aVaVv avVv .vv .v")
        f.put(20, 42, "kkkoOOOOkk kA44II33GOk .oOOOOook")
    elif name == "surcoat":
        # Sleeveless. Leave the mail showing on both shoulders.
        f.draw.polygon((0,47, 0,31, 12,31, 7,47), (0,0,0,0))
        f.draw.polygon((47,47, 47,31, 37,31, 42,47), (0,0,0,0))
        f.line("G", 11,35, 8,47)
        f.line("G", 38,36, 41,47)
        f.line("O", 16,36, 25,44, 34,35)
        f.put(21,41, "....k ...kJk ..kJIGk kOGJIJGOo ..oGJGo ...oGo ....O")
    elif name == "robe":
        f.collar()
        f.line("G", 10,34, 16,36, 26,44, 35,35, 39,34)
        f.line("J", 12,35, 16,36, 20,39)
        for x, y in ((15,39), (19,42), (23,45), (34,40)):
            f.put(x,y,".G JGO .O")
        f.jewel(28, 44)
    elif name in ("leather_coat", "studded_coat"):
        f.collar()
        f.line("o", 13,38, 22,47)
        for x,y in ((14,37), (18,40), (22,44), (36,37), (32,41)):
            f.put(x,y,"JG Ok")
        if name == "studded_coat":
            for x,y in ((5,40), (10,38), (3,45), (8,43), (13,41), (13,46), (39,40), (41,45), (36,44)):
                f.put(x,y,".k k43k k21k .kk")
    else:
        f.line("A", 14,36, 22,43)
        f.line("k", 23,44, 23,47)
        f.line("k", 27,44, 27,47)
        f.put(22,43,"o....o .GooO ..OO .O..O o....o")
        if name == "wool_tunic":
            f.line("v", 12,36, 23,46)
            f.line("a", 11,36, 22,46)
            f.line("v", 37,36, 28,46)
    return f.image


def mail(f, x, y, width, rows, scales=False):
    for j in range(rows):
        for i in range(width):
            if scales:
                f.put(x+5*i+2*(j%2), y+4*j, "23443 12332 k121k .kkk")
            else:
                f.put(x+3*i+j%2, y+2*j, "32i 1ik" if (i+j)%3 else "43i 21k")


def armour(name):
    f = cloth("gold" if name == "cuirass" else "steel")
    mantle(f)
    if name in ("breastplate", "cuirass"):
        f.fill("k", 0,47, 1,40, 7,35, 14,35, 19,40, 19,47)
        f.fill("v", 1,47, 2,41, 7,36, 13,36, 18,41, 18,47)
        f.fill("V", 2,46, 3,41, 7,36, 12,36, 16,40, 10,40, 6,42)
        f.fill("A", 4,41, 8,37, 12,37, 7,40)
        f.line("4", 5,39, 8,37, 10,37)
        f.line("a", 1,45, 9,41, 15,41, 18,43)
        f.line("G", 1,47, 9,43, 15,43, 18,45)
        f.line("A", 35,37, 42,40, 45,43)
        f.line("G", 36,40, 42,42, 46,46)
    else:
        scales = name == "scale_coat"
        for x,y,n in ((2,42,12),(7,38,6),(32,39,6)):
            mail(f, x, y, n//2 if scales else n, 3 if scales else 5, scales)
        f.fill("k", 12,35, 16,33, 26,40, 33,34, 39,36, 27,47, 23,47)
        f.fill("v", 15,35, 25,42, 34,35, 37,36, 26,46)
    f.line("G" if name != "chainmail_coat" else "3", 15,35, 25,43, 34,35)
    if name == "mail_hauberk":
        f.jewel(25, 44)
    return f.image


def cloak(name):
    f = cloth({"wool_cloak": "dye", "dark_cloak": "black", "fur_cloak": "fur"}[name])
    mantle(f)
    f.fill("k", 4,39, 6,34, 14,30, 25,40, 35,31, 42,35, 44,40, 26,45, 15,42)
    f.fill("v", 5,38, 7,35, 14,31, 25,41, 35,32, 41,36, 43,39, 25,44, 15,41)
    f.fill("V", 6,38, 8,35, 14,32, 21,39, 14,35, 12,36, 18,40)
    f.line("A", 8,35, 13,33, 17,36)
    f.line("a", 5,38, 14,40, 20,42)
    f.line("a", 30,39, 35,34, 40,36)
    f.draw.polygon((14,43, 25,45, 36,42, 34,47, 15,47), (0,0,0,0))
    if name == "dark_cloak":
        f.line("V", 8,39, 22,43, 27,43, 39,38)
        f.put(21,39,"..kkkk .k3443k k43kk23k k3k.kk2k k32kk12k .k2221k ..kkkk")
    elif name == "fur_cloak":
        for x,y in ((3,37), (7,34), (11,33), (13,36), (17,38), (28,38), (32,34), (36,33), (40,37)):
            f.put(x,y,"..kk .kAaV kAAaVa AaVaVv aVvaVv Vv.Vv .v.v ...k")
        f.put(21,40, "k..kkkkkk. .k4444433k k33kkk2223k .kk...kkk")
    else:
        f.put(21,38,"...kkk ..kGJGO kOGJRRGOk kGJpRRrGk kOGrRrOok .koGGOok ..koook ...kkk")
    return f.image


def hood(name):
    f = cloth({"wool_hood": "dye", "mourners_hood": "black",
               "wolf_hood": "fur", "chainmail_coif": "steel"}[name])
    f.fill("k", 2,42, 6,33, 4,25, 5,13, 12,5, 23,1, 33,3, 40,9, 43,19,
           42,31, 45,39, 39,37, 31,41, 28,39, 25,42, 13,36)
    f.fill("v", 4,39, 8,33, 5,25, 6,14, 13,6, 24,2, 33,4, 39,10,
           42,19, 41,32, 43,37, 38,35, 29,40, 14,34)
    f.fill("V", 6,27, 7,14, 13,7, 24,3, 32,5, 21,6, 11,15, 8,22)
    f.fill("a", 9,13, 13,7, 22,4, 27,4, 18,7)
    f.line("A", 12,9, 14,7, 20,5)
    f.fill("V", 10,34, 7,25, 14,33, 23,40, 18,38)
    f.line("a", 7,27, 11,32, 19,38)
    f.fill("V", 36,8, 41,17, 40,30, 39,17)
    f.line("a", 31,39, 39,32)
    f.fill("k", 9,24, 11,16, 20,10, 29,8, 35,11, 39,19,
           38,30, 33,36, 27,39, 20,37, 13,31)
    f.draw.polygon((13,25, 14,17, 21,12, 29,10, 34,13, 36,18,
                    35,28, 30,35, 26,37, 20,34), (0,0,0,0))
    f.line("a", 10,18, 12,14, 20,9, 29,7, 34,9)
    f.line("A", 13,13, 20,9, 25,8)
    if name == "mourners_hood":
        f.fill("v", 11,29, 22,33, 35,29, 31,39, 26,43, 19,40)
        f.line("2", 12,29, 22,33, 35,29)
        f.line("V", 13,32, 21,36, 27,36)
        f.put(25,6, "..k .k4k k434k .k2k ..k")
    elif name == "wolf_hood":
        for x in (8, 30):
            f.fill("k", x,11, x+1,0, x+5,2, x+9,9)
            f.fill("a", x+1,10, x+2,2, x+7,8)
            f.fill("v", x+2,10, x+3,4, x+6,10)
        f.fill("k", 10,15, 14,8, 25,6, 34,8, 40,12, 40,16, 22,15)
        f.fill("V", 13,14, 17,8, 27,6, 34,9, 39,13, 21,14)
        f.fill("a", 23,8, 26,6, 34,9, 38,13, 32,13)
        f.put(16, 8, "akkk aaJGkk VvkOkk aaav Aa")
        f.put(31,11,".kkkkkk k1iikkkk kkkkkkk .kkkkk")
        for x in (16,20,30,35):
            f.put(x,15,"43 3")
        for x,y in ((7,19), (9,26), (12,31), (35,27), (38,20)):
            f.put(x,y,".aVa aVaAV VaVVv aVvVv Vv.Vv v..v")
    elif name == "chainmail_coif":
        mail(f, 6,15,2,7)
        mail(f, 10,10,2,3)
        mail(f, 17,6,3,2)
        mail(f, 26,5,2,2)
        mail(f, 36,12,1,3)
        mail(f, 38,18,1,8)
        mail(f, 10,29,1,3)
        f.line("G", 11,23, 12,16, 21,10, 30,8, 36,12, 38,22)
    return f.image


def cap(name):
    f = cloth("leather" if name == "leather_cap" else "wool")
    f.fill("k", 7,18, 9,9, 14,4, 23,2, 32,4, 37,9, 39,16, 29,14, 17,16, 10,21)
    f.fill("V", 9,17, 10,10, 15,5, 23,3, 32,5, 36,10, 37,14, 26,13, 15,15, 10,19)
    f.fill("a", 11,12, 15,6, 23,4, 27,5, 21,7, 19,10)
    f.line("A", 13,9, 16,6, 21,5)
    if name == "felt_hat":
        f.fill("k", 8,17, 10,11, 23,9, 37,10, 38,15)
        f.line("1", 10,12, 24,10, 36,11)
        f.fill("k", 1,16, 12,13, 24,12, 39,13, 46,16, 42,18, 27,15, 11,18, 3,18)
        f.line("a", 2,16, 14,13, 33,13, 44,16)
        f.line("A", 5,16, 14,14, 23,13)
        f.line("V", 12,15, 24,14, 34,14, 40,16)
        f.put(12,9, "kkkk koGGk kGkoOk kGook .kkk")
    else:
        f.fill("v", 9,14, 26,10, 37,12, 37,14, 26,13, 16,15, 10,18)
        f.line("A", 10,14, 25,11, 36,12)
        f.line("v", 20,4, 22,7, 23,11)
        for x,y in ((12,15),(18,13),(24,12),(30,12),(35,13)):
            f.put(x,y,"G o")
    return f.image


def crown():
    f = cloth("gold")
    f.fill("k", 7,9, 15,13, 17,6, 22,11, 27,2, 31,10, 36,6, 36,11, 41,7,
           38,18, 26,15, 16,17, 10,20)
    f.fill("V", 9,11, 16,15, 18,9, 23,13, 27,5, 31,12, 35,8, 35,13, 39,10,
           37,16, 26,14, 17,16, 11,18)
    f.line("J", 10,12, 15,15, 17,9, 22,13, 27,5)
    f.line("G", 11,17, 21,14, 30,13, 36,15)
    f.jewel(27,12)
    for x,y in ((14,15),(19,13),(34,13)):
        f.put(x,y,".G JRO .o")
    return f.image


def great_helm():
    f = cloth("steel")
    f.fill("k", 7,13, 10,6, 17,3, 30,2, 38,5, 41,11, 39,32, 34,40, 22,41, 11,36, 8,27)
    f.fill("v", 8,13, 11,7, 18,4, 30,3, 37,6, 40,11, 38,32, 33,39, 22,40, 12,35, 9,27)
    f.fill("V", 11,9, 19,5, 29,4, 36,6, 39,11, 37,32, 32,38, 22,38, 16,35)
    f.fill("a", 15,7, 22,5, 26,5, 24,16, 23,38, 20,37)
    f.fill("A", 17,7, 20,6, 21,15, 19,17)
    f.fill("v", 30,6, 37,8, 39,12, 36,33, 32,37)
    f.line("A", 10,10, 17,6, 28,4, 37,7)
    f.fill("k", 9,19, 25,18, 39,19, 39,23, 26,22, 10,23)
    f.line("4", 10,23, 27,22, 38,23)
    f.fill("o", 8,14, 26,13, 40,14, 40,18, 26,17, 8,18)
    f.line("G", 9,15, 26,14, 38,15)
    f.line("J", 14,15, 24,14)
    f.fill("o", 25,13, 30,14, 30,39, 27,39)
    f.line("G", 26,14, 28,38)
    f.jewel(27,16)
    for x in (15, 19, 23, 32, 35):
        for y in (26,31):
            f.put(x,y,"k k k 3")
    return f.image


def helm(name):
    crest = name == "crested_helm"
    horns = name == "horned_helm"
    f = cloth("gold" if crest else "steel")
    if crest:
        f.fill("k", 2,26, 1,16, 5,8, 15,2, 22,0, 32,0, 39,3, 41,8, 32,8, 10,20, 6,33)
        f.fill("r", 3,26, 2,16, 6,8, 16,3, 23,1, 31,1, 38,4, 39,7, 28,7, 10,17, 5,30)
        f.fill("R", 3,18, 7,9, 17,3, 27,1, 36,3, 39,6, 27,4, 17,7, 8,12)
        for x,y in ((8,8),(13,5),(21,2),(27,1),(33,2)):
            f.put(x,y,"pp .pR ..R")
    if name == "nasal_helm":
        mail(f, 7,15,2,8)
    if horns or crest:
        f.fill("k", 7,13, 14,12, 16,24, 21,34, 13,31, 8,25)
        f.fill("V", 8,15, 13,15, 15,25, 19,32, 14,30, 9,25)
        f.line("A", 10,16, 11,24, 16,30)
        f.put(10,18,".kk kJGk kGOk .kk")
    f.fill("k", 7,17, 8,12, 13,6, 22,3, 30,4, 36,7, 40,13, 40,17, 27,15, 16,17, 8,20)
    f.fill("v", 8,17, 10,12, 14,7, 22,4, 30,5, 35,8, 39,13, 39,16, 27,14, 16,16, 9,18)
    f.fill("V", 10,15, 14,8, 21,5, 28,5, 35,9, 37,13, 25,11)
    f.fill("a", 12,13, 15,8, 21,5, 25,5, 20,12)
    f.fill("A", 14,11, 17,7, 21,6, 17,11)
    f.line("4", 14,9, 17,7, 21,6)
    f.line("v", 24,4, 28,13)
    f.line("A", 23,4, 27,13)
    f.fill("k", 8,16, 16,13, 28,11, 39,13, 39,17, 26,15, 16,17, 8,20)
    f.line("V" if name == "skullcap" else "O", 9,18, 16,15, 27,13, 38,15)
    f.line("A" if name == "skullcap" else "G", 9,17, 16,14, 27,12, 38,14)
    for x,y in ((11,17),(17,15),(23,14),(30,14),(36,15)):
        f.put(x,y,"4")
    if crest:
        f.fill("k", 28,12, 40,14, 43,18, 36,16, 30,16)
        f.line("G", 28,13, 39,15, 41,16)
        f.jewel(13,15)
    if name == "lampbearers_helm":
        f.fill("k", 23,15, 23,7, 27,4, 31,7, 31,15)
        f.put(24,5,"...J ..JGJ .JGGGO OGGGGOO GkoOOkG GkJGOkO GJIJGOO GJIJJGO OGGGGGO .oOOOo")
        f.put(19,5,"G......J.......G .G.....J......G ..J..........J")
    if name == "nasal_helm" or horns:
        f.put(25,13,"k4A1k k3V1k k4V1k k4V1k .kAVk .kAVk .kAVk .kaVk .kAVk .kAVk .kVvk .kkk")
    if horns:
        f.put(0,1,"""
            ..kk
            .k4k
            .k4k
            k43k
            k43ik
            k443k
            k3433kk
            k234443kk
            .k2344443k
            .k1233332kk
            ..k12222kOGk
            ...kk111kGOk
            .....kkkoGOk
            ........koOk
            .........kk
        """)
        f.put(35,1,"""
            ........kk
            ........k4k
            ........k4k
            ........k43k
            .......k443k
            .......k432k
            ......k4432k
            ....kk4432k
            ..kk443321k
            .kJG33321k
            kJGO221kk
            .kGokkk
            ..kk
        """)
    return f.image


def build():
    pieces = {}
    for kind in ("linen_tunic", "wool_tunic", "padded_jack", "hide_vest", "robe",
                 "leather_coat", "studded_coat", "surcoat"):
        pieces[kind+"_trunk"] = tunic(kind)
    for kind in ("scale_coat", "chainmail_coat", "mail_hauberk", "cuirass", "breastplate"):
        pieces[kind+"_trunk"] = armour(kind)
    for kind in ("wool_cloak", "dark_cloak", "fur_cloak"):
        pieces[kind+"_front"] = cloak(kind)
    for kind in ("chainmail_coif", "mourners_hood", "wool_hood", "wolf_hood"):
        pieces[kind+"_head"] = hood(kind)
    for kind in ("skullcap", "nasal_helm", "horned_helm", "crested_helm", "lampbearers_helm"):
        pieces[kind+"_head"] = helm(kind)
    pieces["leather_cap_head"] = cap("leather_cap")
    pieces["felt_hat_head"] = cap("felt_hat")
    pieces["great_helm_head"] = great_helm()
    pieces["crown_of_the_low_door_head"] = crown()
    return pieces
