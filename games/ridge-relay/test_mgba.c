/* Regression for cartridge autodetection: use mGBA's normal file loader. */
#include <mgba/flags.h>
#include <mgba/core/core.h>
#include <mgba/core/interface.h>
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>

static struct mCore *core;
static unsigned frame;

static unsigned state(unsigned slot) {
    return core->busRead32(core, 33632000 + 4 * slot);
}

static void crashed(void *context) {
    (void) context;
    uint32_t pc = 0;
    core->readRegister(core, "pc", &pc);
    fprintf(stderr, "Crashed on frame %u at PC %08x\n", frame, pc);
    exit(EXIT_FAILURE);
}

static void advance(unsigned count, unsigned keys) {
    core->setKeys(core, keys);
    for (unsigned i = 0; i < count; ++i) {
        core->runFrame(core);
        ++frame;
    }
}

static void press(unsigned key) {
    advance(5, key);
    advance(5, 0);
}

int main(int argc, char **argv) {
    if (argc != 2) return EXIT_FAILURE;
    core = mCoreFind(argv[1]);
    if (!core || !core->init(core)) return EXIT_FAILURE;
    mCoreInitConfig(core, NULL);
    static color_t pixels[240 * 160];
    core->setVideoBuffer(core, pixels, 240);
    if (!mCoreLoadFile(core, argv[1])) return EXIT_FAILURE;
    struct mCoreCallbacks callbacks = { .coreCrashed = crashed };
    core->addCoreCallbacks(core, &callbacks);
    core->reset(core);
    advance(90, 0);
    assert(state(0) == 0 && state(30) > 0); /* Title and music sequencer */
    press(256);
    assert(state(27) == 1);
    press(8);
    advance(30, 0);
    assert(state(0) == 1);
    press(8);
    assert(state(0) == 5);
    press(4);
    assert(state(28) == 0);
    press(4);
    press(8);
    unsigned shots = 0;
    while (state(0) != 6 && frame < 6000) {
        if (state(0) == 1) {
            press(256);
            press(1);
            ++shots;
        } else {
            advance(1, 0);
        }
    }
    assert(state(0) == 6 && shots == 8);
    press(1);
    advance(30, 0);
    assert(state(0) == 1 && state(2) == 1);
    core->deinit(core);
    puts("Cold boot, full match and rematch passed");
    return EXIT_SUCCESS;
}
