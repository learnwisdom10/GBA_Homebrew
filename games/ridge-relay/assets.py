"""Original indexed artwork and two-part score for Ridge Relay."""
from PIL import Image,ImageDraw,ImageFont
import math,random,struct
palette=['080e21','111d37','223752','334969','465779','645773','845c70','a36c70','cc846e','efab79','ffd397','fff0bb','24394b','365062','45657a','547a82','2c4c4a','3e6956','64916a','90b476','bcd485','131d32','253245','39484d','52615b','719076','e8efdc','73e3cd','38acac','e99777','de605c','ffdc74']
labels=['RIDGE RELAY','SOLO ARTILLERY','HOW TO PLAY','LEFT RIGHT AIMS THE GUN','UP DOWN SETS THE POWER','L R PICKS A WEAPON','A FIRES THE SHELL','8 ROUNDS  WIND MATTERS','A OR START PLAYS','L R  LEVEL','SCOUT','RANGER','ACE','RIGHT  SONG','SOUND','BEST','YOU','CPU','ANGLE','POWER','SHELL','QUAKE','SKIPPER','TRIDENT','BORER','EARTHWORK','HEATSEEKER','NAPALM','CPU AIMING','IN FLIGHT','POINTS','NEAR MISS','PAUSED','START RESUMES PLAY','SELECT TOGGLES SOUND','A OR START','RANGE WON','CPU WINS','DRAW GAME','WEAPON SHOP','L R CYCLES THE GUNS','A ADDS THE GUN','A STARTS THE BATTLE','YOUR LOADOUT','OPEN','WIND','MUSIC ON','MUSIC OFF','SUNSET','NIGHT','SMALL CRATER','WIDE BLAST','BOUNCES ONCE','THREE CRATERS','DIGS THEN BLOWS','BUILDS A HILL','HOMES TOWARD FOE','BIG BURN CRATER','ARROWS AIM  LR GUN  A FIRE','RND','PLAY AGAIN']
def assets():
    b=bytearray(0x18000)
    def put(offset,data):b[offset:offset+len(data)]=data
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
        put(0x700+i*32,s.encode()+b'\0')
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
    return b[:0xb800]
