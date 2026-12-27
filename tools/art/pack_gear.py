"""Pack and hand-bar icons. The first 32 pixels of each column hold a
square icon. Long pieces have an upright drawing below for the bag grid.
The column order matches kit_frame in dungeon_godot/src/art.rs."""
from PIL import Image, ImageDraw


def icon(kind, long=False):
    im = Image.new("RGBA", (32, 96 if long else 32))
    d = ImageDraw.Draw(im)
    ink = '#100f18'
    silver = ['#262336', '#434560', '#737e92', '#b1c2c7', '#eef0d5']
    hide = ['#332028', '#583022', '#914828', '#bf713c', '#ecaa61']
    gold = ['#5b2c24', '#a05023', '#db872f', '#ffcd62', '#fff0a0']
    bone = ['#524044', '#86705a', '#b6a076', '#e4cf9e', '#fff2c6']
    def line(points, color, width=1):
        d.line(points, fill=color, width=width)
    def poly(points, color, edge=ink):
        d.polygon(points, fill=color, outline=edge)
    def box(x, y, w, h, color, edge=ink):
        d.rectangle((x,y,x+w-1,y+h-1), fill=color, outline=edge)
    def bead(x, y):
        box(x-1,y-1,4,4,gold[1])
        line((x,y,x+1,y),gold[4])
    # The long ironwork fits a square by running from lower left to
    # upper right. Its shaft lies on x + y = 31, the lit edge above it.
    def haft(start, end, ramp=hide, width=5):
        line((start,31-start,end,31-end),ink,width+2)
        line((start,31-start,end,31-end),ramp[1],width)
        line((start,30-start,end,30-end),ramp[3],width-2)
        line((start-1,30-start,end-1,30-end),ramp[4])
    def wrap(start, end, ramp=hide):
        for x in range(start, end, 3):
            line((x-1,31-x,x+1,31-x),ramp[0],2)
            line((x-1,30-x,x+1,30-x),ramp[4])
    def collar(x, ramp=gold):
        line((x-2,29-x,x+2,33-x),ramp[0],3)
        line((x-2,29-x,x+1,32-x),ramp[3])
    if long and kind in ('dagger', 'sword'):
        poly([(16,3),(20,13),(19,69),(12,69),(12,13)],silver[2])
        poly([(16,5),(16,66),(13,68),(13,14)],silver[4],None)
        line((17,15,17,64), silver[1])
        line((19,15,19,64), silver[3])
        if kind == 'dagger':
            line((15,18,15,62),silver[2],2)
            line((17,36,19,32),silver[4])
        box(13,69,6,21,hide[2])
        for y in range(72,89,4):
            line((14,y,17,y-2),hide[4])
        poly([(4,64),(9,67),(22,67),(27,64),(26,70),(5,70)],gold[2])
        line((7,68,24,68),gold[4])
        box(12,89,8,5,gold[2])
        line((13,90,17,90),gold[4])
    elif kind == 'knife':
        # The curved utility blade has a riveted wooden grip and no guard.
        poly([(3,22),(10,18),(14,22),(8,28),(3,28),(2,26)],hide[2])
        line((3,23,10,19),hide[4],2)
        for x,y in [(5,25),(10,22)]:
            box(x,y,2,2,gold[4],None)
        poly([(9,17),(25,4),(29,4),(27,11),(22,17),(14,22)],silver[1])
        poly([(11,17),(27,5),(24,11),(14,20)],silver[3],None)
        line((15,21,22,16,27,10,28,5),silver[4],2)
        line((10,17,14,21),silver[2],2)
    elif kind == 'dagger':
        haft(6,14)
        wrap(7,14)
        bead(5,26)
        poly([(9,14),(15,8),(26,5),(23,16),(17,22)],silver[1])
        poly([(10,15),(16,9),(25,6),(13,18)],silver[4],None)
        line((14,18,24,8),silver[2],2)
        line((18,20,22,16,24,10),silver[3])
        # A crescent guard cups the short, leaf-shaped blade.
        poly([(7,10),(10,14),(17,21),(21,24),(16,24),(7,15)],gold[2])
        line((8,13,9,16,15,22,18,23),gold[4])
        bead(13,18)
    elif kind in ('sword','short_sword','long_sword','two_handed_sword','great_sword',
                  'falchion','estoc','dungeon_blade','hungry_blade','speaking_blade'):
        # Guard position, point and blade width set the proportions.
        guard, tip, width = {
            'short_sword': (12,26,4), 'long_sword': (12,30,2),
            'two_handed_sword': (14,30,3), 'great_sword': (14,30,5),
            'estoc': (11,30,1),
        }.get(kind, (10,29,3))
        red = ['#330912','#580f1a','#ad2a2a','#ef4534','#ffae76']
        jade = ['#142222','#256055','#409c8a','#78d698','#deffe0']
        trim = {'estoc':silver, 'falchion':silver, 'two_handed_sword':silver,
                'dungeon_blade':silver, 'speaking_blade':jade, 'hungry_blade':red}.get(kind,gold)
        haft(4,guard,hide if trim != red else red)
        wrap(5,guard,hide if trim != red else red)
        box(2,25,5,5,trim[2])
        line((3,26,5,26),trim[4])
        if kind == 'falchion':
            poly([(7,18),(20,7),(27,3),(30,3),(28,12),(23,17),(12,23)],silver[1])
            poly([(9,18),(22,7),(28,4),(24,13),(12,21)],silver[2],None)
            line((12,22,22,16,27,11,29,4),silver[4],2)
            line((11,18,21,9),silver[3])
        else:
            def edge(x, side):
                return x+side,31-x+side
            point = edge(tip,0)
            shoulder = tip - width - 1
            poly([edge(guard,-width),edge(shoulder,-width), point,
                  edge(shoulder,width),edge(guard,width)],silver[1])
            line([edge(guard,width),edge(shoulder,width),point],silver[3])
            poly([edge(guard,1-width),edge(shoulder,1-width),point,edge(guard,0)],
                 silver[4] if trim != red else silver[0],None)
            if kind == 'dungeon_blade':
                for x in (15,20,24):
                    line((x-2,29-x,x,31-x,x+1,30-x,x+2,33-x),ink)
            elif trim == red:
                line((11,20,27,4),red[3],2)
            elif trim == jade:
                for x in range(14,26,4):
                    line((x-1,30-x,x,31-x,x+2,29-x),jade[2],2)
        span = {'short_sword':4,'falchion':4,'great_sword':8,'estoc':5}.get(kind,6)
        for sign in (-1,1):
            x = guard+sign*span
            y = 31-guard+sign*span
            line((guard,31-guard,x,y),ink,5)
            line((guard,31-guard,x,y),trim[2],3)
            line((guard,30-guard,x, y-1),trim[4])
            if kind in ('sword','long_sword','great_sword'):
                bead(x,y)
            if kind in ('two_handed_sword','long_sword','speaking_blade','hungry_blade'):
                line((x,y,x+3,y-3),trim[2],2)
                line((x,y-1,x+3,y-4),trim[4])
        box(guard-1,30-guard,4,4,trim[3])
    elif kind in ('spear','old_standfast','javelin','pike','halberd'):
        old = kind == 'old_standfast'
        metal = gold if old else silver
        haft(4,21,silver if old else hide,4)
        collar(4,metal)
        wrap(8,15,gold if old else hide)
        collar(17)
        if kind in ('spear','old_standfast'):
            poly([(16,12),(19,6),(29,2),(25,12),(19,15)],metal[1])
            poly([(17,12),(20,7),(28,3),(18,13)],metal[4],None)
            line((20,14,24,12,28,4),metal[3])
            line((19,13,26,6),metal[2])
        else:
            haft(18,25,metal,4)
            poly([(21,7),(30,1),(24,10),(24,7)],metal[2])
            line((21,7,30,1),metal[4])
            if kind == 'javelin':
                poly([(18,9),(28,3),(22,13),(22,9)],metal[3])
                line((19,9,28,3),metal[4])
                # Dyed strips bind the throwing grip.
                for x in (8,14):
                    line((x-2,29-x,x+2,33-x),'#db4632',2)
            if kind == 'halberd':
                poly([(9,8),(17,6),(24,13),(30,13),(28,21),(20,24),
                      (21,17),(17,11)],silver[2])
                line((10,8,17,7,23,13),silver[3])
                line((21,23,26,20,29,14),silver[4],2)
                bead(19,12)
    elif kind in ('probing_pole','quarterstaff'):
        haft(4,27,width=5 if kind=='quarterstaff' else 4)
        if kind == 'quarterstaff':
            for start in (4,23):
                haft(start,start+4,silver)
                collar(start+2,silver)
            wrap(12,21,bone)
        else:
            collar(5)
            collar(24)
            wrap(8,12)
            line((26,5,29,2),silver[3],2)
            for x in (14,17,20):
                line((x-1,30-x,x+1,32-x),hide[0])
    elif kind == 'crowbar':
        haft(4,23,silver,5)
        poly([(17,10),(22,4),(26,3),(29,6),(29,12),(24,16),(24,9),(22,8)],silver[2])
        line((18,9,23,4,26,4,28,6),silver[4])
        line((23,9,25,9,25,14),silver[1])
        line((2,29,5,26),silver[3],3)
    elif kind in ('bow','long_bow','horn_bow'):
        # One string, with a different arc and grip for each bow.
        bow = {'bow':[(6,6),(14,5),(20,9),(26,15),(25,25)],
               'long_bow':[(3,3),(11,4),(20,8),(25,14),(28,22),(28,28)],
               'horn_bow':[(3,7),(8,8),(14,5),(20,7),(25,12),(26,18),(23,24),(24,29)]}[kind]
        line([bow[0],bow[-1]],ink,3)
        line([bow[0],bow[-1]],bone[3])
        line(bow,ink,6)
        line(bow,hide[2],4)
        line([(x-1,y-1) for x,y in bow],hide[4])
        for x,y in (bow[0],bow[-1]):
            bead(x,y)
        line((16,6,22,12),hide[0],5)
        line((16,6,22,12),'#be4530' if kind=='horn_bow' else bone[2],3)
        for x in (16,19,22):
            line((x-1,x-9,x+1,x-11),bone[4])
        if kind=='long_bow':
            line((4,26,23,7),hide[1],4)
            line((4,26,23,7),hide[4],2)
            line((4,25,8,21),bone[3],3)
            poly([(20,6),(28,2),(24,11)],silver[3])
    elif kind == 'sling':
        line((6,11,13,3,18,4,26,17,19,25,8,28,4,24,6,19),ink,5)
        line((6,11,13,3,18,4,26,17,19,25,8,28,4,24,6,19),hide[3],2)
        poly([(3,8),(10,11),(17,15),(26,15),(25,20),(16,22),(7,18)],hide[2])
        line((6,13,10,17,16,20,21,19),hide[4])
        d.ellipse((10,7,21,16),silver[1],ink)
        line((12,12,14,9,18,9),silver[3],2)
    elif kind in ('mace','two_handed_mace','war_hammer','handaxe','flail'):
        haft(5,21)
        wrap(6,12)
        collar(14,silver)
        if kind == 'war_hammer':
            poly([(9,3),(17,5),(28,16),(21,23),(15,16),(17,13),(13,9)],silver[1])
            line((10,4,17,6,26,15),silver[3],2)
            line((16,14,21,20,26,15),silver[2],3)
            line((21,21,27,15),silver[4])
            bead(19,11)
        elif kind == 'handaxe':
            poly([(14,4),(21,8),(28,9),(26,16),(19,20),(19,15),(12,8)],silver[2])
            line((20,19,24,16,27,10),silver[4],2)
            line((19,13,22,14),silver[1])
            bead(18,11)
        else:
            x,y,r = (21,10,7) if kind == 'two_handed_mace' else (21,10,5)
            if kind == 'flail':
                for i,j in [(20,10),(17,6),(12,5),(8,9)]:
                    d.ellipse((i-3,j-3,i+3,j+3),silver[1],ink)
                    line((i-2,j,i,j-2,i+1,j-2),silver[4])
                x,y,r = 7,15,5
            for u,v in [(1,0),(0,1),(1,1),(1,-1)]:
                t = r+2 if u*v==0 else r
                line((x-u*t,y-v*t,x+u*t,y+v*t),silver[3],2)
            d.ellipse((x-r,y-r,x+r,y+r),silver[1],ink)
            d.ellipse((x-r+1,y-r+1,x+r-2,y+r-2),silver[2])
            line((x-r+2,y,x-1,y-r+2,x+2,y-r+2),silver[4],2)
            if kind == 'two_handed_mace':
                line((16,6,25,15),gold[1],4)
                line((16,5,25,14),gold[3],2)
    elif kind == 'torch':
        if long:
            poly([(11,20),(22,22),(17,92),(11,93)],hide[1])
            line((13,25,12,90),hide[3],2)
            for y in range(42,72,5):
                line((12,y,18,y+3),hide[4])
                line((12,y+1,18,y+4),hide[0])
            poly([(6,6),(15,2),(25,7),(22,28),(10,29)],hide[0])
            for y in range(8,27,4):
                line((9,y,22,y-2),hide[2],3)
                line((9,y-1,19,y-3),hide[4])
            box(9,26,14,6,gold[1])
            line((10,27,21,27),gold[4])
            line((11,30,18,30),gold[2])
        else:
            line((6,28,21,9),ink,6)
            line((6,28,21,9),hide[2],4)
            line((5,26,19,9),hide[4])
            poly([(13,10),(19,2),(26,3),(29,10),(22,18)],hide[1])
            for i in range(3):
                line((15+2*i,9-3*i,22+3*i,15-3*i),hide[3],2)
            line((12,10,21,18),ink,5)
            line((12,10,21,18),gold[2],3)
            line((12,9,21,17),gold[4])
    elif kind in ('bag', 'rations'):
        if kind == 'bag':
            box(11,2,11,7,hide[3])
            box(13,4,7,5,ink)
        box(4,6,24,23,hide[1])
        box(5,8,21,19,hide[2],None)
        box(2,15,5,11,hide[2])
        box(25,15,5,11,hide[2])
        box(7,18,18,9,hide[3])
        line((8,19,22,19),hide[4])
        line((9,25,22,25),hide[1])
        poly([(4,6),(26,6),(26,14),(21,17),(10,17),(4,14)],hide[3])
        line((5,7,23,7),hide[4])
        for x in (8,20):
            box(x,6,4,16,hide[1])
            line((x+1,7,x+1,18),hide[3])
            bead(x+1,15)
        if kind == 'rations':
            poly([(6,11),(3,7),(6,3),(15,2),(23,4),(24,9),(20,12)],bone[2])
            line((6,5,14,3,20,5),bone[4],2)
            for x in (9,14,19):
                line((x,6,x+2,9),hide[2],2)
    elif kind in ('linen_tunic', 'chainmail_coat', 'leather_coat'):
        c = {'linen_tunic':bone, 'chainmail_coat':silver, 'leather_coat':hide}[kind]
        poly([(11,3),(4,6),(1,15),(7,18),(9,14),(7,28),(24,28),
              (22,14),(25,18),(30,14),(26,6),(20,3)],c[2])
        poly([(11,4),(15,10),(17,10),(20,4)],c[0])
        line((3,13,6,7,10,5),c[4],2)
        line((11,6,15,11,20,6),c[3],2)
        line((11,11,10,25),c[3],2)
        line((21,11,21,26),c[1],2)
        line((24,9,27,15),c[1],2)
        if kind == 'chainmail_coat':
            for j in range(11,26,2):
                for i in range(10+j%4,22,4):
                    line((i,j,i+1,j+1,i+2,j),c[4])
        box(8,17,16,5,hide[1])
        line((9,18,20,18),hide[3])
        bead(15,19)
        line((9,26,21,26),c[4])
    elif kind == 'leather_cap':
        d.ellipse((4,5,27,28),hide[2],ink)
        d.ellipse((6,7,22,20),hide[3])
        line((7,14,10,9,14,8),hide[4],2)
        line((14,6,18,10,20,21),hide[1],3)
        box(4,19,24,10,'#00000000',None)
        box(2,17,28,6,hide[1])
        box(21,19,7,9,hide[2])
        line((3,18,26,18),hide[4])
        for x in (6,13,20,26):
            d.point((x,20),gold[3])
    elif kind == 'bandage':
        poly([(6,8),(18,4),(25,6),(28,15),(20,22),(8,25),(3,21),(3,13)],bone[2])
        poly([(8,9),(22,5),(26,10),(11,15)],bone[3],None)
        for x in (12,17,21):
            line((x,8-(x-12)//3,x+4,13-(x-12)//3),bone[4])
            line((x+4,14-(x-12)//3,x+4,19-(x-12)//3),bone[1])
        poly([(12,19),(23,19),(27,24),(23,27),(11,25)],bone[3])
        d.ellipse((2,9,16,25),bone[3],ink)
        d.ellipse((4,11,14,23),bone[2],bone[0])
        d.ellipse((7,14,12,20),bone[0],bone[4])
        line((19,21,22,25),'#a8452a',2)
    elif kind in ('waterskin','healing_draught'):
        c = hide if kind == 'waterskin' else ['#470d28','#782337','#b42d30','#f35b39','#ffbea3']
        if kind == 'waterskin':
            d.arc((2,4,29,25),105,355,ink,3)
            d.arc((2,4,29,25),105,355,hide[3])
        poly([(12,5),(20,5),(20,10),(26,15),(27,23),(22,29),(10,29),(5,24),(5,16),(12,10)],c[1])
        d.ellipse((7,12,23,26),c[2])
        d.ellipse((8,13,17,22),c[3])
        line((9,19,10,16,13,15),c[4],2)
        line((10,26,20,27,24,23),c[3])
        box(12,2,8,6,hide[3])
        box(10,6,12,4,gold[2] if kind=='waterskin' else silver[3])
        line((12,7,16,7),gold[4])
        if kind == 'waterskin':
            line((14,10,22,16,23,22),hide[1],2)
            bead(22,20)
    elif kind == 'sandals':
        for x, y in ((4,4),(17,7)):
            poly([(x+3,y),(x+8,y),(x+10,y+3),(x+8,y+20),(x+2,y+20),(x,y+3)],hide[2])
            for i in (4,10):
                line((x+1,y+i,x+8,y+i+5),hide[0],3)
                line((x+1,y+i,x+8,y+i+5),hide[4])
                line((x+8,y+i,x+1,y+i+5),hide[3],2)
            bead(x+5,y+10)
    elif kind in ('axe','two_handed_axe','pickaxe','shovel'):
        line((5,28,24,5),ink,6)
        line((5,28,24,5),hide[2],4)
        line((4,27,23,4),hide[4])
        if kind=='shovel':
            poly([(18,5),(27,3),(29,12),(24,17),(14,9)],silver[2])
            line((18,6,26,4,26,8),silver[4],2)
            line((14,10,22,16),silver[3],2)
        elif kind=='pickaxe':
            poly([(6,3),(17,3),(25,9),(29,16),(29,23),(24,14),(15,7)],silver[2])
            line((9,4,15,4,22,8,26,13),silver[4])
        else:
            poly([(11,2),(24,7),(30,18),(21,22),(14,14),(17,9),(8,9)],silver[2])
            line((11,3,22,7,28,17,22,20),silver[4],2)
            line((17,12,22,17,26,16),silver[1],2)
            if kind=='two_handed_axe':
                poly([(9,1),(3,8),(10,14),(16,9)],silver[3])
        bead(20,9)
    return im


# Slugs in kit_frame order, checked by compact_kit_covers_long_weapons_in_sheet_order.
# Tall grid spaces use the upright item pictures except for the three strips below.
KINDS = (
    'dagger', 'sword', 'knife', 'torch', 'bag', 'rations', 'linen_tunic', 'chainmail_coat',
    'leather_coat', 'leather_cap', 'bandage', 'waterskin', 'healing_draught', 'sandals',
    'axe', 'two_handed_axe', 'pickaxe', 'shovel', 'short_sword', 'long_sword',
    'two_handed_sword', 'great_sword', 'falchion', 'estoc', 'dungeon_blade',
    'hungry_blade', 'speaking_blade', 'spear', 'old_standfast', 'javelin', 'pike',
    'halberd', 'probing_pole', 'quarterstaff', 'crowbar', 'bow', 'long_bow', 'horn_bow',
    'sling', 'mace', 'two_handed_mace', 'war_hammer', 'handaxe', 'flail',
)


def build():
    strip = Image.new('RGBA', (len(KINDS)*32, 128))
    drawn = set()
    for i, kind in enumerate(KINDS):
        compact = icon(kind)
        assert compact.getbbox(), f"empty compact icon for {kind}"
        assert compact.tobytes() not in drawn, f"duplicate compact icon for {kind}"
        drawn.add(compact.tobytes())
        strip.paste(compact, (i*32, 0))
        if kind in ('dagger', 'torch', 'sword'):
            strip.paste(icon(kind, True), (i*32, 32))
    return {'ui/kit.png': strip}
