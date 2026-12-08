"""Original indexed artwork and two-part score for Artillery Arcade."""
from PIL import Image,ImageDraw,ImageFont
import math,random,struct
palette=['080e21','111d37','223752','334969','465779','645773','845c70','a36c70','cc846e','efab79','ffd397','fff0bb','24394b','365062','45657a','547a82','2c4c4a','3e6956','64916a','90b476','bcd485','131d32','253245','39484d','52615b','719076','e8efdc','73e3cd','38acac','e99777','de605c','ffdc74']
labels=['ARTILLERY ARCADE','PLAY','HOW TO PLAY','LEFT RIGHT AIMS THE GUN','UP DOWN SETS THE POWER','L R PICKS A WEAPON','A FIRES THE SHELL','10 SHOTS  WIND MATTERS','A PICKS','L R  LEVEL','SCOUT','RANGER','ACE','RIGHT  SONG','SOUND','BEST','YOU','CPU','ANGLE','POWER','SHELL','QUAKE','SKIPPER','TRIDENT','BORER','EARTHWORK','HEATSEEKER','NAPALM','CPU AIMING','IN FLIGHT','POINTS','NEAR MISS','PAUSED','START RESUMES PLAY','SELECT TOGGLES MUSIC','A NEW RIDGE','YOU WIN','CPU WINS','DRAW GAME','WEAPON SHOP','ARROWS PICK A GUN','A ADDS THE GUN','A STARTS THE BATTLE','YOUR LOADOUT','OPEN','WIND','MUSIC ON','MUSIC OFF','SUNSET','NIGHT','SMALL CRATER','WIDE BLAST','BOUNCES ONCE','THREE CRATERS','DIGS THEN BLOWS','BUILDS A HILL','HOMES TOWARD FOE','BIG BURN CRATER','B MOVE  LR GUN  A FIRE','RND','PLAY AGAIN','PICK MODE','ONE PLAYER','B TWO PLAYERS','TARGET PRACTICE','ALL GUNS OPEN','HOTSEAT TURNS','NO LINK PLAY','START GOES BACK','P2 SHOP','SINGLE SHOT','BIG SHOT','3 SHOT','5 SHOT','JACKHAMMER','HEATSEEKER','TRACER','PILE DRIVER','DIRT MOVER','CRAZY IVAN','SPIDER','SNIPER','MAGIC WALL','DIRT SLINGER','ZAPPER','NAPALM','HAIL STORM','GROUND HOG','WORM','HOMING WORM','SKIPPER','CHAIN REACT','PINEAPPLE','FIRECRACKER','HOMING MISS','DIRTBALL','TOMMY GUN','MTN MOVER','SCATTER','CRUISER','SUPER STAR','EARTH MOVER','ISLAND','BOUNCY DIRT','SMALL CRATER','WIDE HEAVY BLAST','THREE SHELLS','FIVE SHELLS','JUMPS AND BLASTS','CURVES TOWARD FOE','FIVE AIM MARKS','BLASTS DOWNWARD','WEDGE ON IMPACT','THIRTEEN TURNING WARHEADS','THREE WAVES OF WEB STRANDS','STRAIGHT SHOT NO DROP','BUILDS A WALL','BUILDS A V OF DIRT','BEAM ON THE FOE','RING OF FIRE','HAIL AFTER IMPACT','FLIES THEN BURROWS','TUNNELS SIDEWAYS','TUNNEL SEEKS FOE','BOUNCES FOUR TIMES','EXTRA LINKED BLASTS','BURSTS NEAR A TANK','POPS INTO SPARKS','DIVES OVER THE FOE','BIG DIRT CLUMP','TWELVE ROUNDS IN A STREAM','CLEARS A HUGE CRATER','BREAKS INTO FIVE','ROLLS AND BLASTS','SPLITS IN TWO','STRIPS A WIDE AREA','CARVES A MOAT AROUND YOU','DIRT THAT BOUNCES','P2','P2 WINS','BORER','DRILLS ALONG ENTRY ANGLE','A PICK   B RANDOM DRAFT','MOVES','B SAME RIDGE','SHOT COMPLETE','HAND THE SP OVER','PRESS A TO AIM','BURIED','A DIGS OUT','STALE MARKS','AT POWER','RANGE','HIT THE STAKE','NICE HIT','TWO PLAYERS']
# Behavior, crater radius, count, guidance, skips, material, color, peak points.
guns=[
    (0, 10, 1, 0, 0, 0, 220, 40),  # SINGLE SHOT
    (0, 16, 1, 0, 0, 0, 221, 50),  # BIG SHOT
    (1, 8, 3, 0, 0, 0, 222, 16),  # 3 SHOT
    (1, 8, 5, 0, 0, 0, 223, 12),  # 5 SHOT
    (2, 7, 1, 0, 4, 0, 224, 16),  # JACKHAMMER
    (3, 14, 1, 1, 0, 0, 225, 30),  # HEATSEEKER
    (1, 0, 5, 0, 0, 0, 226, 0),  # TRACER
    (4, 8, 6, 0, 0, 0, 227, 22),  # PILE DRIVER
    (5, 18, 1, 0, 0, 0, 228, 0),  # DIRT MOVER
    (6, 6, 5, 0, 0, 0, 229, 10),  # CRAZY IVAN
    (7, 6, 4, 0, 0, 0, 230, 10),  # SPIDER
    (8, 1, 1, 0, 0, 0, 231, 75),  # SNIPER
    (9, 14, 1, 0, 0, 2, 232, 0),  # MAGIC WALL
    (10, 8, 1, 0, 0, 1, 233, 0),  # DIRT SLINGER
    (11, 6, 1, 0, 0, 0, 234, 20),  # ZAPPER
    (12, 6, 6, 0, 0, 0, 235, 8),  # NAPALM
    (13, 5, 5, 0, 0, 0, 236, 5),  # HAIL STORM
    (14, 10, 1, 0, 8, 0, 237, 28),  # GROUND HOG
    (15, 8, 1, 0, 10, 0, 238, 24),  # WORM
    (16, 8, 1, 2, 8, 0, 239, 20),  # HOMING WORM
    (17, 9, 1, 0, 4, 0, 240, 28),  # SKIPPER
    (18, 7, 4, 0, 0, 0, 241, 12),  # CHAIN REACT
    (19, 12, 4, 0, 0, 0, 242, 16),  # PINEAPPLE
    (20, 4, 5, 0, 0, 0, 243, 8),  # FIRECRACKER
    (21, 12, 1, 2, 0, 0, 244, 26),  # HOMING MISS
    (22, 12, 1, 0, 0, 1, 245, 0),  # DIRTBALL
    (23, 3, 12, 0, 0, 0, 246, 4),  # TOMMY GUN
    (24, 26, 1, 0, 0, 0, 247, 0),  # MTN MOVER
    (26, 6, 5, 0, 0, 0, 248, 10),  # SCATTER
    (25, 12, 1, 0, 0, 0, 249, 34),  # CRUISER
    (30, 12, 2, 0, 0, 0, 250, 20),  # SUPER STAR
    (24, 20, 1, 0, 0, 0, 251, 0),  # EARTH MOVER
    (27, 18, 1, 0, 0, 1, 252, 0),  # ISLAND
    (28, 12, 1, 0, 0, 3, 253, 0),  # BOUNCY DIRT
    (29, 8, 1, 0, 0, 0, 254, 22),  # BORER
]
# Projectile silhouette, exhaust length, muzzle rays, impact rays, debris speed.
# Tuples are in shop order. Ray counts are authored so related guns share a
# visual vocabulary while their burst envelopes and silhouettes stay distinct.
effects=[
 ('ball',3,5,8,3), ('ball',5,8,12,6), ('ball',2,3,6,3), ('ball',2,5,5,2),
 ('hammer',4,4,4,5), ('dart',5,3,8,4), ('pin',7,5,3,1), ('drill',4,4,7,5),
 ('drill',2,6,3,2), ('star',4,7,9,6), ('star',3,6,8,3), ('pin',7,2,4,6),
 ('brick',2,4,4,2), ('grit',3,5,3,3), ('spark',4,3,7,5), ('drop',4,6,5,3),
 ('grit',3,4,10,5), ('drill',3,3,6,3), ('worm',4,4,5,3), ('worm',5,5,6,4),
 ('disc',3,4,5,4), ('ball',4,6,9,5), ('grit',4,5,12,6), ('spark',3,4,6,4),
 ('dart',6,4,8,4), ('grit',2,5,7,2), ('pin',5,3,4,3), ('ball',6,7,14,6),
 ('grit',4,5,5,4), ('disc',4,4,8,4), ('star',6,8,10,6), ('disc',5,6,12,6),
 ('brick',3,4,6,2), ('drop',3,5,7,4), ('drill',5,3,5,5)]
# One short field hint per gun. Motifs are drawn at the contact point.
# The two rhythms shape the attack of the existing launch and impact samples.
voices = [
    ('RELIABLE HIT', 'ring', 'tap', 'thump'),
    ('WIDE SPLASH', 'ring', 'thump', 'boom'),
    ('BRACKET', 'fan', 'triple', 'tap'),
    ('WIDE BRACKET', 'fan', 'roll', 'tick'),
    ('REPEAT HITS', 'column', 'clack', 'double'),
    ('CLOSE GUIDANCE', 'lock', 'rise', 'thump'),
    ('RANGEFINDER', 'mark', 'ping', 'tick'),
    ('DIG DOWN', 'column', 'thump', 'roll'),
    ('CUT A WEDGE', 'cut', 'scrape', 'scrape'),
    ('TURNING FAN', 'star', 'wobble', 'roll'),
    ('WEB VOLLEYS', 'web', 'double', 'triple'),
    ('LINE OF SIGHT', 'mark', 'snap', 'clack'),
    ('RAISE COVER', 'block', 'clack', 'rise'),
    ('BURY A TANK', 'fan', 'scrape', 'double'),
    ('CLOSE ARC', 'bolt', 'buzz', 'snap'),
    ('LINGERING FIRE', 'flame', 'thump', 'sizzle'),
    ('BOUNCING HAIL', 'rain', 'rise', 'roll'),
    ('UNDER A RIDGE', 'cut', 'thump', 'grind'),
    ('SHALLOW TUNNEL', 'cut', 'grind', 'double'),
    ('SEEK IN SOIL', 'lock', 'wobble', 'grind'),
    ('BANK SHOTS', 'skip', 'clack', 'ping'),
    ('AREA DENIAL', 'ring', 'double', 'double'),
    ('PROXIMITY BURST', 'star', 'clack', 'boom'),
    ('LATERAL POPS', 'fan', 'snap', 'double'),
    ('OVERHEAD DIVE', 'column', 'rise', 'drop'),
    ('BURY A TANK', 'block', 'thump', 'thump'),
    ('BURST FIRE', 'mark', 'tick', 'tap'),
    ('CLEAR YOUR SIDE', 'cut', 'boom', 'boom'),
    ('FIVE FRAGMENTS', 'fan', 'clack', 'triple'),
    ('FOLLOW GROUND', 'skip', 'grind', 'thump'),
    ('SEEKING PAIR', 'star', 'ping', 'double'),
    ('CLEAR A RIDGE', 'cut', 'scrape', 'boom'),
    ('MOAT AT HOME', 'ring', 'ping', 'scrape'),
    ('RICOCHET SOIL', 'skip', 'wobble', 'clack'),
    ('ANGLED TUNNEL', 'cut', 'grind', 'roll'),
]
roles = list(dict.fromkeys(v[0] for v in voices))
# New strings live in a separate bank so the existing steering table stays put.
assert len(roles) <= 40
field_labels = roles + ['']*(40-len(roles)) + ['OFF RIDGE', 'SHORT', 'LONG', 'ON LINE', 'SELF HIT',
    'MARKS SET', 'GROUND CUT', 'DIRT LAID', 'DUG OUT', 'P1', 'PRACTICE',
    'ROLLING RIDGE', 'CENTER CREST', 'DRY BASIN', 'TWIN BLUFFS',
    'A NEW RIDGE', 'START TITLE', 'HITS', 'TRIES', 'A DRAFT WEAPONS',
    'RIGHT SONG', 'A NEXT LETTER', 'LEFT RIGHT LETTER', 'RANGE CLEAR',
    'RANGE OVER', 'SCORE', 'PRACTICE OVER', 'TRACE THE STAKE', 'SHELL THE STAKE',
    'DRAFT TEN / CPU OPPONENT', 'DRAFT TEN / SHARE THE SP',
    'MARK THEN HIT FIVE STAKES', 'TRY ANY OF THE 35 GUNS', 'P1 WINS',
    'B EXIT TO MAIN MENU', 'START PAUSES']

def contact_frame(motif, frame, color):
    im = Image.new('L', (11, 11))
    d = ImageDraw.Draw(im)
    r = min(5, 2 + frame)
    x, y = 5, 5
    light = 26 if frame < 3 else color
    if motif == 'ring':
        d.ellipse((x-r,y-r,x+r,y+r), outline=color)
        d.point((x,y-r),fill=light)
    elif motif in ('fan', 'rain', 'flame', 'web'):
        for k in (-1,0,1):
            end = (x+k*r, y-r+abs(k))
            if motif == 'rain':
                d.line((end[0], end[1], end[0]-1, end[1]+2), fill=light)
            elif motif == 'flame':
                d.line((x+k*2,y+2,end[0]+(frame&1),end[1]),fill=color)
            else:
                d.line((x,y+1,*end),fill=color)
                if motif == 'web':
                    d.line((x,y-r//2,end[0],end[1]),fill=light)
                d.point(end,fill=light)
    elif motif == 'column':
        for yy in (y-r,y+r-2):
            d.line((x-2,yy,x,yy+2,x+2,yy),fill=light)
    elif motif == 'cut':
        for k in (-2,1):
            d.line((x-r,y+k+2,x+r,y+k-2),fill=color)
            d.point((x+r,y+k-2),fill=light)
    elif motif == 'skip':
        d.line((x-r,y-r//2,x,y+2,x+r,y-r),fill=color)
        d.line((x-2,y+3,x+2,y+3),fill=light)
    elif motif == 'block':
        for k in (-2,2):
            d.rectangle((x+k-1,y-r+(k>0),x+k+1,y-r+2+(k>0)),outline=color)
        d.line((x-3,y+2,x+3,y+2),fill=light)
    elif motif == 'bolt':
        d.line((x+2,y-r,x-2,y,x+2,y,x-1,y+r),fill=light)
    elif motif == 'lock':
        for k in (-1,1):
            d.line((x+k*r,y-2,x+k*r,y+2),fill=color)
            d.point((x+k*(r-1),y),fill=light)
    elif motif == 'mark':
        for k in (-1,1):
            d.point((x+k*r,y),fill=light)
            d.point((x,y+k*r),fill=color)
    elif motif == 'star':
        for dx,dy in ((-1,-1),(1,1),(1,-1),(-1,1)):
            d.line((x+dx,y+dy,x+r*dx,y+r*dy),fill=color)
            d.point((x+r*dx,y+r*dy),fill=light)
    else:
        raise ValueError(motif)
    if frame == 0:d.point((x,y),fill=31)
    return im.tobytes()

def voice_sample(src, rhythm, weapon):
    # An 8 kHz signed PCM transient plus a shaped bed of the cartridge sample.
    # Durations include short gaps between strikes. All work happens at build time.
    # (strike offsets in samples, decay length, start/end pitch in Hz)
    patterns = {
        'tick': ((0,),115,880,480), 'tap': ((0,),260,310,155),
        'thump': ((0,),570,175,53), 'boom': ((0,290),790,125,42),
        'double': ((0,330),250,500,180), 'triple': ((0,235,490),170,610,280),
        'roll': ((0,160,360,605),125,520,205), 'clack': ((0,105),150,670,230),
        'rise': ((0,),650,190,790), 'drop': ((0,),580,800,110),
        'ping': ((0,),480,870,840), 'snap': ((0,),120,1300,230),
        'buzz': ((0,95,190),200,670,350), 'sizzle': ((0,180,450),315,970,440),
        'scrape': ((0,210),350,240,135), 'grind': ((0,125,260,395),205,185,80),
        'wobble': ((0,230,500),270,320,620),
    }
    offsets, decay, low, high = patterns[rhythm]
    tune = 0.91 + (weapon % 7) * 0.03
    signed = memoryview(src).cast('b')
    length = max(offsets[-1]+decay, min(len(src), max(1000, offsets[-1]+decay+500)))
    result = bytearray(length)
    for i in range(length):
        bed = signed[i] * (1-i/length) * 0.48 if i < len(src) else 0
        attack = 0
        for start in offsets:
            t = (i-start)/decay
            if 0 <= t < 1:
                phase = 2*math.pi*tune*(i-start)*(low+(high-low)*t/2)/8192
                attack += 68*(1-t)**2*math.sin(phase)
        result[i] = max(-127,min(127,round(bed+attack))) & 255
    return result

def weapon_frames(put):
    shapes={'ball':[(2,1),(4,1),(5,2),(5,4),(4,5),(2,5),(1,4),(1,2)],
            'dart':[(0,1),(3,2),(6,3),(2,5),(2,4),(0,5)],
            'pin':[(1,3),(5,2),(6,3),(3,4)],
            'brick':[(1,1),(5,1),(5,5),(1,5)],
            'drill':[(0,1),(3,1),(6,3),(3,5),(0,5),(2,3)],
            'grit':[(1,1),(4,0),(6,3),(4,5),(1,4)],
            'drop':[(0,1),(3,2),(5,3),(5,5),(2,5),(1,4)],
            'worm':[(0,4),(2,2),(4,3),(5,1),(6,2),(4,5),(2,4),(1,5)],
            'disc':[(0,3),(2,2),(5,2),(6,3),(4,4),(1,4)],
            'spark':[(0,3),(3,2),(4,0),(4,2),(6,3),(4,4),(2,6),(2,4)],
            'hammer':[(0,1),(3,1),(3,2),(6,2),(6,4),(3,4),(3,5),(0,5)],
            'star':[(3,0),(4,2),(6,2),(5,4),(5,6),(3,5),(1,6),(1,4),(0,2),(2,2)]}
    for w,(shape,tail,muzzle,rays,speed) in enumerate(effects):
        base=0xd0000+w*2048
        color=220+w
        put(0xba00+4*w,bytes((tail,muzzle,rays,speed)))
        put(0xbb00+w,bytes([roles.index(voices[w][0])]))
        for t in range(4):
            put(base+1546+t*121,contact_frame(voices[w][1],t,color))
            im=Image.new('L',(7,7))
            draw=ImageDraw.Draw(im)
            draw.polygon(shapes[shape],fill=color)
            draw.point((2+t%3,2+t//2),fill=26)
            put(base+t*49,im.tobytes())
        for t in range(6):
            im=Image.new('L',(15,15))
            draw=ImageDraw.Draw(im)
            for i in range(muzzle):
                angle=(i/muzzle-0.5)*2.4
                length=(6-t/2)*(1 if i%2==0 else .7)
                draw.line((7,7,7+math.cos(angle)*length,7+math.sin(angle)*length),fill=color)
            draw.point((8,7),fill=31)
            put(base+196+t*225,im.tobytes())
def weapon_icons(put):
    """Draw the entire rack on a shared 21-pixel badge at native resolution."""
    ink = 26
    shadow = 25
    warm = 31
    soil = 27
    cold = 28
    pink = 253
    icons = []

    def bolt(d, color):
        d.polygon(((11,4),(6,11),(10,11),(8,16),(15,9),(11,9)), fill=color)

    def ball(d, x, y, r, color):
        d.ellipse((x-r,y-r,x+r,y+r), fill=color)
        d.point((x-1,y-1), fill=ink)

    def shell(d, x, y, color):
        d.polygon(((x-5,y+2),(x+1,y-4),(x+5,y-4),(x+5,y),(x-1,y+6)),
                  fill=color)
        d.line((x-4,y+1,x,y+5), fill=shadow)
        d.line((x+1,y-3,x+4,y-3), fill=ink)

    def land(d, color):
        d.line(((4,14),(7,12),(11,14),(15,12),(17,14)), fill=color)
        d.line((4,15,17,15), fill=shadow)

    def tunnel(d, color, path):
        d.line((4,7,17,7), fill=soil)
        d.line(path, fill=color, width=2)
        x, y = path[-1]
        d.point((x,y), fill=ink)

    def star(d, x, y, color):
        d.polygon(((x,y-5),(x+2,y-1),(x+5,y-1),(x+3,y+1),(x+3,y+4),
                   (x,y+2),(x-3,y+4),(x-3,y+1),(x-5,y-1),(x-2,y-1)),
                  fill=color)
        d.point((x,y-1), fill=ink)

    def sight(d, x, y):
        d.ellipse((x-4,y-4,x+4,y+4), outline=ink)
        d.line((x-6,y,x-2,y), fill=ink)
        d.line((x+2,y,x+6,y), fill=ink)
        d.line((x,y-6,x,y-2), fill=ink)
        d.line((x,y+2,x,y+6), fill=ink)

    for w in range(len(guns)):
        icon = Image.new('L', (21,21))
        d = ImageDraw.Draw(icon)
        d.rounded_rectangle((0,0,20,20), radius=3, fill=2, outline=3)
        d.line((4,1,16,1), fill=4)
        if w in (0,1):
            shell(d, 10, 9, warm)
            if w == 1:
                d.line(((4,12),(5,15),(8,16)), fill=29)
                d.line(((13,4),(16,5),(17,8)), fill=29)
        elif w in (2,3):
            centers = ((6,12),(10,7),(14,12)) if w == 2 else (
                (5,12),(7,8),(10,5),(13,8),(15,12))
            for x, y in centers:
                ball(d, x, y, 1, warm)
        elif w == 4:
            d.rectangle((5,6,15,9), fill=warm)
            d.rectangle((9,9,11,13), fill=ink)
            d.line(((7,13),(10,16),(13,13)), fill=29)
        elif w == 5:
            d.line(((4,15),(6,12),(10,11),(14,7)), fill=shadow)
            d.polygon(((11,6),(16,5),(15,10),(13,9)), fill=warm)
        elif w == 6:
            for y in (5,9,13):
                d.line(((4,y+2),(8,y),(12,y),(16,y+2)), fill=soil)
                d.point((16,y+2), fill=ink)
        elif w == 7:
            d.polygon(((7,5),(13,5),(13,9),(10,12),(7,9)), fill=warm)
            d.line((5,14,15,14), fill=soil)
            d.line((8,16,12,16), fill=shadow)
        elif w == 8:
            land(d, soil)
            d.polygon(((4,8),(16,6),(12,13)), fill=ink)
        elif w == 9:
            d.arc((4,4,16,16), 225, 125, fill=29, width=2)
            star(d, 11, 10, warm)
            d.point((5,13), fill=ink)
        elif w == 10:
            d.line((4,8,16,12), fill=ink)
            d.line((4,12,16,8), fill=ink)
            d.line((10,4,10,16), fill=ink)
            d.polygon(((10,5),(14,7),(15,12),(10,15),(5,12),(6,7)),
                      outline=soil)
            d.ellipse((7,7,13,13), outline=soil)
        elif w == 11:
            sight(d, 10, 10)
            d.line((4,15,15,6), fill=warm)
            d.point((10,10), fill=warm)
        elif w == 12:
            for y in (5,9,13):
                d.rectangle((7,y,13,y+2), fill=soil)
                d.point((10+(y&4),y), fill=ink)
        elif w == 13:
            d.line(((4,6),(10,15),(16,6)), fill=soil, width=2)
            d.point(((7,6),(10,8),(13,6)), fill=ink)
        elif w == 14:
            bolt(d, warm)
        elif w == 15:
            d.polygon(((10,4),(11,8),(14,6),(13,10),(15,12),(13,16),
                       (7,16),(5,12),(8,9),(8,12)), fill=29)
            d.polygon(((10,10),(12,14),(10,16),(8,14)), fill=warm)
        elif w == 16:
            for x, y in ((7,6),(13,9),(8,13)):
                d.line((x+2,y-2,x,y), fill=ink)
                ball(d, x, y, 1, cold)
        elif w == 17:
            tunnel(d, warm, ((5,9),(8,13),(12,14),(16,10)))
        elif w == 18:
            tunnel(d, warm, ((4,12),(7,10),(10,13),(13,11),(16,12)))
        elif w == 19:
            tunnel(d, warm, ((5,10),(8,14),(13,14),(15,9)))
            d.point(((14,5),(16,5)), fill=ink)
        elif w == 20:
            land(d, soil)
            d.line(((4,6),(8,11),(13,6),(16,8)), fill=warm, width=2)
            d.point((8,11), fill=ink)
        elif w == 21:
            d.ellipse((5,4,13,12), outline=29)
            d.ellipse((8,7,16,15), outline=warm)
            d.ellipse((4,11,10,17), outline=ink)
        elif w == 22:
            for x, y in ((4,7),(10,4),(16,7),(4,14),(16,14)):
                d.point((x,y), fill=warm)
            d.rounded_rectangle((7,7,13,15), radius=2, fill=soil)
            d.line((8,9,12,9), fill=ink)
            d.line((8,12,12,12), fill=shadow)
        elif w == 23:
            for x, y in ((5,12),(10,8),(15,11)):
                d.line((x-2,y,x+2,y), fill=29)
                d.line((x,y-2,x,y+2), fill=warm)
        elif w == 24:
            d.line(((4,6),(9,5),(13,7),(13,10)), fill=shadow)
            d.polygon(((10,9),(16,9),(13,16)), fill=warm)
            d.point((13,10), fill=ink)
        elif w == 25:
            d.polygon(((4,15),(6,10),(9,7),(12,7),(16,15)), fill=soil)
            d.line((4,16,16,16), fill=ink)
            d.point(((8,11),(12,10),(13,13)), fill=shadow)
        elif w == 26:
            for x, y in ((4,14),(6,11),(10,10),(12,7),(15,6)):
                d.line((x,y,x+2,y), fill=warm)
            d.point(((6,14),(12,10),(17,6)), fill=ink)
        elif w == 27:
            d.line(((4,15),(9,6),(12,10),(16,15)), fill=soil, width=2)
            d.line((6,13,15,8), fill=warm, width=2)
        elif w == 28:
            for x, y in ((4,10),(7,7),(10,5),(13,7),(16,10)):
                d.line((10,15,x,y), fill=warm)
                d.point((x,y), fill=ink)
        elif w == 29:
            land(d, soil)
            d.ellipse((7,8,15,11), fill=warm)
            d.line((4,9,7,9), fill=ink)
        elif w == 30:
            star(d, 8, 11, warm)
            star(d, 14, 8, soil)
        elif w == 31:
            d.line(((4,9),(7,9),(8,13),(13,13),(15,9),(17,9)), fill=soil, width=2)
            d.line((5,6,15,6), fill=ink, width=2)
            d.point(((8,8),(12,9)), fill=warm)
        elif w == 32:
            d.ellipse((3,8,17,16), outline=cold)
            d.ellipse((6,10,14,14), fill=soil)
            d.polygon(((7,11),(10,5),(13,11)), fill=warm)
        elif w == 33:
            land(d, pink)
            d.line(((4,6),(9,12),(14,5)), fill=pink, width=2)
            d.line(((11,6),(14,5),(14,8)), fill=ink)
            d.point((9,11), fill=ink)
        elif w == 34:
            tunnel(d, warm, ((5,9),(9,11),(15,15)))
            d.polygon(((12,11),(16,14),(16,16),(13,16)), fill=ink)
        icons.append(icon.tobytes())
    put(0x30000, b''.join(icons))

def extra_art(put, patterns):
    def tank_sprite(body, glass):
        im=Image.new('L',(28,16)); d=ImageDraw.Draw(im)
        d.rectangle((1,12,26,15), fill=21)
        for x in (2,7,12,17,22):
            d.rectangle((x,12,x+3,14), fill=25)
            d.point((x+1,13), fill=11)
        d.polygon([(4,12),(6,8),(22,8),(24,12)], fill=body)
        d.rectangle((5,9,22,11), fill=body)
        d.rectangle((6,9,20,9), fill=26)
        d.polygon([(10,8),(12,4),(20,4),(22,8)], fill=body)
        d.rectangle((14,5,19,7), fill=glass)
        return im.tobytes()
    tanks=tank_sprite(27,11)+tank_sprite(29,31)
    if len(tanks)!=2*28*16:raise SystemExit('tanks')
    put(0xA0000, tanks)
    wm=Image.new('L',(160,40))
    d=ImageDraw.Draw(wm)
    d.polygon([(0,32),(16,20),(34,28),(52,14),(74,26),(96,16),(118,27),(138,18),(159,26),(159,39),(0,39)], fill=18)
    d.polygon([(0,34),(22,26),(44,32),(66,22),(90,31),(116,24),(140,33),(159,28),(159,39),(0,39)], fill=20)
    glyphs = dict(zip('ABCDEFGHIJKLMNOPQRSTUVWXYZ', patterns))
    scale = 2
    advance = 6 * scale
    pixels = []
    for word, y in [('ARTILLERY', 2), ('ARCADE', 19)]:
        width = len(word) * advance - scale
        x = (wm.width - width) // 2
        for ch in word:
            for row, mask in enumerate(bytes.fromhex(glyphs[ch])):
                for col in range(5):
                    if mask & (16 >> col):
                        pixels.append((x + col * scale, y + row * scale))
            x += advance
    for x, y in pixels:
        d.rectangle((x + 1, y + 1, x + scale, y + scale), fill=1)
    for x, y in pixels:
        d.rectangle((x, y, x + scale - 1, y + scale - 1), fill=31)
        d.point((x, y), fill=11)
    put(0xA0000+2*28*16, wm.tobytes())
def assets():
    b=bytearray()
    def put(offset,data):
        if offset+len(data)>len(b):b.extend(b'\x00'*(offset+len(data)-len(b)))
        b[offset:offset+len(data)]=data
    put(0,b''.join(struct.pack('<H',(int(c[:2],16)>>3)|((int(c[2:4],16)>>3)<<5)|((int(c[4:],16)>>3)<<10)) for c in palette))
    put(0x100,bytes(round(127*math.sin(math.radians(i))) for i in range(91)))
    patterns=['0E11111F111111','1E11111E11111E','0F10101010100F','1E11111111111E','1F10101E10101F','1F10101E101010','0F10101711110F','1111111F111111','0E04040404040E','0702020212120C','11121418141211','1010101010101F','111B1515111111','11191915131311','0E11111111110E','1E11111E101010','0E11111115120D','1E11111E141211','0F10100E01011E','1F040404040404','1111111111110E','111111110A0A04','11111115151B11','11110A040A1111','11110A04040404','1F01020408101F']
    digits=['0E11131519110E','040C040404040E','0E11010204081F','1E01010E01011E','02060A121F0202','1F10101E01011E','0E10101E11110E','1F010204080808','0E11110E11110E','0E11110F01010E']
    for c,pat in list(zip('ABCDEFGHIJKLMNOPQRSTUVWXYZ',patterns))+list(zip('0123456789',digits))+[('/','01020204080810'),('+','0004041F040400'),('-','00001F00000000')]:
        put(0x200+ord(c)*8,bytes.fromhex(pat))
    allowed=set('ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 /+-')
    for i,s in enumerate(labels):
        if (len(s)>31) or any(ch not in allowed for ch in s):
            raise SystemExit('bad label '+s)
        put(0xC000+i*32,s.encode()+b'\0')
    for i,s in enumerate(field_labels):
        assert len(s)<32 and set(s)<=allowed
        put(0xb0000+i*32,s.encode()+b'\0')
    sky=Image.new('P',(240,160));d=ImageDraw.Draw(sky);rng=random.Random(1976)
    for y in range(160):d.line((0,y,239,y),fill=min(8,1+y//15))
    for _ in range(54):
        x=rng.randrange(240);y=rng.randrange(69);d.point((x,y),fill=rng.choice([4,5,10]))
    d.ellipse((163,38,195,70),fill=9);d.ellipse((166,41,192,67),fill=10)
    for y in (55,59,64):d.line((161,y,197,y),fill=7)
    for level,color,amp in [(96,13,17),(115,12,12),(134,14,10)]:
        points=[(x,level+rng.randrange(-amp,amp)) for x in range(-10,255,11)]
        d.polygon(points+[(250,160),(-10,160)],fill=color)
    put(0x1000,sky.tobytes())
    # Track 1 (original)
    phrases1=[[69,0,72,76,0,74,72,0],[67,0,71,74,0,71,67,0],[65,69,72,0,76,0,72,69],[64,0,68,71,74,71,68,0],
             [69,72,76,0,79,76,74,72],[67,71,74,0,77,74,71,0],[65,0,69,72,0,74,72,69],[68,71,74,0,71,68,69,0]]
    # Track 2 (slightly different, more minor feel)
    phrases2=[[65,0,69,72,0,71,69,0],[64,0,67,71,0,67,64,0],[62,65,69,0,72,0,69,65],[60,0,64,67,71,67,64,0],
              [65,69,72,0,76,72,71,69],[64,67,71,0,74,71,67,0],[62,0,65,69,0,71,69,65],[64,67,71,0,67,64,65,0]]
    def reg(n):return round(2048-131072/(440*2**((n-69)/12))) if n else 0
    arrangement=bytearray()
    for bar,phrase in enumerate(phrases1):
        bass=[45,43,41,40,45,43,41,40][bar]
        for i,n in enumerate(phrase):
            arrangement.extend(struct.pack('<HH',reg(n),reg([bass,0,bass+7,0,bass+12,0,bass+7,0][i])))
    put(0xb000,arrangement)
    arrangement=bytearray()
    for bar,phrase in enumerate(phrases2):
        bass=[41,40,38,36,41,40,38,36][bar]
        for i,n in enumerate(phrase):
            arrangement.extend(struct.pack('<HH',reg(n),reg([bass,0,bass+7,0,bass+12,0,bass+7,0][i])))
    put(0xb400,arrangement)
    raw=bytes(v for row in guns for v in row)
    if len(raw)!=35*8:raise SystemExit('gun table')
    put(0xB800,raw)
    from pathlib import Path
    from zipfile import ZipFile
    with ZipFile(Path(__file__).with_name('standard-assets.zip')) as archive:
        put(0x2f000,b[:64]+archive.read('icon-palette'))
        samples=[archive.read('pcm/%02d'%i) for i in range(18)]
    colors='64c8fa fa00dc 55b9ff 92dfff ff3399 ff7628 b8b8b8 ef36d6 b8a573 7864ff e0d9ef e5edfa 966432 fac800 00e650 ff581c 64ffff 805cdb 9764ff b496ff 4fafff fc5d42 99d848 f02020 60c8ff fadcb4 b4c8ff dbaa66 ff0064 f0f0f0 ffe932 5be280 8eae59 ff74c8 bd9674'.split()
    for w,color in enumerate(colors):
        r,g,blue=bytes.fromhex(color)
        put(0x2f000+2*(220+w),struct.pack('<H',(r>>3)|((g>>3)<<5)|((blue>>3)<<10)))
    # Crazy Ivan's indexed steering angles from Standard.js updateParticleMotion.
    ivan=bytearray()
    for index in range(13):
        for move in range(50):
            turns=8*(move*math.pi/(index+3)+index*math.pi/3)
            angle=abs((turns+math.pi)%(2*math.pi)-math.pi)
            ivan.append(round(math.degrees(angle)))
    assert 0xc000+32*len(labels)<=0xd800
    put(0xd800,ivan)
    put(48000,bytes(math.isqrt(i) for i in range(1024)))
    put(47460,bytes((1,6,10,13,16,17)))
    put(47468,bytes((9,8,6,4,3,1)))
    put(0xb980,bytes(v+16 for v in (0,-3,4,6,-1,0,2,5,-4,5,-2,2)))
    put(0xb990,bytes(v+16 for v in (0,3,-1,1,-2,2,1,0,-1,-3,1,0)))
    # Resample the original cues by weapon and phase. Guard each DMA sample
    # with silence because FIFO requests continue until the next game tick.
    launches=[0,0,0,0,11,7,14,0,10,12,12,14,9,10,8,0,15,0,0,7,11,0,12,5,7,10,16,0,0,12,12,10,9,11,10]
    impacts=[2,4,1,1,1,3,14,2,10,17,17,13,9,10,8,6,15,3,2,2,11,17,17,5,3,10,1,4,12,3,13,4,9,11,10]
    cue_path=Path(__file__).with_name('cues.bin')
    if cue_path.exists():
        blob=cue_path.read_bytes()
    cursor=0x36000
    for phase,sources in enumerate((launches,impacts)):
        for w,idx in enumerate(sources):
            if cue_path.exists():
                off,length=struct.unpack_from('<II',blob,(phase*len(guns)+w)*8)
                start=560+off-0x36000
                src=blob[start:start+length]
            else:
                src=samples[idx]
            pcm=voice_sample(src,voices[w][2+phase],w)
            put(0xe000+8*(phase*len(guns)+w),struct.pack('<II',cursor,len(pcm)))
            put(cursor,pcm+bytes(2048))
            cursor=(cursor+len(pcm)+2051)&~3
    assert cursor<=0xa0000
    weapon_icons(put)
    weapon_frames(put)
    extra_art(put, patterns)
    return bytes(b)
