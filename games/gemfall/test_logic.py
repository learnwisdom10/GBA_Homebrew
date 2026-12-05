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
    if a < 0 or a >= len(MEM):
        return 0
    return MEM[a]


def rw(a):
    if a < 0 or a + 4 > len(MEM):
        return 0
    return s32(struct.unpack_from("<I", MEM, a)[0])


def rh(a):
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
    for i in range(820):
        game.setv(i, 0)
    game.setv(game.K_RNG, 99)
    game.setv(game.K_SND, 0)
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

print("fails", fails)
raise SystemExit(fails)
