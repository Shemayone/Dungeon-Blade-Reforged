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
    if kind in ('dagger', 'sword', 'knife'):
        dx = 0 if kind == 'knife' else 2
        if long:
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
        else:
            poly([(29,2),(27,10+dx),(13,24),(7,18),(22-dx,3)],silver[1])
            poly([(28,3),(10,21),(9,18),(23-dx,4)],silver[4],None)
            line((12,21,27,6),silver[3],2)
            line((6,26,12,20),ink,7)
            line((5,26,12,19),hide[2],4)
            for x in (5,8,11):
                line((x,29-x,x+2,31-x),hide[4])
            metal = silver if kind == 'knife' else gold
            line((5,15,17,27),ink,5)
            line((5,15,17,27),metal[2],3)
            line((5,14,17,26),metal[4])
            bead(4,27)
            if kind == 'sword':
                bead(5,15)
                bead(17,27)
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
    elif kind in ('tunic', 'mail', 'leather'):
        c = {'tunic':bone, 'mail':silver, 'leather':hide}[kind]
        poly([(11,3),(4,6),(1,15),(7,18),(9,14),(7,28),(24,28),
              (22,14),(25,18),(30,14),(26,6),(20,3)],c[2])
        poly([(11,4),(15,10),(17,10),(20,4)],c[0])
        line((3,13,6,7,10,5),c[4],2)
        line((11,6,15,11,20,6),c[3],2)
        line((11,11,10,25),c[3],2)
        line((21,11,21,26),c[1],2)
        line((24,9,27,15),c[1],2)
        if kind == 'mail':
            for j in range(11,26,2):
                for i in range(10+j%4,22,4):
                    line((i,j,i+1,j+1,i+2,j),c[4])
        box(8,17,16,5,hide[1])
        line((9,18,20,18),hide[3])
        bead(15,19)
        line((9,26,21,26),c[4])
    elif kind == 'cap':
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
    elif kind in ('waterskin','draught'):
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
    elif kind in ('axe','greataxe','pick','shovel'):
        line((5,28,24,5),ink,6)
        line((5,28,24,5),hide[2],4)
        line((4,27,23,4),hide[4])
        if kind=='shovel':
            poly([(18,5),(27,3),(29,12),(24,17),(14,9)],silver[2])
            line((18,6,26,4,26,8),silver[4],2)
            line((14,10,22,16),silver[3],2)
        elif kind=='pick':
            poly([(6,3),(17,3),(25,9),(29,16),(29,23),(24,14),(15,7)],silver[2])
            line((9,4,15,4,22,8,26,13),silver[4])
        else:
            poly([(11,2),(24,7),(30,18),(21,22),(14,14),(17,9),(8,9)],silver[2])
            line((11,3,22,7,28,17,22,20),silver[4],2)
            line((17,12,22,17,26,16),silver[1],2)
            if kind=='greataxe':
                poly([(9,1),(3,8),(10,14),(16,9)],silver[3])
        bead(20,9)
    return im


# Compact equipment, belt and floor slots. The long version is used only
# where the item's actual shape matters.
KINDS = ('dagger', 'sword', 'knife', 'torch', 'bag', 'rations', 'tunic', 'mail',
         'leather', 'cap', 'bandage', 'waterskin', 'draught', 'sandals', 'axe',
         'greataxe', 'pick', 'shovel')


def build():
    strip = Image.new('RGBA', (len(KINDS)*32, 128))
    for i, kind in enumerate(KINDS):
        strip.paste(icon(kind), (i*32, 0))
        if kind in ('dagger', 'torch', 'sword'):
            strip.paste(icon(kind, True), (i*32, 32))
    return {'ui/kit.png': strip}
