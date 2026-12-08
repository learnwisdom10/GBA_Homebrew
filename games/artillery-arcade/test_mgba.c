/* Build with cc -O2 test_mgba.c -lmgba -o test_mgba. Run on a disposable
 * copy of the ROM so the record-entry test does not touch a player's SRAM. */
#include <mgba/flags.h>
#include <mgba/core/core.h>
#include <mgba/core/interface.h>
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

enum Key { A=1, B=2, SELECT=4, START=8, RIGHT=16, DOWN=128, R=256, L=512 };
enum Mode { TITLE, AIM, CPU, FLIGHT, RESULT, PAUSE, END, SHOP, PLAY, LEVEL,
            HELP, HANDOFF, INITIALS };
static struct mCore *core;
static unsigned frame;
static int32_t state(unsigned slot) {
    return (int32_t)core->busRead32(core, 33632000 + 4 * slot);
}
static void crashed(void *context) {
    (void)context;
    uint32_t pc = 0;
    core->readRegister(core, "pc", &pc);
    fprintf(stderr, "Crash on frame %u at PC %08x\n", frame, pc);
    exit(EXIT_FAILURE);
}
static void advance(unsigned count, unsigned keys) {
    core->setKeys(core, keys);
    while (count--) {
        core->runFrame(core);
        ++frame;
    }
}
static void press(unsigned keys) {
    advance(10, keys);
    advance(10, 0);
}
static void until(enum Mode mode) {
    unsigned end = frame + 4000;
    while (state(0) != (int)mode && frame < end) advance(1, 0);
    if (state(0) != (int)mode) {
        fprintf(stderr, "Frame %u expected mode %d, got %d (round %d, weapon %d)\n",
                frame, mode, state(0), state(2), state(54));
        exit(EXIT_FAILURE);
    }
}
static void choose_mode(unsigned index) {
    until(TITLE);
    press(A);
    until(PLAY);
    while (index--) press(DOWN);
    press(A);
}
static uint32_t land_hash(void) {
    uint32_t h = 2166136261u;
    for (unsigned i=0; i<38400; i+=4)
        h = (h ^ core->busRead32(core, 33592832+i)) * 16777619u;
    return h;
}
static void solo(void) {
    press(DOWN); press(A); until(HELP);
    press(RIGHT); assert(state(39)==1);
    press(START); until(TITLE);
    /* The title remembers the highlighted Help row. */
    press(64);
    choose_mode(0);
    until(LEVEL);
    press(R); assert(state(27)==1);
    press(A); until(SHOP);
    uint32_t land = land_hash();
    int wind=state(32), pad=state(56);
    assert(state(68)==114 && state(69)==114 && state(57)==239-pad);
    unsigned long long dealt=0;
    for (int i=0; i<20; ++i) {
        unsigned w=(unsigned)state(512+i);
        assert(w<35 && !(dealt & (1ULL<<w)));
        dealt |= 1ULL<<w;
    }
    press(A); assert(state(572)==1);
    press(B); assert(state(572)==10);
    press(A); until(AIM);
    press(START); until(PAUSE);
    press(SELECT); assert(state(28)==0);
    press(SELECT); assert(state(28)==1);
    press(START); until(AIM);
    press(B|RIGHT); assert(state(573)==3 && state(56)==pad+8);
    for (int round=1; round<=10; ++round) {
        until(AIM); assert(state(1)==0 && state(2)==round);
        press(R); press(A);
        if (round<10) until(AIM);
    }
    unsigned timeout=frame+4000;
    while (state(0)!=INITIALS && state(0)!=END && frame<timeout) advance(1,0);
    if (state(0)==INITIALS) {
        int best=state(3)>state(4)?state(3):state(4);
        assert(state(929)==best);
        press(RIGHT); press(A); press(A); press(A);
        assert(core->busRead8(core,0x0e000000)==0xaa);
        assert(core->busRead8(core,0x0e000003)==1);
        assert((core->busRead8(core,0x0e000001)
              +256*core->busRead8(core,0x0e000002))==(unsigned)best);
    }
    until(END);
    press(B); until(SHOP);
    assert(land_hash()==land && state(32)==wind && state(56)==pad);
    press(START); until(LEVEL); press(START); until(PLAY);
    press(START); until(TITLE);
    puts("Solo draft, ten volleys, pause, move and same-ridge rematch passed.");
}
static void shared(void) {
    choose_mode(1); until(SHOP); press(B); until(AIM);
    for (int side=0; side<2; ++side) {
        assert(state(1)==side);
        press(A); until(HANDOFF); assert(state(1)==1-side);
        press(A); until(AIM);
    }
    for (int turn=2; turn<20; ++turn) {
        press(A);
        if (turn<19) { until(HANDOFF); press(A); until(AIM); }
    }
    unsigned timeout=frame+4000;
    while (state(0)!=INITIALS && state(0)!=END && frame<timeout) advance(1,0);
    if (state(0)==INITIALS) { press(A); press(A); press(A); }
    until(END); press(START); until(TITLE);
    puts("Pass-and-play draft, alternating handoffs and ending passed.");
}
static void range_test(void) {
    choose_mode(2); until(AIM);
    int wind=state(32);
    for (int attempt=0; attempt<8; ++attempt) {
        assert(state(7)==6 && state(32)==wind);
        press(A); until(AIM);
        assert(state(7)==0 && state(103) && state(694)>0);
        press(RIGHT|64);
        press(A);
        unsigned timeout=frame+3000;
        while (state(0)!=AIM && state(0)!=END && frame<timeout) advance(1,0);
        if (state(0)==END) break;
    }
    until(END); assert(state(85)==5 || state(86)==8);
    press(START); until(TITLE);
    puts("Range, five recorded tracer paths and frozen wind passed.");
}
static void quit_match(void) {
    press(START); until(PAUSE);
    press(B); until(TITLE);
    assert(state(45)==0 && state(59)==0);
    assert(!(core->busRead16(core,0x04000102)&0x80));
}
static void early_exits(void) {
    choose_mode(0); until(LEVEL); press(A); until(SHOP);
    press(B); press(A); until(AIM);
    press(A); until(CPU);
    quit_match();

    choose_mode(1); until(SHOP); press(B); until(AIM);
    press(A); until(HANDOFF);
    press(START); until(PAUSE);
    press(START); until(HANDOFF);
    assert(state(1)==1);
    quit_match();

    choose_mode(2); until(AIM);
    quit_match();
    puts("Early exits from CPU aim, pass-and-play handoff and Range passed.");
}
static void check_sfx(int cue) {
    assert(state(931)==cue && state(59)>0);
    assert((core->busRead16(core,0x04000082)&0x0300)==0x0300);
    assert(core->busRead16(core,0x04000102)&0x80);
}
static void practice_audio_and_exit(void) {
    choose_mode(3); until(AIM);
    advance(500,DOWN); advance(10,0);
    assert(state(6)==20);
    assert(state(28)==1);
    advance(3,A); until(FLIGHT);
    check_sfx(0);
    advance(2,0);
    advance(2,SELECT); assert(state(28)==0);
    check_sfx(0);
    assert(!(core->busRead16(core,0x04000080)&0x3300));
    until(RESULT);
    check_sfx(35);
    quit_match();

    choose_mode(3); until(AIM);
    assert(state(28)==0);
    advance(3,A); until(FLIGHT);
    check_sfx(0);
    quit_match();
    press(SELECT); assert(state(28)==1);
    puts("Target Practice exits and launch and impact cues with music muted passed.");
}
static void practice(void) {
    choose_mode(3); until(AIM);
    for (int gun=0; gun<35; ++gun) {
        int selected=state(7);
        while (selected!=gun) {
            press(R);
            assert(state(7)==(selected+1)%35);
            selected=state(7);
        }
        press(A);
        assert(state(54)==gun && !state(91));
        if (state(2)==10 && gun%10==9) {
            until(END); press(A); until(AIM);
        } else until(AIM);
    }
    puts("All 35 weapons selected and fired through Target Practice.");
}
static void write_state(unsigned slot, int32_t value) {
    core->busWrite32(core, 33632000 + 4 * slot, (uint32_t)value);
}
static void flat_field(void) {
    for (unsigned i=0; i<38400; i+=4)
        core->busWrite32(core, 33592832+i, i<114*240 ? 0x01010101 : 0x16161616);
    write_state(56, 40);
    write_state(57, 200);
    write_state(68, 114);
    write_state(69, 114);
    write_state(80, 0);
    write_state(81, 0);
}
static void practice_setup(int gun, int angle, int wind) {
    choose_mode(3); until(AIM);
    flat_field();
    write_state(5, angle);
    write_state(6, 80);
    write_state(7, gun);
    write_state(32, wind);
}
static void launch_player(void) {
    advance(1, A); until(FLIGHT);
    advance(1, 0);
}
static void sniper_test(void) {
    practice_setup(11, 0, 22);
    launch_player();
    int32_t y=state(257), vx=state(258);
    unsigned end=frame+90;
    while (state(0)==FLIGHT && frame<end) {
        assert(state(257)==y && state(258)==vx && state(259)==0);
        advance(1, 0);
    }
    until(RESULT);
    assert(state(22)==75 && state(57)==208);
    quit_match();

    practice_setup(11, 0, -22);
    for (unsigned y=90; y<114; ++y)
        core->busWrite8(core, 33592832+y*240+110, 253);
    launch_player();
    until(RESULT);
    assert(state(22)==0 && state(926)==110 && state(57)==200);
    quit_match();
    puts("Sniper kept a straight path in high wind and stopped at a one-pixel ricochet wall.");
}
static int32_t wind_sample(int wind) {
    practice_setup(0, 45, wind);
    launch_player();
    unsigned end=frame+80;
    while (state(260)<32 && frame<end) advance(1, 0);
    assert(state(0)==FLIGHT && state(260)==32);
    int32_t x=state(256);
    quit_match();
    return x;
}
static void wind_test(void) {
    int32_t left=wind_sample(-22), calm=wind_sample(0), right=wind_sample(22);
    assert(calm-left==right-calm && right-left>=40*256);
    puts("Equal left and right winds produced opposite drift in regular shells.");
}
static void cpu_setup(int first, int second, int wind) {
    choose_mode(0); until(LEVEL);
    press(A); until(SHOP);
    press(B); press(A); until(AIM);
    flat_field();
    for (int i=0; i<10; ++i) write_state(562+i,-1);
    write_state(562, first);
    write_state(569, second);
    write_state(27, 7);
    write_state(32, wind);
}
static void cpu_shoot(int gun) {
    write_state(1, 1);
    write_state(18, 40);
    write_state(0, CPU);
    unsigned start=frame;
    until(FLIGHT);
    assert(frame-start<160 && state(54)==gun);
    until(RESULT);
}
static void cpu_tactics(void) {
    cpu_setup(11, 1, 22);
    cpu_shoot(11);
    assert(state(22)==75);
    until(AIM);
    assert(state(32)==17 || state(32)==18 || state(32)==19 || state(32)==20);
    quit_match();

    cpu_setup(11, 1, -12);
    for (unsigned y=78; y<114; ++y)
        for (unsigned x=110; x<126; ++x)
            core->busWrite8(core, 33592832+y*240+x, 22);
    cpu_shoot(1);
    assert(state(22)>=35);
    quit_match();

    cpu_setup(6, 25, -8);
    cpu_shoot(25);
    assert(state(80));
    quit_match();

    cpu_setup(16, -1, 0);
    cpu_shoot(16);
    assert(state(22)>=30 && state(22)<=100);
    quit_match();
    puts("CPU chose clear Sniper, a lob over cover, targeted burial and scoring Hail Storm.");
}
int main(int argc, char **argv) {
    if (argc!=2) return EXIT_FAILURE;
    core=mCoreFind(argv[1]);
    if (!core || !core->init(core)) return EXIT_FAILURE;
    mCoreInitConfig(core,NULL);
    static color_t pixels[240*160];
    core->setVideoBuffer(core,pixels,240);
    if (!mCoreLoadFile(core,argv[1])) return EXIT_FAILURE;
    struct mCoreCallbacks callbacks={ .coreCrashed=crashed };
    core->addCoreCallbacks(core,&callbacks);
    core->reset(core);
    advance(120,0); assert(state(0)==TITLE && state(30)>0);
    solo(); shared(); range_test();
    early_exits(); practice_audio_and_exit(); practice();
    quit_match(); sniper_test(); wind_test(); cpu_tactics();
    core->deinit(core);
    printf("Passed in %u emulator frames.\n",frame);
    return EXIT_SUCCESS;
}
