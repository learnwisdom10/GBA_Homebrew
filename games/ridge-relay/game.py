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
    p=ART+1792+idx*32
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
    if who==0:return 29
    return 210
def ground(x,y):
    if (x<0)|(x>=240)|(y<20)|(y>=160):return 0
    return rb(LAND+y*240+x)>=16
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
def tank(who,angle):
    x=tx(who)
    y=floorat(x)-4
    c=27
    step=1
    if who:
        c=29
        step=-1
    rect(x-7,y+1,15,4,21)
    rect(x-6,y,13,3,c)
    rect(x-4,y-4,9,5,c)
    px(x-5,y+3,25)
    px(x-2,y+3,25)
    px(x+1,y+3,25)
    px(x+4,y+3,25)
    i=0
    while i<11:
        bx=x+step*((sine(90-angle)*i+64)>>7)
        by=y-3-((sine(angle)*i+64)>>7)
        px(bx,by,26)
        if (i&1)==0:px(bx+step,by,26)
        i=i+1
    px(x-5,y+2,25)
    px(x,y+2,25)
    px(x+5,y+2,25)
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
def toggle():
    setv(28,1-get(28))
    if get(28):wh(IO+128,0xff77)
    else:wh(IO+128,0x8877)
def load_high():
    s=rb(SRAM)
    if s==0xAA:return rb(SRAM+1)+(rb(SRAM+2)<<8)
    return 0
def save_high(sc):
    wb(SRAM,0xAA)
    wb(SRAM+1,sc&255)
    wb(SRAM+2,(sc>>8)&255)
# Particle system: 12 particles starting at slot 60. Each uses 6 slots: x,y,vx,vy,life,color
def spawn_particles(x,y,n,kind):
    i=0
    while i<n:
        base=60+(i*6)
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
        base=60+(i*6)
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
        base=60+(i*6)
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
    setv(32,(rand()&31)-15)
    setv(0,7)
    setv(1,0)
    setv(2,1)
    setv(3,0)
    setv(4,0)
    setv(5,45)
    setv(6,72)
    setv(7,0)
    setv(8,45)
    setv(9,75)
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
    setv(39,0)
    i=0
    while i<8:
        setv(40+i,-1)
        setv(48+i,-1)
        i=i+1
    i=0
    while i<12:
        setv(60+(i*6)+4,0)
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
    setv(14,get(14)+34)
    if weapon==6:
        enemy=tx(1-who)
        if (get(11)>>8)<enemy:setv(13,get(13)+3)
        else:setv(13,get(13)-3)
    age=get(15)+1
    setv(15,age)
    ix=x>>8
    iy=y>>8
    if (ix<0)|(ix>=240)|(iy>=159)|(age>240):return 2
    enemy=tx(1-who)
    if (absolute(ix-enemy)<6)&(absolute(iy-get(21))<5):return 1
    if ground(ix,iy):
        if (weapon==2)&(get(16)==0)&(get(14)>0):
            setv(14,-((get(14)*3)>>2))
            setv(12,(floorat(ix)-2)<<8)
            setv(16,1)
            return 0
        if (weapon==4)&(get(16)<5):
            setv(16,get(16)+1)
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
def resolve(out):
    x=get(11)>>8
    y=get(12)>>8
    w=get(7+3*get(1))
    if get(1)==0:setv(24,x)
    setv(19,x)
    setv(20,y)
    setv(22,0)
    if out==1:
        r=11
        if w==1:r=19
        if w==2:r=15
        if w==4:r=16
        if w==5:r=17
        if w==6:r=13
        if w==7:r=18
        dist=absolute(x-tx(1-get(1)))+(absolute(y-get(21))>>1)
        points=clamp(32+r-dist,0,36)
        if w==3:
            blast(x-14,y+2,8,0)
            blast(x+14,y+2,8,0)
            points=clamp(51-dist,0,31)
        if w==7:
            blast(x,y,r+2,0)
        blast(x,y,r,w==5)
        setv(3+get(1),get(3+get(1))+points)
        setv(22,points)
        setv(35,40)
        setv(36,points)
        setv(37,x-8)
        setv(38,y-10)
        if points>=20:setv(34,8)
        # Weapon-specific particle polish
        kind=0
        n=6
        if w==1:kind=1
        if w==2:kind=3
        if w==3:kind=4
        if w==5:kind=2
        if w==6:kind=5
        if w==7:kind=3
        if w==1:n=10
        if w==7:n=9
        spawn_particles(x,y,n,kind)
        if get(3)>load_high():save_high(get(3))
    noise(1)
    setv(0,4)
    setv(18,39)
def cpuplan():
    w=get(48+(rand()&3))
    if w<0:w=0
    setv(10,w)
    target=tx(0)
    err=28-(get(27)*10)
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
            p=p+5
        a=a+10
    spread=3-get(27)
    setv(9,clamp(get(9)+(((rand()&15)-7)*spread),20,99))
def fire():
    who=get(1)
    setv(21,floorat(tx(1-who))-4)
    launch(who,get(5+who*3),get(6+who*3))
    setv(0,3)
    noise(0)
def step(keys,hit):
    mode=get(0)
    if hit&4:toggle()
    if mode==0:
        if hit&768:setv(27,(get(27)+1)&3)
        if get(27)==3:setv(27,0)
        if hit&9:newgame()
        if hit&16:setv(39,1-get(39))
        return 0
    if mode==7:
        if hit&768:setv(33,(get(33)+1)&7)
        if hit&1:
            slot=0
            while (slot<4)&(get(40+slot)>=0):slot=slot+1
            if slot<4:setv(40+slot,get(33))
            else:
                i=0
                while i<4:
                    setv(48+i,rand()&7)
                    i=i+1
                setv(44,0)
                setv(7,get(40))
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
        if (hit&240)|((get(25)&3)==0):
            delta=((keys>>4)&1)-((keys>>5)&1)
            power=((keys>>6)&1)-((keys>>7)&1)
            setv(5,clamp(get(5)+delta,5,85))
            setv(6,clamp(get(6)+power,20,99))
        slot=get(44)
        if hit&256:slot=slot+1
        if hit&512:slot=slot-1
        if slot<0:slot=3
        if slot>3:slot=0
        setv(44,slot)
        picked=get(40+slot)
        if picked<0:picked=0
        setv(7,picked)
        if hit&1:fire()
    elif mode==2:
        setv(18,get(18)-1)
        if get(18)==16:cpuplan()
        if get(18)<=0:fire()
    elif mode==3:
        out=advance(get(1),get(7+3*get(1)))
        if out:resolve(out)
    elif mode==4:
        setv(18,get(18)-1)
        if get(18)<=0:
            if get(1)==0:
                setv(1,1)
                setv(21,floorat(tx(0))-4)
                setv(18,46)
                setv(0,2)
            elif get(2)==8:setv(0,6)
            else:
                setv(2,get(2)+1)
                setv(1,0)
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
    glyph(88,3,56,25,1)
    label(100,3,L_CPU,29,1)
    number(122,3,get(4),26)
    if get(32)!=0:
        label(150,3,L_WIND,25,1)
        if get(32)<0:glyph(176,3,45,26,1)
        else:glyph(176,3,43,26,1)
        number(184,3,absolute(get(32)),26)
    rect(0,146,240,14,0)
    rect(0,146,240,1,3)
    who=get(1)
    wpn=get(7+3*who)
    if wpn<0:wpn=0
    if wpn>7:wpn=0
    label(2,150,L_SHELL+wpn,31,1)
    label(76,150,L_ANGLE,25,1)
    number(110,150,get(5+3*who),26)
    label(134,150,L_POWER,25,1)
    number(168,150,get(6+3*who),26)
def title():
    label(54,2,L_RIDGE,26,2)
    panel(4,18,232,138)
    label(78,24,L_SOLO,27,1)
    label(16,36,L_HOWTO,31,1)
    label(16,48,L_AIMHELP,26,1)
    label(16,58,L_POWERHELP,26,1)
    label(16,68,L_GUNHELP,26,1)
    label(16,78,L_FIREHELP,26,1)
    label(16,88,L_ROUNDS,25,1)
    rect(16,100,200,1,3)
    label(16,106,L_STARTPLAY,27,1)
    label(16,118,L_LRLEVEL,27,1)
    label(120,118,L_SCOUT+get(27),31,1)
    label(16,130,L_RIGHTSONG,27,1)
    label(120,130,L_SUNSET+get(39),31,1)
    label(16,142,L_SOUND,27,1)
    label(64,142,L_MUSOFF-get(28),26,1)
    label(140,142,L_BEST,25,1)
    number(168,142,load_high(),26)
def shop():
    panel(6,6,228,148)
    label(18,12,L_SHOP,31,1)
    n=0
    i=0
    while i<4:
        if get(40+i)>=0:n=n+1
        i=i+1
    glyph(176,12,48+n,26,1)
    glyph(184,12,47,25,1)
    glyph(192,12,52,25,1)
    label(18,26,L_SHOPHINT1,26,1)
    if n==4:label(18,36,L_SHOPGO,27,1)
    else:label(18,36,L_SHOPHINT2,27,1)
    w=get(33)
    label(18,50,L_SHELL+w,31,2)
    label(18,70,L_DESC+w,27,1)
    label(18,84,L_LOADOUT,25,1)
    i=0
    while i<4:
        y=98+i*12
        glyph(18,y,49+i,25,1)
        slot=get(40+i)
        if slot<0:label(32,y,L_OPEN,25,1)
        else:label(32,y,L_SHELL+slot,26,1)
        i=i+1
def draw_ghost():
    if get(0)!=1:return 0
    who=0
    a=get(5)
    p=get(6)
    ox=get(11)
    oy=get(12)
    ovx=get(13)
    ovy=get(14)
    launch(who,a,p)
    i=0
    while i<18:
        advance(who,get(7))
        ix=get(11)>>8
        iy=get(12)>>8
        if (i&2)==0:px(ix,iy,14)
        i=i+1
    setv(11,ox)
    setv(12,oy)
    setv(13,ovx)
    setv(14,ovy)
def draw(fresh):
    mode=get(0)
    if (mode==0)|(mode==7):
        dma(LAND,FRAME,9600)
        if mode==0:title()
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
        w=get(7)
        if w<0:w=0
        if w>7:w=0
        label(4,17,L_DESC+w,31,1)
        label(4,28,L_PLAYHINT,27,1)
    elif mode==2:label(4,17,L_CPUAIM,29,1)
    elif mode==3:
        x=get(11)>>8
        y=get(12)>>8
        dx=get(13)
        dy=get(14)
        w=get(7+3*get(1))
        # Weapon-colored trail polish
        trail=9
        if w==1:trail=10
        if w==6:trail=26
        if w==7:trail=29
        i=1
        while i<6:
            px(x-((dx*i)>>9),y-((dy*i)>>9),trail)
            if (i&1)==0:px(x-((dx*i)>>9)+1,y-((dy*i)>>9),trail+1)
            i=i+1
        # Projectile core color by weapon
        core=31
        if w==6:core=26
        if w==7:core=29
        rect(x-1,y-1,3,3,core)
        if y<14:px(x,15,31)
    elif mode==4:
        x=get(19)
        y=get(20)
        if (get(18)>22)&(x>=0)&(x<240):
            k=1+((39-get(18))>>1)
            i=0
            while i<14:
                a=(i&1)*2-1
                b=((i>>1)&1)*2-1
                c=31
                if (i&3)==0:c=9
                if (i&3)==1:c=10
                px(x+k*a,y+(k*b>>1),c)
                px(x+(k*a>>1),y+k*b,c)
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
        label(x,38,msg,31,2)
        label(36,68,L_YOU,27,1)
        number(60,68,get(3),26)
        label(112,68,L_CPU,29,1)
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
    wh(IO,0x0484)
    dma(ART,0x05000000,16)
    wh(IO+132,128)
    wh(IO+128,0xff77)
    wh(IO+130,2)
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
        mode=get(0)
        key=mode+(get(27)<<3)+(get(28)<<5)+(get(39)<<7)
        if mode==1:key=key+(get(5)<<6)+(get(6)<<13)+(get(7)<<20)
        if mode==2:key=key+(get(8)<<6)+(get(9)<<13)+(get(10)<<20)
        fresh=key!=previous
        redraw=fresh|(mode==0)|(mode==3)|(mode==4)|(mode==7)|(get(34)>0)|(get(35)>0)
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
