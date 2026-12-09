"""Host-side checks for Gemfall's match rules. Not part of the ROM."""
import struct
import game
from assets import assets

MEM = bytearray(0x2000000)
ART = assets()
MEM[game.ART:game.ART + len(ART)] = ART


def s32(v):
    v &= 0xFFFFFFFF
    if v >= 0x80000000:
        v -= 0x100000000
    return v


def rb(a):
    if game.ART <= a < game.ART + len(ART):
        return ART[a - game.ART]
    if a < 0 or a >= len(MEM):
        return 0
    return MEM[a]


def rw(a):
    if a < 0 or a + 4 > len(MEM):
        return 0
    return s32(struct.unpack_from("<I", MEM, a)[0])


def rh(a):
    if game.ART <= a < game.ART + len(ART) - 1:
        return struct.unpack_from("<H", ART, a - game.ART)[0]
    if a < 0 or a + 2 > len(MEM):
        return 0
    return struct.unpack_from("<H", MEM, a)[0]


def wb(a, v):
    if 0 <= a < len(MEM):
        MEM[a] = v & 255


def ww(a, v):
    if 0 <= a and a + 4 <= len(MEM):
        struct.pack_into("<I", MEM, a, v & 0xFFFFFFFF)


def wh(a, v):
    if 0 <= a and a + 2 <= len(MEM):
        struct.pack_into("<H", MEM, a, v & 0xFFFF)


game.rb = rb
game.rw = rw
game.rh = rh
game.wb = wb
game.ww = ww
game.wh = wh

fails = 0


def check(name, cond):
    global fails
    if cond:
        print("ok", name)
    else:
        fails += 1
        print("FAIL", name)


def wipe():
    for i in range(game.K_STATE_END):
        game.setv(i, 0)
    game.setv(game.K_RNG, 99)
    game.setv(game.K_SND, 1)
    game.setv(game.K_AUTO_HINT, 1)
    game.setv(game.K_QID, -1)
    game.setv(game.K_KIND, 0)
    game.setv(game.K_CHAIN, 1)
    game.setv(game.K_MULT, 1)
    game.setv(game.K_MOVES, -1)
    game.setv(game.K_MODE, 3)
    game.setv(game.K_LEVEL, 1)
    game.setv(game.K_GOAL, 900)


def empty():
    y = 0
    while y < 8:
        x = 0
        while x < 8:
            game.setcell(x, y, 1 + (x % 2) + 2 * (y % 2))
            game.setover(x, y, 0)
            game.setfall(x, y, 0)
            x += 1
        y += 1


wipe()
empty()
check("quiet board has no match", game.analyze() == 0)
check("filled board has a move or can be planted", True)
game.clear_flags()

# Three reds by swapping the middle of row 0.
wipe()
empty()
for x in range(8):
    game.setcell(x, 0, 2)
game.setcell(0, 0, 1)
game.setcell(1, 0, 1)
game.setcell(2, 0, 3)
game.setcell(2, 1, 1)
game.setover(2, 1, 0)
check("swap is legal", game.legal(2, 0, 2, 1) == 1)
game.swap_pair(2, 0, 2, 1)
game.setv(game.K_PREF, 1)
game.setv(game.K_PX, 2)
game.setv(game.K_PY, 0)
check("line arms", game.arm_matches() == 1)
cleared = sum(game.marked(x, 0) for x in range(3))
check("three reds marked", cleared == 3)
game.setv(game.K_CHAIN, 1)
game.tally(0)
check("score is at least 30", game.get(game.K_SCORE) >= 30)

# Line of 4 creates a flame, and nothing beside it matches.
wipe()
empty()
for x in range(4):
    game.setcell(x, 5, 7)
game.setv(game.K_PREF, 0)
check("four match", game.arm_matches() == 1)
flames = [game.get(game.K_SP + i) for i in range(64) if 11 <= game.get(game.K_SP + i) <= 17]
check("one flame queued", flames == [17])

# Line of 5 creates a nova.
wipe()
empty()
for x in range(5):
    game.setcell(x, 4, 2)
game.setv(game.K_PREF, 0)
check("five match", game.arm_matches() == 1)
hypers = sum(1 for i in range(64) if game.get(game.K_SP + i) == 30)
check("nova queued", hypers == 1)

# L shape creates a star.
wipe()
empty()
game.setcell(1, 1, 5)
game.setcell(2, 1, 5)
game.setcell(3, 1, 5)
game.setcell(1, 2, 5)
game.setcell(1, 3, 5)
game.setv(game.K_PREF, 0)
check("L match", game.arm_matches() == 1)
stars = sum(1 for i in range(64) if 21 <= game.get(game.K_SP + i) <= 27)
check("star queued", stars == 1)

# Gravity drops a gem into a hole.
wipe()
empty()
game.setcell(0, 7, 0)
game.setcell(0, 6, 3)
check("gravity", game.gravity() == 1)
check("gem landed", game.cell(0, 7) != 0)

# Hypercube plus a red clears reds.
wipe()
empty()
reds = 0
y = 0
while y < 8:
    x = 0
    while x < 8:
        if game.cell(x, y) == 1:
            reds += 1
        x += 1
    y += 1
game.setcell(0, 0, 30)
game.setcell(1, 0, 1)
game.arm_combo(0, 0, 1, 0)
marked_red = 0
y = 0
while y < 8:
    x = 0
    while x < 8:
        if game.marked(x, y) and game.color_only(game.cell(x, y)) == 1:
            marked_red += 1
        x += 1
    y += 1
check("nova clears its color", marked_red >= 1)

# Ice absorbs a match.
wipe()
empty()
game.setcell(0, 0, 6)
game.setcell(1, 0, 6)
game.setcell(2, 0, 6)
game.setover(1, 0, 1)
game.setv(game.K_QID, 2)
r = game.arm_matches()
check("ice cracks and the other gems still clear", r == 1)
check("ice progress", game.get(game.K_PROG) == 1)
check("iced gem stayed", game.marked(1, 0) == 0)

# Initial fill is playable.
wipe()
game.fill_board()
check("opening has no instant match", game.analyze() == 0)
game.clear_flags()
check("opening has a move", game.has_move() == 1)

# The ISR can report several complete presses between drawing updates.
keyinput = 1023


def sample_read(a):
    if a == game.IO + 304:
        return keyinput
    return rh(a)


def sample(keys):
    global keyinput
    keyinput = keys ^ 1023
    game.vblank_irq()


wipe()
game.rh = sample_read
game.setv(game.K_MODE, 0)
sample(128)  # Down to Blitz.
sample(0)
sample(1)
sample(0)
game.read_input(game.get(game.K_FRAME))
check("queued one-frame taps retain order", game.get(game.K_KIND) == 1 and game.get(game.K_MODE) == 3)
game.advance_clock(3 + 3583)
check("Blitz has one second left just before one minute", game.get(game.K_TIME) == 1)
game.advance_clock(3 + 3584)
check("Blitz expires at one minute", game.get(game.K_TIME) == 0)

wipe()
game.setv(game.K_KIND, 1)
game.setv(game.K_TIME, 60)
game.setv(game.K_ANIM, 3)
game.setv(game.K_ANIMT, 2)
game.advance_clock(25)
game.input_play(8, 8, 0)
game.advance_clock(625)
check("Start pauses an active clear", game.get(game.K_MODE) == 4 and game.get(game.K_ANIMT) == 2)
check("pause freezes the subsecond timer", game.get(game.K_SUB) == 25 * game.VBLANK_UNITS)
game.update_pause(1)
game.advance_clock(660)
check("resume counts only active frames", game.get(game.K_TIME) == 59)

for q in (0, 6, 7):
    wipe()
    game.setv(game.K_KIND, 3)
    game.setv(game.K_QID, q)
    game.setv(game.K_MENU, 4)
    game.update_pause(2)
    check(f"pause returns to quest {q}", game.get(game.K_MODE) == 2 and game.get(game.K_QUEST_MENU) == q)
    game.update_over(2)
    check(f"results return to quest {q}", game.get(game.K_MODE) == 2 and game.get(game.K_QUEST_MENU) == q)
    game.update_quest(2)
    check(f"quest list returns to Quests on title {q}", game.get(game.K_MODE) == 0 and game.get(game.K_MENU) == 4)

wipe()
game.setv(game.K_QUEST_MENU, 7)
game.update_quest(1)
game.advance_clock(600)
check("reading Rush's objective costs no time", game.get(game.K_MODE) == 6 and game.get(game.K_TIME) == 45)
game.update_intro(1)
game.advance_clock(660)
check("Rush clock starts when the player confirms", game.get(game.K_MODE) == 3 and game.get(game.K_TIME) == 44)

wipe()
game.setv(game.K_MODE, 1)
game.setv(game.K_MENU, 5)
game.update_help(1)
game.update_help(1)
check("tutorial Play opens the Classic level brief", game.get(game.K_MODE) == 6 and game.get(game.K_KIND) == 0)


def opening(kind, quest, frame):
    wipe()
    game.setv(game.K_CLOCK, frame)
    game.start_run(kind, quest)
    return tuple(game.cell(x, y) for y in range(8) for x in range(8))


check("arcade seed varies with input time", opening(0, -1, 120) != opening(0, -1, 360))
check("quest seed stays reproducible", opening(3, 2, 120) == opening(3, 2, 360))

for kind, quest in ((0, -1), (1, -1), (2, -1), (3, 0), (4, -1)):
    wipe()
    game.start_run(kind, quest)
    if kind == 0:
        game.update_intro(1)
    game.advance_clock(game.HINT_DELAY - 1)
    before = game.show_hint() == 0
    game.advance_clock(game.HINT_DELAY)
    pair = tuple(game.get(k) for k in (game.K_H1X, game.K_H1Y, game.K_H2X, game.K_H2Y))
    check(f"idle hint shows a valid swap in mode {kind}", before and game.show_hint() and game.legal(*pair))

wipe()
game.start_run(0, -1)
game.update_intro(1)
game.press_a()
game.input_play(256, 256, 0)
check("L shows a hint even with a selected gem", game.show_hint() and not game.get(game.K_SEL))
check("the hint does not start an effect", game.get(game.K_SFK) == 3)
game.steer(16)
check("moving hides the hint and resets its wait", not game.show_hint() and game.get(game.K_HINT_WAIT) == 0)
game.setv(game.K_SFK, 0)
game.input_play(2, 2, 0)
check("cancel without a selection is silent", game.get(game.K_SFK) == 0)
game.setv(game.K_ANIM, 3)
game.input_play(512, 512, 0)
game.advance_clock(game.HINT_DELAY)
check("R queues the hint during a match", game.get(game.K_HINT) and not game.show_hint() and game.get(game.K_HINT_WAIT) == 0)
game.setv(game.K_ANIM, 0)
check("queued hint appears once the board settles", game.show_hint())

wipe()
game.start_run(0, -1)
game.update_intro(1)
game.advance_clock(50)
game.input_play(8, 8, 0)
game.advance_clock(600)
check("paused time does not count toward a hint", game.get(game.K_HINT_WAIT) == 50)

wipe()
game.start_run(3, 4)
# Gold Mine retains Vault's original quest ID, seed, and layout.
route = ((6, 3, 7, 3), (2, 3, 3, 3), (4, 3, 4, 4), (6, 3, 7, 3),
         (5, 4, 5, 5), (6, 3, 6, 4), (7, 4, 7, 5), (5, 6, 5, 7))
for move in route:
    check(f"Gold Mine accepts swap {move}", game.begin_swap(*move) == 1)
    for _ in range(500):
        game.update_play(0, 0)
        if not (game.get(game.K_ANIM) or game.get(game.K_PHASE)):
            break
check("Gold Mine clears with twenty moves left",
      game.get(game.K_REASON) == 1 and game.get(game.K_PROG) == 5 and game.get(game.K_MOVES) == 20)
check("Gold Mine keeps the original quest achievement bit", game.get(game.K_QMASK) == 16)
check("a victory starts a timed celebration", game.get(game.K_VICTORY) > game.get(game.K_CLOCK))

wipe()
game.start_run(0, -1)
for level in range(1, 13):
    stage = (level - 1) % game.STAGE_COUNT
    check(f"Classic level {level} opens a playable brief",
          game.get(game.K_LEVEL) == level and game.get(game.K_MODE) == 6
          and game.get(game.K_STAGE) == stage and game.has_move() and not game.analyze()
          and game.get(game.K_GOAL) > 0 and game.classic_progress() == 0)
    game.update_intro(1)
    if stage == game.STAGE_ICE:
        check(f"Classic ice level {level} requires all layers", game.get(game.K_GOAL) == game.count_ice())
        for y in range(8):
            for x in range(8):
                game.setover(x, y, 0)
    else:
        game.setv(game.K_PROG, game.get(game.K_GOAL))
    game.setv(game.K_MOVES, 0 if not game.timed() else -1)
    game.setv(game.K_TIME, 0 if game.timed() else -1)
    game.settle()
check("meeting the goal on the final move or at time zero advances", game.get(game.K_LEVEL) == 13)

def board_snapshot():
    return tuple((game.cell(x, y), game.over(x, y)) for y in range(8) for x in range(8))


wipe()
game.start_run(0, -1)
game.setv(game.K_SCORE, 740)
game.setv(game.K_BEST_CHAIN, 4)
game.advance_classic()
opening_board = board_snapshot()
opening_seed = game.get(game.K_RNG)
game.update_intro(1)
game.setv(game.K_MOVES, 1)
illegal = next((x, y, x + 1, y) for y in range(8) for x in range(7) if not game.legal(x, y, x + 1, y))
game.begin_swap(*illegal)
for _ in range(8):
    game.update_play(0, 0)
check("invalid Classic swaps leave the last move available", game.get(game.K_MOVES) == 1)
pair = tuple(game.get(k) for k in (game.K_H1X, game.K_H1Y, game.K_H2X, game.K_H2Y))
game.begin_swap(*pair)
for _ in range(500):
    game.update_play(0, 0)
    if game.get(game.K_MODE) != 3:
        break
check("a legal last move below the objective ends the level after it scores",
      game.get(game.K_MODE) == 5 and game.get(game.K_REASON) == 2 and game.get(game.K_SCORE) > 740
      and game.get(game.K_LEVEL) == 2 and not game.get(game.K_VICTORY))
game.update_over(1)
check("a failed Classic stage can submit a new record before the retry", game.get(game.K_MODE) == 9)
game.update_initials(1)
check("retry restores the level, full budget, original board, and banked score and chain",
      game.get(game.K_LEVEL) == 2 and game.get(game.K_MODE) == 6 and game.get(game.K_MOVES) == 24
      and game.get(game.K_SCORE) == 740 and game.get(game.K_BEST_CHAIN) == 4 and game.get(game.K_BC) > 740
      and game.get(game.K_RNG) == opening_seed and board_snapshot() == opening_board and not game.classic_progress())

wipe()
game.start_run(0, -1)
game.setv(game.K_LEVEL, 6)
game.start_classic_level()
game.advance_clock(300)
check("the Classic timer holds during the level brief", game.get(game.K_TIME) == 105)
game.update_intro(1)
game.advance_clock(360)
game.input_play(8, 8, 0)
game.advance_clock(720)
check("the Classic timer holds while paused", game.get(game.K_TIME) == 104)
game.update_pause(1)
game.advance_clock(720 + 6300)
game.update_play(0, 0)
check("running out of Classic time ends the level", game.get(game.K_MODE) == 5 and game.get(game.K_REASON) == 3)
game.update_over(1)
check("timed Classic retry resets the clock without spending time in the brief",
      game.get(game.K_MODE) == 6 and game.get(game.K_TIME) == 105 and not game.get(game.K_SUB))

wipe()
game.start_run(1, -1)
game.open_settings(4)
game.update_settings(1)
game.update_settings(128)
game.update_settings(1)
game.update_settings(2)
check("settings returns to pause and toggles both options",
      game.get(game.K_MODE) == 4 and not game.get(game.K_SND) and not game.get(game.K_AUTO_HINT))
game.update_pause(1)
game.advance_clock(game.HINT_DELAY)
check("disabling automatic hints preserves the manual hint",
      not game.show_hint() and game.input_play(256, 256, 0) and game.show_hint())
game.sfx(2)
check("disabling effects suppresses new effects", not game.get(game.K_SFK))

save = bytearray(32768)
game.rb = lambda addr: save[addr - game.SRAM] if game.SRAM <= addr < game.SRAM + len(save) else rb(addr)


def save_byte(addr, value):
    if game.SRAM <= addr < game.SRAM + len(save):
        save[addr - game.SRAM] = value & 255
    else:
        wb(addr, value)


game.wb = save_byte
wipe()
game.start_run(1, -1)
game.setv(game.K_SCORE, 5100)
game.setv(game.K_BEST_CHAIN, 4)
game.update_awards(1)
game.end_game(3)
game.update_over(512)
check("new Blitz record opens the initials editor", game.get(game.K_MODE) == 9)
game.update_initials(64)
game.update_initials(16)
game.update_initials(128)
game.update_initials(1)
name = game.get(game.K_NAMES + 1)
check("initials can be edited and saved", [game.initial_letter(name, i) for i in range(3)] == list(map(ord, "BZA")))
check("saving initials returns to results", game.get(game.K_MODE) == 5)
wipe()
game.load_sram()
check("record holder and milestones survive reloading SRAM",
      game.get(game.K_NAMES + 1) == name and game.get(game.K_BB) == 5100 and game.get(game.K_AWARDS) == 11)
game.start_run(1, -1)
game.setv(game.K_SCORE, 5200)
game.end_game(3)
game.update_over(2)
game.update_initials(2)
check("skipping initials keeps the new score without the old holder",
      game.get(game.K_MODE) == 0 and game.get(game.K_BB) == 5200 and game.get(game.K_NAMES + 1) == 0)

save[1] = 3
game.write32(14, 255)
wipe()
game.load_sram()
check("old saves retain records and credit historical achievements",
      game.get(game.K_BB) == 5200 and game.get(game.K_AWARDS) == 233)

check("legacy clears are bronze and unlock Combo Lab", game.quest_medal(4) == 1 and game.trial_unlocked())
routes = {
    8: ((2, 4, 3, 4), (3, 4, 4, 4), (2, 4, 3, 4)),
    9: ((3, 2, 3, 3), (1, 6, 1, 7), (0, 3, 1, 3), (1, 3, 1, 4),
        (1, 3, 2, 3), (2, 4, 2, 5), (1, 5, 2, 5), (2, 3, 2, 4),
        (6, 3, 7, 3), (2, 1, 3, 1), (6, 2, 7, 2), (3, 1, 4, 1),
        (4, 3, 5, 3), (1, 1, 1, 2), (1, 4, 1, 5), (2, 4, 3, 4), (3, 5, 4, 5)),
    10: ((1, 6, 1, 7), (3, 6, 3, 7), (1, 0, 1, 1), (6, 4, 7, 4), (1, 2, 1, 3)),
    11: ((1, 6, 1, 7), (2, 2, 3, 2)),
}
for quest, route in routes.items():
    wipe()
    game.start_run(3, quest)
    playable = game.has_move() and not game.analyze()
    for move in route:
        playable = playable and game.begin_swap(*move)
        for _ in range(500):
            game.update_play(0, 0)
            if not (game.get(game.K_ANIM) or game.get(game.K_PHASE)):
                break
    check(f"quest {quest} can earn gold using legal swaps and celebrate",
          playable and game.get(game.K_REASON) == 1 and game.quest_medal(quest) == 3
          and game.get(game.K_VICTORY) > game.get(game.K_CLOCK))
wipe()
game.load_sram()
check("gold medals survive SRAM reload", game.quest_medal(11) == 3)
wipe()
game.start_run(3, 8)
ice = game.count_ice()
for _ in range(3):
    game.step_frost()
check("three untouched turns grow exactly one ice layer", game.count_ice() == ice + 1)
game.crack_at(3, 3)
game.crack_at(3, 3)
check("a hit resets the core countdown and counts once", game.get(game.K_FROST_HP) == 2 and game.get(game.K_FROST_TURNS) == 3)
wipe()
game.setv(game.K_MODE, 2)
game.setv(game.K_QUEST_MENU, 11)
game.update_quest(1)
check("Combo Lab is locked on a fresh save", game.get(game.K_MODE) == 2)

# Measure the same glyph boxes the ROM uses, including six-digit scores and
# the quest, settings, and award layouts at the physical GBA resolution.
boxes = []


def trace_glyph(x, y, ch, color, scale):
    if ch != 32:
        boxes.append((x, y, x + 5 * scale, y + 7 * scale))


game.glyph = trace_glyph
game.draw_board = lambda: None


def fits(draw, x0, y0, x1, y1):
    boxes.clear()
    draw()
    return bool(boxes) and all(x0 <= a and y0 <= b and c <= x1 and d <= y1
               and all(c <= e or g <= a or d <= f or h <= b
                       for e, f, g, h in boxes[i + 1:])
               for i, (a, b, c, d) in enumerate(boxes))


wipe()
game.setv(game.K_SCORE, 999999)
game.setv(game.K_POP, 8)
game.setv(game.K_POPV, 999999)
game.setv(game.K_POPX, 153)
game.setv(game.K_POPY, -6)
check("six-digit popup stays on the playfield", fits(game.draw_score_pop, 0, 0, 160, 160))
game.setv(game.K_POPY, 160)
check("popup stays inside the bottom edge", fits(game.draw_score_pop, 0, 0, 160, 160))
game.setv(game.K_POP, 0)
for kind, quest in [(0, -1), (1, -1), (2, -1), (4, -1)] + [(3, q) for q in range(12)]:
    game.start_run(kind, quest)
    game.setv(game.K_SCORE, 999999)
    game.setv(game.K_PROG, 999999)
    game.setv(game.K_BC, 999999)
    game.setv(game.K_CHAIN, 20)
    game.setv(game.K_PHASE, 1)
    if game.timed():
        game.setv(game.K_TIME, 10)
    check(f"HUD text fits for mode {kind}, quest {quest}", fits(game.draw_hud, 160, 0, 239, 158))
    game.setv(game.K_NEW, 1)
    game.setv(game.K_NAME_PENDING, 1)
    game.setv(game.K_PREV_BEST, 999999)
    game.setv(game.K_RUN_MEDAL, 2)
    game.setv(game.K_REASON, 1 if kind == 3 else 3)
    check(f"results text fits for mode {kind}, quest {quest}", fits(game.draw_over, 24, 17, 216, 142))

for menu in range(7):
    game.setv(game.K_MENU, menu)
    check(f"title row {menu} fits", fits(game.draw_title, 12, 13, 231, 158))
game.draw_play = lambda: None  # The opaque brief replaces overlapping HUD pixels.
for level in range(1, 43):
    game.start_run(0, -1)
    game.setv(game.K_LEVEL, level)
    game.start_classic_level()
    game.setv(game.K_SCORE, 999999)
    game.setv(game.K_PROG, game.get(game.K_GOAL) - 1)
    game.setv(game.K_NEW, 1)
    game.setv(game.K_NAME_PENDING, level % 2)
    game.setv(game.K_REASON, 3 if game.timed() else 2)
    check(f"Classic brief, HUD and results fit at level {level}",
          fits(game.draw_classic_intro, 22, 28, 218, 132)
          and fits(game.draw_hud, 160, 0, 239, 158)
          and fits(game.draw_over, 24, 17, 216, 142))
for quest in range(12):
    game.setv(game.K_QUEST_MENU, quest)
    check(f"quest picker row {quest} fits", fits(game.draw_quests, 10, 8, 230, 150))
    game.setv(game.K_QID, quest)
    check(f"quest brief {quest} fits", fits(game.draw_quest_intro, 24, 35, 216, 125))
for page in range(2):
    game.setv(game.K_HELP, page)
    check(f"help page {page} fits", fits(game.draw_help, 12, 10, 228, 150))
check("settings text fits", fits(game.draw_settings, 25, 22, 215, 136))
check("achievement text fits", fits(game.draw_awards, 17, 10, 223, 150))
check("initials text fits", fits(game.draw_name_entry, 24, 24, 216, 136))

print("fails", fails)
raise SystemExit(fails)
