# Fixed-point simulation, native-resolution indexed graphics and PSG music.
# Memory-efficient advanced particles + weapon-specific polish.
# Features: Weapon Shop, Wind, Heatseeker, Napalm, score popups, screen flash,
# aim ghost, particle variety, SRAM high scores, two music tracks, difficulty levels.
IO=67108864
ART=134283264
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
NW=34
L_YOU=16
L_CPU=17
L_ANGLE=18
L_POWER=19
L_SHELL=20
L_RIGHTSONG=13
L_SOUND=14
L_BEST=15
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
    while rb(p):
        glyph(x,y,rb(p),c,z)
        x=x+6*z
        p=p+1
def number(x,y,v,c):
    if v>=100:
        h=0
        while v>=100:
            h=h+1
            v=v-100
        glyph(x,y,48+h,c,1)
        x=x+6
    t=0
    while v>=10:
        t=t+1
        v=v-10
    glyph(x,y,48+t,c,1)
    glyph(x+6,y,48+v,c,1)
def sine(a):
    return rb(ART+256+a)
def tx(who):
    if who==0:return get(56)
    return get(57)
def wbyte(w,f):
    return rb(ART+47104+w*8+f)
def ground(x,y):
    if (x<0)|(x>=240)|(y<20)|(y>=160):return 0
    c=rb(LAND+y*240+x)
    if c==15:return 1
    if c>=16:return 1
    return 0
def floorat(x):
    y=20
    while (y<159)&(ground(x,y)==0):y=y+1
    return y
def dirt(x,y):
    c=22
    if ((x*13+y*27+(x^y)*3)&31)<4:c=23
    if ((x*11+y*17)&63)==3:c=24
    return c
def terrain():
    dma(ART+4096,LAND,9600)
    h=116
    dest=114
    x=0
    while x<240:
        if (x&15)==0:dest=97+(rand()&31)
        if h<dest:h=h+1
        elif h>dest:h=h-1
        y=h
        while y<160:
            c=dirt(x,y)
            if y<h+3:c=17
            if y==h:c=19
            wb(LAND+y*240+x,c)
            y=y+1
        x=x+1
def icon(x,y,id):
    if (id<0)|(id>29):return 0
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
def logo(x,y):
    base=ART+209838
    j=0
    while j<40:
        i=0
        row=base+j*160
        while i<160:
            c=rb(row+i)
            if c:px(x+i,y+j,c)
            i=i+1
        j=j+1
def owned(w):
    i=0
    while i<4:
        if get(40+i)==w:return 1
        i=i+1
    return 0
def tank(who,angle):
    x=tx(who)
    y=floorat(x)-4
    c=27
    step=1
    if who:
        c=29
        step=-1
    rect(x-9,y+2,19,3,21)
    rect(x-8,y-1,17,4,c)
    rect(x-5,y-4,11,4,c)
    px(x-6,y+3,25)
    px(x-2,y+3,25)
    px(x+2,y+3,25)
    px(x+6,y+3,25)
    i=0
    while i<12:
        bx=x+step*((sine(90-angle)*i+64)>>7)
        by=y-4-((sine(angle)*i+64)>>7)
        px(bx,by,26)
        if (i&1)==0:px(bx+step,by,26)
        i=i+1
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
            wh(IO+98,25216)
            wh(IO+100,32768+a)
        if b:
            wh(IO+104,29504)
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
    if get(28)==0:return 0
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
    setv(59,(length>>7)+2)
def sfx_tick():
    if get(59)<=0:return 0
    setv(59,get(59)-1)
    if get(59)==0:
        wh(IO+198,0)
        wh(IO+258,0)
        wh(IO+130,2)
def shake():
    n=get(58)
    if n<=0:return 0
    n=n-1
    setv(58,n)
    if n==0:
        ww(IO+40,0)
        ww(IO+44,0)
        return 0
    mag=n
    if mag>4:mag=4
    ww(IO+40,(((rand()&7)-3)*mag)<<8)
    ww(IO+44,(((rand()&7)-3)*mag)<<8)
def launch_sfx(w):
    beh=wbyte(w,0)
    if wbyte(w,3):sfx(7)
    elif w==6:sfx(14)
    elif beh==23:sfx(16)
    elif beh==13:sfx(15)
    elif beh==20:sfx(5)
    elif wbyte(w,5):sfx(10)
    else:sfx(0)
def hitsfx(w):
    if get(62):return 0
    setv(62,1)
    beh=wbyte(w,0)
    if beh==8:sfx(13)
    elif beh==9:sfx(9)
    elif beh==11:sfx(8)
    elif beh==12:sfx(6)
    elif beh==20:sfx(5)
    elif (beh==24)|(beh==27):sfx(3)
    elif wbyte(w,5):sfx(10)
    elif wbyte(w,1)>=18:sfx(4)
    elif wbyte(w,1)>=14:sfx(3)
    elif wbyte(w,1)>=11:sfx(2)
    else:sfx(1)
def toggle():
    setv(28,1-get(28))
    if get(28):
        wh(IO+128,0xff77)
        wh(IO+130,2)
    else:
        wh(IO+128,0x8877)
        stopsfx()
def load_high():
    s=rb(SRAM)
    if s==0xAA:return rb(SRAM+1)+(rb(SRAM+2)<<8)
    return 0
def save_high(sc):
    wb(SRAM,0xAA)
    wb(SRAM+1,sc&255)
    wb(SRAM+2,(sc>>8)&255)
# Particle system: 12 particles starting at slot 140. Each uses 6 slots: x,y,vx,vy,life,color
def spawn_particles(x,y,n,kind):
    i=0
    while i<n:
        base=140+(i*6)
        if get(base+4)<=0:
            setv(base,x<<8)
            setv(base+1,y<<8)
            setv(base+2,((rand()&127)-64)<<1)
            setv(base+3,-((rand()&63)+20)<<1)
            setv(base+4,30+(rand()&15))
            c=31
            if kind==1:c=9
            if kind==2:c=22
            if kind==3:c=10
            if kind==4:c=26
            if kind==5:c=29
            if (rand()&3)==0:c=c+1
            setv(base+5,c)
        i=i+1
def update_particles():
    i=0
    while i<12:
        base=140+(i*6)
        life=get(base+4)
        if life>0:
            vx=get(base+2)
            vy=get(base+3)
            setv(base,get(base)+vx)
            setv(base+1,get(base+1)+vy)
            setv(base+3,vy+8)
            setv(base+4,life-1)
            iy=get(base+1)>>8
            if iy>150:
                setv(base+3,-(vy>>1))
                setv(base+1,150<<8)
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
            if life<10:c=c-1
            px(ix,iy,c)
            if (life&1)==0:px(ix+1,iy,c)
        i=i+1
def newgame():
    terrain()
    setv(56,32)
    setv(57,208)
    setv(17,24)
    setv(32,(rand()&31)-15)
    if get(52)==2:setv(0,1)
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
    i=0
    while i<4:
        setv(40+i,-1)
        setv(48+i,-1)
        i=i+1
    i=0
    while i<12:
        setv(140+(i*6)+4,0)
        i=i+1
    i=0
    while i<6:
        setv(80+(i<<3)+5,0)
        i=i+1
def launch(who,a,p):
    sign=1
    if who:sign=-1
    setv(11,(tx(who)<<8)+sign*(sine(90-a)*18))
    setv(12,((floorat(tx(who))-7)<<8)-sine(a)*18)
    setv(13,sign*((sine(90-a)*p)>>3))
    setv(14,-((sine(a)*p)>>3))
    setv(15,0)
    setv(16,0)
def advance(who,weapon):
    x=get(11)+get(13)
    y=get(12)+get(14)
    setv(11,x)
    setv(12,y)
    wind=get(32)
    setv(13,get(13)+(wind>>2))
    beh=wbyte(weapon,0)
    g=34
    if beh==25:g=18
    if (beh==14)|(beh==15)|(beh==16):g=12
    setv(14,get(14)+g)
    hm=wbyte(weapon,3)
    if hm:
        step=4
        if hm==2:step=8
        enemy=tx(1-who)
        if (get(11)>>8)<enemy:setv(13,get(13)+step)
        else:setv(13,get(13)-step)
        if (get(12)>>8)>get(21):setv(14,get(14)-2)
    if beh==21:
        if absolute((get(11)>>8)-tx(1-who))<10:
            if get(14)<80:setv(14,96)
    age=get(15)+1
    setv(15,age)
    ix=x>>8
    iy=y>>8
    if (ix<0)|(ix>=240)|(iy>=159)|(age>220):return 2
    enemy=tx(1-who)
    if (absolute(ix-enemy)<7)&(absolute(iy-get(21))<6):return 1
    if ground(ix,iy):
        pix=rb(LAND+iy*240+ix)
        if (pix==15)&(beh!=9)&(get(16)<3):
            setv(14,-(get(14)>>1)-16)
            setv(16,get(16)+1)
            setv(12,(iy-2)<<8)
            return 0
        dig=wbyte(weapon,4)
        if (dig>0)&(get(16)<dig)&((beh==14)|(beh==15)|(beh==16)):
            setv(16,get(16)+1)
            if beh==14:
                setv(14,46)
                setv(13,0)
            if beh==15:
                if tx(who)<enemy:setv(13,72)
                else:setv(13,-72)
                setv(14,6)
            if beh==16:
                if absolute((x>>8)-enemy)<14:
                    setv(14,-90)
                    setv(13,0)
                    setv(12,((y>>8)-6)<<8)
                    setv(16,dig)
                    return 0
                if tx(who)<enemy:setv(13,64)
                else:setv(13,-64)
                setv(14,8)
            return 0
        if (beh==17)&(get(16)<dig)&(get(14)>0):
            setv(14,-((get(14)*3)>>2))
            setv(12,(floorat(ix)-2)<<8)
            setv(16,get(16)+1)
            return 0
        if (beh==25)&(get(16)<10):
            setv(16,get(16)+1)
            setv(14,0)
            if get(13)>=0:setv(13,36)
            else:setv(13,-36)
            setv(12,(floorat(ix)-2)<<8)
            return 0
        return 1
    return 0
def blast(x,y,r,build):
    j=clamp(y-r,20,159)
    while j<=clamp(y+r,20,159):
        i=clamp(x-r,0,239)
        while i<=clamp(x+r,0,239):
            if (i-x)*(i-x)+(j-y)*(j-y)<=r*r:
                addr=j*240+i
                if build:wb(LAND+addr,dirt(i,j))
                else:wb(LAND+addr,rb(ART+4096+addr))
            i=i+1
        j=j+1
def addpts(x,y,w):
    if wbyte(w,5):return 0
    r=wbyte(w,1)
    dist=absolute(x-tx(1-get(1)))+(absolute(y-get(21))>>1)
    pts=clamp(18+r+wbyte(w,7)-dist,0,28)
    if get(22)+pts>42:pts=42-get(22)
    if pts<0:pts=0
    setv(22,get(22)+pts)
    setv(3+get(1),get(3+get(1))+pts)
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
def wall(x,y,h):
    j=0
    while j<h:
        i=-2
        while i<=2:
            xx=x+i
            yy=y-j
            if (xx>=0)&(xx<240)&(yy>=20)&(yy<160):wb(LAND+yy*240+xx,15)
            i=i+1
        j=j+1
def wedge(who):
    a=get(5+who*3)
    sign=1
    if who:sign=-1
    x=tx(who)
    y=floorat(x)-6
    i=0
    while i<36:
        half=2+(i>>3)
        cx=x+sign*((sine(90-a)*i)>>5)
        cy=y-((sine(a)*i)>>5)
        j=-half
        while j<=half:
            xx=cx+j
            yy=cy
            if (xx>=0)&(xx<240)&(yy>=20)&(yy<160):wb(LAND+yy*240+xx,rb(ART+4096+yy*240+xx))
            j=j+1
        i=i+1
def boom(x,y):
    w=get(54)
    beh=wbyte(w,0)
    r=wbyte(w,1)
    build=wbyte(w,5)
    if (get(61))&((beh==19)|(beh==26)):r=r>>1
    if r<=0:
        setv(19,x)
        setv(20,y)
        spawn_particles(x,y,4,0)
        return 0
    if build==2:wall(x,y,r+8)
    else:blast(x,y,r,build)
    if beh==4:
        i=1
        while i<6:
            blast(x,y+(i*5),8-i,0)
            i=i+1
    if beh==12:
        blast(x-10,y,4,0)
        blast(x+10,y,4,0)
        blast(x,y-8,4,0)
        blast(x-6,y+6,3,0)
        blast(x+6,y+6,3,0)
    if beh==18:
        blast(x-14,y+3,5,0)
        blast(x+12,y-2,5,0)
        blast(x-22,y+6,4,0)
        blast(x+18,y+5,4,0)
    if beh==20:
        blast(x-8,y-4,3,0)
        blast(x+7,y+5,3,0)
        blast(x-3,y+7,3,0)
        blast(x+9,y-2,3,0)
    if beh==11:
        foe=tx(1-get(1))
        if absolute(x-foe)+absolute(y-get(21))<34:
            blast((x+foe)>>1,(y+get(21))>>1,4,0)
            blast(foe,get(21),5,0)
    if beh==25:
        blast(x-8,y,4,0)
        blast(x+8,y,4,0)
    addpts(x,y,w)
    if get(1)==0:setv(24,x)
    setv(19,x)
    setv(20,y)
    pk=0
    if build:pk=2
    if beh==12:pk=3
    n=6+(r>>2)
    if n>12:n=12
    spawn_particles(x,y,n,pk)
    if r>get(55):setv(55,r)
    sk=r>>1
    if sk>8:sk=8
    if sk>get(58):setv(58,sk)
    if r>=16:setv(34,6)
    hitsfx(w)
def sbase(i):
    return 80+(i<<3)
def clear_shots():
    i=0
    while i<6:
        setv(sbase(i)+5,0)
        i=i+1
def spawn(x,y,vx,vy,extra,child):
    i=0
    while i<6:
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
            return 0
        i=i+1
    return 0
def step_shot(i):
    b=sbase(i)
    setv(11,get(b))
    setv(12,get(b+1))
    setv(13,get(b+2))
    setv(14,get(b+3))
    setv(15,get(b+4))
    setv(16,get(b+6))
    before=get(b+6)
    r=advance(get(1),get(54))
    setv(b,get(11))
    setv(b+1,get(12))
    setv(b+2,get(13))
    setv(b+3,get(14))
    setv(b+4,get(15))
    setv(b+6,get(16))
    if (r==0)&(before==0)&(get(16)==1):
        beh=wbyte(get(54),0)
        if beh==17:sfx(11)
    beh=wbyte(get(54),0)
    ix=get(11)>>8
    iy=get(12)>>8
    if (r==0)&(get(16)>before)&((beh==14)|(beh==15)|(beh==16)):blast(ix,iy,2,0)
    if (r==0)&(get(b+7)==0):
        dx=absolute(ix-tx(1-get(1)))
        dy=absolute(iy-get(21))
        if (beh==6)&(dx+dy<42):
            setv(b+5,0)
            burst(ix,iy,5)
            return 0
        if (beh==7)&(dx+dy<42):
            setv(b+5,0)
            spawn(ix<<8,iy<<8,-60,18,0,1)
            spawn(ix<<8,iy<<8,-20,32,0,1)
            spawn(ix<<8,iy<<8,20,32,0,1)
            spawn(ix<<8,iy<<8,60,18,0,1)
            sfx(12)
            return 0
        if (beh==11)&(dx+dy<30):
            setv(b+5,0)
            setv(61,0)
            boom(ix,iy)
            return 0
    return r
def burst(x,y,n):
    sfx(12)
    k=0
    while (k<n)&(k<5):
        spawn(x<<8,y<<8,((k*40)-60)<<1,-(30+(k*18)),0,1)
        k=k+1
def kill_shot(i,out):
    b=sbase(i)
    x=get(b)>>8
    y=get(b+1)>>8
    child=get(b+7)
    extra=get(b+6)
    setv(b+5,0)
    if out!=1:return 0
    beh=wbyte(get(54),0)
    if (beh==26)&(child==0):
        burst(x,y,5)
        return 0
    if (beh==13)&(child==0):
        spawn((x-18)<<8,14<<8,-8,48,0,1)
        spawn((x-8)<<8,10<<8,0,56,0,1)
        spawn(x<<8,8<<8,0,60,0,1)
        spawn((x+8)<<8,10<<8,8,56,0,1)
        spawn((x+18)<<8,14<<8,12,48,0,1)
        sfx(15)
        return 0
    setv(61,child)
    boom(x,y)
    if (beh==2)&(extra<4):spawn(x<<8,(y-3)<<8,0,-140,extra+1,1)
    if child:return 0
    if beh==19:burst(x,y,wbyte(get(54),2))
    return 0
def shots_left():
    n=0
    i=0
    while i<6:
        if get(sbase(i)+5):n=n+1
        i=i+1
    return n
def endvolley():
    setv(35,36)
    setv(36,get(22))
    setv(37,get(19)-8)
    setv(38,get(20)-12)
    if get(22)>=18:setv(34,8)
    if get(3)>load_high():save_high(get(3))
    setv(0,4)
    setv(18,34)
def fly():
    i=0
    while i<6:
        if get(sbase(i)+5):
            r=step_shot(i)
            if r:kill_shot(i,r)
        i=i+1
    if shots_left()==0:endvolley()
def cpuplan():
    w=get(48+(rand()&3))
    if w<0:w=0
    setv(10,w)
    setv(54,w)
    target=tx(0)
    err=36-(get(27)*4)
    target=target+((((rand()&31)-16)*err)>>4)
    best=9999
    a=33+(rand()&7)
    while a<=78:
        p=49
        while p<=98:
            launch(1,a,p)
            result=0
            while result==0:result=advance(1,w)
            score=absolute((get(11)>>8)-target)+(absolute((get(12)>>8)-get(21))>>2)
            if score<best:
                best=score
                setv(8,a)
                setv(9,p)
            p=p+7
        a=a+12
    spread=4-(get(27)>>1)
    if spread<1:spread=1
    setv(9,clamp(get(9)+(((rand()&15)-7)*spread),20,99))
    if (rand()&3)==0:shove(1,8-((rand()&1)<<4))
def shove(who,d):
    x=tx(who)+d
    if x<14:return 0
    if x>226:return 0
    if absolute(x-tx(1-who))<26:return 0
    if who==0:setv(56,x)
    else:setv(57,x)
    return 0
def fire():
    who=get(1)
    w=get(7+who*3)
    if w<0:w=0
    if w>33:w=0
    setv(54,w)
    setv(22,0)
    setv(55,0)
    setv(62,0)
    setv(21,floorat(tx(1-who))-4)
    beh=wbyte(w,0)
    if beh==5:
        wedge(who)
        sfx(10)
        endvolley()
        return 0
    if beh==24:
        sign=1
        if who:sign=-1
        boom(tx(who)+sign*8,floorat(tx(who))-4)
        endvolley()
        return 0
    clear_shots()
    n=wbyte(w,2)
    a=get(5+who*3)
    p=get(6+who*3)
    if (beh==1)|(beh==23):
        k=0
        step=5
        if beh==23:step=3
        while k<n:
            off=(k-(n>>1))*step
            pp=p
            if beh==23:pp=clamp(p-8+(k*3),22,99)
            launch(who,clamp(a+off,8,85),pp)
            spawn(get(11),get(12),get(13),get(14),0,0)
            k=k+1
    else:
        launch(who,a,p)
        spawn(get(11),get(12),get(13),get(14),0,0)
    setv(0,3)
    launch_sfx(w)
def step(keys,hit):
    mode=get(0)
    if hit&4:toggle()
    if mode==0:
        if hit&64:setv(45,0)
        if hit&128:setv(45,1)
        if hit&9:
            setv(45,get(45)&1)
            if get(45)==0:setv(0,8)
            else:setv(0,10)
        return 0
    if mode==8:
        if hit&64:setv(45,0)
        if hit&128:setv(45,1)
        if hit&1:
            if get(45)==0:setv(0,9)
            else:
                setv(52,2)
                newgame()
        if hit&8:setv(0,0)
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
            setv(0,9)
            return 0
        if (hit&16)|(hit&256):setv(33,get(33)+1)
        if (hit&32)|(hit&512):setv(33,get(33)-1)
        if hit&128:setv(33,get(33)+10)
        if hit&64:setv(33,get(33)-10)
        if get(33)<0:setv(33,get(33)+30)
        if get(33)>29:setv(33,get(33)-30)
        if hit&1:
            base=40
            slot=0
            while (slot<4)&(get(base+slot)>=0):slot=slot+1
            if slot<4:
                if owned(get(33))==0:setv(base+slot,get(33))
            else:
                i=0
                while i<4:
                    w=rand()&63
                    while w>=30:w=w-30
                    tries=0
                    while (tries<12)&(owned(w)|(get(48)==w)|(get(49)==w)|(get(50)==w)|(get(51)==w)):
                        w=w+1
                        if w>29:w=0
                        tries=tries+1
                    setv(48+i,w)
                    i=i+1
                setv(44,0)
                setv(7,get(40))
                setv(10,get(48))
                setv(17,24)
                setv(1,0)
                setv(0,1)
        return 0
    if mode==5:
        if hit&8:setv(0,get(26))
        return 0
    if mode==6:
        if hit&9:newgame()
        return 0
    if hit&8:
        setv(26,mode)
        setv(0,5)
        return 0
    if mode==1:
        who=get(1)
        if (keys&2)&(get(17)>0):
            if hit&32:
                shove(who,-8)
                setv(17,get(17)-8)
            if hit&16:
                shove(who,8)
                setv(17,get(17)-8)
        else:
            if (hit&240)|((get(25)&3)==0):
                delta=((keys>>4)&1)-((keys>>5)&1)
                power=((keys>>6)&1)-((keys>>7)&1)
                setv(5+who*3,clamp(get(5+who*3)+delta,5,85))
                setv(6+who*3,clamp(get(6+who*3)+power,20,99))
        if get(52)==2:
            w=get(7)
            if hit&256:w=w+1
            if hit&512:w=w-1
            if w<0:w=29
            if w>29:w=0
            setv(7,w)
        else:
            slot=get(44)
            if hit&256:slot=slot+1
            if hit&512:slot=slot-1
            if slot<0:slot=3
            if slot>3:slot=0
            setv(44,slot)
            base=40
            if who:base=48
            picked=get(base+slot)
            if picked<0:picked=0
            setv(7+who*3,picked)
        if hit&1:fire()
    elif mode==2:
        setv(18,get(18)-1)
        if get(18)==16:cpuplan()
        if get(18)<=0:fire()
    elif mode==3:fly()
    elif mode==4:
        setv(18,get(18)-1)
        if get(18)<=0:
            if get(52)==2:
                if get(2)>=10:setv(0,6)
                else:
                    setv(2,get(2)+1)
                    setv(17,24)
                    setv(1,0)
                    setv(0,1)
            elif get(1)==0:
                setv(1,1)
                setv(17,24)
                setv(21,floorat(tx(0))-4)
                if get(52)==0:
                    setv(18,40)
                    setv(0,2)
                else:setv(0,1)
            elif get(2)>=10:setv(0,6)
            else:
                setv(2,get(2)+1)
                setv(1,0)
                setv(17,24)
                setv(0,1)
                if (rand()&3)==0:setv(32,clamp(get(32)+((rand()&7)-3),-25,25))
    if get(34)>0:setv(34,get(34)-1)
    if get(35)>0:
        setv(35,get(35)-1)
        setv(38,get(38)-1)
    update_particles()
    setv(25,get(25)+1)
def panel(x,y,w,h):
    rect(x,y,w,h,0)
    rect(x,y,w,1,14)
    rect(x,y,2,h,27)
def hud():
    rect(0,0,240,14,0)
    rect(0,13,240,1,3)
    label(2,3,L_YOU,27,1)
    number(24,3,get(3),26)
    label(46,3,L_RND,25,1)
    number(66,3,get(2),31)
    glyph(80,3,47,14,1)
    glyph(88,3,49,25,1)
    glyph(94,3,48,25,1)
    foe=L_CPU
    if get(52)==1:foe=L_P2
    label(108,3,foe,29,1)
    number(128,3,get(4),26)
    if get(32)!=0:
        label(156,3,L_WIND,25,1)
        if get(32)<0:glyph(182,3,45,26,1)
        else:glyph(182,3,43,26,1)
        number(190,3,absolute(get(32)),26)
    rect(0,136,240,24,0)
    rect(0,136,240,1,3)
    who=get(1)
    wpn=get(7+3*who)
    if wpn<0:wpn=0
    if wpn>29:wpn=0
    icon(2,138,wpn)
    label(26,140,L_WNAME+wpn,31,1)
    label(26,150,L_ANGLE,25,1)
    number(60,150,get(5+3*who),26)
    label(96,150,L_POWER,25,1)
    number(132,150,get(6+3*who),26)
    glyph(176,150,48+(get(17)>>3),26,1)
def mark(x,y,on):
    if on:rect(x,y+2,8,8,31)
def title():
    rect(0,0,240,160,0)
    label(48,28,L_RIDGE,26,2)
    mark(28,80,get(45)==0)
    c=26
    if get(45)==0:c=31
    label(48,78,L_SOLO,c,2)
    mark(28,112,get(45)==1)
    c=26
    if get(45)==1:c=31
    label(48,110,L_HOWTO,c,2)
    label(96,146,L_STARTPLAY,25,1)
def playmenu():
    rect(0,0,240,160,0)
    label(66,16,L_PICK,31,2)
    mark(8,64,get(45)==0)
    c=19
    if get(45)==0:c=31
    label(24,62,L_ONE,c,2)
    mark(8,100,get(45)==1)
    c=29
    if get(45)==1:c=31
    label(24,98,L_PRAC,c,2)
    label(66,142,L_BACK,25,1)
def levelmenu():
    rect(0,0,240,160,0)
    label(102,16,L_CPU,31,2)
    label(84,48,L_LRLEVEL,25,1)
    glyph(114,70,48+get(27)+1,31,2)
    label(60,112,L_SHOPGO,27,1)
    label(66,138,L_BACK,25,1)
def helpmenu():
    rect(0,0,240,160,0)
    label(60,4,L_HOWTO,31,2)
    label(16,32,L_AIMHELP,26,1)
    label(16,46,L_POWERHELP,26,1)
    label(16,60,L_GUNHELP,26,1)
    label(16,74,L_FIREHELP,26,1)
    label(16,88,L_PLAYHINT,26,1)
    label(16,102,L_ROUNDS,25,1)
    label(16,118,L_MUSHELP,27,1)
    label(16,132,L_MUSOFF-get(28),26,1)
    label(66,148,L_BACK,25,1)
def shop():
    rect(0,0,240,160,0)
    label(4,2,L_SHOP,31,1)
    n=0
    i=0
    while i<4:
        if get(40+i)>=0:n=n+1
        i=i+1
    glyph(196,2,48+n,26,1)
    glyph(204,2,47,25,1)
    glyph(212,2,52,25,1)
    id=0
    while id<30:
        col=id
        row=0
        while col>=10:
            col=col-10
            row=row+1
        x=6+col*23
        y=14+row*23
        icon(x,y,id)
        if owned(id):rect(x+16,y+16,4,4,31)
        id=id+1
    sel=get(33)
    col=sel
    row=0
    while col>=10:
        col=col-10
        row=row+1
    x=5+col*23
    y=13+row*23
    rect(x,y,23,1,27)
    rect(x,y+22,23,1,27)
    rect(x,y,1,22,27)
    rect(x+22,y,1,22,27)
    label(8,88,L_WNAME+sel,31,1)
    label(8,100,L_WDESC+sel,25,1)
    i=0
    while i<4:
        slot=get(40+i)
        if slot>=0:icon(8+i*26,114,slot)
        i=i+1
    if n==4:label(8,142,L_SHOPGO,27,1)
    else:label(8,142,L_SHOPHINT2,25,1)
def draw_ghost():
    if get(0)!=1:return 0
    who=get(1)
    a=get(5+who*3)
    p=get(6+who*3)
    ox=get(11)
    oy=get(12)
    ovx=get(13)
    ovy=get(14)
    launch(who,a,p)
    i=0
    while i<18:
        advance(who,get(7+who*3))
        ix=get(11)>>8
        iy=get(12)>>8
        if (i&2)==0:px(ix,iy,14)
        i=i+1
    setv(11,ox)
    setv(12,oy)
    setv(13,ovx)
    setv(14,ovy)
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
def draw(fresh):
    mode=get(0)
    if (mode==0)|(mode==7)|(mode==8)|(mode==9)|(mode==10):
        rect(0,0,240,160,0)
        if mode==0:title()
        elif mode==8:playmenu()
        elif mode==9:levelmenu()
        elif mode==10:helpmenu()
        else:shop()
        return 0
    if fresh:
        dma(LAND,FRAME,9600)
    else:
        dma(33633024,FRAME,9600)
    if fresh:
        tank(0,get(5))
        tank(1,get(8))
        hud()
        if (mode==3)|(mode==4):dma(FRAME,33633024,9600)
    if get(34)>0:
        c=31
        if (get(34)&1)==0:c=9
        rect(0,0,240,160,c)
    draw_particles()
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
        if w>33:w=0
        label(4,17,L_WDESC+w,31,1)
        label(4,28,L_PLAYHINT,27,1)
        glyph(168,28,48+(get(17)>>3),26,1)
    elif mode==2:label(4,17,L_CPUAIM,29,1)
    elif mode==3:
        w=get(54)
        col=wbyte(w,6)
        i=0
        while i<6:
            b=sbase(i)
            if get(b+5):
                x=get(b)>>8
                y=get(b+1)>>8
                dx=get(b+2)
                dy=get(b+3)
                px(x-(dx>>8),y-(dy>>8),col)
                px(x-((dx*3)>>9),y-((dy*3)>>9),col)
                rect(x-1,y-1,3,3,31)
                if y<14:px(x,15,31)
            i=i+1
    elif mode==4:
        x=get(19)
        y=get(20)
        left=get(18)
        age=34-left
        if age<0:age=0
        rad=2+((age*get(55))>>3)
        if rad>36:rad=36
        col=9
        beh=wbyte(get(54),0)
        if wbyte(get(54),5):col=22
        if beh==12:col=29
        if beh==8:col=26
        if beh==11:col=31
        if (get(55)>0)&(x>=0)&(x<240)&(left>4):
            ring(x,y,rad,col)
            if rad>6:ring(x,y,rad>>1,31)
            k=1+(age>>1)
            i=0
            while i<8:
                a=(i&1)*2-1
                b=((i>>1)&1)*2-1
                px(x+k*a,y+(k*b>>1),31)
                px(x+(k*a>>1),y+k*b,col)
                i=i+1
        if get(22)>0:
            label(4,17,L_POINTS,26,1)
            number(46,17,get(22),31)
        else:label(4,17,L_MISS,25,1)
    if get(35)>0:
        c=31
        if get(35)<15:c=26
        number(get(37),get(38),get(36),c)
        glyph(get(37)-6,get(38),43,c,1)
    elif mode==5:
        panel(20,28,200,104)
        label(84,36,L_PAUSED,31,2)
        label(66,58,L_RESUME,26,1)
        label(57,74,L_MUSHELP,25,1)
        label(93,92,L_MUSOFF-get(28),27,1)
    elif mode==6:
        panel(12,30,216,108)
        msg=L_DRAW
        x=66
        if get(3)>get(4):msg=L_RANGEWON
        if get(3)<get(4):
            msg=L_CPUWINS
            x=72
            if get(52)==1:
                msg=L_P2WINS
                x=78
        label(x,38,msg,31,2)
        label(36,68,L_YOU,27,1)
        number(60,68,get(3),26)
        foe=L_CPU
        if get(52)==1:foe=L_P2
        label(112,68,foe,29,1)
        number(136,68,get(4),26)
        label(90,90,L_REMATCH,26,1)
        label(90,106,L_AGAIN,25,1)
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
    wh(IO+130,2)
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
    while 1:
        keys=(rh(IO+304)^1023)&1023
        hit=keys&(prev^1023)
        prev=keys
        if get(0)==0:rand()
        step(keys,hit)
        music()
        sfx_tick()
        shake()
        mode=get(0)
        key=mode+(get(27)<<3)+(get(28)<<5)+(get(39)<<7)
        if mode==1:
            who=get(1)
            key=key+(get(5+who*3)<<6)+(get(6+who*3)<<13)+(get(7+who*3)<<20)+get(56+who)+(get(17)<<2)
        if mode==2:key=key+(get(8)<<6)+(get(9)<<13)+(get(10)<<20)
        if (mode==0)|(mode==8):key=key+(get(45)<<8)
        if mode==7:key=key+((get(63)&255)<<8)
        fresh=key!=previous
        redraw=fresh|(mode==3)|(mode==4)|(get(34)>0)|(get(35)>0)
        if redraw:
            draw(fresh)
            dst=0x0600a000
            if page:dst=0x06000000
            dma(FRAME,dst,9600)
        previous=key
        while rh(IO+6)>=160:passwait=0
        while rh(IO+6)<160:passwait=0
        if redraw:page=1-page
        wh(IO,0x404+(page<<4))
