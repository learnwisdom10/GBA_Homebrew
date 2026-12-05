"""Original indexed artwork and two-part score for Ridge Relay."""
from PIL import Image,ImageDraw,ImageFont
import math,random,struct
palette=['080e21','111d37','223752','334969','465779','645773','845c70','a36c70','cc846e','efab79','ffd397','fff0bb','24394b','365062','45657a','547a82','2c4c4a','3e6956','64916a','90b476','bcd485','131d32','253245','39484d','52615b','719076','e8efdc','73e3cd','38acac','e99777','de605c','ffdc74']
labels=['RIDGE RELAY','SOLO ARTILLERY','HOW TO PLAY','LEFT RIGHT AIMS THE GUN','UP DOWN SETS THE POWER','L R PICKS A WEAPON','A FIRES THE SHELL','10 SHOTS  WIND MATTERS','A OR START  MODES','L R  LEVEL','SCOUT','RANGER','ACE','RIGHT  SONG','SOUND','BEST','YOU','CPU','ANGLE','POWER','SHELL','QUAKE','SKIPPER','TRIDENT','BORER','EARTHWORK','HEATSEEKER','NAPALM','CPU AIMING','IN FLIGHT','POINTS','NEAR MISS','PAUSED','START RESUMES PLAY','SELECT TOGGLES SOUND','A OR START','RANGE WON','CPU WINS','DRAW GAME','WEAPON SHOP','ARROWS PICK A GUN','A ADDS THE GUN','A STARTS THE BATTLE','YOUR LOADOUT','OPEN','WIND','MUSIC ON','MUSIC OFF','SUNSET','NIGHT','SMALL CRATER','WIDE BLAST','BOUNCES ONCE','THREE CRATERS','DIGS THEN BLOWS','BUILDS A HILL','HOMES TOWARD FOE','BIG BURN CRATER','B MOVE  LR GUN  A FIRE','RND','PLAY AGAIN','PICK MODE','A ONE PLAYER','B TWO PLAYERS','B TARGET PRACTICE','ALL GUNS OPEN','HOTSEAT TURNS','NO LINK PLAY','START GOES BACK','P2 SHOP','SINGLE SHOT','BIG SHOT','3 SHOT','5 SHOT','JACKHAMMER','HEATSEEKER','TRACER','PILE DRIVER','DIRT MOVER','CRAZY IVAN','SPIDER','SNIPER','MAGIC WALL','DIRT SLINGER','ZAPPER','NAPALM','HAIL STORM','GROUND HOG','WORM','HOMING WORM','SKIPPER','CHAIN REACT','PINEAPPLE','FIRECRACKER','HOMING MISS','DIRTBALL','TOMMY GUN','MTN MOVER','SCATTER','CRUISER','SUPER STAR','EARTH MOVER','ISLAND','BOUNCY DIRT','SMALL CRATER','WIDE HEAVY BLAST','THREE SHELLS','FIVE SHELLS','DRILLS DOWN','CURVES TOWARD FOE','THREE TRACERS','DIGS THEN BLOWS','DROPS A DIRT PILE','SPLITS IN THE AIR','BLASTS ALONG GROUND','TINY HIT BIG SCORE','BUILDS A WALL','THROWS DIRT CLUMPS','BLASTS IN A LINE','WIDE BURN CRATER','FIVE SMALL STONES','FLIES THEN BURROWS','TUNNELS SIDEWAYS','TUNNEL SEEKS FOE','BOUNCES ONCE','EXTRA LINKED BLASTS','SPLITS ON IMPACT','POPS INTO SPARKS','STRONG HOMING','BIG DIRT CLUMP','FIVE FAST SHOTS','HUGE DIRT MOUND','BREAKS ON IMPACT','FLIES LOW AND LONG','SPLITS IN TWO','WIDER DIRT MOUND','BUILDS AN ISLAND','DIRT THAT BOUNCES','P2','P2 WINS']
# behavior, radius, count, homing, dig, build, color, score bonus
# Behaviors follow the Amankumar321/pocket-tanks standard pack plus four extra guns.
guns=[
(0,12,1,0,0,0,26,0),(0,18,1,0,0,0,29,4),(1,10,3,0,0,0,27,0),(1,8,5,0,0,0,27,0),
(2,8,4,0,5,0,31,0),(3,12,1,1,0,0,26,2),(1,6,3,0,0,0,31,0),(4,16,1,0,8,0,25,2),
(5,16,1,0,0,1,22,0),(6,11,3,0,0,0,29,0),(7,10,3,0,0,0,25,0),(8,5,1,0,0,0,26,12),
(9,14,1,0,0,2,14,0),(10,8,3,0,0,1,22,0),(11,8,4,0,0,0,31,0),(12,16,1,0,0,0,29,2),
(13,6,5,0,0,0,26,0),(14,12,1,0,6,0,23,0),(15,10,1,0,8,0,25,0),(16,11,1,2,8,0,27,2),
(17,12,1,0,0,0,26,0),(18,12,3,0,0,0,29,2),(19,10,4,0,0,0,31,0),(20,7,5,0,0,0,31,0),
(21,13,1,2,0,0,29,4),(22,14,1,0,0,1,22,0),(23,6,5,0,0,0,25,0),(24,22,1,0,0,1,23,0),
(19,8,5,0,0,0,29,0),(25,14,1,0,0,0,27,0),(26,12,2,0,0,0,31,2),(24,20,1,0,0,1,22,0),
(27,18,1,0,0,1,17,0),(28,12,1,0,0,1,22,0)]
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
    if len(raw)!=34*8:raise SystemExit('gun table')
    put(0xB800,raw)
    # Standard-pack weapon icons (21x21) and the title wordmark.
    # Near-black is index 0 so it drops out. Other colors live at palette 32+.
    import os
    from PIL import Image as PILImage
    icon_names=['Single_Shot','Big_Shot','3_Shot','5_Shot','Jackhammer','Heatseeker','Tracer','Pile_Driver','Dirt_Mover','Crazy_Ivan','Spider','Sniper_Rifle','Magic_Wall','Dirt_Slinger','Zapper','Napalm','Hail_Storm','Ground_Hog','Worm','Homing_Worm','Skipper','Chain_Reaction','Pineapple','Firecracker','Homing_Missile','Dirtball','Tommy_Gun','Mountain_Mover','Scatter_Shot','Cruiser']
    icon_root='/tmp/pocket-tanks/client/public/assets/images/logos/standard'
    def is_bg(rgb):
        return rgb[0]<16 and rgb[1]<16 and rgb[2]<16
    icons=[]
    samples=[]
    for name in icon_names:
        im=PILImage.open(os.path.join(icon_root,name+'.webp')).convert('RGB')
        if im.size!=(21,21):im=im.resize((21,21), PILImage.NEAREST)
        icons.append(im)
        for p in im.getdata():
            if not is_bg(p):samples.append(p)
    logo=PILImage.open('/tmp/pocket-tanks/client/public/assets/images/logo.png').convert('RGB')
    px=logo.load();w0,h0=logo.size
    x0,y0,x1,y1=w0,h0,0,0
    for yy in range(h0):
        for xx in range(w0):
            if not is_bg(px[xx,yy]):
                if xx<x0:x0=xx
                if yy<y0:y0=yy
                if xx>x1:x1=xx
                if yy>y1:y1=yy
    logo=logo.crop((x0,y0,x1+1,y1+1)).resize((160,40), PILImage.LANCZOS)
    for p in logo.getdata():
        if not is_bg(p):samples.append(p)
    sw=128
    sh=(len(samples)+sw-1)//sw
    sheet=PILImage.new('RGB',(sw,sh))
    sheet.putdata(samples+[(0,0,0)]*(sw*sh-len(samples)))
    reduced=sheet.quantize(colors=192, method=PILImage.FASTOCTREE).convert('RGB')
    used=[]
    seen=set()
    for p in reduced.getdata():
        if p not in seen and not is_bg(p):
            seen.add(p); used.append(p)
        if len(used)==192:break
    def classify(rgb):
        if is_bg(rgb):return 0
        r,g,b=rgb
        best=0; bd=1<<30
        for i,c in enumerate(used):
            d=(r-c[0])*(r-c[0])+(g-c[1])*(g-c[1])+(b-c[2])*(b-c[2])
            if d<bd:
                bd=d; best=i
                if d==0:break
        return 32+best
    icon_bytes=bytearray()
    for im in icons:
        for p in im.getdata():icon_bytes.append(classify(p))
    logo_bytes=bytearray(classify(p) for p in logo.getdata())
    put(0x30000,icon_bytes)
    put(0x30000+len(icon_bytes),logo_bytes)
    pal=bytearray(512)
    for i,c in enumerate(palette):
        pal[i*2:i*2+2]=struct.pack('<H',(int(c[:2],16)>>3)|((int(c[2:4],16)>>3)<<5)|((int(c[4:],16)>>3)<<10))
    for i,c in enumerate(used):
        pal[(32+i)*2:(32+i)*2+2]=struct.pack('<H',(c[0]>>3)|((c[1]>>3)<<5)|((c[2]>>3)<<10))
    put(0x2F000,pal)
    # Pocket Tanks weapon samples, 8192 Hz signed 8-bit, played by DMA on FIFO A.
    import os,wave,subprocess
    root='/tmp/pocket-tanks/client/public/assets/sounds/others'
    clips=[
        ('launch.mp3',0.42),('expshort.wav',0.55),('expmedium.wav',0.72),('explong.wav',0.85),
        ('exphuge.wav',0.90),('firecracker.wav',0.70),('napalm.wav',0.80),('homingmissile.wav',0.33),
        ('laser1.wav',0.17),('magicbeans_grow.wav',0.70),('rocks_1.wav',0.48),('rubberbullet.wav',0.31),
        ('rocket.wav',0.48),('bigpop.wav',0.42),('tick.wav',0.02),('hailstorm.wav',0.60),
        ('rungun.wav',0.48),('clusterbombs_exp.wav',0.46)]
    def s16_from(path,seconds):
        if path.endswith('.mp3'):
            raw=subprocess.check_output(['ffmpeg','-v','error','-i',path,'-ac','1','-ar','8192','-f','s16le','-acodec','pcm_s16le','pipe:1'])
            n=min(len(raw)//2,int(seconds*8192))
            return list(struct.unpack('<'+'h'*n, raw[:n*2]))
        w=wave.open(path)
        ch=w.getnchannels(); sw=w.getsampwidth(); rate=w.getframerate()
        frames=w.readframes(w.getnframes()); w.close()
        vals=[]
        step=sw*ch
        for i in range(0,len(frames)-step+1,step):
            if sw==1:v=(frames[i]-128)<<8
            else:v=struct.unpack_from('<h',frames,i)[0]
            vals.append(v)
        if not vals:return []
        out_n=max(1,len(vals)*8192//rate)
        out_n=min(out_n,int(seconds*8192))
        picked=[]
        for i in range(out_n):
            picked.append(vals[i*rate//8192])
        return picked
    blob=bytearray(); entries=[]; cursor=0xE000+len(clips)*8
    if cursor&3:cursor=(cursor+3)&~3
    for name,seconds in clips:
        vals=s16_from(os.path.join(root,name),seconds)
        peak=max(1,max(abs(v) for v in vals)) if vals else 1
        pcm=bytearray()
        for v in vals:
            s=(v*120)//peak
            if s>127:s=127
            if s<-128:s=-128
            pcm.append(s&255)
        while len(pcm)&3:pcm.append(0)
        entries.append((cursor,len(pcm)))
        blob+=pcm+bytes(2048)
        cursor+=len(pcm)+2048
    table=b''.join(struct.pack('<II',off,ln) for off,ln in entries)
    put(0xE000,table)
    put(0xE000+len(table),blob)
    return bytes(b)
