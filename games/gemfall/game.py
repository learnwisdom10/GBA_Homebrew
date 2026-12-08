# Gemfall: original match-3 for the GBA.
# Rules follow the public classic / blitz / zen / quest set:
# flame (line of 4), star (L or T), nova (line of 5), and special combos.
IO=67108864
IRQ_HANDLER=134217932
BIOS_IRQ_VECTOR=50364412
VBLANK_UNITS=4389
SECOND_UNITS=262144
HINT_DELAY=300
ART=134283264
FRAME=33554432
S=33652736
SRAM=234881024
GEM=134299648
GRID_GEM=134402048
LAB=134395392
MUS=134296832
SFX=134297088
QUEST_ART=134297600
CLASSIC_ART=134298112
QUEST_COUNT=12
TITLEBG=134316032
PLAYBG=134356992
OX=0
OY=0
GS=20
SPR=400
K_RNG=1
K_MODE=2
K_KIND=3
K_CX=4
K_CY=5
K_SEL=6
K_SX=7
K_SY=8
K_SCORE=9
K_LEVEL=10
K_CHAIN=11
K_MOVES=12
K_QID=13
K_PROG=14
K_GOAL=15
K_ANIM=16
K_ANIMT=17
K_AX=18
K_AY=19
K_BX=20
K_BY=21
K_MULT=22
K_TIME=23
K_BC=24
K_BB=25
K_BZ=26
K_SND=27
K_MUSP=28
K_MUST=29
K_MENU=30
K_POPV=31
K_POPX=32
K_POPY=33
K_POP=34
K_SHAKE=35
K_IDLE=36
K_HINT=37
K_H1X=38
K_H1Y=39
K_H2X=40
K_H2Y=41
K_BASE=42
K_REASON=43
K_TICK=44
K_PHASE=45
K_CASC=46
K_PMOVE=47
K_BSTEP=48
K_SHUF=49
K_QMASK=51
K_HELP=52
K_NOMV=53
K_NEW=55
K_PREF=56
K_PX=57
K_PY=58
K_LAST=59
K_REP=60
K_RDIR=61
K_SUB=62
K_BF=63
K_BGM=64
K_SFK=65
K_SFS=66
K_SFW=67
K_SPN=68
K_QUEST_MENU=69
K_FRAME=70
K_CLOCK=71
K_KEYS=72
K_SAMPLED_KEYS=73
K_INPUT_READ=74
K_INPUT_WRITE=75
K_HINT_WAIT=76
K_HINT_VALID=77
K_AUTO_HINT=78
K_SETTINGS_ROW=79
K_PREV_BEST=864
K_BEST_CHAIN=865
K_VICTORY=866
K_SETTINGS_RETURN=868
K_AWARDS=869
K_AWARD_UNTIL=870
K_NAMES=871
K_LAST_NAME=876
K_NAME_EDIT=877
K_NAME_POS=878
K_NAME_DEST=879
K_NAME_PENDING=880
K_MEDALS=881
K_RUN_MEDAL=882
K_TURNS=883
K_FROST_TURNS=884
K_FROST_HP=885
K_FROST_TOUCH=886
K_STAGE=887
K_STAGE_LIMIT=888
K_STAGE_SEED=889
K_STAGE_CHAIN=890
K_STAGE_COLOR=891
K_STATE_END=892
K_B=80
K_O=160
K_M=240
K_F=320
K_IH=400
K_IV=480
K_SP=560
K_PR=640
K_EX=720
K_INPUT=800
INPUT_MASK=31
L_TITLE=0
L_CLASSIC=1
L_BLITZ=2
L_ZEN=3
L_QUESTS=4
L_HOW=5
L_MATCH3=6
L_SWAPHELP=7
L_FLAMERULE=8
L_FLAMEB=9
L_NOVARULE=10
L_NOVAC=11
L_STARRULE=12
L_STARC=13
L_COMBINE=14
L_BURST=15
L_WIDE=16
L_FULL=17
L_CONTROLS=18
L_STARTP=19
L_SELECTS=20
L_SCORE=21
L_LEVEL=22
L_BEST=23
L_TIME=24
L_MOVES=25
L_MULTI=26
L_CHAIN=27
L_PAUSED=28
L_RESUME=29
L_QUIT=30
L_YOUWIN=31
L_TIMEUP=32
L_NOMOVES=33
L_GOAL=34
L_RETRY=35
L_SNDON=36
L_SNDOFF=37
L_SPARK=38
L_QDESC=46
L_CLEARED=54
L_FAILED=55
L_ESCAPED=56
L_OUT=57
L_NEWBEST=58
L_ONEMIN=59
L_ENDLESS=60
L_CLIMB=61
L_SELECTQ=62
L_ANEXT=63
L_APLAY=64
L_GO=65
L_BACK=66
L_SHUFFLE=68
L_X=69
L_LV=70
L_ICE=71
L_GOLD=72
L_FREE=73
L_MADE=74
L_HOME=75
L_SPEC=76
L_TOGGLE=78
L_FRENZY=79
L_WILD=80
L_DPAD_SWAP=81
L_B_CANCEL=82
L_RED=83
L_FLAMES=84
L_STARS=85
L_WINGS_RISE=86
L_MATCH_WINGS=87
L_MATCH_ROCKS=88
L_MATCH_GOLD=89
L_ICE_HELP=90
L_HINT_KEY=91
L_HINT_HELP=92
L_HINT_SWAP=93
L_SETTINGS=94
L_EFFECTS=95
L_AUTO_HINTS=96
L_ON=97
L_OFF=98
L_PREV_BEST=99
L_BEST_CHAIN=100
L_ICE_LEFT=101
L_PAUSE_SETTINGS=103
L_AWARDS=104
L_OPEN_AWARDS=105
L_AWARD_FIRST=106
L_AWARD_EARNED=114
L_INITIALS=115
L_NAME_KEYS=116
L_NAME_SAVE=117
L_NAME_SKIP=118
L_OPEN_INITIALS=119
L_NEW_QUEST=120
L_NEW_GOAL=124
L_FROST_HELP=128
L_RELIC_HELP=129
L_MIXED_HELP=130
L_COMBO_HELP=131
L_LOCKED_TRIAL=132
L_MEDAL_BRONZE=133
L_MEDAL_SILVER=134
L_MEDAL_GOLD=135
L_NEXT_SILVER=136
L_NEXT_GOLD=137
L_SWAPS_LEFT=138
L_SECONDS_LEFT=139
L_SWAPS_MAX=140
L_MAX_MEDAL=141
L_RELIC=142
L_CRYSTAL=143
L_COMBOS=144
L_CHAIN_MIN=145
L_FROST_SPREAD=146
L_ARCADE=147
L_RECORD=148
L_HELP_DETAILS=149
L_SETTINGS_DETAILS=150
L_MENU=151
L_RETRY_WORD=152
L_QUEST_CLEARED=153
L_PERSONAL_BEST=154
L_SFX_OFF=155
L_SAVE_WORD=156
L_SKIP_WORD=157
L_NEXT_WORD=158
L_PLAY_WORD=159
L_STAGE_NAME=160
L_STAGE_RULE=166
L_STAGE_COLOR=172
L_POINTS=179
L_SPECIALS=180
L_CASCADES=181
L_SECONDS=182
L_RETRY_LEVEL=183
STAGE_SCORE=0
STAGE_COLOR=1
STAGE_ICE=2
STAGE_FORGE=3
STAGE_GOLD=4
STAGE_DASH=5
STAGE_COUNT=6
UI_SHADOW=48
UI_INK=49
UI_PANEL=50
UI_ACTIVE=51
UI_RULE=52
UI_BRASS=53
UI_GOLD=54
UI_MINT_DARK=55
UI_MUTED=56
UI_HEADER=58
def get(i):
    return rw(S+(i<<2))
def setv(i,v):
    ww(S+(i<<2),v)
def gi(x,y):
    return y*8+x
def cell(x,y):
    return get(K_B+gi(x,y))
def setcell(x,y,v):
    setv(K_B+gi(x,y),v)
def over(x,y):
    return get(K_O+gi(x,y))
def setover(x,y,v):
    setv(K_O+gi(x,y),v)
def marked(x,y):
    return get(K_M+gi(x,y))
def setmark(x,y,v):
    setv(K_M+gi(x,y),v)
def fall(x,y):
    return get(K_F+gi(x,y))
def setfall(x,y,v):
    setv(K_F+gi(x,y),v)
def divide(n,d):
    if d<=0:return 0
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
def mod(n,d):
    if d<=0:return 0
    if n<0:n=0
    return n-divide(n,d)*d
def absolute(x):
    if x<0:return -x
    return x
def rand():
    x=(get(K_RNG)*1664525+1013904223)&2147483647
    setv(K_RNG,x)
    return x>>12
def dma(src,dst,words):
    ww(IO+212,src)
    ww(IO+216,dst)
    ww(IO+220,2147483648+67108864+words)
def vblank_irq():
    # The BIOS calls this ARM function once per VBlank. Keep the queue
    # producer independent of the game's drawing and animation work.
    wh(IO+514,1)
    frame=get(K_FRAME)+1
    setv(K_FRAME,frame)
    keys=(rh(IO+304)^1023)&1023
    if keys!=get(K_SAMPLED_KEYS):
        write=get(K_INPUT_WRITE)
        next_write=(write+1)&INPUT_MASK
        if next_write!=get(K_INPUT_READ):
            setv(K_INPUT+write*2,frame)
            setv(K_INPUT+write*2+1,keys)
            setv(K_SAMPLED_KEYS,keys)
            setv(K_INPUT_WRITE,next_write)
def blocking(x,y):
    o=over(x,y)
    if o==4:return 1
    if o==5:return 1
    if o==7:return 1
    return 0
def color_only(v):
    if v==30:return 0
    if v>=21:
        if v<=27:return v-20
        return 0
    if v>=11:
        if v<=17:return v-10
        return 0
    if v>=1:
        if v<=7:return v
    return 0
def color_of(x,y):
    if x<0:return 0
    if y<0:return 0
    if x>7:return 0
    if y>7:return 0
    if blocking(x,y)|(over(x,y)==6):return 0
    return color_only(cell(x,y))
def is_flame(v):
    if v<11:return 0
    if v>17:return 0
    return 1
def is_star(v):
    if v<21:return 0
    if v>27:return 0
    return 1
def is_hyper(v):
    if v==30:return 1
    return 0
def is_power(v):
    if is_hyper(v):return 1
    if is_flame(v):return 1
    if is_star(v):return 1
    return 0
def can_pick(x,y):
    if cell(x,y)==0:return 0
    if blocking(x,y)|(over(x,y)==6):return 0
    return 1
def swap_pair(x1,y1,x2,y2):
    a=cell(x1,y1)
    b=cell(x2,y2)
    setcell(x1,y1,b)
    setcell(x2,y2,a)
    a=over(x1,y1)
    b=over(x2,y2)
    setover(x1,y1,b)
    setover(x2,y2,a)
def adjacent(x1,y1,x2,y2):
    if absolute(x1-x2)+absolute(y1-y2)==1:return 1
    return 0
def runlen(x,y,dx,dy):
    c=color_of(x,y)
    if c==0:return 0
    n=1
    i=1
    stop=0
    while stop==0:
        xx=x-dx*i
        yy=y-dy*i
        if xx<0:stop=1
        elif yy<0:stop=1
        elif xx>7:stop=1
        elif yy>7:stop=1
        elif color_of(xx,yy)!=c:stop=1
        else:
            n=n+1
            i=i+1
    i=1
    stop=0
    while stop==0:
        xx=x+dx*i
        yy=y+dy*i
        if xx<0:stop=1
        elif yy<0:stop=1
        elif xx>7:stop=1
        elif yy>7:stop=1
        elif color_of(xx,yy)!=c:stop=1
        else:
            n=n+1
            i=i+1
    return n
def line_at(x,y):
    if runlen(x,y,1,0)>=3:return 1
    if runlen(x,y,0,1)>=3:return 1
    return 0
def legal(x1,y1,x2,y2):
    if can_pick(x1,y1)==0:return 0
    if can_pick(x2,y2)==0:return 0
    a=cell(x1,y1)
    b=cell(x2,y2)
    if is_hyper(a):return 1
    if is_hyper(b):return 1
    if is_power(a)&is_power(b):return 1
    swap_pair(x1,y1,x2,y2)
    m=0
    if line_at(x1,y1):m=1
    if line_at(x2,y2):m=1
    swap_pair(x1,y1,x2,y2)
    return m
def has_move():
    y=0
    while y<8:
        x=0
        while x<8:
            if x<7:
                if legal(x,y,x+1,y):return 1
            if y<7:
                if legal(x,y,x,y+1):return 1
            x=x+1
        y=y+1
    return 0
def find_hint():
    y=0
    while y<8:
        x=0
        while x<8:
            if x<7:
                if legal(x,y,x+1,y):
                    setv(K_H1X,x)
                    setv(K_H1Y,y)
                    setv(K_H2X,x+1)
                    setv(K_H2Y,y)
                    return 1
            if y<7:
                if legal(x,y,x,y+1):
                    setv(K_H1X,x)
                    setv(K_H1Y,y)
                    setv(K_H2X,x)
                    setv(K_H2Y,y+1)
                    return 1
            x=x+1
        y=y+1
    return 0
def clear_flags():
    i=0
    while i<64:
        setv(K_M+i,0)
        setv(K_SP+i,0)
        setv(K_PR+i,0)
        setv(K_EX+i,0)
        setv(K_IH+i,0)
        setv(K_IV+i,0)
        i=i+1
def any_mark():
    i=0
    while i<64:
        if get(K_M+i):return 1
        i=i+1
    return 0
def analyze():
    clear_flags()
    found=0
    y=0
    while y<8:
        x=0
        while x<8:
            c=color_of(x,y)
            if c!=0:
                left=0
                if x>0:
                    if color_of(x-1,y)==c:left=1
                if left==0:
                    n=1
                    stop=0
                    while stop==0:
                        if x+n>=8:stop=1
                        elif color_of(x+n,y)!=c:stop=1
                        else:n=n+1
                    if n>=3:
                        found=1
                        k=0
                        while k<n:
                            setv(K_IH+gi(x+k,y),n)
                            setmark(x+k,y,1)
                            k=k+1
                up=0
                if y>0:
                    if color_of(x,y-1)==c:up=1
                if up==0:
                    n=1
                    stop=0
                    while stop==0:
                        if y+n>=8:stop=1
                        elif color_of(x,y+n)!=c:stop=1
                        else:n=n+1
                    if n>=3:
                        found=1
                        k=0
                        while k<n:
                            setv(K_IV+gi(x,y+k),n)
                            setmark(x,y+k,1)
                            k=k+1
            x=x+1
        y=y+1
    return found
def absorb_ice():
    changed=0
    y=0
    while y<8:
        x=0
        while x<8:
            if marked(x,y):
                o=over(x,y)
                if o==1:
                    setover(x,y,0)
                    setmark(x,y,0)
                    if get(K_QID)==2:setv(K_PROG,get(K_PROG)+1)
                    changed=1
                if o==2:
                    setover(x,y,1)
                    setmark(x,y,0)
                    if get(K_QID)==2:setv(K_PROG,get(K_PROG)+1)
                    changed=1
            x=x+1
        y=y+1
    return changed
def offer(x,y,val,pri):
    if marked(x,y)==0:return 0
    if is_power(cell(x,y)):return 0
    i=gi(x,y)
    if get(K_PR+i)>=pri:return 0
    setv(K_PR+i,pri)
    setv(K_SP+i,val)
    return 1
def offer_run(x,y,n,dire,val,pri):
    best=-1
    center=divide(n,2)
    picked=-1
    favored=-1
    k=0
    while k<n:
        xx=x
        yy=y
        if dire==0:xx=x+k
        else:yy=y+k
        if marked(xx,yy):
            if best<0:best=k
            if k==center:picked=k
            if get(K_PREF):
                if (xx==get(K_PX))&(yy==get(K_PY)):favored=k
        k=k+1
    if favored>=0:best=favored
    elif picked>=0:best=picked
    if best<0:return 0
    xx=x
    yy=y
    if dire==0:xx=x+best
    else:yy=y+best
    return offer(xx,yy,val,pri)
def run_start_h(x,y,n):
    if x==0:return 1
    if get(K_IH+gi(x-1,y))!=n:return 1
    if color_of(x-1,y)!=color_of(x,y):return 1
    return 0
def run_start_v(x,y,n):
    if y==0:return 1
    if get(K_IV+gi(x,y-1))!=n:return 1
    if color_of(x,y-1)!=color_of(x,y):return 1
    return 0
def run_has_cross(x,y,n,dire):
    k=0
    while k<n:
        xx=x
        yy=y
        if dire==0:xx=x+k
        else:yy=y+k
        h=get(K_IH+gi(xx,yy))
        v=get(K_IV+gi(xx,yy))
        if (h>=3)&(v>=3):return 1
        k=k+1
    return 0
def place_specials():
    y=0
    while y<8:
        x=0
        while x<8:
            n=get(K_IH+gi(x,y))
            if n>=5:
                if run_start_h(x,y,n):offer_run(x,y,n,0,30,3)
            if n==4:
                if run_start_h(x,y,n):
                    if run_has_cross(x,y,n,0)==0:offer_run(x,y,n,0,10+color_of(x,y),1)
            n=get(K_IV+gi(x,y))
            if n>=5:
                if run_start_v(x,y,n):offer_run(x,y,n,1,30,3)
            if n==4:
                if run_start_v(x,y,n):
                    if run_has_cross(x,y,n,1)==0:offer_run(x,y,n,1,10+color_of(x,y),1)
            x=x+1
        y=y+1
    y=0
    while y<8:
        x=0
        while x<8:
            h=get(K_IH+gi(x,y))
            v=get(K_IV+gi(x,y))
            if (h>=3)&(v>=3)&(h<5)&(v<5):offer(x,y,20+color_of(x,y),2)
            x=x+1
        y=y+1
def crack_at(x,y):
    if x<0:return 0
    if y<0:return 0
    if x>7:return 0
    if y>7:return 0
    o=over(x,y)
    if o==7:
        if get(K_FROST_TOUCH)==0:
            setv(K_FROST_TOUCH,1)
            hp=get(K_FROST_HP)-1
            setv(K_FROST_HP,hp)
            setv(K_FROST_TURNS,3)
            if hp==0:setover(x,y,0)
        return 1
    if o==4:
        setover(x,y,0)
        return 1
    if o==5:
        setover(x,y,9)
        setcell(x,y,7)
        return 1
    return 0
def affect(x,y):
    if x<0:return 0
    if y<0:return 0
    if x>7:return 0
    if y>7:return 0
    if blocking(x,y):
        crack_at(x,y)
        return 1
    if (cell(x,y)!=0)&(over(x,y)!=6):setmark(x,y,1)
    return 1
def blast(cx,cy,r):
    y=cy-r
    while y<=cy+r:
        x=cx-r
        while x<=cx+r:
            affect(x,y)
            x=x+1
        y=y+1
def star_cross(x,y):
    i=0
    while i<8:
        affect(x,i)
        affect(i,y)
        i=i+1
def wide(x,y):
    star_cross(x,y)
    if x>0:star_cross(x-1,y)
    if x<7:star_cross(x+1,y)
    if y>0:star_cross(x,y-1)
    if y<7:star_cross(x,y+1)
def mark_color(c):
    if c==0:return 0
    y=0
    while y<8:
        x=0
        while x<8:
            if color_of(x,y)==c:setmark(x,y,1)
            x=x+1
        y=y+1
    return 1
def arm_hyper_flame(c):
    y=0
    while y<8:
        x=0
        while x<8:
            if color_of(x,y)==c:blast(x,y,1)
            x=x+1
        y=y+1
def arm_hyper_star(c):
    y=0
    while y<8:
        x=0
        while x<8:
            if color_of(x,y)==c:star_cross(x,y)
            x=x+1
        y=y+1
def mark_all():
    y=0
    while y<8:
        x=0
        while x<8:
            if blocking(x,y):crack_at(x,y)
            elif (cell(x,y)!=0)&(over(x,y)!=6):setmark(x,y,1)
            x=x+1
        y=y+1
def hyper_on(v):
    if is_flame(v):arm_hyper_flame(color_only(v))
    elif is_star(v):arm_hyper_star(color_only(v))
    else:mark_color(color_only(v))
def crack_neighbors():
    y=0
    while y<8:
        x=0
        while x<8:
            if marked(x,y):
                crack_at(x-1,y)
                crack_at(x+1,y)
                crack_at(x,y-1)
                crack_at(x,y+1)
            x=x+1
        y=y+1
def expand():
    guard=0
    changed=1
    while (changed==1)&(guard<24):
        changed=0
        guard=guard+1
        y=0
        while y<8:
            x=0
            while x<8:
                i=gi(x,y)
                if marked(x,y)&(get(K_EX+i)==0):
                    v=cell(x,y)
                    if is_flame(v):
                        setv(K_EX+i,1)
                        blast(x,y,1)
                        changed=1
                    elif is_star(v):
                        setv(K_EX+i,1)
                        star_cross(x,y)
                        changed=1
                x=x+1
            y=y+1
def arm_matches():
    if analyze()==0:return 0
    ice=absorb_ice()
    place_specials()
    expand()
    crack_neighbors()
    if any_mark():return 1
    if ice:return 2
    return 0
def arm_combo(x1,y1,x2,y2):
    clear_flags()
    a=cell(x1,y1)
    b=cell(x2,y2)
    if is_hyper(a)&is_hyper(b):mark_all()
    elif is_hyper(a):
        hyper_on(b)
        setmark(x1,y1,1)
    elif is_hyper(b):
        hyper_on(a)
        setmark(x2,y2,1)
    elif is_flame(a)&is_flame(b):
        blast(x1,y1,2)
        blast(x2,y2,2)
    elif is_star(a)&is_star(b):
        wide(x1,y1)
        wide(x2,y2)
    else:
        star_cross(x1,y1)
        star_cross(x2,y2)
        blast(x1,y1,1)
        blast(x2,y2,1)
    expand()
    crack_neighbors()
def creation_bonus():
    bonus=0
    flames=0
    stars=0
    hypers=0
    i=0
    while i<64:
        v=get(K_SP+i)
        if (v>=11)&(v<=17):
            flames=flames+1
            bonus=bonus+50
        if (v>=21)&(v<=27):
            stars=stars+1
            bonus=bonus+120
        if v==30:
            hypers=hypers+1
            bonus=bonus+250
        i=i+1
    if get(K_QID)==5:setv(K_PROG,get(K_PROG)+flames)
    if get(K_QID)==6:setv(K_PROG,get(K_PROG)+stars)
    if (get(K_KIND)==0)&(get(K_STAGE)==STAGE_FORGE):
        setv(K_PROG,get(K_PROG)+flames+stars+hypers)
    return bonus
def add_score(p):
    if p<0:p=0
    s=get(K_SCORE)+p
    if s>999999:s=999999
    setv(K_SCORE,s)
def tally(extra):
    n=0
    px=80
    py=64
    seen=0
    classic=get(K_KIND)==0
    stage=get(K_STAGE)
    stage_color=get(K_STAGE_COLOR)
    quest=get(K_QID)
    y=0
    while y<8:
        x=0
        while x<8:
            if marked(x,y):
                n=n+1
                v=cell(x,y)
                o=over(x,y)
                if seen==0:
                    px=OX+x*GS
                    py=OY+y*GS-6
                    seen=1
                if quest==1:
                    if color_only(v)==1:setv(K_PROG,get(K_PROG)+1)
                if quest==2:
                    if o==1:setv(K_PROG,get(K_PROG)+1)
                    if o==2:setv(K_PROG,get(K_PROG)+2)
                if quest==3:
                    if o==3:setv(K_PROG,get(K_PROG)+1)
                if o==9:
                    if (quest==4)|(quest==10)|(classic&(stage==STAGE_GOLD)):
                        setv(K_PROG,get(K_PROG)+1)
                if classic&(stage==STAGE_COLOR):
                    if color_only(v)==stage_color:setv(K_PROG,get(K_PROG)+1)
            x=x+1
        y=y+1
    bonus=creation_bonus()
    mult=get(K_CHAIN)
    if mult>get(K_BEST_CHAIN):setv(K_BEST_CHAIN,mult)
    if mult<1:mult=1
    if (get(K_KIND)==1)|(get(K_KIND)==4):
        extra_m=get(K_MULT)
        if extra_m<1:extra_m=1
        mult=mult*extra_m
    cap=40
    if get(K_KIND)==4:cap=80
    if mult>cap:mult=cap
    pts=n*10*mult+bonus+extra
    if classic:
        if stage==STAGE_SCORE:setv(K_PROG,get(K_PROG)+pts)
        if (stage==STAGE_DASH)&(mult==2):setv(K_PROG,get(K_PROG)+1)
    if bonus>0:setv(K_SPN,1)
    else:setv(K_SPN,0)
    add_score(pts)
    update_awards(1)
    setv(K_LAST,pts)
    setv(K_POPV,pts)
    setv(K_POPX,px)
    setv(K_POPY,py)
    if get(K_KIND)==4:setv(K_POP,18)
    elif pts>=120:setv(K_POP,12)
    else:setv(K_POP,0)
def consume_move():
    setv(K_TURNS,get(K_TURNS)+1)
    m=get(K_MOVES)
    if m>0:setv(K_MOVES,m-1)
def start_clear():
    if any_mark()==0:
        setv(K_PHASE,1)
        return 0
    setv(K_ANIM,3)
    setv(K_ANIMT,0)
    sfx(16)
    return 1
def commit_clear():
    y=0
    while y<8:
        x=0
        while x<8:
            if marked(x,y):
                setcell(x,y,get(K_SP+gi(x,y)))
                setover(x,y,0)
            x=x+1
        y=y+1
    clear_flags()
def random_gem():
    colors=7
    # Gold Seam gives yellow three slots in the refill distribution.
    if (get(K_KIND)==0)&(get(K_STAGE)==STAGE_GOLD):colors=9
    color=1+mod(rand(),colors)
    if color>7:return 7
    return color
def gravity():
    anyf=0
    x=0
    while x<8:
        y=0
        while y<8:
            setfall(x,y,0)
            y=y+1
        y=7
        while y>0:
            if (cell(x,y)==0)&(blocking(x,y)==0):
                k=y-1
                found=-1
                stop=0
                while (k>=0)&(stop==0):
                    if blocking(x,k):stop=1
                    elif cell(x,k)!=0:
                        found=k
                        stop=1
                    else:k=k-1
                if found>=0:
                    setcell(x,y,cell(x,found))
                    setover(x,y,over(x,found))
                    setcell(x,found,0)
                    setover(x,found,0)
                    setfall(x,y,(y-found)*GS)
                    anyf=1
            y=y-1
        n=0
        y=0
        stop=0
        while (y<8)&(stop==0):
            if blocking(x,y):stop=1
            elif cell(x,y)!=0:stop=1
            else:
                n=n+1
                y=y+1
        i=0
        while i<n:
            setcell(x,i,random_gem())
            setover(x,i,0)
            setfall(x,i,n*GS)
            anyf=1
            i=i+1
        x=x+1
    return anyf
def pick_initial(x,y):
    t=0
    c=1
    while t<16:
        c=random_gem()
        bad=0
        if x>=2:
            if (cell(x-1,y)==c)&(cell(x-2,y)==c):bad=1
        if y>=2:
            if (cell(x,y-1)==c)&(cell(x,y-2)==c):bad=1
        if bad==0:return c
        t=t+1
    return c
def shuffle_colors():
    i=0
    while i<80:
        x1=mod(rand(),8)
        y1=mod(rand(),8)
        x2=mod(rand(),8)
        y2=mod(rand(),8)
        if can_pick(x1,y1)&can_pick(x2,y2):
            if (over(x1,y1)==0)&(over(x2,y2)==0):
                a=cell(x1,y1)
                setcell(x1,y1,cell(x2,y2))
                setcell(x2,y2,a)
        i=i+1
def region_ok(x,y):
    if x>5:return 0
    if y>6:return 0
    yy=y
    while yy<y+2:
        xx=x
        while xx<x+3:
            if can_pick(xx,yy)==0:return 0
            if over(xx,yy)!=0:return 0
            xx=xx+1
        yy=yy+1
    if x>0:
        if cell(x-1,y)==1:return 0
    return 1
def plant_move():
    y=0
    while y<7:
        x=0
        while x<6:
            if region_ok(x,y):
                setcell(x,y,1)
                setcell(x+1,y,1)
                setcell(x+2,y,2)
                setcell(x,y+1,3)
                setcell(x+1,y+1,4)
                setcell(x+2,y+1,1)
                if analyze()==0:
                    clear_flags()
                    return 1
                setcell(x,y,pick_initial(x,y))
                setcell(x+1,y,pick_initial(x+1,y))
                setcell(x+2,y,pick_initial(x+2,y))
                setcell(x,y+1,pick_initial(x,y+1))
                setcell(x+1,y+1,pick_initial(x+1,y+1))
                setcell(x+2,y+1,pick_initial(x+2,y+1))
                clear_flags()
            x=x+1
        y=y+1
    return 0
def scrub():
    t=0
    while t<8:
        if analyze()==0:
            clear_flags()
            return 0
        y=0
        while y<8:
            x=0
            while x<8:
                if marked(x,y):setcell(x,y,pick_initial(x,y))
                x=x+1
            y=y+1
        clear_flags()
        t=t+1
    clear_flags()
    return 1
def stabilize():
    scrub()
    t=0
    while t<8:
        if has_move():t=99
        else:
            shuffle_colors()
            scrub()
            t=t+1
    if has_move()==0:plant_move()
    scrub()
def fill_board():
    y=0
    while y<8:
        x=0
        while x<8:
            setcell(x,y,0)
            setover(x,y,0)
            setfall(x,y,0)
            x=x+1
        y=y+1
    y=0
    while y<8:
        x=0
        while x<8:
            setcell(x,y,pick_initial(x,y))
            x=x+1
        y=y+1
    stabilize()
def count_ice():
    n=0
    y=0
    while y<8:
        x=0
        while x<8:
            o=over(x,y)
            if o==1:n=n+1
            if o==2:n=n+2
            x=x+1
        y=y+1
    return n
def authored_board(q):
    # Each cartridge entry stores the gem and overlay for one cell.
    a=QUEST_ART+(q-8)*128
    i=0
    while i<64:
        setv(K_B+i,rb(a+i*2))
        setv(K_O+i,rb(a+i*2+1))
        setv(K_F+i,0)
        i=i+1
def setup_quest(q):
    setv(K_QID,q)
    setv(K_PROG,0)
    setv(K_MOVES,-1)
    setv(K_TIME,-1)
    if q==0:
        setv(K_GOAL,1000)
        setv(K_MOVES,22)
    if q==1:
        setv(K_GOAL,18)
        setv(K_MOVES,26)
    if q==2:
        n=0
        while n<14:
            x=mod(rand(),8)
            y=mod(rand(),8)
            if over(x,y)==0:
                if n<5:setover(x,y,2)
                else:setover(x,y,1)
                n=n+1
        setv(K_GOAL,count_ice())
        setv(K_MOVES,24)
    if q==3:
        n=0
        y=5
        while y<8:
            x=0
            while x<8:
                if (n<5)&(((x+y)&1)==0):
                    setover(x,y,3)
                    n=n+1
                x=x+1
            y=y+1
        setv(K_GOAL,5)
    if q==4:
        y=5
        while y<8:
            x=0
            while x<8:
                setover(x,y,4)
                x=x+1
            y=y+1
        n=0
        while n<8:
            x=mod(rand(),8)
            y=5+mod(rand(),3)
            if over(x,y)==4:
                setover(x,y,5)
                n=n+1
        setv(K_GOAL,5)
        setv(K_MOVES,28)
    if q==5:
        setv(K_GOAL,2)
        setv(K_MOVES,24)
    if q==6:
        setv(K_GOAL,1)
        setv(K_MOVES,30)
    if q==7:
        setv(K_GOAL,1200)
        setv(K_TIME,45)
    if q>=8:
        authored_board(q)
        if q==8:
            setv(K_MOVES,22)
            setv(K_GOAL,3)
            setv(K_FROST_HP,3)
            setv(K_FROST_TURNS,3)
        if q==9:
            setv(K_MOVES,22)
            setv(K_GOAL,1)
        if q==10:
            setv(K_MOVES,26)
            setv(K_GOAL,2)
        if q==11:
            setv(K_MOVES,2)
            setv(K_GOAL,1)
    if has_move()==0:plant_move()
def quest_met():
    q=get(K_QID)
    if q<0:return 0
    if q==0:
        if get(K_SCORE)>=get(K_GOAL):return 1
        return 0
    if q==7:
        if get(K_SCORE)>=get(K_GOAL):return 1
        return 0
    if q==8:return (get(K_FROST_HP)==0)&(count_ice()==0)
    if q==9:return over(3,7)==6
    if q==10:return (get(K_PROG)>=get(K_GOAL))&(count_ice()==0)
    if get(K_PROG)>=get(K_GOAL):return 1
    return 0
def timed():
    if (get(K_KIND)==0)&(get(K_STAGE)==STAGE_DASH):return 1
    if get(K_KIND)==1:return 1
    if get(K_KIND)==4:return 1
    if (get(K_KIND)==3)&(get(K_QID)==7):return 1
    return 0
def read32(o):
    b0=rb(SRAM+o)
    b1=rb(SRAM+o+1)
    b2=rb(SRAM+o+2)
    b3=rb(SRAM+o+3)
    return b0+(b1<<8)+(b2<<16)+(b3<<24)
def write32(o,v):
    if v<0:v=0
    wb(SRAM+o,v&255)
    wb(SRAM+o+1,(v>>8)&255)
    wb(SRAM+o+2,(v>>16)&255)
    wb(SRAM+o+3,(v>>24)&255)
def read16(o):
    return rb(SRAM+o)|(rb(SRAM+o+1)<<8)
def write16(o,v):
    wb(SRAM+o,v&255)
    wb(SRAM+o+1,(v>>8)&255)
def save_sram():
    wb(SRAM,165)
    wb(SRAM+1,5)
    write32(2,get(K_BC))
    write32(6,get(K_BB))
    write32(10,get(K_BZ))
    write32(14,get(K_QMASK))
    write32(18,get(K_BF))
    wb(SRAM+22,get(K_BGM))
    wb(SRAM+23,get(K_SND))
    wb(SRAM+24,get(K_AUTO_HINT))
    wb(SRAM+25,get(K_AWARDS))
    i=0
    while i<5:
        write16(26+i*2,get(K_NAMES+i))
        i=i+1
    write16(36,get(K_LAST_NAME))
    write32(38,get(K_MEDALS))
def load_sram():
    if rb(SRAM)!=165:return 0
    v=rb(SRAM+1)
    if v==0:return 0
    if v>5:return 0
    setv(K_BC,read32(2))
    setv(K_BB,read32(6))
    setv(K_BZ,read32(10))
    setv(K_QMASK,read32(14))
    if v>=2:setv(K_BF,read32(18))
    b=rb(SRAM+22)
    if b==0:setv(K_BGM,0)
    else:setv(K_BGM,1)
    if v>=3:
        setv(K_SND,rb(SRAM+23)!=0)
        setv(K_AUTO_HINT,rb(SRAM+24)!=0)
    if v>=4:
        setv(K_AWARDS,rb(SRAM+25))
        i=0
        while i<5:
            setv(K_NAMES+i,read16(26+i*2))
            i=i+1
        setv(K_LAST_NAME,read16(36))
    if v>=5:setv(K_MEDALS,read32(38)&16777215)
    update_awards(0)
    return 1
def best_score(kind):
    if kind==0:return get(K_BC)
    if kind==1:return get(K_BB)
    if kind==2:return get(K_BZ)
    if kind==4:return get(K_BF)
    return 0
def update_awards(announce):
    old=get(K_AWARDS)
    mask=old
    q=get(K_QMASK)
    kind=get(K_KIND)
    score=get(K_SCORE)
    blitz=get(K_BB)
    frenzy=get(K_BF)
    if (kind==1)&(score>blitz):blitz=score
    if (kind==4)&(score>frenzy):frenzy=score
    if (score>0)|(get(K_BC)>0)|(blitz>0)|(get(K_BZ)>0)|(frenzy>0)|(q!=0):mask=mask|1
    if get(K_BEST_CHAIN)>=4:mask=mask|2
    if (kind==0)&(get(K_LEVEL)>=5):mask=mask|4
    if blitz>=5000:mask=mask|8
    if frenzy>=10000:mask=mask|16
    if q!=0:mask=mask|32
    if q&16:mask=mask|64
    if (q&255)==255:mask=mask|128
    if mask!=old:
        setv(K_AWARDS,mask)
        if announce:
            setv(K_AWARD_UNTIL,get(K_CLOCK)+135)
            save_sram()
def consider_best():
    k=get(K_KIND)
    s=get(K_SCORE)
    ch=0
    if k==0:
        if s>get(K_BC):
            setv(K_BC,s)
            ch=1
    if k==1:
        if s>get(K_BB):
            setv(K_BB,s)
            ch=1
    if k==2:
        if s>get(K_BZ):
            setv(K_BZ,s)
            ch=1
    if k==4:
        if s>get(K_BF):
            setv(K_BF,s)
            ch=1
    if ch:
        if get(K_NEW)==0:
            setv(K_NAMES+k,0)
            setv(K_NAME_PENDING,1)
        setv(K_NEW,1)
        save_sram()
def sfx(kind):
    if get(K_SND)==0:return 0
    setv(K_SFK,kind)
    setv(K_SFS,0)
    setv(K_SFW,0)
    return 1
def sfx_tick():
    k=get(K_SFK)
    if k==0:return 0
    w=get(K_SFW)
    if w>0:
        setv(K_SFW,w-1)
        return 1
    s=get(K_SFS)
    if s>=4:
        setv(K_SFK,0)
        return 0
    addr=SFX+((k-1)<<4)+(s<<2)
    per=rh(addr)
    if per==0:
        setv(K_SFK,0)
        return 0
    setv(K_SFS,s+1)
    setv(K_SFW,3)
    # Channel 2 effects decay to silence before their length expires.
    wh(IO+104,rh(addr+2))
    wh(IO+108,49152+per)
    return 1
def toggle_music():
    if get(K_BGM):
        setv(K_BGM,0)
    else:setv(K_BGM,1)
    save_sram()
    return 1
def quest_medal(q):
    rank=(get(K_MEDALS)>>(q*2))&3
    if (rank==0)&((get(K_QMASK)&(1<<q))!=0):return 1
    return rank
def medal_target(q,rank):
    if q==3:
        if rank==2:return 16
        return 10
    if q==11:
        if rank==2:return 2
        return 2
    if q==7:
        if rank==2:return 8
        return 16
    if q==4:
        if rank==2:return 12
        return 18
    if q==9:
        if rank==2:return 2
        return 5
    if rank==2:return 5
    return 9
def medal_passes(q,rank):
    target=medal_target(q,rank)
    if (q==11)&(rank==3):return get(K_BEST_CHAIN)>=target
    if (q==3)|(q==11):return get(K_TURNS)<=target
    if q==7:return get(K_TIME)>=target
    return get(K_MOVES)>=target
def award_medal(q):
    rank=1
    if medal_passes(q,2):rank=2
    if medal_passes(q,3):rank=3
    setv(K_RUN_MEDAL,rank)
    shift=q*2
    medals=get(K_MEDALS)
    stored=(medals>>shift)&3
    if rank>stored:setv(K_MEDALS,(medals^(stored<<shift))|(rank<<shift))
def end_game(reason):
    setv(K_REASON,reason)
    setv(K_MODE,5)
    setv(K_ANIM,0)
    setv(K_PHASE,0)
    consider_best()
    if (reason==1)&(get(K_KIND)==3):
        q=get(K_QID)
        award_medal(q)
        setv(K_QMASK,get(K_QMASK)|(1<<q))
        update_awards(1)
        save_sram()
    if (reason==1)|((get(K_NEW)!=0)&(get(K_KIND)!=0)&(get(K_KIND)!=3)):
        setv(K_VICTORY,get(K_CLOCK)+90)
        sfx(11)
    else:sfx(12)
def classic_layout(layout,mirror):
    addr=CLASSIC_ART+STAGE_COUNT*4+layout*64
    i=0
    while i<64:
        x=(i&7)^mirror
        setover(x,i>>3,rb(addr+i))
        i=i+1
    if has_move()==0:stabilize()
def start_classic_level():
    reset_board_state()
    setv(K_RNG,get(K_STAGE_SEED))
    level=get(K_LEVEL)-1
    stage=mod(level,STAGE_COUNT)
    setv(K_STAGE,stage)
    fill_board()
    lap=divide(level,STAGE_COUNT)
    tier=lap
    if tier>5:tier=5
    setup=CLASSIC_ART+stage*4
    goal=rh(setup)
    limit=rb(setup+2)-tier
    layout=mod(lap,3)
    mirror=(lap&1)*7
    if stage==STAGE_SCORE:goal=goal+tier*80
    if stage==STAGE_COLOR:
        setv(K_STAGE_COLOR,1+mod(lap*3,7))
        goal=goal+tier*2
    if stage==STAGE_ICE:
        classic_layout(layout,mirror)
        goal=count_ice()
    if stage==STAGE_FORGE:
        x=(2+layout)^mirror
        setcell(x,4,10+cell(x,4))
        if tier>=3:goal=3
    if stage==STAGE_GOLD:
        classic_layout(3+layout,mirror)
        if tier>=2:goal=3
    if stage==STAGE_DASH:
        limit=rb(setup+2)-tier*5
        goal=goal+divide(tier,2)
        setv(K_TIME,limit)
    else:setv(K_MOVES,limit)
    setv(K_GOAL,goal)
    setv(K_STAGE_LIMIT,limit)
    setv(K_HINT_VALID,find_hint())
    setv(K_MODE,6)
def classic_progress():
    if get(K_STAGE)==STAGE_ICE:return get(K_GOAL)-count_ice()
    return get(K_PROG)
def advance_classic():
    consider_best()
    setv(K_BASE,get(K_SCORE))
    setv(K_STAGE_CHAIN,get(K_BEST_CHAIN))
    setv(K_STAGE_SEED,get(K_RNG))
    setv(K_LEVEL,get(K_LEVEL)+1)
    start_classic_level()
    update_awards(1)
    sfx(10)
def settle():
    if get(K_MODE)!=3:return 0
    if get(K_KIND)==3:
        if quest_met():
            end_game(1)
            return 0
    if get(K_KIND)==0:
        if classic_progress()>=get(K_GOAL):
            advance_classic()
            return 0
    if timed():
        if get(K_TIME)==0:
            end_game(3)
            return 0
    if get(K_MOVES)==0:
        end_game(2)
        return 0
    if has_move()==0:
        if get(K_SHUF)<2:
            setv(K_SHUF,get(K_SHUF)+1)
            setv(K_ANIM,5)
            setv(K_ANIMT,0)
            setv(K_NOMV,36)
            sfx(14)
            return 1
        plant_move()
        setv(K_SHUF,0)
        setv(K_BSTEP,1)
        setv(K_PMOVE,0)
        setv(K_PREF,0)
        return 2
    setv(K_SHUF,0)
    setv(K_HINT_VALID,find_hint())
    setv(K_HINT_WAIT,0)
    setv(K_IDLE,0)
    consider_best()
    return 0
def frenzy_pop():
    c=get(K_CHAIN)
    m=get(K_MULT)+1
    if c>=4:m=m+1
    if m>20:m=20
    setv(K_MULT,m)
    if c<2:return 0
    setv(K_SHAKE,c+2)
    if c>=3:blast(mod(rand(),8),mod(rand(),8),1)
    if c>=5:star_cross(mod(rand(),8),mod(rand(),8))
    if c>=8:mark_color(1+mod(rand(),7))
    if c>=3:expand()
    if c>=4:
        t=get(K_TIME)+1
        if t>120:t=120
        setv(K_TIME,t)
    return 1
def frost_frosted(x,y):
    if over(x,y)!=0:return 0
    if is_power(cell(x,y)):return 0
    setover(x,y,1)
    return 1
def step_frost():
    if get(K_FROST_HP)==0:return 0
    if get(K_FROST_TOUCH):return 0
    left=get(K_FROST_TURNS)-1
    if left==0:
        left=3
        if frost_frosted(3,2)==0:
            if frost_frosted(2,3)==0:
                if frost_frosted(4,3)==0:frost_frosted(3,4)
    setv(K_FROST_TURNS,left)
    return 1
def phase_check():
    if get(K_MODE)!=3:return 0
    if get(K_CASC)==1:setv(K_PREF,0)
    r=arm_matches()
    if r==1:
        if get(K_CASC)==0:setv(K_CHAIN,1)
        else:
            c=get(K_CHAIN)+1
            if c>20:c=20
            setv(K_CHAIN,c)
            if get(K_KIND)==1:
                m=get(K_MULT)+1
                if m>10:m=10
                setv(K_MULT,m)
        if get(K_KIND)==4:frenzy_pop()
        setv(K_CASC,1)
        if get(K_PMOVE)==1:
            consume_move()
            setv(K_PMOVE,0)
        tally(0)
        start_clear()
        return 1
    if get(K_PMOVE)==1:
        consume_move()
        setv(K_PMOVE,0)
    if (get(K_BSTEP)==0)&(get(K_QID)==3):
        e=step_butterflies()
        setv(K_BSTEP,1)
        setv(K_CASC,1)
        if e==2:
            end_game(4)
            return 0
        setv(K_PHASE,1)
        return 1
    if (get(K_QID)==8)&(get(K_BSTEP)==0):step_frost()
    setv(K_BSTEP,0)
    setv(K_CASC,0)
    code=settle()
    if code==2:setv(K_PHASE,1)
    else:setv(K_PHASE,0)
    return 0
def step_butterflies():
    x=0
    while x<8:
        if over(x,0)==3:return 2
        x=x+1
    y=1
    while y<8:
        x=0
        while x<8:
            if over(x,y)==3:
                if can_pick(x,y-1):
                    if over(x,y-1)!=3:swap_pair(x,y,x,y-1)
            x=x+1
        y=y+1
    return 1
def after_swap():
    a=cell(get(K_AX),get(K_AY))
    b=cell(get(K_BX),get(K_BY))
    power=0
    if is_hyper(a):power=1
    if is_hyper(b):power=1
    if is_power(a)&is_power(b):power=1
    if power:
        if get(K_QID)==11:
            if (is_flame(a)&is_star(b))|(is_star(a)&is_flame(b)):setv(K_PROG,1)
        arm_combo(get(K_AX),get(K_AY),get(K_BX),get(K_BY))
        setv(K_CHAIN,1)
        setv(K_CASC,1)
        if get(K_PMOVE)==1:
            consume_move()
            setv(K_PMOVE,0)
        tally(300)
        start_clear()
        return 1
    setv(K_PHASE,1)
    return 0
def tick_fall():
    moving=0
    y=0
    while y<8:
        x=0
        while x<8:
            f=fall(x,y)
            if f>0:
                step=4
                if get(K_KIND)==4:step=8
                f=f-step
                if f<0:f=0
                setfall(x,y,f)
                if f>0:moving=1
            x=x+1
        y=y+1
    if moving==0:
        setv(K_ANIM,0)
        setv(K_PHASE,1)
def anim_done():
    a=get(K_ANIM)
    setv(K_ANIM,0)
    setv(K_ANIMT,0)
    if a==1:after_swap()
    elif a==3:
        commit_clear()
        if gravity():setv(K_ANIM,4)
        else:setv(K_PHASE,1)
    elif a==5:
        shuffle_colors()
        if get(K_KIND)==0:stabilize()
        setv(K_BSTEP,1)
        setv(K_PMOVE,0)
        setv(K_CASC,0)
        setv(K_PREF,0)
        setv(K_PHASE,1)
def tick_anim():
    if get(K_ANIM)==4:
        tick_fall()
        return 0
    t=get(K_ANIMT)+1
    limit=8
    if get(K_ANIM)==3:
        limit=8
        if get(K_KIND)==4:limit=4
    if get(K_ANIM)==5:limit=10
    if get(K_ANIM)==2:limit=8
    if t>=limit:anim_done()
    else:setv(K_ANIMT,t)
    return 1
def begin_swap(x1,y1,x2,y2):
    setv(K_AX,x1)
    setv(K_AY,y1)
    setv(K_BX,x2)
    setv(K_BY,y2)
    setv(K_SEL,0)
    if legal(x1,y1,x2,y2)==0:
        setv(K_ANIM,2)
        setv(K_ANIMT,0)
        sfx(5)
        return 0
    swap_pair(x1,y1,x2,y2)
    setv(K_PX,x2)
    setv(K_PY,y2)
    setv(K_PREF,1)
    setv(K_ANIM,1)
    setv(K_ANIMT,0)
    setv(K_PMOVE,1)
    setv(K_FROST_TOUCH,0)
    setv(K_CASC,0)
    setv(K_BSTEP,0)
    setv(K_CHAIN,1)
    sfx(4)
    return 1
def dir_swap(d):
    x=get(K_SX)
    y=get(K_SY)
    nx=x
    ny=y
    if d==1:nx=x-1
    if d==2:nx=x+1
    if d==3:ny=y-1
    if d==4:ny=y+1
    if nx<0:return 0
    if nx>7:return 0
    if ny<0:return 0
    if ny>7:return 0
    begin_swap(x,y,nx,ny)
    if get(K_ANIM)==1:
        setv(K_CX,nx)
        setv(K_CY,ny)
    return 1
def hide_hint():
    setv(K_HINT,0)
    setv(K_HINT_WAIT,0)
def press_a():
    if get(K_ANIM)!=0:return 0
    x=get(K_CX)
    y=get(K_CY)
    setv(K_IDLE,0)
    hide_hint()
    if get(K_SEL)==0:
        if can_pick(x,y):
            setv(K_SEL,1)
            setv(K_SX,x)
            setv(K_SY,y)
            sfx(3)
        else:sfx(5)
        return 0
    setv(K_SEL,0)
    sfx(1)
    return 0
def steer(keys):
    d=0
    if keys&32:d=1
    elif keys&16:d=2
    elif keys&64:d=3
    elif keys&128:d=4
    if d==0:
        setv(K_REP,0)
        setv(K_RDIR,0)
        return 0
    if d!=get(K_RDIR):
        setv(K_RDIR,d)
        setv(K_REP,0)
    r=get(K_REP)
    go=0
    if r==0:go=1
    if r>=16:
        if mod(r,4)==0:go=1
    setv(K_REP,r+1)
    if go==0:return 0
    setv(K_IDLE,0)
    hide_hint()
    if get(K_SEL):
        if r==0:dir_swap(d)
        return 1
    x=get(K_CX)
    y=get(K_CY)
    if d==1:x=x-1
    if d==2:x=x+1
    if d==3:y=y-1
    if d==4:y=y+1
    if x<0:x=0
    if x>7:x=7
    if y<0:y=0
    if y>7:y=7
    setv(K_CX,x)
    setv(K_CY,y)
    return 1
def hud_tick():
    if get(K_POP)>0:setv(K_POP,get(K_POP)-1)
    if get(K_SHAKE)>0:setv(K_SHAKE,get(K_SHAKE)-1)
    if get(K_NOMV)>0:setv(K_NOMV,get(K_NOMV)-1)
    setv(K_TICK,get(K_TICK)+1)
    if (get(K_ANIM)==0)&(get(K_PHASE)==0):
        setv(K_IDLE,get(K_IDLE)+1)
        if get(K_KIND)==1:
            if get(K_IDLE)>100:
                if get(K_MULT)>1:setv(K_MULT,get(K_MULT)-1)
                setv(K_IDLE,40)
        if get(K_KIND)==4:
            if get(K_IDLE)>140:
                if get(K_MULT)>1:setv(K_MULT,get(K_MULT)-1)
                setv(K_IDLE,60)
def advance_clock(frame):
    elapsed=frame-get(K_CLOCK)
    setv(K_CLOCK,frame)
    if get(K_MODE)!=3:return 0
    if (get(K_ANIM)==0)&(get(K_PHASE)==0)&(get(K_SEL)==0):
        wait=get(K_HINT_WAIT)+elapsed
        if wait>HINT_DELAY:wait=HINT_DELAY
        setv(K_HINT_WAIT,wait)
    if get(K_TIME)<=0:return 0
    # 280896 CPU cycles per GBA frame at 16777216 Hz, reduced by 64.
    s=get(K_SUB)+elapsed*VBLANK_UNITS
    if s>=SECOND_UNITS:
        seconds=divide(s,SECOND_UNITS)
        s=s-seconds*SECOND_UNITS
        left=get(K_TIME)-seconds
        if left<0:left=0
        setv(K_TIME,left)
    setv(K_SUB,s)
    return 1
def update_play(keys,repeat):
    if get(K_ANIM)!=0:
        tick_anim()
        hud_tick()
        return 0
    if get(K_PHASE)==1:
        phase_check()
        hud_tick()
        return 0
    if timed():
        if get(K_TIME)==0:
            end_game(3)
            hud_tick()
            return 0
    if repeat:steer(keys)
    hud_tick()
    return 1
def input_play(keys,hit,direction_changed):
    if hit&8:
        if get(K_TIME)!=0:
            setv(K_MODE,4)
            sfx(15)
        return 0
    if hit&4:toggle_music()
    if ((hit&768)!=0)&(get(K_TIME)!=0):
        setv(K_SEL,0)
        setv(K_HINT,1)
        setv(K_IDLE,0)
        return 1
    if (get(K_ANIM)!=0)|(get(K_PHASE)!=0)|(get(K_TIME)==0):return 0
    if direction_changed:steer(keys)
    if hit&2:
        if get(K_SEL):sfx(1)
        setv(K_SEL,0)
        setv(K_IDLE,0)
        hide_hint()
    if hit&1:press_a()
    return 1
def update_title(hit):
    if hit&256:
        setv(K_MODE,8)
        return 0
    if hit&64:
        m=get(K_MENU)-1
        if m<0:m=6
        setv(K_MENU,m)
        sfx(1)
    elif hit&128:
        m=get(K_MENU)+1
        if m>6:m=0
        setv(K_MENU,m)
        sfx(1)
    if (hit&1)|(hit&8):
        sfx(2)
        m=get(K_MENU)
        if m==0:start_run(0,-1)
        if m==1:start_run(1,-1)
        if m==2:start_run(4,-1)
        if m==3:start_run(2,-1)
        if m==4:setv(K_MODE,2)
        if m==5:
            setv(K_MODE,1)
            setv(K_HELP,0)
        if m==6:open_settings(0)
    if hit&4:toggle_music()
def update_help(hit):
    if (hit&2)|(hit&8):setv(K_MODE,0)
    elif hit&1:
        if get(K_HELP)==0:setv(K_HELP,1)
        else:
            setv(K_MENU,0)
            start_run(0,-1)
    if hit&4:toggle_music()
def trial_unlocked():
    q=get(K_QMASK)&255
    n=0
    while q:
        n=n+(q&1)
        q=q>>1
    return n>=3
def quest_name(q):
    if q<8:return L_SPARK+q
    return L_NEW_QUEST+q-8
def quest_description(q):
    if q<8:return L_QDESC+q
    return L_NEW_GOAL+q-8
def update_quest(hit):
    if hit&2:
        setv(K_MODE,0)
        return 0
    q=get(K_QUEST_MENU)
    if hit&64:
        q=q-1
        if q<0:q=QUEST_COUNT-1
        setv(K_QUEST_MENU,q)
        sfx(1)
    elif hit&128:
        q=q+1
        if q>=QUEST_COUNT:q=0
        setv(K_QUEST_MENU,q)
        sfx(1)
    elif hit&48:
        if q<6:q=q+6
        else:q=q-6
        setv(K_QUEST_MENU,q)
        sfx(1)
    if (hit&1)|(hit&8):
        if (q==11)&(trial_unlocked()==0):return 0
        sfx(2)
        start_run(3,q)
        setv(K_MODE,6)
    if hit&4:toggle_music()
    return 1
def leave_run():
    if get(K_KIND)==3:
        setv(K_QUEST_MENU,get(K_QID))
        setv(K_MODE,2)
    else:setv(K_MODE,0)
def update_intro(hit):
    if hit&2:
        if get(K_NAME_PENDING):open_initials(0)
        else:leave_run()
    elif (hit&1)|(hit&8):
        sfx(2)
        setv(K_MODE,3)
    if hit&4:toggle_music()
def open_settings(source):
    setv(K_SETTINGS_RETURN,source)
    setv(K_SETTINGS_ROW,0)
    setv(K_MODE,7)
def update_settings(hit):
    if hit&2:
        setv(K_MODE,get(K_SETTINGS_RETURN))
        return 0
    if hit&192:setv(K_SETTINGS_ROW,get(K_SETTINGS_ROW)^1)
    if hit&49:
        if get(K_SETTINGS_ROW)==0:
            setv(K_SND,get(K_SND)^1)
            setv(K_SFK,0)
        else:setv(K_AUTO_HINT,get(K_AUTO_HINT)^1)
        save_sram()
    if hit&4:toggle_music()
    return 1
def update_pause(hit):
    if hit&256:
        open_settings(4)
        return 0
    if hit&2:
        consider_best()
        if get(K_NAME_PENDING):open_initials(0)
        else:leave_run()
    elif (hit&1)|(hit&8):
        sfx(2)
        setv(K_MODE,3)
    if hit&4:toggle_music()
def update_award_screen(hit):
    if (hit&2)|(hit&256):setv(K_MODE,0)
    if hit&4:toggle_music()
def open_initials(destination):
    setv(K_NAME_DEST,destination)
    setv(K_NAME_POS,0)
    name=get(K_LAST_NAME)
    if name==0:name=1057
    setv(K_NAME_EDIT,name)
    setv(K_MODE,9)
def update_initials(hit):
    dest=get(K_NAME_DEST)
    if (hit&1)|(hit&2):
        if hit&1:
            name=get(K_NAME_EDIT)
            setv(K_NAMES+get(K_KIND),name)
            setv(K_LAST_NAME,name)
            save_sram()
        setv(K_NAME_PENDING,0)
        if dest==3:retry_run()
        else:setv(K_MODE,dest)
        return 1
    pos=get(K_NAME_POS)
    if ((hit&32)!=0)&(pos>0):pos=pos-1
    if ((hit&16)!=0)&(pos<2):pos=pos+1
    setv(K_NAME_POS,pos)
    if hit&192:
        shift=pos*5
        name=get(K_NAME_EDIT)
        letter=(name>>shift)&31
        if hit&64:
            letter=letter+1
            if letter>26:letter=1
        else:
            letter=letter-1
            if letter<1:letter=26
        setv(K_NAME_EDIT,(name^(((name>>shift)&31)<<shift))|(letter<<shift))
    return 0
def update_over(hit):
    pending=get(K_NAME_PENDING)
    if hit&2:
        if pending:open_initials(0)
        else:leave_run()
    elif (hit&1)|(hit&8):
        if pending:open_initials(3)
        else:retry_run()
    elif hit&512:
        if pending:open_initials(5)
    if hit&4:toggle_music()
def read_input(frame):
    direction_changed=0
    read=get(K_INPUT_READ)
    while read!=get(K_INPUT_WRITE):
        when=get(K_INPUT+read*2)
        if when>frame:return direction_changed
        keys=get(K_INPUT+read*2+1)
        read=(read+1)&INPUT_MASK
        setv(K_INPUT_READ,read)
        advance_clock(when)
        prev=get(K_KEYS)
        setv(K_KEYS,keys)
        hit=keys&(prev^1023)
        changed=(keys&240)!=(prev&240)
        if changed:
            direction_changed=1
            setv(K_REP,0)
            setv(K_RDIR,0)
        mode=get(K_MODE)
        if mode==3:input_play(keys,hit,changed)
        elif mode==4:update_pause(hit)
        elif mode==5:update_over(hit)
        elif mode==6:update_intro(hit)
        elif mode==7:update_settings(hit)
        elif mode==8:update_award_screen(hit)
        elif mode==9:update_initials(hit)
        elif mode==2:update_quest(hit)
        elif mode==1:update_help(hit)
        else:update_title(hit)
    return direction_changed
def reset_board_state():
    setv(K_RUN_MEDAL,0)
    setv(K_TURNS,0)
    setv(K_FROST_HP,0)
    setv(K_FROST_TURNS,0)
    setv(K_FROST_TOUCH,0)
    setv(K_VICTORY,0)
    setv(K_CHAIN,1)
    setv(K_MULT,1)
    setv(K_MOVES,-1)
    setv(K_TIME,-1)
    setv(K_PROG,0)
    setv(K_REASON,0)
    setv(K_PHASE,0)
    setv(K_ANIM,0)
    setv(K_ANIMT,0)
    setv(K_SEL,0)
    setv(K_CX,3)
    setv(K_CY,4)
    setv(K_PMOVE,0)
    setv(K_CASC,0)
    setv(K_BSTEP,0)
    setv(K_SHUF,0)
    setv(K_POP,0)
    hide_hint()
    setv(K_SHAKE,0)
    setv(K_IDLE,0)
    setv(K_NOMV,0)
    setv(K_PREF,0)
    setv(K_SUB,0)
    setv(K_REP,0)
    setv(K_RDIR,0)
def retry_run():
    kind=get(K_KIND)
    if kind==0:
        setv(K_SCORE,get(K_BASE))
        setv(K_BEST_CHAIN,get(K_STAGE_CHAIN))
        setv(K_NEW,0)
        setv(K_PREV_BEST,best_score(kind))
        setv(K_AWARD_UNTIL,0)
        start_classic_level()
    else:start_run(kind,get(K_QID))
def start_run(kind,q):
    setv(K_KIND,kind)
    setv(K_QID,q)
    setv(K_SCORE,0)
    setv(K_PREV_BEST,best_score(kind))
    setv(K_NAME_PENDING,0)
    setv(K_AWARD_UNTIL,0)
    setv(K_BEST_CHAIN,0)
    setv(K_LEVEL,1)
    setv(K_BASE,0)
    setv(K_NEW,0)
    setv(K_GOAL,900)
    if kind==3:setv(K_RNG,262143)
    else:
        seed=get(K_RNG)^(get(K_CLOCK)*1103515245)^(kind*1013904223)
        setv(K_RNG,seed&2147483647)
    if kind==0:
        setv(K_STAGE_SEED,get(K_RNG))
        setv(K_STAGE_CHAIN,0)
        start_classic_level()
        return 1
    reset_board_state()
    setv(K_MODE,3)
    fill_board()
    if kind==1:
        setv(K_TIME,60)
        setv(K_MULT,1)
    if kind==4:
        setv(K_TIME,90)
        setv(K_MULT,1)
    if kind==2:setv(K_GOAL,0)
    if kind==3:setup_quest(q)
    setv(K_HINT_VALID,find_hint())
def music():
    if get(K_MODE)!=3:setv(K_TICK,get(K_TICK)+1)
    sfx_tick()
    if get(K_BGM)==0:return 0
    t=get(K_MUST)+1
    period=12
    if get(K_MODE)==3:
        if get(K_KIND)==1:period=8
        if get(K_KIND)==4:period=5
        if get(K_KIND)==2:period=16
    if t<period:
        setv(K_MUST,t)
        return 0
    setv(K_MUST,0)
    pos=get(K_MUSP)
    note=rh(MUS+(pos<<1))
    if note:
        # Channel 1 is reserved for music. Leave rests to the envelope.
        wh(IO+98,0x3168)
        wh(IO+100,49152+note)
    setv(K_MUSP,(pos+1)&63)
    return 1
def px(x,y,c):
    if (x>=0)&(x<240)&(y>=0)&(y<160):wb(FRAME+y*240+x,c)
def rect(x,y,w,h,c):
    right=x+w
    bottom=y+h
    if x<0:x=0
    if y<0:y=0
    if right>240:right=240
    if bottom>160:bottom=160
    if (x>=right)|(y>=bottom):return 0
    fill=c*16843009
    while y<bottom:
        addr=FRAME+y*240+x
        end=FRAME+y*240+right
        while (addr<end)&((addr&3)!=0):
            wb(addr,c)
            addr=addr+1
        while addr+4<=end:
            ww(addr,fill)
            addr=addr+4
        while addr<end:
            wb(addr,c)
            addr=addr+1
        y=y+1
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
def text_width(idx,z):
    p=LAB+idx*32
    n=0
    while rb(p):
        n=n+6*z
        p=p+1
    return n
def label_fit(x,y,width,idx,c,z):
    if (z==2)&(text_width(idx,z)>width):z=1
    p=LAB+idx*32
    right=x+width
    while rb(p)&255:
        if x+5*z>right:return 0
        glyph(x,y,rb(p),c,z)
        x=x+6*z
        p=p+1
    return 1
def label(x,y,idx,c,z):
    return label_fit(x,y,238-x,idx,c,z)
def center_label(x,y,w,idx,c,z):
    size=text_width(idx,z)
    if (size>w)&(z==2):
        z=1
        size=text_width(idx,z)
    left=x
    if size<w:left=x+((w-size)>>1)
    return label_fit(left,y,x+w-left,idx,c,z)
def number_width(v,z):
    width=6*z
    while v>=10:
        v=divide(v,10)
        width=width+6*z
    return width
def digits(x,y,v,c,z):
    if v<0:v=0
    if v>999999:v=999999
    place=100000
    while (place>1)&(v<place):
        place=divide(place,10)
    while place>0:
        d=divide(v,place)
        glyph(x,y,48+d,c,z)
        x=x+6*z
        v=v-d*place
        place=divide(place,10)
    return x
def number(x,y,v,c):
    return digits(x,y,v,c,1)
def number_right(right,y,v,c,z):
    if v>999999:v=999999
    return digits(right-number_width(v,z),y,v,c,z)
def panel(x,y,w,h):
    rect(x+3,y+4,w,h,UI_SHADOW)
    rect(x,y,w,h,UI_PANEL)
    rect(x,y,w,1,UI_BRASS)
    rect(x,y,1,h,UI_RULE)
    rect(x+w-1,y,1,h,UI_RULE)
    rect(x,y+h-1,w,1,UI_BRASS)
    rect(x+4,y+3,w-8,1,UI_HEADER)
    rect(x+4,y+h-4,w-8,1,UI_HEADER)
def ui_rule(x,y,w):
    rect(x,y,w,1,UI_RULE)
def key_badge(x,y,key,idx,c):
    rect(x,y,12,11,UI_ACTIVE)
    rect(x,y+10,12,1,UI_BRASS)
    glyph(x+4,y+2,key,c,1)
    label_fit(x+16,y+2,88,idx,c,1)
def metric(x,y,right,idx,value,color):
    label_fit(x,y,right-x-37,idx,UI_MUTED,1)
    number_right(right,y,value,color,1)
def bar(x,y,w,have,need,c):
    rect(x,y,w,4,UI_HEADER)
    if need<=0:return 0
    if have<0:have=0
    if have>need:have=need
    f=divide(have*w,need)
    if f>w:f=w
    if f>0:
        rect(x,y,f,4,c)
        rect(x,y,f,1,UI_GOLD)
    return f
def show_time(x,y,sec,c):
    if sec<0:sec=0
    if sec>599:sec=599
    m=divide(sec,60)
    s=mod(sec,60)
    glyph(x,y,48+m,c,1)
    px(x+6,y+1,c)
    px(x+6,y+2,c)
    px(x+6,y+4,c)
    px(x+6,y+5,c)
    glyph(x+10,y,48+divide(s,10),c,1)
    glyph(x+16,y,48+mod(s,10),c,1)
def blit_fast(addr,x,y):
    j=0
    while j<GS:
        yy=y+j
        if (yy>=0)&(yy<160)&(x>=0)&(x<=220):
            s=addr+j*GS
            d=FRAME+yy*240+x
            ww(d,rw(s))
            ww(d+4,rw(s+4))
            ww(d+8,rw(s+8))
            ww(d+12,rw(s+12))
            ww(d+16,rw(s+16))
        j=j+1
def blit_key(addr,x,y):
    j=0
    while j<GS:
        yy=y+j
        if (yy>=0)&(yy<160):
            i=0
            while i<GS:
                xx=x+i
                if (xx>=0)&(xx<240):
                    c=rb(addr+j*GS+i)
                    if (c!=0)&(c!=2):wb(FRAME+yy*240+xx,c)
                i=i+1
        j=j+1
def gem_sprite(v):
    if v==30:return 21
    if (v>=21)&(v<=27):return 14+(v-21)
    if (v>=11)&(v<=17):return 7+(v-11)
    if (v>=1)&(v<=7):return v-1
    return -1
def sprite_of(x,y):
    o=over(x,y)
    if o==4:return 22
    if o==5:return 23
    if o==6:return 21
    if o==7:return 22
    return gem_sprite(cell(x,y))
def outline(x,y,n,c):
    rect(x,y,n,1,c)
    rect(x,y+n-1,n,1,c)
    rect(x,y,1,n,c)
    rect(x+n-1,y,1,n,c)
def corners(x,y,n,c,arm):
    rect(x,y,arm,2,c)
    rect(x,y,2,arm,c)
    rect(x+n-arm,y,arm,2,c)
    rect(x+n-2,y,2,arm,c)
    rect(x,y+n-2,arm,2,c)
    rect(x,y+n-arm,2,arm,c)
    rect(x+n-arm,y+n-2,arm,2,c)
    rect(x+n-2,y+n-arm,2,arm,c)
def jewel(x,y):
    outline(x,y,GS,10)
    outline(x+2,y+2,GS-4,7)
def draw_gem(x,y,px0,py,key):
    id=sprite_of(x,y)
    if id<0:return 0
    if key|(px0&3):blit_key(GEM+id*SPR,px0,py)
    elif py==OY+y*GS:blit_fast(GRID_GEM+id*SPR,px0,py)
    else:blit_fast(GEM+id*SPR,px0,py)
    o=over(x,y)
    if o==1:blit_key(GEM+24*SPR,px0,py)
    if o==2:blit_key(GEM+25*SPR,px0,py)
    if o==3:blit_key(GEM+26*SPR,px0,py)
    if (o==3)&(y==0):
        alert=9
        if get(K_TICK)&8:alert=10
        outline(px0,py,GS,alert)
    if o==9:corners(px0,py,GS,10,4)
    if o==6:corners(px0,py,GS,10,5)
    if o==7:
        outline(px0,py,GS,35)
        rect(px0+11,py+9,8,10,UI_INK)
        glyph(px0+13,py+10,48+get(K_FROST_TURNS),7,1)
    if (get(K_QID)==9)&(x==3)&(y==7):
        corners(px0,py,GS,8,5)
    return 1
def hidden(x,y):
    if (get(K_ANIM)==1)|(get(K_ANIM)==2):
        if (x==get(K_AX))&(y==get(K_AY)):return 1
        if (x==get(K_BX))&(y==get(K_BY)):return 1
    return 0
def shake_x():
    s=get(K_SHAKE)
    if s<=0:return 0
    if s&1:return 1
    return 0
def show_hint():
    if get(K_MODE)!=3:return 0
    if get(K_HINT_VALID)==0:return 0
    if (get(K_ANIM)!=0)|(get(K_PHASE)!=0):return 0
    if get(K_SEL):return 0
    return (get(K_HINT)>0)|((get(K_AUTO_HINT)!=0)&(get(K_HINT_WAIT)>=HINT_DELAY))
def draw_hint(sh):
    x=OX+get(K_H1X)*GS+sh
    y=OY+get(K_H1Y)*GS
    bx=OX+get(K_H2X)*GS+sh
    by=OY+get(K_H2Y)*GS
    outline(x,y,GS,8)
    outline(bx,by,GS,8)
    if x==bx:rect(x+7,by-2,6,4,8)
    else:rect(bx-2,y+7,4,6,8)
def draw_board():
    sh=shake_x()
    clearing=get(K_ANIM)==3
    frenzy=get(K_KIND)==4
    t=get(K_ANIMT)
    y=7
    while y>=0:
        x=0
        while x<8:
            if hidden(x,y)==0:
                px0=OX+x*GS+sh
                py0=OY+y*GS-fall(x,y)
                if clearing&marked(x,y):
                    power=get(K_SP+gi(x,y))
                    if power>0:
                        blit_key(GEM+gem_sprite(power)*SPR,px0,py0)
                        pulse=7
                        if t&2:pulse=10
                        outline(px0,py0,GS,pulse)
                        outline(px0+2,py0+2,GS-4,pulse)
                        burst=3+t
                        px(px0+burst,py0+3,7)
                        px(px0+GS-1-burst,py0+GS-4,UI_GOLD)
                    elif frenzy&((t&1)==0):rect(px0,py0,GS,GS,10)
                    else:
                        draw_gem(x,y,px0,py0,0)
                        outline(px0,py0,GS,6)
                        px(px0+3+t,py0+3,UI_GOLD)
                        px(px0+GS-4-t,py0+GS-4,7)
                else:draw_gem(x,y,px0,py0,0)
            x=x+1
        y=y-1
    if get(K_ANIM)==1:
        t=get(K_ANIMT)
        slide=divide((8-t)*GS,8)
        if slide<0:slide=0
        draw_gem(get(K_BX),get(K_BY),OX+get(K_BX)*GS+(get(K_AX)-get(K_BX))*slide+sh,OY+get(K_BY)*GS+(get(K_AY)-get(K_BY))*slide,1)
        draw_gem(get(K_AX),get(K_AY),OX+get(K_AX)*GS+(get(K_BX)-get(K_AX))*slide+sh,OY+get(K_AY)*GS+(get(K_BY)-get(K_AY))*slide,1)
    if get(K_ANIM)==2:
        t=get(K_ANIMT)
        n=t
        if t>4:n=8-t
        if n<0:n=0
        slide=n*2
        draw_gem(get(K_AX),get(K_AY),OX+get(K_AX)*GS+(get(K_BX)-get(K_AX))*slide+sh,OY+get(K_AY)*GS+(get(K_BY)-get(K_AY))*slide,1)
        draw_gem(get(K_BX),get(K_BY),OX+get(K_BX)*GS+(get(K_AX)-get(K_BX))*slide+sh,OY+get(K_BY)*GS+(get(K_AY)-get(K_BY))*slide,1)
    if get(K_SEL):jewel(OX+get(K_SX)*GS+sh,OY+get(K_SY)*GS)
    else:corners(OX+get(K_CX)*GS+sh,OY+get(K_CY)*GS,GS,5,5)
    if show_hint():draw_hint(sh)
def draw_quest_goal(x,y):
    q=get(K_QID)
    goal=L_GOAL
    count=get(K_PROG)
    target=get(K_GOAL)
    if (q==0)|(q==7):count=get(K_SCORE)
    if q==1:goal=L_RED
    if q==2:goal=L_ICE
    if q==3:goal=L_FREE
    if q==4:goal=L_GOLD
    if q==5:goal=L_FLAMES
    if q==6:goal=L_STARS
    if q==8:
        goal=L_CRYSTAL
        count=3-get(K_FROST_HP)
    if q==9:
        goal=L_RELIC
        count=over(3,7)==6
    if q==10:goal=L_GOLD
    if q==11:goal=L_COMBOS
    label(x,y,goal,6,1)
    slash=number(x,y+10,count,8)
    glyph(slash,y+10,47,6,1)
    number(slash+6,y+10,target,5)
    bar(x,y+20,68,count,target,8)
    if ((q==8)|(q==10))&(x>=160):
        label(x,y+29,L_ICE,UI_MUTED,1)
        number_right(234,y+29,count_ice(),5,1)
def draw_score_pop():
    life=get(K_POP)
    if life<=0:return 0
    span=12
    if get(K_KIND)==4:span=18
    value=get(K_POPV)
    width=number_width(value,1)+12
    x=get(K_POPX)-4
    y=get(K_POPY)-(span-life)
    if x<2:x=2
    if x+width>158:x=158-width
    if y<2:y=2
    if y>147:y=147
    rect(x+1,y+1,width,11,UI_SHADOW)
    rect(x,y,width,11,UI_INK)
    ui_rule(x+2,y+10,width-4)
    glyph(x+2,y+2,43,UI_GOLD,1)
    number(x+9,y+2,value,5)
    return 1
def classic_objective():
    stage=get(K_STAGE)
    if stage==STAGE_COLOR:return L_STAGE_COLOR+get(K_STAGE_COLOR)-1
    if stage==STAGE_ICE:return L_ICE
    if stage==STAGE_FORGE:return L_SPECIALS
    if stage==STAGE_GOLD:return L_GOLD
    if stage==STAGE_DASH:return L_CASCADES
    return L_POINTS
def classic_accent():
    stage=get(K_STAGE)
    if stage==STAGE_COLOR:return 9+get(K_STAGE_COLOR)*3
    return rb(CLASSIC_ART+stage*4+3)
def draw_classic_count(right,y,progress,goal,ink):
    if progress>goal:progress=goal
    slash=right-number_width(goal,1)-6
    number_right(slash-1,y,progress,ink,1)
    glyph(slash,y,47,UI_MUTED,1)
    number(slash+6,y,goal,5)
def draw_classic_hud(accent):
    metric(166,76,234,L_LEVEL,get(K_LEVEL),accent)
    if timed():
        label(166,89,L_TIME,UI_MUTED,1)
        left=get(K_TIME)
        ink=5
        if left<=10:ink=9
        show_time(211,89,left,ink)
    else:
        moves=get(K_MOVES)
        ink=5
        if moves<=3:ink=9
        metric(166,89,234,L_MOVES,moves,ink)
    label(166,101,classic_objective(),UI_MUTED,1)
    progress=classic_progress()
    goal=get(K_GOAL)
    draw_classic_count(234,110,progress,goal,accent)
    bar(166,118,68,progress,goal,accent)
def draw_hud():
    # The sidebar is baked into PLAYBG. Restore the edge after a shake.
    if shake_x():rect(160,0,1,160,UI_BRASS)
    kind=get(K_KIND)
    title=L_STAGE_NAME+get(K_STAGE)
    accent=UI_GOLD
    if kind==0:
        accent=classic_accent()
        rect(164,3,72,1,accent)
    if kind==1:title=L_BLITZ
    if kind==2:title=L_ZEN
    if kind==3:title=quest_name(get(K_QID))
    if kind==4:title=L_FRENZY
    center_label(164,9,72,title,accent,1)
    label(166,28,L_SCORE,UI_MUTED,1)
    number_right(234,38,get(K_SCORE),5,2)
    if kind!=3:
        label(166,63,L_BEST,UI_MUTED,1)
        number_right(234,63,best_score(kind),5,1)
    if kind==0:draw_classic_hud(accent)
    elif timed():
        y=82
        total=60
        if kind==4:total=90
        if kind==3:
            y=63
            total=45
        label(166,y,L_TIME,UI_MUTED,1)
        left=get(K_TIME)
        timer_color=7
        if left<=10:timer_color=9
        show_time(212,y,left,timer_color)
        remaining=left*SECOND_UNITS-get(K_SUB)
        if left<=10:total=10
        bar(166,y+11,68,remaining,total*SECOND_UNITS,timer_color)
    if (kind==1)|(kind==4):
        label(166,106,L_MULTI,UI_MUTED,1)
        glyph(207,106,88,UI_GOLD,1)
        number_right(234,106,get(K_MULT),UI_GOLD,1)
    if kind==3:
        if get(K_MOVES)>=0:
            label(166,63,L_MOVES,UI_MUTED,1)
            number_right(234,63,get(K_MOVES),5,1)
        draw_quest_goal(166,81)
    if (get(K_CHAIN)>1)&((get(K_ANIM)!=0)|(get(K_PHASE)!=0)|(get(K_POP)>0)):
        label(166,127,L_CHAIN,UI_GOLD,1)
        glyph(207,127,88,UI_GOLD,1)
        number_right(234,127,get(K_CHAIN),UI_GOLD,1)
    elif (get(K_SEL)==0)&(get(K_CLOCK)<get(K_AWARD_UNTIL)):
        center_label(164,127,72,L_AWARD_EARNED,UI_GOLD,1)
    elif get(K_BGM)==0:center_label(164,127,72,L_SNDOFF,UI_MUTED,1)
    elif get(K_SND)==0:center_label(164,127,72,L_SFX_OFF,UI_MUTED,1)
    if get(K_SEL):
        center_label(164,139,72,L_DPAD_SWAP,UI_GOLD,1)
        center_label(164,148,72,L_B_CANCEL,5,1)
    elif show_hint():center_label(164,144,72,L_HINT_SWAP,8,1)
    else:center_label(164,144,72,L_HINT_KEY,UI_MUTED,1)
    if get(K_NOMV)>0:
        panel(16,66,128,22)
        center_label(18,73,124,L_SHUFFLE,UI_GOLD,1)
    else:draw_score_pop()
def draw_play():
    dma(PLAYBG,FRAME,9600)
    draw_board()
    draw_hud()
def title_jewels():
    t=get(K_TICK)
    x=22
    y=22
    if (t&16)!=0:y=y+1
    blit_key(GEM+4*SPR,x,y)
    y=23
    if (t&16)==0:y=y+1
    blit_key(GEM+6*SPR,198,y)
    rect(49,19,3,1,UI_GOLD)
    rect(50,18,1,3,UI_GOLD)
    rect(188,39,3,1,UI_GOLD)
    rect(189,38,1,3,UI_GOLD)
def gem_dot(x,y,c):
    rect(x+2,y,2,1,c)
    rect(x+1,y+1,4,1,c)
    rect(x,y+2,6,2,c)
    rect(x+1,y+4,4,1,c)
    rect(x+2,y+5,2,1,c)
    return 1
def initial_letter(name,slot):
    letter=(name>>(slot*5))&31
    if (letter<1)|(letter>26):return 45
    return 64+letter
def draw_initials(x,y,name,c):
    i=0
    while i<3:
        glyph(x+i*6,y,initial_letter(name,i),c,1)
        i=i+1
def title_mode_label(m):
    if m==0:return L_CLASSIC
    if m==1:return L_BLITZ
    if m==2:return L_FRENZY
    if m==3:return L_ZEN
    if m==4:return L_QUESTS
    if m==5:return L_HOW
    return L_SETTINGS
def draw_title():
    dma(TITLEBG,FRAME,9600)
    title_jewels()
    center_label(52,24,136,L_TITLE,UI_GOLD,2)
    center_label(58,45,124,L_ARCADE,5,1)
    m=get(K_MENU)
    i=0
    while i<7:
        y=70+i*10
        color=5
        if i==m:
            rect(16,y-1,88,10,UI_ACTIVE)
            rect(16,y-1,2,10,UI_GOLD)
            color=UI_GOLD
        label_fit(24,y,76,title_mode_label(i),color,1)
        i=i+1
    title=title_mode_label(m)
    label_fit(120,71,104,title,UI_GOLD,1)
    ui_rule(120,82,106)
    detail=L_CLIMB
    if m==1:detail=L_ONEMIN
    if m==2:detail=L_WILD
    if m==3:detail=L_ENDLESS
    if m==4:detail=L_SELECTQ
    if m==5:detail=L_HELP_DETAILS
    if m==6:detail=L_SETTINGS_DETAILS
    label_fit(120,88,106,detail,UI_MUTED,1)
    if m<4:
        kind=m
        if m==2:kind=4
        if m==3:kind=2
        best=best_score(kind)
        label(120,103,L_RECORD,UI_MUTED,1)
        number(120,115,best,5)
        if best>0:draw_initials(192,115,get(K_NAMES+kind),UI_GOLD)
    key_badge(119,134,82,L_AWARDS,8)
    if get(K_BGM):label_fit(167,151,65,L_SNDON,UI_MUTED,1)
    else:label_fit(167,151,65,L_SNDOFF,9,1)
def draw_help():
    dma(TITLEBG,FRAME,9600)
    panel(10,8,220,144)
    ui_rule(16,23,208)
    if get(K_HELP)==0:
        label(16,14,L_HOW,UI_GOLD,1)
        label(16,30,L_SWAPHELP,5,1)
        help_special(43,7,L_FLAMERULE,L_FLAMEB)
        help_special(71,21,L_NOVARULE,L_NOVAC)
        help_special(99,14,L_STARRULE,L_STARC)
        key_badge(17,133,65,L_NEXT_WORD,8)
    else:
        label(16,14,L_SPEC,UI_GOLD,1)
        label(16,30,L_BURST,5,1)
        label(16,44,L_WIDE,5,1)
        label(16,58,L_FULL,5,1)
        ui_rule(16,72,208)
        label(16,79,L_CONTROLS,5,1)
        label(16,91,L_STARTP,UI_MUTED,1)
        label(16,103,L_SELECTS,UI_MUTED,1)
        label(16,115,L_HINT_HELP,UI_MUTED,1)
        key_badge(17,133,65,L_PLAY_WORD,8)
    key_badge(119,133,66,L_BACK,UI_MUTED)
def help_special(y,sprite,rule,effect):
    rect(16,y,208,23,UI_INK)
    rect(16,y,2,23,UI_BRASS)
    blit_key(GEM+sprite*SPR,21,y+2)
    label_fit(48,y+4,171,rule,5,1)
    label_fit(48,y+14,171,effect,UI_MUTED,1)
def draw_medal_target(x,y,q,rank):
    next=rank+1
    if next<2:next=2
    if next>3:
        label(x,y,L_MAX_MEDAL,10,1)
        return 0
    if next==2:label(x,y,L_NEXT_SILVER,6,1)
    else:label(x,y,L_NEXT_GOLD,6,1)
    unit=L_SWAPS_LEFT
    if q==7:unit=L_SECONDS_LEFT
    if (q==3)|(q==11):unit=L_SWAPS_MAX
    if (q==11)&(next==3):unit=L_CHAIN_MIN
    end=number(x+49,y,medal_target(q,next),10)
    label(end+6,y,unit,5,1)
    return 1
def draw_quests():
    dma(TITLEBG,FRAME,9600)
    panel(8,6,224,145)
    label_fit(16,13,205,L_SELECTQ,UI_GOLD,2)
    ui_rule(16,31,208)
    m=get(K_QUEST_MENU)
    unlocked=trial_unlocked()
    i=0
    while i<QUEST_COUNT:
        x=16
        row=i
        if i>=6:
            x=124
            row=i-6
        y=37+row*10
        rank=quest_medal(i)
        ink=5
        if (i==11)&(unlocked==0):ink=UI_MUTED
        if i==m:
            rect(x,y-1,99,10,UI_ACTIVE)
            rect(x,y-1,2,10,UI_GOLD)
            ink=UI_GOLD
        label_fit(x+6,y,78,quest_name(i),ink,1)
        if rank>0:
            color=14
            letter=66
            if rank==2:
                color=7
                letter=83
            if rank==3:
                color=UI_GOLD
                letter=71
            rect(x+86,y-1,10,9,UI_HEADER)
            glyph(x+89,y,letter,color,1)
        i=i+1
    rect(16,98,208,31,UI_INK)
    ui_rule(16,98,208)
    if (m==11)&(unlocked==0):
        label_fit(22,109,194,L_LOCKED_TRIAL,UI_MUTED,1)
    else:
        label_fit(22,104,194,quest_description(m),5,1)
        draw_medal_target(22,117,m,quest_medal(m))
    if (m!=11)|(unlocked!=0):key_badge(16,134,65,L_GO,8)
    key_badge(83,134,66,L_BACK,UI_MUTED)
def draw_quest_intro():
    draw_play()
    panel(22,33,196,94)
    q=get(K_QID)
    label_fit(32,43,176,quest_name(q),UI_GOLD,2)
    ui_rule(32,59,176)
    label_fit(32,65,176,quest_description(q),5,1)
    if q==8:
        label_fit(32,79,176,L_FROST_HELP,UI_MUTED,1)
        label_fit(32,89,176,L_FROST_SPREAD,UI_MUTED,1)
    if q==9:label_fit(32,79,176,L_RELIC_HELP,UI_MUTED,1)
    if q==10:label(32,79,L_MIXED_HELP,6,1)
    if q==11:label(32,79,L_COMBO_HELP,6,1)
    if q==2:label(32,79,L_ICE_HELP,6,1)
    if q==3:
        label(32,77,L_WINGS_RISE,6,1)
        label(32,89,L_MATCH_WINGS,6,1)
    if q==4:
        label(32,77,L_MATCH_ROCKS,6,1)
        label(32,89,L_MATCH_GOLD,6,1)
    if q==5:label(32,79,L_FLAMERULE,6,1)
    if q==6:label(32,79,L_STARRULE,6,1)
    key_badge(32,104,65,L_GO,8)
    key_badge(104,104,66,L_BACK,UI_MUTED)
def draw_classic_intro():
    draw_play()
    panel(20,26,200,108)
    stage=get(K_STAGE)
    accent=classic_accent()
    label_fit(32,37,176,L_STAGE_NAME+stage,accent,2)
    metric(32,56,207,L_LEVEL,get(K_LEVEL),5)
    ui_rule(32,68,176)
    label_fit(32,75,176,L_STAGE_RULE+stage,UI_MUTED,1)
    metric(32,88,207,classic_objective(),get(K_GOAL),accent)
    limit=L_MOVES
    if timed():limit=L_SECONDS
    metric(32,101,207,limit,get(K_STAGE_LIMIT),5)
    key_badge(32,115,65,L_GO,8)
    key_badge(104,115,66,L_MENU,UI_MUTED)
def draw_pause():
    draw_play()
    panel(36,26,168,112)
    center_label(42,40,156,L_PAUSED,UI_GOLD,2)
    ui_rule(51,60,138)
    key_badge(54,72,65,L_RESUME,8)
    key_badge(54,92,66,L_QUIT,UI_MUTED)
    key_badge(54,112,82,L_SETTINGS,UI_MUTED)
def option_row(y,idx,enabled,active):
    fill=UI_INK
    if active:fill=UI_ACTIVE
    rect(35,y,170,17,fill)
    if active:rect(35,y,2,17,UI_GOLD)
    label_fit(44,y+5,96,idx,5,1)
    if enabled:
        rect(157,y+3,38,11,UI_MINT_DARK)
        center_label(158,y+5,36,L_ON,8,1)
    else:
        rect(157,y+3,38,11,UI_HEADER)
        center_label(158,y+5,36,L_OFF,UI_MUTED,1)
def draw_settings():
    dma(TITLEBG,FRAME,9600)
    panel(24,21,192,116)
    label_fit(36,34,168,L_SETTINGS,UI_GOLD,2)
    ui_rule(36,53,168)
    row=get(K_SETTINGS_ROW)
    option_row(61,L_EFFECTS,get(K_SND),row==0)
    option_row(83,L_AUTO_HINTS,get(K_AUTO_HINT),row==1)
    key_badge(37,112,65,L_TOGGLE,8)
    key_badge(122,112,66,L_BACK,UI_MUTED)
def victory_sparks(x,y,t):
    i=0
    while i<20:
        px0=x+mod(i*47+divide(t,3)*((i&3)+1),212)
        py0=y+mod(i*29+t*((i&1)+1),132)
        c=10
        if i&1:c=8
        if i&2:c=7
        rect(px0-2,py0,5,1,c)
        rect(px0,py0-2,1,5,c)
        i=i+1
def draw_over():
    dma(PLAYBG,FRAME,9600)
    remain=get(K_VICTORY)-get(K_CLOCK)
    if get(K_VICTORY):draw_board()
    if remain>0:victory_sparks(14,14,90-remain)
    panel(22,15,196,128)
    reason=get(K_REASON)
    kind=get(K_KIND)
    title=L_FAILED
    ink=9
    if reason==1:
        title=L_QUEST_CLEARED
        ink=UI_GOLD
    elif reason==3:
        title=L_TIMEUP
        ink=UI_GOLD
    elif reason==4:title=L_ESCAPED
    elif reason==2:title=L_OUT
    if (kind!=0)&(kind!=3)&(get(K_NEW)!=0):
        title=L_PERSONAL_BEST
        ink=UI_GOLD
    center_label(29,24,182,title,ink,2)
    ui_rule(34,43,172)
    rect(33,49,174,24,UI_INK)
    label(40,57,L_SCORE,UI_MUTED,1)
    number_right(200,54,get(K_SCORE),5,2)
    if remain>0:
        sweep=29+divide((90-remain)*152,90)
        rect(sweep,15,24,1,UI_GOLD)
        rect(211-sweep,142,24,1,UI_GOLD)
    if kind==3:
        q=get(K_QID)
        if (q==0)|(q==7):metric(40,80,201,L_GOAL,get(K_GOAL),5)
        elif q==2:metric(40,80,201,L_ICE_LEFT,count_ice(),5)
        else:
            draw_quest_goal(40,77)
            if (q==8)|(q==10):
                label_fit(126,77,78,L_ICE_LEFT,UI_MUTED,1)
                number(126,87,count_ice(),5)
        rank=get(K_RUN_MEDAL)
        if rank>0:
            medal_color=14
            if rank==2:medal_color=7
            if rank==3:medal_color=UI_GOLD
            rect(125,96,78,10,UI_ACTIVE)
            gem_dot(130,98,medal_color)
            center_label(143,98,54,L_MEDAL_BRONZE+rank-1,medal_color,1)
        best=quest_medal(q)
        if (best<3)|(rank<best):draw_medal_target(40,111,q,best)
    elif kind==0:
        label(40,80,L_STAGE_NAME+get(K_STAGE),UI_GOLD,1)
        metric(140,80,201,L_LV,get(K_LEVEL),5)
        label(40,93,classic_objective(),UI_MUTED,1)
        draw_classic_count(201,93,classic_progress(),get(K_GOAL),9)
        if get(K_NEW):
            if get(K_NAME_PENDING):key_badge(34,108,76,L_INITIALS,8)
            else:
                label(40,110,L_NEWBEST,UI_GOLD,1)
                draw_initials(96,110,get(K_NAMES+kind),5)
    else:
        metric(40,80,201,L_PREV_BEST,get(K_PREV_BEST),5)
        metric(40,93,201,L_BEST_CHAIN,get(K_BEST_CHAIN),5)
        if get(K_NEW):
            if get(K_NAME_PENDING):key_badge(34,108,76,L_INITIALS,8)
            else:draw_initials(40,111,get(K_NAMES+kind),UI_GOLD)
    retry=L_RETRY_WORD
    if kind==0:retry=L_RETRY_LEVEL
    key_badge(34,126,65,retry,8)
    key_badge(117,126,66,L_MENU,UI_MUTED)
def draw_awards():
    dma(TITLEBG,FRAME,9600)
    panel(16,9,208,142)
    label_fit(29,17,151,L_AWARDS,UI_GOLD,2)
    ui_rule(29,37,182)
    mask=get(K_AWARDS)
    count=0
    i=0
    while i<8:
        y=42+i*11
        color=6
        if i&1:rect(25,y-1,189,10,UI_HEADER)
        if mask&(1<<i):
            color=8
            count=count+1
            gem_dot(29,y,color)
        else:outline(30,y,5,4)
        label(43,y,L_AWARD_FIRST+i,color,1)
        i=i+1
    slash=number(191,24,count,10)
    glyph(slash,24,47,6,1)
    number(slash+6,24,8,5)
    key_badge(29,134,66,L_BACK,UI_MUTED)
def draw_name_entry():
    dma(TITLEBG,FRAME,9600)
    panel(23,23,194,114)
    label_fit(36,34,113,L_NEWBEST,UI_GOLD,2)
    number_right(202,39,get(K_SCORE),5,1)
    ui_rule(36,53,167)
    label(42,61,L_INITIALS,5,1)
    i=0
    while i<3:
        x=90+i*22
        c=5
        rect(x-4,69,18,22,UI_INK)
        if i==get(K_NAME_POS):
            rect(x-3,71,16,20,3)
            rect(x-3,90,16,2,10)
            c=10
        glyph(x,74,initial_letter(get(K_NAME_EDIT),i),c,2)
        i=i+1
    center_label(34,99,171,L_NAME_KEYS,UI_MUTED,1)
    key_badge(42,114,65,L_SAVE_WORD,8)
    key_badge(130,114,66,L_SKIP_WORD,UI_MUTED)
def draw():
    mode=get(K_MODE)
    if mode==3:draw_play()
    elif mode==4:draw_pause()
    elif mode==5:draw_over()
    elif mode==6:
        if get(K_KIND)==0:draw_classic_intro()
        else:draw_quest_intro()
    elif mode==7:draw_settings()
    elif mode==8:draw_awards()
    elif mode==9:draw_name_entry()
    elif mode==2:draw_quests()
    elif mode==1:draw_help()
    else:draw_title()
def fill_frame(c):
    pack=c*16843009
    i=0
    while i<9600:
        ww(FRAME+(i<<2),pack)
        i=i+1
def main():
    wh(IO+520,0)
    i=0
    while i<K_STATE_END:
        setv(i,0)
        i=i+1
    setv(K_RNG,262143)
    setv(K_SND,1)
    setv(K_AUTO_HINT,1)
    setv(K_BGM,1)
    setv(K_MENU,0)
    wh(IO,0x0484)
    dma(ART,83886080,128)
    wh(IO+132,128)
    wh(IO+128,0x3377)
    wh(IO+130,2)
    wh(IO+96,0)
    wh(IO+32,256)
    wh(IO+34,0)
    wh(IO+36,0)
    wh(IO+38,256)
    ww(IO+40,0)
    ww(IO+44,0)
    load_sram()
    fill_frame(1)
    dma(FRAME,100663296,9600)
    dma(FRAME,100704256,9600)
    ww(BIOS_IRQ_VECTOR,rw(IRQ_HANDLER))
    wh(IO+514,1)
    wh(IO+512,1)
    wh(IO+4,8)
    wh(IO+520,1)
    page=0
    while 1:
        frame=get(K_FRAME)
        changed=read_input(frame)
        advance_clock(frame)
        if get(K_MODE)==3:update_play(get(K_KEYS),changed==0)
        music()
        draw()
        dst=100704256
        if page:dst=100663296
        dma(FRAME,dst,9600)
        spin=0
        while rh(IO+6)>=160:spin=0
        while rh(IO+6)<160:spin=0
        page=1-page
        wh(IO,0x404+(page<<4))
