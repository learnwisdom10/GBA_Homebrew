# Fixed-point simulation, native-resolution indexed graphics and PSG music.
# Memory-efficient advanced particles + weapon-specific polish.
# Features: Weapon Shop, Wind, Heatseeker, Napalm, score popups, screen flash,
# aim ghost, particle variety, SRAM high scores, two music tracks, difficulty levels.
IO=67108864
ART=0x08014000
FRAME=33554432
LAND=33592832
S=33632000
SRAM=234881024
L_RIDGE=0
L_SOLO=1
L_HOWTO=2
L_AIMHELP=3
L_POWERHELP=4
L_GUNHELP=5
L_FIREHELP=6
L_ROUNDS=7
L_STARTPLAY=8
L_LRLEVEL=9
L_SCOUT=10
L_CPUAIM=28
L_FLIGHT=29
L_POINTS=30
L_MISS=31
L_PAUSED=32
L_RESUME=33
L_MUSHELP=34
L_REMATCH=35
L_RANGEWON=36
L_CPUWINS=37
L_DRAW=38
L_SHOP=39
L_SHOPHINT1=40
L_SHOPHINT2=41
L_SHOPGO=42
L_LOADOUT=43
L_OPEN=44
L_WIND=45
L_MUSON=46
L_MUSOFF=47
L_SUNSET=48
L_DESC=50
L_PLAYHINT=58
L_RND=59
L_AGAIN=60
L_PICK=61
L_ONE=62
L_TWO=63
L_PRAC=64
L_ALLGUNS=65
L_HOTSEAT=66
L_NOLINK=67
L_BACK=68
L_P2SHOP=69
L_WNAME=70
L_WDESC=104
L_P2=138
L_P2WINS=139
NW=35
SHOT_COUNT=24
MUZZLE_REACH=18
TANK_ART=0xA0000
L_HANDOFF=146
L_PRESSA=147
L_BURIED=148
L_DIGS=149
L_STALE=150
L_ATPOWER=151
L_RANGE=152
L_STAKE=153
L_NICE=154
L_TWOP=155
# Shot records and the cached terrain/tank frame occupy disjoint EWRAM.
CACHE=33710080
L_YOU=16
L_CPU=17
L_ANGLE=18
L_POWER=19
L_SHELL=20
L_RIGHTSONG=13
L_BEST=15
L_SOUND=14
L_BEST=15
# Slots 700..891 store the five Tracer paths, including the fifth path at 860.
FLOATERS=900
CLOSEST=924
OFFSET=925
HIT_X=926
HIT_Y=927
EXIT_X=928
PENDING_BEST=929
RIDGE=930
LAST_CUE=931
CUE_GATE=932
TRACE_ANGLE=933
TRACE_POWER=934
TRACE_LABEL_X=936
TRACE_LABEL_Y=941
CPU_SLOT=946
CPU_CANDIDATE=947
CPU_RAY=948
CPU_TOTAL=949
CPU_TRIAL_A=950
CPU_TRIAL_P=951
CPU_WEAPON_BEST=952
CPU_WEAPON_A=953
CPU_WEAPON_P=954
CPU_REFINE_A=955
CPU_REFINE_P=956
CPU_BEST=957
CPU_COVER=958
CPU_BEARING=959
CPU_LAST_A=960
CPU_LAST_P=961
ROLE_BASE=200
L_OFF=240
L_SHORT=241
L_LONG=242
L_LINE=243
L_SELF=244
L_MARKS=245
L_CUT=246
L_LAID=247
L_DUG=248
L_P1=249
L_PRACTICE=250
L_RIDGES=251
L_TITLEBACK=256
L_HITS=257
L_TRIES=258
L_DRAFT=259
L_SONG=260
L_LETTER=261
L_EDIT=262
L_CLEAR=263
L_RANGEOVER=264
L_SCORE=265
L_PRACOVER=266
L_RANGEAIM=267
L_RANGEFIRE=268
L_MODEHINT=269
L_P1WINS=273
L_QUIT=274
L_PAUSEHELP=275
def get(i):
    return rw(S+(i<<2))
def setv(i,v):
    ww(S+(i<<2),v)
def clamp(v,lo,hi):
    if v<lo:return lo
    if v>hi:return hi
    return v
def absolute(x):
    if x<0:return -x
    return x
def rand():
    x=(get(31)*1664525+1013904223)&2147483647
    setv(31,x)
    return x>>12
def dma(src,dst,words):
    ww(IO+212,src)
    ww(IO+216,dst)
    ww(IO+220,2147483648+67108864+words)
def px(x,y,c):
    if (x>=0)&(x<240)&(y>=0)&(y<160):wb(FRAME+y*240+x,c)
def rect(x,y,w,h,c):
    if (x>=0)&(y>=0)&(x+w<=240)&(y+h<=160):
        row=FRAME+y*240+x
        pack=c*16843009
        j=0
        while j<h:
            addr=row
            end=addr+w
            while ((addr&3)!=0)&(addr<end):
                wb(addr,c)
                addr=addr+1
            while addr+4<=end:
                ww(addr,pack)
                addr=addr+4
            while addr<end:
                wb(addr,c)
                addr=addr+1
            row=row+240
            j=j+1
        return 0
    j=0
    while j<h:
        i=0
        while i<w:
            px(x+i,y+j,c)
            i=i+1
        j=j+1
def glyph(x,y,ch,c,z):
    j=0
    while j<7:
        mask=rb(ART+512+ch*8+j)
        i=0
        while i<5:
            if mask&(16>>i):
                if z==1:px(x+i,y+j,c)
                else:rect(x+(i<<1),y+(j<<1),2,2,c)
            i=i+1
        j=j+1
def label(x,y,idx,c,z):
    p=ART+49152+idx*32
    if idx>=ROLE_BASE:p=ART+720896+(idx-ROLE_BASE)*32
    while rb(p):
        glyph(x,y,rb(p),c,z)
        x=x+6*z
        p=p+1
def number(x,y,v,c):
    if v<0:
        glyph(x,y,45,c,1)
        x=x+6
        v=-v
    shown=0
    if v>=100:
        h=divide(v,100)
        if h>9:h=9
        glyph(x,y,48+h,c,1)
        x=x+6
        v=v-h*100
        shown=1
    t=0
    while v>=10:
        t=t+1
        v=v-10
    if (t>0)|shown:
        glyph(x,y,48+t,c,1)
        x=x+6
    glyph(x,y,48+v,c,1)
def sine(a):
    sign=1
    if a<0:
        sign=-1
        a=-a
    if a>90:a=180-a
    return sign*rb(ART+256+a)
def tx(who):
    if who==0:return get(56)
    return get(57)
def wbyte(w,f):
    return rb(ART+47104+w*8+f)
def ground(x,y):
    if (x<0)|(x>=240)|(y<20)|(y>=160):return 0
    c=rb(LAND+y*240+x)
    if c==15:return 0
    if c>=16:return 1
    return 0
def floorat(x):
    y=20
    while (y<159)&(ground(x,y)==0):y=y+1
    return y
def dirt(x,y):
    c=22
    if ((y+(x>>4))&15)<3:c=23
    if ((x*13+y*27+(x^y)*3)&31)<4:c=23
    if ((x*11+y*17)&63)==3:c=24
    return c
def terrain():
    dma(ART+4096,LAND,9600)
    profile=rand()&3
    setv(RIDGE,profile)
    pad=26+(rand()&15)
    setv(56,pad)
    setv(57,239-pad)
    h=114
    dest=114
    x=0
    while x<240:
        if (x&15)==0:dest=99+(rand()&31)
        if h<dest:h=h+1
        elif h>dest:h=h-1
        center=clamp(72-absolute(x-120),0,72)
        height=h
        if profile==1:height=h-(center>>1)
        elif profile==2:height=h+(center>>2)
        elif profile==3:
            shoulder=clamp(36-absolute(absolute(x-120)-45),0,36)
            height=h-(shoulder>>1)
        # Level both starting pads, tapering into the surrounding slope.
        edge=x
        if x>=120:edge=239-x
        blend=clamp(absolute(edge-pad)-9,0,16)
        height=114+(((height-114)*blend)>>4)
        y=height
        while y<160:
            c=dirt(x,y)
            if y<height+3:c=17
            if y==height:c=19
            wb(LAND+y*240+x,c)
            y=y+1
        x=x+1
def icon(x,y,id):
    if (id<0)|(id>=NW):return 0
    base=ART+196608+id*441
    j=0
    while j<21:
        i=0
        row=base+j*21
        while i<21:
            c=rb(row+i)
            if c:px(x+i,y+j,c)
            i=i+1
        j=j+1
# Draft cards 512..531, owners 532..551, ten weapon slots per tank 552..571.
DECK=512
OWNERS=532
HAND=552
PICKS=572
MOVES=573
def random_below(n):
    v=rand()&63
    while v>=n:v=rand()&63
    return v
def setup_draft():
    i=0
    while i<NW:
        setv(580+i,i)
        i=i+1
    i=0
    while i<20:
        j=i+random_below(NW-i)
        setv(DECK+i,get(580+j))
        setv(580+j,get(580+i))
        setv(OWNERS+i,0)
        setv(HAND+i,-1)
        i=i+1
    setv(PICKS,0)
    setv(33,0)
def pick_pair(card):
    n=get(PICKS)
    setv(HAND+n,get(DECK+card))
    setv(OWNERS+card,1)
    cpu=random_below(20)
    while get(OWNERS+cpu):cpu=random_below(20)
    setv(HAND+10+n,get(DECK+cpu))
    setv(OWNERS+cpu,2)
    setv(PICKS,n+1)
def available_slot(side,slot,direction):
    base=HAND+10*side
    i=0
    while i<10:
        slot=slot+direction
        if slot<0:slot=9
        if slot>9:slot=0
        if get(base+slot)>=0:return slot
        i=i+1
    return 0
def blit(addr,w,h,x,y,flip):
    j=0
    while j<h:
        i=0
        while i<w:
            c=rb(addr+j*w+i)
            xx=i
            if flip:xx=w-1-i
            if c:px(x+xx,y+j,c)
            i=i+1
        j=j+1
def tank(who,angle):
    x=tx(who)
    y=get(68+who)-9
    blit(ART+TANK_ART+who*448,28,16,x-14,y-6,who)
    tip_x=((x<<8)+barrel_dx(who,angle))>>8
    tip_y=((y<<8)-barrel_rise(angle))>>8
    # The second stroke shades the edge of the same barrel.
    edge_x=0
    edge_y=1
    if absolute(tip_x-x)<absolute(tip_y-y):
        edge_x=1-2*who
        edge_y=0
    plot_line(x+edge_x,y+edge_y,tip_x+edge_x,tip_y+edge_y,25)
    plot_line(x,y,tip_x,tip_y,26)
def music():
    if get(28)==0:return 0
    tick=get(29)
    if tick==0:
        pos=get(30)
        base=45056
        if get(39):base=46080
        addr=ART+base+pos*4
        a=rh(addr)
        b=rh(addr+2)
        if a:
            env=25216
            if get(59)>0:env=0x3280
            wh(IO+98,env)
            wh(IO+100,32768+a)
        if b:
            env=29504
            if get(59)>0:env=0x4340
            wh(IO+104,env)
            wh(IO+108,32768+b)
        setv(30,(pos+1)&63)
    tick=tick+1
    if tick==15:tick=0
    setv(29,tick)
def noise(big):
    wh(IO+120,0x8140)
    if big:wh(IO+124,0x8045)
    else:wh(IO+124,0x8023)
def stopsfx():
    wh(IO+198,0)
    wh(IO+258,0)
    wh(IO+130,2)
    setv(59,0)
def sfx(id):
    if (id==get(LAST_CUE))&(get(CUE_GATE)>0):return 0
    setv(LAST_CUE,id)
    setv(CUE_GATE,5)
    wh(IO+198,0)
    rec=ART+57344+(id<<3)
    off=rw(rec)
    length=rw(rec+4)
    if length<=0:return 0
    ww(IO+188,ART+off)
    ww(IO+192,67109024)
    wh(IO+196,0)
    wh(IO+256,63488)
    wh(IO+258,0)
    wh(IO+130,2821)
    wh(IO+132,128)
    wh(IO+198,46656)
    wh(IO+258,128)
    setv(59,divide(length*60,8192)+1)
def sfx_tick():
    if get(CUE_GATE)>0:setv(CUE_GATE,get(CUE_GATE)-1)
    if get(59)<=0:return 0
    setv(59,get(59)-1)
    if get(59)==0:stopsfx()
def launch_sfx(w):
    sfx(w)
def hitsfx(w):
    sfx(NW+w)
def toggle_music():
    setv(28,1-get(28))
    # Route the two PSG music channels independently of Direct Sound A.
    wh(IO+128,0xcc77+(get(28)*0x3300))
def return_to_title():
    stopsfx()
    setv(CUE_GATE,0)
    setv(34,0)
    setv(35,0)
    setv(45,0)
    setv(0,0)
def load_high():
    s=rb(SRAM)
    if s==0xAA:return rb(SRAM+1)+(rb(SRAM+2)<<8)
    return 0
def load_letter(i):
    if rb(SRAM)!=0xAA:return 0
    c=rb(SRAM+3+i)
    if c>25:return 0
    return c
def save_high(sc):
    wb(SRAM,0xAA)
    wb(SRAM+1,sc&255)
    wb(SRAM+2,(sc>>8)&255)
    wb(SRAM+3,get(97)&255)
    wb(SRAM+4,get(98)&255)
    wb(SRAM+5,get(99)&255)
# Particle system: 12 particles starting at slot 140. Each uses 6 slots: x,y,vx,vy,life,color
def spawn_particles(x,y,n,kind):
    i=0
    while (i<12)&(n>0):
        base=140+(i*6)
        if get(base+4)<=0:
            setv(base,x<<8)
            setv(base+1,y<<8)
            speed=rb(ART+47616+get(54)*4+3)
            setv(base+2,((rand()&127)-64)*speed)
            setv(base+3,-((rand()&63)+20)*speed)
            setv(base+4,30+(rand()&15))
            c=kind
            if (rand()&3)==0:c=26
            setv(base+5,c)
            n=n-1
        i=i+1
def update_particles():
    i=0
    while i<12:
        base=140+(i*6)
        life=get(base+4)
        if life>0:
            if get(0)==1:setv(75,1)
            vx=get(base+2)
            vy=get(base+3)
            setv(base,get(base)+vx)
            setv(base+1,get(base+1)+vy)
            setv(base+3,vy+8)
            setv(base+4,life-1)
            iy=get(base+1)>>8
            if (vy>0)&ground(get(base)>>8,iy):
                setv(base+3,-(vy>>1))
                setv(base+1,(iy-1)<<8)
        i=i+1
def draw_particles():
    i=0
    while i<12:
        base=140+(i*6)
        life=get(base+4)
        if life>0:
            ix=get(base)>>8
            iy=get(base+1)>>8
            c=get(base+5)
            if life<10:c=25
            px(ix,iy,c)
            if (life&1)==0:px(ix+1,iy,c)
        i=i+1
def newgame():
    live=get(31)
    if get(93):setv(31,get(96))
    else:setv(96,live)
    terrain()
    setv(68,floorat(tx(0)))
    setv(69,floorat(tx(1)))
    wind=(rand()&31)-15
    if get(52)==3:wind=(rand()&15)-7
    setv(32,wind)
    if get(93):setv(31,(live+1013904223)&2147483647)
    setv(93,0)
    if (get(52)==2)|(get(52)==3):setv(0,1)
    else:setv(0,7)
    setv(1,0)
    setv(2,1)
    setv(3,0)
    setv(4,0)
    setv(5,45)
    setv(6,72)
    setv(7,0)
    setv(8,50)
    setv(9,70)
    setv(10,0)
    setv(18,0)
    setv(22,0)
    setv(24,-1)
    setv(25,0)
    setv(26,0)
    setv(33,0)
    setv(34,0)
    setv(35,0)
    setv(36,0)
    setv(37,0)
    setv(38,0)
    setv(44,0)
    setv(53,0)
    setv(54,0)
    clear_floaters()
    setv(TRACE_ANGLE,-1)
    setv(103,0)
    setv(64,0)
    setv(74,0)
    setv(79,0)
    setv(80,0)
    setv(81,0)
    setv(91,0)
    setv(92,0)
    setv(102,0)
    setv(110,0)
    setv(129,0)
    setv(MOVES,4)
    setv(MOVES+1,4)
    if get(52)==3:
        setv(7,6)
        setv(5,50)
        setv(6,70)
        setv(84,110+(rand()&79))
        setv(85,0)
        setv(86,0)
        setv(87,0)
    if (get(52)==0)|(get(52)==1):setup_draft()
    i=0
    while i<12:
        setv(140+(i*6)+4,0)
        i=i+1
    i=0
    while i<SHOT_COUNT:
        setv(sbase(i)+5,0)
        i=i+1
def barrel_dx(who,angle):
    return (1-2*who)*sine(90-angle)*MUZZLE_REACH
def barrel_rise(angle):
    return sine(angle)*MUZZLE_REACH
def launch(who,a,p):
    sign=1-2*who
    setv(11,(tx(who)<<8)+barrel_dx(who,a))
    setv(12,((get(68+who)-7)<<8)-barrel_rise(a))
    setv(13,sign*((sine(90-a)*p)>>3))
    setv(14,-((sine(a)*p)>>3))
    setv(15,0)
    setv(16,0)
def sniper_step(who):
    # Sweep a straight segment a pixel at a time, including thin dirt walls.
    oldx=get(11)
    oldy=get(12)
    vx=get(13)
    vy=get(14)
    target=tx(1-who)
    height=get(69-who)-4
    k=1
    if get(15)==1:k=0
    # At maximum power, each of the 16 substeps advances less than one pixel.
    while k<=16:
        x=oldx+((vx*k)>>4)
        y=oldy+((vy*k)>>4)
        ix=x>>8
        iy=y>>8
        setv(11,x)
        setv(12,y)
        if (ix<0)|(ix>=240)|(iy>=160)|(iy<0):return 2
        if ground(ix,iy):return 1
        if (absolute(ix-target)<8)&(absolute(iy-height)<6):
            setv(16,1)
            return 1
        k=k+1
    return 0
def advance(who,weapon):
    if weapon==11:
        setv(15,get(15)+1)
        return sniper_step(who)
    # Simulation scratch is private to a launch/preview. Only step_shot edits land.
    vx=get(13)
    vy=get(14)
    oldx=get(11)
    oldy=get(12)
    x=oldx+vx
    y=oldy+vy
    ix=x>>8
    iy=y>>8
    beh=wbyte(weapon,0)
    phase=get(16)
    enemy=tx(1-who)
    target=get(68+1-who)-4
    dx=enemy-ix
    dy=target-iy
    age=get(15)+1
    setv(15,age)
    setv(11,x)
    setv(12,y)
    if (ix<0)|(ix>=240)|(age>360):return 2
    if iy>=159:
        setv(12,158<<8)
        return 1
    pellet=(weapon==16)&(get(73)!=0)
    build=(beh==9)|(beh==10)|(beh==22)|(beh==28)
    if (pellet==0)&(build==0):
        if (absolute(dx)<8)&(absolute(dy)<6):return 1
        if (age>6)&(absolute(ix-tx(who))<8)&(absolute(iy-get(68+who)+4)<6):return 1
    elif pellet&(age>100):return 2
    if (beh==25)&(phase>0):
        setv(12,(floorat(ix)-2)<<8)
        setv(16,phase+1)
        if phase>=110:return 1
        return 0
    if ((beh>=14)&(beh<=16))|(beh==29):
        if phase>0:
            if (phase>3)&(ground(ix,iy)==0):return 1
            if beh==15:setv(14,clamp(vy-12,-420,540))
            if beh==16:
                if (absolute(dx)<=3)|(phase>=200):
                    setv(13,0)
                    setv(14,-420)
                    setv(16,200)
                else:setv(14,clamp(dy*6+92,-160,230))
            setv(16,get(16)+1)
            if (beh==29)&(phase>=32):return 1
            return 0
    wind=get(32)
    drift=(absolute(wind)+1)>>1
    if wind<0:drift=-drift
    setv(13,vx+drift)
    setv(14,vy+34)
    if (weapon==10)&get(73):
        setv(13,vx+(vx>>6)+drift)
        setv(14,vy+(vy>>6))
    if (beh==3)&(dx*dx+dy*dy<38*38):
        setv(13,vx+drift+clamp(dx*32-vx,-120,120))
        setv(14,vy+clamp(dy*32-vy,-120,120))
    if beh==21:
        if (dy>0)&(dy<105)&((absolute(dx)<3)|((enemy-(oldx>>8))*dx<=0)):
            setv(16,1)
        if get(16):
            setv(13,0)
            setv(14,clamp(absolute(vy)+45,520,1400))
    # Sample the segment so a fast shell cannot pass through a thin pink coat.
    steps=4
    k=1
    while k<=steps:
        ix=(oldx+((vx*k)>>2))>>8
        iy=(oldy+((vy*k)>>2))>>8
        if ground(ix,iy):
            setv(11,ix<<8)
            setv(12,iy<<8)
            pink=rb(LAND+iy*240+ix)==253
            if (pink&(get(72)<3))|((beh==17)&(phase<4))|pellet:
                if pink:setv(72,get(72)+1)
                else:setv(16,phase+1)
                if (ground(oldx>>8,iy)==0)&ground(ix,oldy>>8):
                    setv(13,-((vx*3)>>2))
                    setv(14,(vy*3)>>2)
                    setv(11,oldx)
                    setv(12,oldy)
                    return 0
                slope=clamp(floorat(clamp(ix+2,0,239))-floorat(clamp(ix-2,0,239)),-4,4)
                normal=divide(2*(vy*4-vx*slope),16+slope*slope)
                setv(13,((vx+normal*slope)*3)>>2)
                setv(14,clamp(((vy-normal*4)*3)>>2,-1200,-180))
                setv(12,(iy-2)<<8)
                return 0
            if ((beh>=14)&(beh<=16))|(beh==29):
                setv(16,1)
                setv(13,clamp(vx,-620,620))
                setv(14,clamp(vy,52,410))
                if beh==16:
                    speed=360
                    if dx<0:speed=-360
                    setv(13,speed)
                return 0
            if beh==25:
                setv(16,1)
                speed=270
                if vx<0:speed=-270
                setv(13,speed)
                setv(14,0)
                return 0
            return 1
        k=k+1
    return 0
def divide(n,d):
    # Positive small denominators, signed numerator; avoids ARM runtime helpers.
    if n<0:return -divide(-n,d)
    q=0
    bit=1
    while d+d<=n:
        d=d+d
        bit=bit+bit
    while bit>0:
        if n>=d:
            n=n-d
            q=q+bit
        d=d>>1
        bit=bit>>1
    return q
def blast(x,y,r,build):
    last=clamp(y+r,20,159)
    left=clamp(x-r,0,239)
    right=clamp(x+r,0,239)
    j=clamp(y-r,20,159)
    while j<=last:
        i=left
        while i<=right:
            if (i-x)*(i-x)+(j-y)*(j-y)<=r*r:
                addr=j*240+i
                if build==3:wb(LAND+addr,253)
                elif build:wb(LAND+addr,dirt(i,j))
                else:
                    wb(LAND+addr,rb(ART+4096+addr))
                    if (j<159)&ground(i,j+1):
                        if rb(LAND+addr+240)!=253:wb(LAND+addr+240,24)
            i=i+1
        j=j+1
def clear_floaters():
    i=0
    while i<6:
        setv(FLOATERS+i*4+3,0)
        i=i+1
def spawn_floater(x,y,pts):
    if pts==0:return 0
    slot=0
    i=0
    x=clamp(x-6,2,200)
    while i<6:
        base=FLOATERS+i*4
        if get(base+3)<=0:slot=i
        elif (get(base)==x)&(get(base+3)>28):
            pts=pts+get(base+2)
            slot=i
            i=6
        i=i+1
    setv(FLOATERS+slot*4,x)
    setv(FLOATERS+slot*4+1,clamp(y,18,130))
    setv(FLOATERS+slot*4+2,pts)
    setv(FLOATERS+slot*4+3,52)
    return 1
def tick_floaters():
    i=0
    while i<6:
        life=get(FLOATERS+i*4+3)
        if life>0:
            setv(FLOATERS+i*4+3,life-1)
            if (life&1)==0:
                y=get(FLOATERS+i*4+1)
                if y>10:setv(FLOATERS+i*4+1,y-1)
            setv(75,1)
        i=i+1
def draw_score(x,y,v,c):
    if v<0:
        glyph(x,y,45,c,1)
        x=x+6
        v=-v
    if v>=100:
        h=divide(v,100)
        if h>9:h=9
        glyph(x,y,48+h,c,1)
        x=x+6
        v=v-h*100
        glyph(x,y,48+divide(v,10),c,1)
        x=x+6
        glyph(x,y,48+(v-divide(v,10)*10),c,1)
        return 0
    if v>=10:
        glyph(x,y,48+divide(v,10),c,1)
        x=x+6
        v=v-divide(v,10)*10
    glyph(x,y,48+v,c,1)
def draw_floaters():
    i=0
    while i<6:
        life=get(FLOATERS+i*4+3)
        if life>0:
            v=get(FLOATERS+i*4+2)
            c=26
            if v<0:c=30
            x=get(FLOATERS+i*4)
            y=get(FLOATERS+i*4+1)
            draw_score(x,y,v,c)
            rise=(52-life)>>1
            ax=x+6
            ay=y+rise+9
            px(ax-2,ay-2,27)
            px(ax+2,ay-2,27)
            px(ax-1,ay-1,27)
            px(ax+1,ay-1,27)
            px(ax,ay,27)
        i=i+1
def hit_value(dx,dy,w,r):
    dx=absolute(dx)
    dy=absolute(dy)
    peak=wbyte(w,7)
    if (dx<10)&(dy<8):return peak
    if w==11:return 0
    reach=r+6
    d2=dx*dx+dy*dy
    if (d2<reach*reach)&(d2<1024):
        return peak-divide(peak*rb(ART+48000+d2),reach)
    return 0
def addpts(x,y,w,r):
    peak=wbyte(w,7)
    if peak==0:return 0
    side=0
    total=0
    while side<2:
        pts=hit_value(x-tx(side),y-(get(68+side)-6),w,r)
        if pts>0:
            if side==get(1):pts=-pts
            total=total+pts
            spawn_floater(tx(side),get(68+side)-22,pts)
            if absolute(pts)>=18:setv(94,3)
        side=side+1
    if total!=0:
        setv(22,get(22)+total)
        setv(3+get(1),get(3+get(1))+total)
    return total
def pillar(x,y,h):
    j=0
    while j<h:
        i=-4
        while i<=4:
            xx=x+i
            yy=y-j
            if (xx>=0)&(xx<240)&(yy>=20)&(yy<160):wb(LAND+yy*240+xx,dirt(xx,yy))
            i=i+1
        j=j+1
def wedge(who):
    a=get(5+who*3)
    sign=1
    if who:sign=-1
    x=tx(who)
    y=floorat(x)-6
    i=0
    while i<35:
        half=3+(i>>3)
        cx=x+sign*((sine(90-a)*i)>>7)
        cy=y-((sine(a)*i)>>7)
        j=-half
        while j<=half:
            xx=cx+((sine(a)*j)>>7)
            yy=cy+sign*((sine(90-a)*j)>>7)
            if (xx>=0)&(xx<240)&(yy>=20)&(yy<160):wb(LAND+yy*240+xx,rb(ART+4096+yy*240+xx))
            j=j+1
        i=i+1
def note_contact(x,y):
    target=tx(1-get(1))
    height=get(69-get(1))-6
    if get(52)==3:
        target=get(84)
        height=floorat(target)
    dx=x-target
    dy=y-height
    distance=dx*dx+dy*dy
    if distance<get(CLOSEST):
        setv(CLOSEST,distance)
        setv(OFFSET,dx)
def contact(x,y,r):
    note_contact(x,y)
    setv(HIT_X,x)
    setv(HIT_Y,y)
    setv(55,r)
    setv(74,8)
    setv(24,x)
    setv(19,x)
    setv(20,y)
def impact(x,y,r,material):
    w=get(54)
    contact(x,y,r)
    if r>0:
        blast(x,y,r,material)
        addpts(x,y,w,r)
    setv(75,1)
    spawn_particles(x,y,clamp(3+(r>>1),3,12),wbyte(w,6))
    if r>=17:setv(34,3)
    hitsfx(w)
def settle():
    who=0
    while who<2:
        x=tx(who)
        y=get(68+who)
        k=0
        while (k<2)&(y<158)&(ground(x,y)==0):
            y=y+1
            k=k+1
        cover=0
        j=2
        while j<=8:
            if ground(x,y-j):cover=cover+1
            j=j+1
        if ground(x,y-1):
            if cover<3:y=y-1
        if y<22:y=22
        if y>158:y=158
        if y!=get(68+who):setv(75,1)
        setv(68+who,y)
        deep=0
        n=0
        j=2
        while j<=12:
            if ground(x,y-j):n=n+1
            j=j+1
        if n>=6:deep=1
        setv(80+who,deep)
        who=who+1
def wedge_at(x,y):
    sign=1
    if get(13)<0:sign=-1
    i=0
    while i<24:
        half=2+(i>>3)
        cx=x+sign*i
        cy=y+(i>>2)
        j=-half
        while j<=half:
            xx=cx
            yy=cy+j
            if (xx>=0)&(xx<240)&(yy>=20)&(yy<160):wb(LAND+yy*240+xx,rb(ART+4096+yy*240+xx))
            j=j+1
        i=i+1
    setv(75,1)
def dig_out(who):
    x=tx(who)
    y=get(68+who)-8
    blast(x,y,11,0)
    setv(75,1)
    setv(80+who,0)
def sequence(x,y,count):
    setv(64,count)
    setv(65,0)
    setv(66,x)
    setv(67,y)
    setv(76,0)
def effect_tick():
    w=get(54)
    x=get(66)
    y=get(67)
    k=get(76)
    delay=4
    if w==27:impact(x,y,wbyte(w,1),0)
    elif w==10:
        ray=k
        while ray<=20:
            angle=divide(ray*90,20)
            spawn(x<<8,y<<8,get(617)*sine(90-angle),sine(angle),0,1)
            ray=ray+3
        delay=9
    elif w==7:
        impact(x,y+rb(ART+47460+k)-4,rb(ART+47468+k),0)
    elif w==16:
        spawn(x<<8,(y-2)<<8,(rand()&511)-256,-180-(rand()&255),0,1)
        delay=5
    elif w==21:
        impact(x+((rand()&31)-16),y+((rand()&15)-8),8,0)
        delay=6
    elif w==23:
        impact(x-k*2,y,4,0)
        if k:impact(x+k*2,y,4,0)
        delay=3
    elif w==12:
        pillar(x,y-k*2,3)
        impact(x,y-k*2,0,0)
        delay=1
    elif w==13:
        impact(x-k,y-k,3,1)
        impact(x+k,y-k,3,1)
        delay=1
    elif w==32:
        angle=k*15
        sign=1
        if angle>=180:
            angle=angle-180
            sign=-1
        sy=-sign
        if angle>90:
            angle=180-angle
            sy=-sy
        impact(x+sign*((sine(angle)*19)>>7),y+sy*((sine(90-angle)*19)>>7),5,0)
        delay=1
    setv(64,get(64)-1)
    setv(65,delay)
    setv(76,k+1)
def sbase(i):
    return 256+i*10
def clear_shots():
    i=0
    while i<SHOT_COUNT:
        setv(sbase(i)+5,0)
        i=i+1
def spawn(x,y,vx,vy,extra,child):
    i=0
    while i<SHOT_COUNT:
        b=sbase(i)
        if get(b+5)==0:
            setv(b,x)
            setv(b+1,y)
            setv(b+2,vx)
            setv(b+3,vy)
            setv(b+4,0)
            setv(b+5,1)
            setv(b+6,extra)
            setv(b+7,child)
            setv(b+8,0)
            setv(b+9,child-1)
            return 0
        i=i+1
    return 0
def ivan_split(x,y,vx,vy):
    # Rotate a unit vector along the incoming heading through a 180-degree fan.
    major=absolute(vx)
    minor=absolute(vy)
    if minor>major:
        major=absolute(vy)
        minor=absolute(vx)
    speed=clamp(major+((minor*3)>>3),1,4096)
    ux=divide(vx*420,speed)
    uy=divide(vy*420,speed)
    k=0
    while k<13:
        a=k*15-90
        c=sine(90-a)
        sn=sine(a)
        spawn(x<<8,y<<8,(ux*c-uy*sn)>>7,(uy*c+ux*sn)>>7,0,k+1)
        k=k+1
    contact(x,y,0)
    hitsfx(9)
def ivan_steer(b):
    index=get(b+7)-1
    move=get(b+9)
    nextmove=move*2+4
    while nextmove>=50:nextmove=nextmove-50
    setv(b+9,nextmove)
    period=3*move+2*index
    if period==0:return 0
    frame=get(616)
    if divide(frame,period)*period!=frame:return 0
    a=rb(ART+55296+index*50+move)
    vx=absolute(get(b+2))
    vy=absolute(get(b+3))
    speed=vx+(vy>>1)
    if vy>vx:speed=vy+(vx>>1)
    speed=clamp(speed,140,1100)
    setv(b+2,(speed*sine(90-a))>>7)
    setv(b+3,(speed*sine(a))>>7)
def proximity(w,dx,dy):
    if (w==9)|(w==10)|(w==22):
        if (w==10)&((dy<0)|(dx*get(13)<0)):return 0
        return dx*dx+dy*dy<34*34
    if (w==14)|(w==30):return dx*dx+dy*dy<28*28
    return 0
def napalm_lands(x,y):
    if get(14)<=0:return 0
    return ground(x,y+4)
def step_shot(i):
    b=sbase(i)
    if (get(54)==9)&(get(b+7)>0):ivan_steer(b)
    if (get(54)==15)&(get(b+7)==2):
        # Settled fuel creeps down local slopes and scores during combustion.
        x=get(b)>>8
        y=get(b+1)>>8
        age=get(b+4)+1
        setv(b+4,age)
        if (age&3)==0:
            direction=1
            if get(b+2)<0:direction=-1
            if ground(x+direction,y)==0:x=clamp(x+direction,0,239)
            if ground(x,y+1)==0:y=clamp(y+1,20,158)
            setv(b,x<<8)
            setv(b+1,y<<8)
            spawn_particles(x,y,1,wbyte(15,6))
        if (age&15)==0:addpts(x,y,15,6)
        if age>=52:setv(b+5,0)
        return 0
    setv(11,get(b))
    setv(12,get(b+1))
    setv(13,get(b+2))
    setv(14,get(b+3))
    setv(15,get(b+4))
    setv(16,get(b+6))
    setv(72,get(b+8))
    setv(73,get(b+7))
    before=get(b+6)
    r=advance(get(1),get(54))
    setv(b+8,get(72))
    setv(b,get(11))
    setv(b+1,get(12))
    setv(b+2,get(13))
    setv(b+3,get(14))
    setv(b+4,get(15))
    setv(b+6,get(16))
    w=get(54)
    x=get(11)>>8
    y=get(12)>>8
    dx=tx(1-get(1))-x
    dy=get(68+1-get(1))-4-y
    if ((w>=17)&(w<=19))|(w==34):
        if get(16)>0:
            # Cut behind the nose, preserving undisturbed soil for exit detection.
            hx=0
            hy=0
            if get(13)>0:hx=3
            if get(13)<0:hx=-3
            if get(14)>0:hy=3
            if get(14)<0:hy=-3
            blast(x-hx,y-hy,2,0)
            setv(75,1)
    if (w==6)&(get(b+7)==0)&((get(b+4)&3)==0):record_trace(i,x,y)
    if (w==16)&get(b+7)&(r!=2):
        if addpts(x,y,16,wbyte(16,1)):
            setv(b+5,0)
            spawn_particles(x,y,2,wbyte(16,6))
            return 0
    if (w==20)&(before!=get(16)):
        contact(x,y,0)
        hitsfx(w)
    if (w==30)&(get(b+7)==1)&((get(b+4)&7)==0):
        spawn(x<<8,y<<8,dx*20,dy*20,0,2)
    if (w==15)&(get(b+7)==0)&(r!=2):
        if napalm_lands(x,y):return 1
    if (get(b+7)==0)&(r!=2):
        burst=proximity(w,dx,dy)
        if burst&((w==9)|(w==10)|(w==22)):
            setv(b+5,0)
            if w==22:
                impact(x,y,9,0)
                radial(x,y,20)
            elif w==10:
                direction=1
                if get(13)<0:direction=-1
                setv(617,direction)
                sequence(x,y,3)
                setv(65,4)
                contact(x,y,0)
                hitsfx(10)
            else:ivan_split(x,y,get(13),get(14))
            return 0
        if (w==14)&burst:
            setv(77,x)
            setv(78,y)
            setv(79,12)
            setv(b+5,0)
            impact(x+dx,y+dy,0,0)
            addpts(x+dx,y+dy,14,1)
            return 0
        if (w==30)&burst:
            setv(b+5,0)
            contact(x,y,0)
            hitsfx(w)
            spawn(x<<8,y<<8,dx*12-130,-450,0,1)
            spawn(x<<8,y<<8,dx*12+130,-250,0,1)
            return 0
    return r
def radial(x,y,count):
    i=0
    while i<count:
        angle=divide(i*360,count)
        quad=0
        while angle>=90:
            angle=angle-90
            quad=quad+1
        vx=sine(90-angle)*4
        vy=sine(angle)*4
        if (quad&1):
            vx=sine(angle)*4
            vy=sine(90-angle)*4
        if (quad==1)|(quad==2):vx=-vx
        if quad>=2:vy=-vy
        spawn(x<<8,y<<8,vx,vy,0,1)
        i=i+1
def record_trace(i,x,y):
    if get(103)==0:return 0
    if get(54)!=6:return 0
    if get(1)!=get(128):return 0
    if i>=5:return 0
    n=get(690+i)
    if n>=16:return 0
    if n>0:
        ox=get(700+i*40+n-1)
        oy=get(716+i*40+n-1)
        if (absolute(x-ox)+absolute(y-oy))<4:return 0
    setv(700+i*40+n,x)
    setv(716+i*40+n,y)
    setv(690+i,n+1)
    return 1
def arm_tracer(who,w):
    human=0
    if get(52)==1:human=1
    if get(52)==2:human=1
    if get(52)==3:human=1
    if (get(52)==0)&(who==0):human=1
    if human==0:return 0
    if w==6:
        setv(103,1)
        setv(128,who)
        setv(124,get(6+who*3))
        setv(125,get(32))
        setv(126,tx(who))
        setv(129,1)
        k=0
        while k<5:
            setv(112+k,-1)
            setv(118+k,-1)
            setv(690+k,0)
            k=k+1
    else:
        if who==get(128):setv(103,0)
    return 0
def give_card(side,card):
    n=0
    base=HAND+10*side
    while (n<10)&(get(base+n)>=0):n=n+1
    if n>=10:return 0
    setv(base+n,get(DECK+card))
    setv(OWNERS+card,side+1)
    setv(PICKS,get(PICKS)+1)
    return 1
def fill_rest(side):
    card=0
    while card<20:
        if get(OWNERS+card)==0:give_card(side,card)
        card=card+1
def hand_count(side):
    n=0
    i=0
    while i<10:
        if get(HAND+10*side+i)>=0:n=n+1
        i=i+1
    return n
def hand_has(side,w):
    i=0
    while i<10:
        if get(HAND+10*side+i)==w:return i
        i=i+1
    return -1
def range_next():
    if get(87)==0:
        setv(87,1)
        setv(7,0)
        setv(1,0)
        setv(0,1)
        return 0
    close=0
    if (get(CLOSEST)<2147483647)&(absolute(get(OFFSET))<=12):close=1
    if close:setv(85,get(85)+1)
    setv(92,close)
    setv(86,get(86)+1)
    if (get(85)>=5)|(get(86)>=8):
        setv(0,6)
        return 0
    setv(84,110+(rand()&79))
    setv(87,0)
    setv(7,6)
    setv(5,50)
    setv(6,70)
    setv(103,0)
    setv(1,0)
    setv(0,1)
    return 0
def kill_shot(i,out):
    b=sbase(i)
    x=get(b)>>8
    y=get(b+1)>>8
    child=get(b+7)
    setv(b+5,0)
    if out!=1:
        setv(EXIT_X,x)
        return 0
    w=get(54)
    r=wbyte(w,1)
    if (w==6)&(i<5)&(get(52)==0)&(get(1)==1):
        dx=x-tx(0)
        dy=y-(get(68)-6)
        if dx*dx+dy*dy<get(CLOSEST):
            setv(TRACE_ANGLE,clamp(get(8)+(i-2)*5,0,180))
            setv(TRACE_POWER,get(9))
    if (w==6)&(i<5)&(get(103)!=0)&(get(1)==get(128)):
        setv(112+i,x)
        setv(118+i,y)
        record_trace(i,x,y)
    if w==8:
        wedge_at(x,y)
        contact(x,y,0)
        spawn_particles(x,y,6,wbyte(8,6))
        hitsfx(8)
        return 0
    if w==7:sequence(x,y,6)
    elif w==12:sequence(x,y,16)
    elif w==13:sequence(x,y,14)
    elif (w==15)&(child==0):
        k=0
        while k<12:
            spawn(x<<8,(y-2)<<8,(k-6)*60,-160-(rand()&255),0,1)
            k=k+1
        impact(x,y,4,0)
    elif w==15:
        spawn(x<<8,(y-1)<<8,get(b+2),0,0,2)
    elif w==21:sequence(x,y,15)
    elif w==23:sequence(x,y,21)
    elif (w==33)&(child==0):
        k=0
        while k<16:
            spawn(x<<8,(y-2)<<8,(k-8)*60,-160-(rand()&255),0,1)
            k=k+1
        contact(x,y,0)
        hitsfx(w)
    elif w==33:impact(x,y,3,3)
    elif (w==16)&(child==0):
        sequence(x,y,20)
        impact(x,y,0,0)
    elif w==16:return 0
    elif (w==28)&(child==0):
        k=-2
        while k<=2:
            angle=divide(k*15,2)
            spawn(x<<8,(y-2)<<8,sine(angle)*5,-sine(90-angle)*5,0,1)
            k=k+1
        contact(x,y,0)
        hitsfx(w)
    else:
        if (w==22)&(child!=0):r=4
        if (w==30)&(child==2):r=2
        if (w==11)&(get(b+6)==0):r=0
        impact(x,y,r,wbyte(w,5))
        if (w==11)&(get(22)!=0):
            victim=1-get(1)
            if get(22)<0:victim=get(1)
            push=8
            if get(b+2)<0:push=-8
            shove(victim,push)
            setv(68+victim,clamp(get(68+victim)-6,20,158))
        if (w==4)&(get(b+6)<4):
            spawn(x<<8,(y-2)<<8,0,-730,get(b+6)+1,1)
def shots_left():
    n=0
    i=0
    while i<SHOT_COUNT:
        if get(sbase(i)+5):n=n+1
        i=i+1
    return n
def finish_match():
    if (get(52)==0)|(get(52)==1):
        best=get(3)
        if get(4)>best:best=get(4)
        if best>load_high():
            setv(PENDING_BEST,best)
            setv(97,0)
            setv(98,0)
            setv(99,0)
            setv(100,0)
            setv(0,12)
            return 0
    setv(0,6)
def endvolley():
    setv(35,0)
    if absolute(get(22))>=40:setv(34,2)
    setv(0,4)
    setv(18,16)
    if get(22)!=0:setv(18,26)
    if absolute(get(22))>=40:setv(18,34)
    if (get(52)==3)&(get(87)==0):setv(18,14)
    if (get(52)==0)&(get(1)==1)&(get(54)!=27)&(get(54)!=32):
        error=get(OFFSET)
        if get(CLOSEST)==2147483647:error=get(EXIT_X)-tx(0)
        setv(110,error)
def fly():
    if get(94)>0:
        setv(94,get(94)-1)
        return 0
    setv(616,get(616)+1)
    if get(79)>0:setv(79,get(79)-1)
    if get(64)>0:
        if get(65)>0:setv(65,get(65)-1)
        elif get(54)==26:
            tommy_round(get(76))
            setv(76,get(76)+1)
            setv(65,5)
            setv(64,get(64)-1)
        else:effect_tick()
    i=0
    while i<SHOT_COUNT:
        if get(sbase(i)+5):
            r=step_shot(i)
            if r:kill_shot(i,r)
        i=i+1
    if (shots_left()==0)&(get(64)==0)&(get(79)==0):endvolley()
def cpu_bearing():
    # The CPU tank faces left. Elevation is measured from its barrel pivot.
    rise=get(69)-get(68)-3
    run=tx(1)-tx(0)
    best=99999
    angle=0
    a=0
    while a<=85:
        error=absolute(rise*sine(90-a)-run*sine(a))
        if error<best:
            best=error
            angle=a
        if run*sine(a)>rise*sine(90-a):return angle
        a=a+1
    return angle
def cpu_cover(home,floor):
    x=home-10
    end=tx(0)+10
    rise=floor-get(68)-2
    run=home-tx(0)
    while x>end:
        y=floor-7-divide((home-x)*rise,run)
        if ground(x,y):return x
        x=x-3
    return -1
def cpu_move(cover):
    if (cover<0)|(get(MOVES+1)==0):return 0
    if (hand_has(1,11)<0)&(absolute(get(110))<=26):return 0
    home=tx(1)
    floor=get(69)
    direction=-8
    while direction<=8:
        x=home+direction
        if (x<=226)&(x-tx(0)>=26):
            y=floorat(x)
            if absolute(y-floor)<=4:
                obstruction=cpu_cover(x,y)
                if (obstruction<0)|(x-obstruction>home-cover+15):
                    if shove(1,direction):
                        setv(69,y)
                        setv(MOVES+1,get(MOVES+1)-1)
                        return 1
        direction=direction+16
    return 0
def cpu_effect_points(w,dx,dy,r,trigger):
    # For payloads that change the terrain, estimate the footprint at contact.
    # Flight, guidance, skips, tunneling and proximity triggers use the game physics.
    if w==4:return hit_value(dx,dy,w,r)*3
    if w==7:
        pts=0
        k=0
        while k<6:
            pts=pts+hit_value(dx,dy+rb(ART+47460+k)-4,w,rb(ART+47468+k))
            k=k+1
        return pts
    if (w==15)|(w==16):
        pts=hit_value(dx,dy,w,12)+hit_value(dx-8,dy,w,9)+hit_value(dx+8,dy,w,9)
        if w==16:return pts*4
        return pts*2
    if w==21:
        return hit_value(dx,dy,w,16)*2+hit_value(dx-10,dy,w,12)+hit_value(dx+10,dy,w,12)
    if w==23:
        pts=0
        x=-36
        while x<=36:
            pts=pts+hit_value(dx+x,dy,w,4)
            x=x+4
        return pts*2
    if w==28:
        return hit_value(dx,dy,w,12)+hit_value(dx-12,dy-8,w,12)+hit_value(dx+12,dy-8,w,12)
    if trigger:
        near=clamp(38-absolute(dx)-(absolute(dy)>>1),0,38)
        if w==14:return wbyte(w,7)
        if w==10:return near+12
        if w==9:return near+6
        if w==22:return hit_value(dx,dy,w,9)+near
        if w==30:return near+16
    return hit_value(dx,dy,w,r)
def cpu_utility(w,x,y,result):
    dx=absolute(x-tx(0))
    dy=absolute(y-get(68))
    remaining=10-get(2)
    cover=get(CPU_COVER)
    if w==6:
        value=1
        if remaining>0:
            value=clamp(remaining*2,0,13)
            if absolute(get(110))>24:value=value+7
        return value*8-clamp(dx+dy,0,260)
    if w==32:
        if remaining==0:return -300
        # A moat is worth a turn when the CPU has a lead and just took a hit.
        if (get(4)>get(3))&(get(22)>0):return 72
        return -190
    if result!=1:return -400-clamp(dx,0,240)
    if (w==8)|(w==27)|(w==31):
        if (remaining>0)&(cover>=0):
            distance=absolute(x-cover)
            value=18
            if hand_has(1,11)>=0:value=value+8
            if w==27:
                value=value+3
                if ground(x,y)==0:value=value-8
            if w==8:
                # The wedge only cuts ahead of the impact.
                if x<cover:distance=distance+14
                else:distance=absolute(x-cover-7)
            return value*8-distance*12
        middle=(tx(0)+tx(1))>>1
        return -145-clamp(absolute(x-middle),0,240)
    if remaining==0:return -260-clamp(dx+dy,0,240)
    value=-60-clamp(dx+(dy>>1),0,240)
    if (w==13)|(w==25):
        width=9
        if w==13:width=16
        if (dx<=width)&(dy<12)&(get(80)==0):
            value=34*8-(dy+dx)*6
            if w==13:value=value-absolute(dx-7)*8
    elif w==12:
        # A slowly rising wall can lift a tank. Build it in an open lane.
        value=66-absolute(x-tx(1)+31)*6
        if (cover<0)&((get(4)>get(3))|(get(22)>0)):value=value+48
    elif w==33:
        # Put ricochet soil on the attacking side of the opponent's pad.
        value=135-absolute(x-tx(0)-21)*7-dy*4
    if absolute(x-tx(1))<15:value=value-120
    return value
def cpu_trial(w,a,p):
    first_launch(1,w,a,p)
    r=1
    trigger=0
    if (w!=27)&(w!=32):
        special=(w==9)|(w==10)|(w==14)|(w==15)|(w==22)|(w==30)
        r=0
        while r==0:
            r=advance(1,w)
            if special&(r!=2):
                x=get(11)>>8
                y=get(12)>>8
                if w==15:
                    if napalm_lands(x,y):r=1
                else:
                    trigger=proximity(w,tx(0)-x,get(68)-4-y)
                    if trigger:r=1
    x=get(11)>>8
    y=get(12)>>8
    if wbyte(w,7)==0:return cpu_utility(w,x,y,r)
    dx=x-tx(0)
    dy=y-get(68)+6
    gap=absolute(dx)+(absolute(dy)>>1)
    score=-clamp(gap,0,340)
    if (r!=1)|((w==11)&(get(16)==0)):return score-30
    radius=wbyte(w,1)
    foe=cpu_effect_points(w,dx,dy,radius,trigger)
    own=0
    if absolute(x-tx(1))<55:
        own=cpu_effect_points(w,x-tx(1),y-get(69)+6,radius,0)
    if w==16:
        if (floorat(clamp(x-12,0,239))<y-2)&(floorat(clamp(x+12,0,239))<y-2):
            foe=foe+(foe>>2)
    return (foe-2*own)*8+score
def cpu_coarse(w):
    if w==11:return 7
    if w==27:return 6
    if w==32:return 1
    if get(27)>=4:return 20
    return 12
def cpu_begin_trial(w,index,coarse):
    a=0
    p=93
    if w==11:a=get(CPU_BEARING)+index-3
    elif w==27:a=index*15
    elif w==32:a=60
    elif index<coarse:
        if coarse==20:
            a=8+(index>>2)*19
            p=39+(index&3)*20
        else:
            row=divide(index,3)
            a=12+row*21
            p=45+(index-row*3)*27
    elif index==coarse:
        a=get(CPU_LAST_A)
        p=get(CPU_LAST_P)
    elif index==coarse+1:
        a=get(CPU_LAST_A)+6
        p=get(CPU_LAST_P)
        if get(TRACE_ANGLE)>=0:
            a=get(TRACE_ANGLE)
            p=get(TRACE_POWER)
    else:
        pos=index-coarse-2
        if (pos==0)|(pos==8):
            setv(CPU_REFINE_A,get(CPU_WEAPON_A))
            setv(CPU_REFINE_P,get(CPU_WEAPON_P))
        a=get(CPU_REFINE_A)
        p=get(CPU_REFINE_P)
        if pos<8:
            if pos>=4:pos=pos+1
            row=divide(pos,3)
            a=a+(row-1)*7
            p=p+(pos-row*3-1)*10
        elif pos==9:a=a-4
        elif pos==10:a=a+4
    setv(CPU_TRIAL_A,clamp(a,0,180))
    setv(CPU_TRIAL_P,clamp(p,20,99))
    setv(CPU_TOTAL,0)
def cpu_launch_option(w,ray,count):
    a=get(CPU_TRIAL_A)
    p=get(CPU_TRIAL_P)
    if count>1:
        if w==26:
            i=ray*3+1
            a=tommy_angle(a,i)
            p=tommy_power(p,i)
        else:a=spread_angle(a,count,ray)
    return cpu_trial(w,a,p)
def cpuplan():
    setv(CPU_LAST_A,get(8))
    setv(CPU_LAST_P,get(9))
    cover=cpu_cover(tx(1),get(69))
    if cpu_move(cover):cover=cpu_cover(tx(1),get(69))
    setv(CPU_COVER,cover)
    setv(CPU_BEARING,cpu_bearing())
    setv(CPU_SLOT,0)
    setv(CPU_CANDIDATE,0)
    setv(CPU_RAY,0)
    setv(CPU_WEAPON_BEST,-9999)
    setv(CPU_BEST,-9999)
def cpu_finish_trial(w,slot,score,complete_volley):
    candidate=get(CPU_CANDIDATE)
    if score>get(CPU_WEAPON_BEST):
        setv(CPU_WEAPON_BEST,score)
        setv(CPU_WEAPON_A,get(CPU_TRIAL_A))
        setv(CPU_WEAPON_P,get(CPU_TRIAL_P))
    if complete_volley&(score>get(CPU_BEST)):
        setv(CPU_BEST,score)
        setv(109,slot)
        setv(8,get(CPU_TRIAL_A))
        setv(9,get(CPU_TRIAL_P))
        setv(10,w)
    setv(CPU_CANDIDATE,candidate+1)
    setv(CPU_RAY,0)
def cpu_row():
    # Spread planning over video frames, including the individual spread rays.
    budget=245
    slot=get(CPU_SLOT)
    while (slot<10)&(budget>0):
        w=get(HAND+10+slot)
        candidate=get(CPU_CANDIDATE)
        coarse=0
        limit=0
        count=1
        if w>=0:
            coarse=cpu_coarse(w)
            limit=coarse
            if wbyte(w,0)==1:count=wbyte(w,2)
            if w==26:count=4
            if (w!=11)&(w!=27)&(w!=32):limit=coarse+10
            if count>1:limit=limit+3
        if candidate>=limit:
            slot=slot+1
            setv(CPU_SLOT,slot)
            setv(CPU_CANDIDATE,0)
            setv(CPU_WEAPON_BEST,-9999)
        else:
            ray=get(CPU_RAY)
            complete_volley=(count==1)|(candidate>=coarse+10)
            if complete_volley==0:count=1
            if ray==0:
                # Center shots find a firing solution first. The last three
                # candidates compare full spreads around that solution.
                cpu_begin_trial(w,candidate,coarse)
            score=cpu_launch_option(w,ray,count)
            budget=budget-get(15)-8
            if w==11:budget=budget-get(15)*2
            total=get(CPU_TOTAL)
            if w==6:
                if (ray==0)|(score>total):total=score
            else:total=total+score
            ray=ray+1
            if ray==count:
                if (w==26)&complete_volley:total=total*3
                cpu_finish_trial(w,slot,total,complete_volley)
            else:
                setv(CPU_TOTAL,total)
                setv(CPU_RAY,ray)
    return slot>=10
def cpu_fire():
    level=get(27)
    w=get(10)
    aim_error=(7-level)>>1
    power_error=7-level
    if w==11:
        aim_error=(7-level)>>2
        power_error=0
    if aim_error:setv(8,clamp(get(8)+random_below(aim_error*2+1)-aim_error,0,180))
    if power_error:setv(9,clamp(get(9)+random_below(power_error*2+1)-power_error,20,99))
    if w==6:setv(129,1)
    setv(TRACE_ANGLE,-1)
    fire()
def shove(who,d):
    x=tx(who)+d
    if x<14:return 0
    if x>226:return 0
    if absolute(x-tx(1-who))<26:return 0
    if who==0:setv(56,x)
    else:setv(57,x)
    return 1
def first_launch(who,w,a,p):
    launch(who,a,p)
    if w==11:
        setv(13,get(13)*2)
        setv(14,get(14)*2)
    setv(72,0)
    setv(73,0)
def spread_angle(a,count,k):
    return clamp(a+(k-(count>>1))*5,0,180)
def muzzle(w):
    setv(100,get(11)>>8)
    setv(101,get(12)>>8)
    setv(102,5)
    spawn_particles(get(100),get(101),2,wbyte(w,6))
    launch_sfx(w)
def tommy_angle(a,index):
    return clamp(a+rb(ART+47488+index)-16,0,180)
def tommy_power(p,index):
    return clamp(p+rb(ART+47504+index)-16,20,99)
def tommy_round(index):
    who=get(1)
    a=tommy_angle(get(5+who*3),index)
    p=tommy_power(get(6+who*3),index)
    launch(who,a,p)
    spawn(get(11),get(12),get(13),get(14),0,0)
    muzzle(26)
def fire():
    who=get(1)
    clear_floaters()
    setv(CLOSEST,2147483647)
    setv(EXIT_X,tx(who))
    setv(74,0)
    setv(24,-1)
    setv(94,0)
    if get(80+who):
        dig_out(who)
        setv(91,1)
        setv(22,0)
        setv(19,tx(who))
        setv(20,get(68+who))
        setv(54,8)
        setv(35,0)
        setv(0,4)
        setv(18,22)
        return 0
    setv(91,0)
    w=clamp(get(7+who*3),0,NW-1)
    setv(54,w)
    setv(616,0)
    if (get(52)==0)|(get(52)==1):
        slot=get(44)
        if who:slot=get(109)
        setv(HAND+who*10+slot,-1)
    setv(22,0)
    setv(55,0)
    setv(64,0)
    setv(74,0)
    setv(79,0)
    setv(19,tx(who))
    setv(20,get(68+who))
    setv(21,get(68+1-who)-4)
    clear_shots()
    arm_tracer(who,w)
    if (w==27)|(w==32):
        first_launch(who,w,get(5+who*3),get(6+who*3))
        muzzle(w)
        if w==27:
            sequence(get(11)>>8,get(12)>>8,1)
            setv(65,3)
            setv(0,3)
        else:
            sequence(tx(who),get(68+who)-3,24)
            setv(0,3)
        return 0
    a=get(5+who*3)
    p=get(6+who*3)
    setv(0,3)
    if w==26:
        tommy_round(0)
        setv(76,1)
        setv(64,wbyte(w,2)-1)
        setv(65,5)
        return 0
    n=1
    if wbyte(w,0)==1:n=wbyte(w,2)
    k=0
    while k<n:
        first_launch(who,w,spread_angle(a,n,k),p)
        spawn(get(11),get(12),get(13),get(14),0,0)
        if k==0:muzzle(w)
        k=k+1
def step(keys,hit):
    mode=get(0)
    if hit&4:toggle_music()
    if mode==0:
        if hit&64:setv(45,0)
        if hit&128:setv(45,1)
        if hit&9:
            setv(45,get(45)&1)
            if get(45)==0:setv(0,8)
            else:setv(0,10)
        return 0
    if mode==8:
        if hit&64:setv(45,get(45)-1)
        if hit&128:setv(45,get(45)+1)
        if get(45)<0:setv(45,3)
        if get(45)>3:setv(45,0)
        if hit&1:
            if get(45)==0:setv(0,9)
            else:
                if get(45)==1:setv(52,1)
                if get(45)==2:setv(52,3)
                if get(45)==3:setv(52,2)
                newgame()
        if hit&8:
            setv(45,0)
            setv(0,0)
        return 0
    if mode==9:
        if (hit&16)|(hit&256):setv(27,(get(27)+1)&7)
        if hit&32:setv(27,(get(27)+7)&7)
        if hit&512:setv(27,(get(27)+7)&7)
        if hit&1:
            setv(52,0)
            newgame()
        if hit&8:setv(0,8)
        return 0
    if mode==10:
        if hit&16:setv(39,1-get(39))
        if hit&8:setv(0,0)
        return 0
    if mode==7:
        if hit:setv(63,(get(63)+1)&255)
        if hit&8:
            if get(52)==1:setv(0,8)
            else:setv(0,9)
            return 0
        if (hit&16)|(hit&256):setv(33,get(33)+1)
        if (hit&32)|(hit&512):setv(33,get(33)-1)
        if hit&128:setv(33,get(33)+10)
        if hit&64:setv(33,get(33)-10)
        if get(33)<0:setv(33,get(33)+20)
        if get(33)>=20:setv(33,get(33)-20)
        if get(52)==1:
            if hand_count(0)<10:
                if (hit&1)&(get(OWNERS+get(33))==0):
                    give_card(0,get(33))
                    if hand_count(0)>=10:
                        fill_rest(1)
                        setv(44,0)
                        setv(7,get(HAND))
                        setv(10,get(HAND+10))
                        setv(1,0)
                        setv(0,1)
                if hit&2:
                    while hand_count(0)<10:
                        card=random_below(20)
                        while get(OWNERS+card):card=random_below(20)
                        give_card(0,card)
                    fill_rest(1)
                    setv(44,0)
                    setv(7,get(HAND))
                    setv(10,get(HAND+10))
                    setv(1,0)
                    setv(0,1)
            return 0
        if get(PICKS)<10:
            if (hit&1)&(get(OWNERS+get(33))==0):pick_pair(get(33))
            if hit&2:
                while get(PICKS)<10:
                    card=random_below(20)
                    while get(OWNERS+card):card=random_below(20)
                    pick_pair(card)
        elif hit&1:
            setv(44,0)
            setv(7,get(HAND))
            setv(10,get(HAND+10))
            setv(0,1)
        return 0
    if mode==5:
        if hit&8:setv(0,get(26))
        elif hit&2:return_to_title()
        return 0
    if mode==6:
        if hit&8:return_to_title()
        elif hit&2:
            setv(93,1)
            newgame()
        elif hit&1:newgame()
        return 0
    if mode==12:
        i=get(100)
        if i<0:i=0
        if i>2:i=2
        if hit&16:
            n=get(97+i)+1
            if n>25:n=0
            setv(97+i,n)
        if hit&32:
            n=get(97+i)-1
            if n<0:n=25
            setv(97+i,n)
        if hit&1:
            if i>=2:
                save_high(get(PENDING_BEST))
                setv(0,6)
            else:setv(100,i+1)
        return 0
    if hit&8:
        setv(26,mode)
        setv(0,5)
        return 0
    if mode==11:
        if hit&1:setv(0,1)
        return 0
    if (mode==3)|(mode==4):
        if get(74)>0:setv(74,get(74)-1)
    if mode==1:
        who=get(1)
        if get(80+who)==0:
            if ((keys&2)!=0)&(get(MOVES+who)>0):
                if hit&32:
                    if shove(who,-8):setv(MOVES+who,get(MOVES+who)-1)
                if hit&16:
                    if shove(who,8):setv(MOVES+who,get(MOVES+who)-1)
            else:
                if (hit&240)|((get(25)&3)==0):
                    delta=((keys>>4)&1)-((keys>>5)&1)
                    power=((keys>>6)&1)-((keys>>7)&1)
                    setv(5+who*3,clamp(get(5+who*3)+delta,0,180))
                    setv(6+who*3,clamp(get(6+who*3)+power,20,99))
            if get(52)==2:
                w=get(7)
                if hit&256:w=w+1
                if hit&512:w=w-1
                if w<0:w=NW-1
                if w>=NW:w=0
                setv(7,w)
            elif get(52)==3:
                setv(7,6)
                if get(87):setv(7,0)
            else:
                slot=get(44)
                if hit&256:slot=available_slot(who,slot,1)
                elif hit&512:slot=available_slot(who,slot,-1)
                elif get(HAND+10*who+slot)<0:slot=available_slot(who,slot,1)
                setv(44,slot)
                setv(7+who*3,get(HAND+10*who+slot))
        if hit&1:fire()
    elif mode==2:
        if get(81):
            fire()
        else:
            setv(18,get(18)-1)
            if get(18)==39:cpuplan()
            ready=cpu_row()
            if ready&(get(18)<=24):cpu_fire()
    elif mode==3:fly()
    elif mode==4:
        setv(18,get(18)-1)
        if get(18)<=0:
            if get(52)==3:range_next()
            elif get(52)==2:
                if get(2)>=10:setv(0,6)
                else:
                    setv(2,get(2)+1)
                    setv(1,0)
                    setv(0,1)
            elif get(1)==0:
                setv(1,1)
                setv(21,floorat(tx(0))-4)
                if get(52)==0:
                    if get(81):
                        fire()
                    else:
                        setv(18,40)
                        setv(0,2)
                elif get(52)==1:setv(0,11)
                else:setv(0,1)
            elif get(2)>=10:finish_match()
            else:
                setv(2,get(2)+1)
                setv(1,0)
                if get(129):setv(129,0)
                else:
                    gust=2+(rand()&3)
                    if rand()&1:gust=-gust
                    next_wind=get(32)+gust
                    if absolute(next_wind)>22:next_wind=get(32)-gust
                    setv(32,next_wind)
                if get(52)==1:setv(0,11)
                else:setv(0,1)
    settle()
    if get(102)>0:setv(102,get(102)-1)
    if get(34)>0:setv(34,get(34)-1)
    if get(35)>0:
        setv(35,get(35)-1)
        setv(38,get(38)-1)
    update_particles()
    tick_floaters()
    setv(25,get(25)+1)
def panel(x,y,w,h):
    rect(x,y,w,h,0)
    rect(x,y,w,1,14)
    rect(x,y,2,h,27)
def hud():
    rect(0,0,240,14,0)
    rect(0,13,240,1,3)
    player=L_YOU
    if get(52)==1:player=L_P1
    if get(52)==3:
        label(2,3,L_TRIES,25,1)
        number(38,3,get(86),26)
        glyph(46,3,47,25,1)
        glyph(53,3,56,26,1)
        label(82,3,L_HITS,27,1)
        number(112,3,get(85),26)
        glyph(120,3,47,25,1)
        glyph(127,3,53,26,1)
    else:
        label(2,3,player,27,1)
        number(23,3,get(3),26)
        label(50,3,L_RND,25,1)
        number(70,3,get(2),31)
        glyph(83,3,47,14,1)
        number(91,3,10,25)
        if get(52)!=2:
            foe=L_CPU
            if get(52)==1:foe=L_P2
            label(108,3,foe,29,1)
            number(128,3,get(4),26)
            start=2
            if get(1):start=108
            rect(start,11,17,1,31)
    label(156,3,L_WIND,25,1)
    if get(32)==0:number(190,3,0,25)
    if get(32)!=0:
        if get(32)<0:glyph(182,3,45,26,1)
        else:glyph(182,3,43,26,1)
        number(190,3,absolute(get(32)),26)
        length=3+(absolute(get(32))>>1)
        direction=1
        if get(32)<0:direction=-1
        tip=218+direction*length
        color=27
        if absolute(get(32))>=12:color=31
        plot_line(218,6,tip,6,color)
        px(tip-direction,5,color)
        px(tip-direction,7,color)
        px(tip-2*direction,4,color)
        px(tip-2*direction,8,color)
def hud_gun():
    top=14
    rect(0,top,240,24,0)
    rect(0,top,240,1,3)
    who=get(1)
    wpn=get(7+3*who)
    if wpn<0:wpn=0
    if wpn>=NW:wpn=0
    icon(2,top+2,wpn)
    if get(80+who):
        label(26,top+4,L_BURIED,30,1)
        label(26,top+14,L_DIGS,26,1)
    else:
        name=L_WNAME+wpn
        if wpn==34:name=140
        label(26,top+4,name,31,1)
        label(142,top+4,ROLE_BASE+rb(ART+47872+wpn),27,1)
        label(26,top+14,L_ANGLE,25,1)
        number(60,top+14,get(5+3*who),26)
        label(96,top+14,L_POWER,25,1)
        number(132,top+14,get(6+3*who),26)
        label(163,top+14,143,25,1)
        glyph(201,top+14,48+get(MOVES+who),26,1)
def mark(x,y,on):
    if on:rect(x,y+2,8,8,31)
def title():
    blit(ART+TANK_ART+896,160,40,40,8,0)
    if rb(SRAM)==0xAA:
        label(8,50,L_BEST,25,1)
        number(40,50,load_high(),26)
        glyph(78,50,65+load_letter(0),31,1)
        glyph(86,50,65+load_letter(1),31,1)
        glyph(94,50,65+load_letter(2),31,1)
    rect(36,74,168,18,0)
    rect(36,106,176,18,0)
    mark(28,78,get(45)==0)
    c=26
    if get(45)==0:c=31
    label(48,76,L_SOLO,c,2)
    mark(28,110,get(45)==1)
    c=26
    if get(45)==1:c=31
    label(48,108,L_HOWTO,c,2)
    label(96,146,L_STARTPLAY,25,1)
def playmenu():
    rect(0,0,240,160,0)
    label(54,6,L_PICK,31,2)
    mark(6,36,get(45)==0)
    c=19
    if get(45)==0:c=31
    label(22,34,L_ONE,c,1)
    mark(6,58,get(45)==1)
    c=29
    if get(45)==1:c=31
    label(22,56,L_TWOP,c,1)
    mark(6,80,get(45)==2)
    c=26
    if get(45)==2:c=31
    label(22,78,L_RANGE,c,1)
    mark(6,102,get(45)==3)
    c=27
    if get(45)==3:c=31
    label(22,100,L_PRAC,c,1)
    label(22,128,L_MODEHINT+get(45),26,1)
    label(66,150,L_BACK,25,1)
def levelmenu():
    rect(0,0,240,160,0)
    label(102,16,L_CPU,31,2)
    label(84,48,L_LRLEVEL,25,1)
    glyph(114,70,48+get(27)+1,31,2)
    label(72,112,L_DRAFT,27,1)
    label(66,138,L_BACK,25,1)
def helpmenu():
    rect(0,0,240,160,0)
    label(60,4,L_HOWTO,31,2)
    label(16,32,L_AIMHELP,26,1)
    label(16,44,L_POWERHELP,26,1)
    label(16,56,L_GUNHELP,26,1)
    label(16,68,L_FIREHELP,26,1)
    label(16,80,L_PLAYHINT,26,1)
    label(16,92,L_ROUNDS,25,1)
    label(16,104,L_PAUSEHELP,25,1)
    label(16,118,L_MUSHELP,27,1)
    label(16,132,L_SONG,27,1)
    label(88,132,L_SUNSET+get(39),26,1)
    label(146,132,L_MUSOFF-get(28),26,1)
    label(66,148,L_BACK,25,1)
def shop():
    rect(0,0,240,160,0)
    label(4,2,L_SHOP,31,1)
    label(82,2,L_RIDGES+get(RIDGE),26,1)
    n=get(PICKS)
    number(188,2,n,26)
    glyph(202,2,47,25,1)
    number(211,2,10,26)
    card=0
    while card<20:
        row=card>=10
        col=card-row*10
        x=6+col*23
        y=14+row*23
        icon(x,y,get(DECK+card))
        owner=get(OWNERS+card)
        if owner:
            color=27
            if owner==2:color=29
            rect(x,y+17,21,4,color)
        card=card+1
    card=get(33)
    sel=get(DECK+card)
    row=card>=10
    col=card-row*10
    x=5+col*23
    y=13+row*23
    rect(x,y,23,1,27)
    rect(x,y+22,23,1,27)
    rect(x,y,1,22,27)
    rect(x+22,y,1,22,27)
    name=L_WNAME+sel
    desc=L_WDESC+sel
    if sel==34:
        name=140
        desc=141
    label(8,66,name,31,1)
    label(142,66,ROLE_BASE+rb(ART+47872+sel),27,1)
    label(8,77,desc,25,1)
    label(8,94,L_LOADOUT,27,1)
    i=0
    while i<n:
        icon(6+i*23,106,get(HAND+i))
        i=i+1
    if n==10:label(8,142,L_SHOPGO,27,1)
    else:label(8,142,142,25,1)
def trace_fresh():
    if get(103)==0:return 0
    who=get(128)
    if get(6+who*3)!=get(124):return 0
    if get(32)!=get(125):return 0
    if tx(who)!=get(126):return 0
    return 1
def plot_line(x0,y0,x1,y1,c):
    dx=absolute(x1-x0)
    dy=absolute(y1-y0)
    sx=1
    if x0>x1:sx=-1
    sy=1
    if y0>y1:sy=-1
    err=dx-dy
    n=0
    while (n<40)&((x0!=x1)|(y0!=y1)):
        px(x0,y0,c)
        e2=err<<1
        if e2>-dy:
            err=err-dy
            x0=x0+sx
        if e2<dx:
            err=err+dx
            y0=y0+sy
        n=n+1
    px(x1,y1,c)
def draw_delta(x,y,d,c):
    y=clamp(y,42,148)
    x=clamp(x,2,219)
    if d<0:
        glyph(x,y,45,c,1)
        x=x+6
        d=-d
    else:
        if d>0:
            glyph(x,y,43,c,1)
            x=x+6
    if d>=10:
        glyph(x,y,49,c,1)
        x=x+6
        d=d-10
    glyph(x,y,48+d,c,1)
def trace_color(k,dim):
    if dim:return 25
    if k==2:return 31
    if k>2:return 29
    return 27
def trace_index(order):
    if order&1:return 2-((order+1)>>1)
    return 2+(order>>1)
def draw_traces():
    if get(103)==0:return 0
    if get(0)==11:return 0
    if (get(52)==1)&(get(0)==1)&(get(1)!=get(128)):return 0
    dim=0
    if trace_fresh()==0:dim=1
    k=0
    while k<5:
        c=trace_color(k,dim)
        n=get(690+k)
        i=1
        while i<n:
            plot_line(get(700+k*40+i-1),get(716+k*40+i-1),get(700+k*40+i),get(716+k*40+i),c)
            i=i+1
        k=k+1
    # Lay out the centre reading first. Closely spaced landings get separate
    # rows, with a leader back to the exact endpoint. Scratch is render-only.
    order=0
    while order<5:
        k=trace_index(order)
        endx=get(112+k)
        if endx>=0:
            endy=get(118+k)
            lx=clamp(endx-6,2,219)
            ly=clamp(endy-15,90,146)
            j=0
            while j<order:
                if (absolute(get(TRACE_LABEL_X+j)-lx)<20)&(absolute(get(TRACE_LABEL_Y+j)-ly)<10):
                    ly=ly-10
                    j=0
                else:j=j+1
            setv(TRACE_LABEL_X+order,lx)
            setv(TRACE_LABEL_Y+order,ly)
            c=trace_color(k,dim)
            plot_line(endx,endy,lx+3,ly+7,c)
        else:setv(TRACE_LABEL_X+order,-100)
        order=order+1
    order=0
    while order<5:
        lx=get(TRACE_LABEL_X+order)
        if lx>=0:
            k=trace_index(order)
            ly=get(TRACE_LABEL_Y+order)
            c=trace_color(k,dim)
            width=13
            if k==2:width=7
            if (k==0)|(k==4):width=19
            rect(lx-1,ly-1,width,9,0)
            draw_delta(lx,ly,(k-2)*5,c)
        order=order+1
    return 1
def draw_stake():
    if get(52)!=3:return 0
    x=get(84)
    y=floorat(x)
    rect(x,y-20,2,20,31)
    px(x-3,y-20,31)
    px(x+3,y-20,31)
    px(x-2,y-19,26)
    px(x+2,y-19,26)
    return 1
def draw_ghost():
    if get(0)!=1:return 0
    if get(80+get(1)):return 0
    if trace_fresh():return 0
    who=get(1)
    a=get(5+who*3)
    p=get(6+who*3)
    w=get(7+who*3)
    if (w==27)|(w==32):return 0
    ox=get(11)
    oy=get(12)
    ovx=get(13)
    ovy=get(14)
    oa=get(15)
    ob=get(16)
    o72=get(72)
    o73=get(73)
    first_launch(who,w,a,p)
    limit=64
    if w==11:limit=18
    if w==6:limit=16
    i=0
    result=0
    while (i<limit)&(result==0):
        result=advance(who,w)
        if (i&3)==0:px(get(11)>>8,get(12)>>8,25)
        i=i+1
    if result==1:
        lx=get(11)>>8
        ly=get(12)>>8
        px(lx,ly,31)
        px(lx-1,ly,31)
        px(lx+1,ly,31)
        px(lx,ly-1,31)
    setv(11,ox)
    setv(12,oy)
    setv(13,ovx)
    setv(14,ovy)
    setv(15,oa)
    setv(16,ob)
    setv(72,o72)
    setv(73,o73)
    return 0
def ring(x,y,rad,c):
    if rad<1:return 0
    i=0
    while i<=90:
        dx=(sine(i)*rad)>>7
        dy=(sine(90-i)*rad)>>7
        px(x+dx,y+dy,c)
        px(x-dx,y+dy,c)
        px(x+dx,y-dy,c)
        px(x-dx,y-dy,c)
        i=i+10
    return 0
def stamp(addr,size,x,y,flip):
    j=0
    while j<size:
        i=0
        while i<size:
            c=rb(addr+j*size+i)
            if c:px(x+(i-(size>>1))*flip,y+j-(size>>1),c)
            i=i+1
        j=j+1
def shock(w,x,y,rad):
    if rad<1:return 0
    c=wbyte(w,6)
    rays=rb(ART+47616+w*4+2)
    k=0
    while k<rays:
        angle=divide(k*360,rays)
        dx=rad
        dy=rad
        if angle>=180:
            dx=-dx
            dy=-dy
            angle=angle-180
        if angle>90:
            angle=180-angle
            dx=-dx
        xx=(dx*sine(90-angle))>>7
        yy=(dy*sine(angle))>>7
        px(x+xx,y+yy,c)
        px(x+((xx*7)>>3),y+((yy*7)>>3),26)
        k=k+1
    ring(x,y,rad>>1,c)
def draw_contact():
    life=get(74)
    if life<=0:return 0
    w=get(54)
    x=get(HIT_X)
    y=get(HIT_Y)
    age=8-life
    # Expand only as far as the radius used by the actual terrain operation.
    r=(get(55)*(age+1))>>3
    if r>=4:shock(w,x,y,r)
    stamp(ART+851968+w*2048+1546+(age>>1)*121,11,x,y,1)
def result_label():
    if get(91):return L_DUG
    if get(CLOSEST)==2147483647:return L_OFF
    w=get(54)
    if (get(52)==3)&(get(87)==1):
        if absolute(get(OFFSET))<=12:return L_NICE
    else:
        if get(22)<0:return L_SELF
        if get(22)>0:return L_POINTS
        if w==6:return L_MARKS
        if (w==8)|(w==27)|(w==31)|(w==32):return L_CUT
        if wbyte(w,5):return L_LAID
    if get(CLOSEST)<=28*28:return L_MISS
    dx=get(OFFSET)*(1-2*get(1))
    if dx<-4:return L_SHORT
    if dx>4:return L_LONG
    return L_LINE
def draw(fresh):
    mode=get(0)
    if mode==0:
        dma(LAND,FRAME,9600)
        title()
        return 0
    if mode==12:
        rect(0,0,240,160,0)
        label(78,28,L_BEST,31,2)
        number(96,52,get(PENDING_BEST),26)
        i=0
        while i<3:
            c=25
            if i==get(100):c=31
            glyph(78+i*16,78,65+get(97+i),c,2)
            i=i+1
        label(68,108,L_EDIT,25,1)
        label(81,124,L_LETTER,27,1)
        return 0
    if (mode==7)|(mode==8)|(mode==9)|(mode==10):
        rect(0,0,240,160,0)
        if mode==0:title()
        elif mode==8:playmenu()
        elif mode==9:levelmenu()
        elif mode==10:helpmenu()
        else:shop()
        return 0
    if mode==5:
        dma(LAND,FRAME,9600)
        panel(20,28,200,104)
        label(84,36,L_PAUSED,31,2)
        label(42,58,L_RESUME,26,1)
        label(42,74,L_QUIT,26,1)
        label(42,94,L_MUSHELP,25,1)
        label(42,110,L_MUSOFF-get(28),27,1)
        return 0
    if mode==11:
        dma(LAND,FRAME,9600)
        rect(0,0,240,22,0)
        label(8,3,L_HANDOFF,31,1)
        who=L_P1
        if get(1):who=L_P2
        label(128,3,who,26,1)
        label(8,12,L_PRESSA,27,1)
        label(128,12,L_PAUSEHELP,25,1)
        return 0
    if fresh|(mode!=3)&(mode!=4):
        dma(LAND,FRAME,9600)
    else:
        dma(CACHE,FRAME,9600)
    if fresh|(mode!=3)&(mode!=4):
        tank(0,get(5))
        tank(1,get(8))
        hud()
        if (mode==1)|(mode==2):hud_gun()
        if (mode==3)|(mode==4):dma(FRAME,CACHE,9600)
    draw_particles()
    draw_floaters()
    draw_stake()
    if (mode==1)|(mode==2)|(mode==3)|(mode==4):draw_traces()
    if mode==1:
        draw_ghost()
        marker=get(24)
        if (marker>=0)&(marker<240):
            top=floorat(marker)-2
            px(marker,top,31)
            px(marker-1,top-1,31)
            px(marker+1,top-1,31)
        w=get(7+3*get(1))
        if w<0:w=0
        desc=L_WDESC+w
        if w==34:desc=141
        if get(52)==3:
            desc=L_RANGEAIM
            if get(87):desc=L_RANGEFIRE
        label(4,39,desc,31,1)
        if get(103):
            if trace_fresh():
                label(4,49,L_ATPOWER,27,1)
                number(64,49,get(124),26)
            else:label(4,49,L_STALE,25,1)
        else:label(4,49,L_PLAYHINT,27,1)
        label(164,49,L_PAUSEHELP,25,1)

    elif mode==2:label(4,39,L_CPUAIM,29,1)
    elif mode==3:
        w=get(54)
        col=wbyte(w,6)
        draw_contact()
        if get(102):
            sign=1-get(1)*2
            if get(5+get(1)*3)>90:sign=-sign
            stamp(ART+851968+w*2048+196+(5-get(102))*225,15,get(100),get(101),sign)
        if get(79):
            k=0
            while k<=16:
                px(get(77)+(((get(HIT_X)-get(77))*k)>>4),get(78)+(((get(HIT_Y)-get(78))*k)>>4),col)
                k=k+1
        i=0
        while i<SHOT_COUNT:
            b=sbase(i)
            if get(b+5):
                x=get(b)>>8
                y=get(b+1)>>8
                dx=get(b+2)
                dy=get(b+3)
                child=get(b+7)
                tail=rb(ART+47616+w*4)
                if child:tail=2
                k=1
                while k<=tail:
                    px(x-((dx*k)>>9),y-((dy*k)>>9),col)
                    k=k+1
                if child:
                    px(x,y,col)
                    px(x+1,y,26)
                    if w==15:
                        # Grounded fuel flickers upward for its whole burn.
                        px(x,y-1,col)
                        if child==2:px(x+1,y-2-((get(b+4)>>2)&1),31)
                    elif w==16:
                        px(x,y-1,26)
                        px(x-1,y,col)
                    elif (w==9)|(w==30):
                        px(x,y-1,col)
                        px(x,y+1,col)
                        px(x-1,y,26)
                    elif w==10:px(x-(dx>>7),y-(dy>>7),26)
                    elif w==33:px(x+1,y+1,col)
                else:
                    sign=1
                    if dx<0:sign=-1
                    stamp(ART+851968+w*2048+((get(b+4)>>1)&3)*49,7,x,y,sign)
                if y<14:px(x,15,31)
            i=i+1
    elif mode==4:
        draw_contact()
        msg=result_label()
        c=26
        if msg==L_SELF:c=30
        if msg==L_NICE:c=31
        label(4,18,msg,c,1)
        if (msg==L_POINTS)|(msg==L_SELF):number(62,18,get(22),c)
    if (mode==4)&(get(35)>0):
        c=31
        if get(35)<15:c=26
        number(get(37),get(38),get(36),c)
        if get(36)>0:glyph(get(37)-6,get(38),43,c,1)
    if mode==6:
        panel(12,30,216,116)
        if get(52)==3:
            msg=L_RANGEOVER
            if get(85)>=5:msg=L_CLEAR
            label(54,40,msg,31,2)
            label(38,70,L_HITS,27,1)
            number(72,70,get(85),26)
            label(112,70,L_TRIES,25,1)
            number(150,70,get(86),26)
        elif get(52)==2:
            label(42,40,L_PRACOVER,31,2)
            label(75,70,L_SCORE,27,1)
            number(117,70,get(3),26)
        else:
            msg=L_DRAW
            if get(3)>get(4):
                msg=L_RANGEWON
                if get(52)==1:msg=L_P1WINS
            if get(3)<get(4):
                msg=L_CPUWINS
                if get(52)==1:msg=L_P2WINS
            label(68,40,msg,31,2)
            player=L_YOU
            foe=L_CPU
            if get(52)==1:
                player=L_P1
                foe=L_P2
            label(36,68,player,27,1)
            number(62,68,get(3),26)
            label(120,68,foe,29,1)
            number(146,68,get(4),26)
        label(42,95,L_REMATCH,26,1)
        label(42,111,144,25,1)
        label(42,127,L_TITLEBACK,25,1)
def main():
    i=0
    while i<32:
        setv(i,0)
        i=i+1
    setv(31,78219)
    setv(27,0)
    setv(28,1)
    setv(32,0)
    setv(34,0)
    setv(35,0)
    setv(39,0)
    setv(45,0)
    setv(52,0)
    setv(56,32)
    setv(57,208)
    wh(IO,0x0484)
    dma(ART+192512,0x05000000,128)
    wh(IO+132,128)
    wh(IO+128,0xff77)
    stopsfx()
    setv(CUE_GATE,0)
    wh(IO+32,256)
    wh(IO+34,0)
    wh(IO+36,0)
    wh(IO+38,256)
    ww(IO+40,0)
    ww(IO+44,0)
    wh(IO+96,0)
    terrain()
    prev=0
    page=0
    previous=-1
    lastmode=-1
    while 1:
        keys=(rh(IO+304)^1023)&1023
        hit=keys&(prev^1023)
        prev=keys
        if get(0)==0:rand()
        step(keys,hit)
        music()
        sfx_tick()
        mode=get(0)
        key=mode+(get(27)<<3)+(get(28)<<5)+(get(39)<<7)
        if mode==1:
            who=get(1)
            key=key+(get(5+who*3)<<6)+(get(6+who*3)<<13)+(get(7+who*3)<<20)+get(56+who)+(get(MOVES+who)<<2)
        if mode==2:key=key+(get(8)<<6)+(get(9)<<13)+(get(10)<<20)
        if (mode==0)|(mode==8):key=key+(get(45)<<8)
        if mode==7:key=key+((get(63)&255)<<8)
        fresh=(mode!=lastmode)|(key!=previous)|get(75)
        setv(75,0)
        redraw=fresh|(mode==3)|(mode==4)|(mode==11)|(mode==12)|(get(34)>0)|(get(35)>0)
        if mode==6:setv(35,0)
        if redraw:
            draw(fresh)
            dst=0x0600a000
            if page:dst=0x06000000
            dma(FRAME,dst,9600)
        previous=key
        lastmode=mode
        while rh(IO+6)>=160:passwait=0
        while rh(IO+6)<160:passwait=0
        if redraw:page=1-page
        wh(IO+80,196)
        wh(IO+84,clamp(get(34),0,3))
        wh(IO,0x404+(page<<4))
