"""Original Gemfall art: jewel sprites, cabinet backgrounds, font, and score."""
import math, struct
from PIL import Image, ImageDraw

# GBA palette indices. Board cells use 2 so gem corners can key against the well.
PALETTE = [
    "000000", "120810", "241428", "3a2048", "6e4a78", "ffe7b8", "b79cc4", "ffffff",
    "7dffa8", "ff5b6a", "ffd24a", "e4263a", "ff8b98", "8c1020", "f08818", "ffd27a",
    "8a4c08", "1ea84a", "8dffb0", "0c5c28", "2f6dff", "a9c4ff", "16348f", "b44dff",
    "e4b6ff", "64148f", "d5d8ea", "f4f6ff", "8d93ad", "e6c83a", "fff3a8", "8a7010",
    "ff7a18", "ffe14a", "fff6c8", "5ce8ff", "ff4fd8", "d7f6ff", "8fd4ff", "ff5fa8",
    "ffe0f2", "6a6270", "3a3442", "b1a8b8", "2a1834", "14c88a", "102018", "ffd0a8",
    "0b0916", "151327", "232039", "383151", "5c517a", "957044", "ffe09a", "1b493f",
    "cec4e4", "2b1c34", "2c2745", "32294d", "40315c",
]

LABELS = [
    "GEMFALL", "CLASSIC", "BLITZ", "ZEN", "QUESTS", "HOW TO PLAY", "MATCH 3",
    "SWAP GEMS TO MATCH 3", "4 IN A LINE MAKES A FLAME", "FLAME BLASTS A 3X3",
    "5 IN A LINE MAKES A NOVA", "NOVA CLEARS A COLOR", "L OR T MAKES A STAR",
    "STAR CLEARS ROW + COLUMN", "COMBINE TWO SPECIALS", "FLAME + FLAME BIG BURST",
    "STAR + STAR WIDE CROSS", "NOVA + NOVA FULL CLEAR", "A SELECT  DIR SWAPS  B BACK",
    "START PAUSES THE GAME", "SELECT MUTES MUSIC", "SCORE", "LEVEL", "BEST",
    "TIME", "MOVES", "MULTI", "CHAIN", "PAUSED", "RESUME", "QUIT", "YOU WIN",
    "TIME UP", "NO MOVES", "GOAL", "A RETRY  B MENU", "MUSIC ON", "MUSIC OFF",
    "SPARK", "RUBIES", "FROST", "WINGS", "GOLD MINE", "PYRE", "CROSS", "RUSH",
    "1000 PTS IN 22 MOVES", "MATCH 18 RED GEMS", "BREAK ALL THE ICE",
    "FREE 5 BUTTERFLIES", "MATCH 5 GOLD GEMS", "CREATE 2 FLAMES",
    "CREATE ONE STAR", "1200 PTS IN 45 SEC", "CLEARED", "FAILED",
    "ESCAPED", "OUT OF MOVES", "NEW BEST", "ONE MINUTE RUSH", "ENDLESS RELAX",
    "BEAT LEVEL GOALS", "SELECT A TRIAL", "A NEXT", "A PLAY", "GO", "BACK",
    "HINT", "SHUFFLE", "X", "LV", "ICE", "GOLD", "SAVED", "MADE", "HOMEBREW",
    "SPECIALS CAN COMBINE", "PAUSED", "TOGGLE",
    "FRENZY", "EVERY MATCH POPS",
    "D-PAD SWAP", "B CANCEL", "RED GEMS", "FLAMES", "STARS",
    "RISE AFTER A VALID SWAP", "MATCH THEM BEFORE THEY FLY",
    "MATCH BESIDE ROCKS", "THEN MATCH THE GOLD", "MATCH GEMS ON ICE",
    "L/R HINT", "L/R SHOWS A HINT", "SWAP THESE",
    "SETTINGS", "EFFECTS", "AUTO HINTS", "ON", "OFF", "PREV BEST",
    "LONGEST CHAIN", "ICE REMAINING", "ICE ON BOARD", "R SETTINGS",
    "ACHIEVEMENTS", "R AWARDS",
    "MAKE A MATCH", "REACH A CHAIN OF 4", "REACH CLASSIC LEVEL 5",
    "SCORE 5000 IN BLITZ", "SCORE 10000 IN FRENZY", "CLEAR YOUR FIRST QUEST",
    "CLEAR GOLD MINE", "CLEAR ALL 8 ORIGINAL QUESTS", "AWARD EARNED",
    "ENTER INITIALS", "UP/DOWN A-Z   LEFT/RIGHT SLOT", "A SAVE", "B SKIP", "L INITIALS",
    "FROST CORE", "RELIC RUN", "FROZEN ORE", "COMBO LAB",
    "BREAK CORE AND CLEAR ICE", "DROP RELIC TO THE EXIT", "CLEAR ICE AND MATCH 2 GOLD", "COMBINE TWO SPECIALS",
    "MATCH BESIDE CORE TO HIT IT", "CLEAR THE TILES BELOW IT", "MATCH BESIDE ROCKS FOR GOLD", "SET UP A FLAME AND STAR SWAP",
    "CLEAR 3 QUESTS TO UNLOCK", "BRONZE", "SILVER", "GOLD",
    "SILVER", "GOLD", "MOVES LEFT", "SEC LEFT", "MOVES MAX", "GOLD EARNED",
    "RELIC", "CORE HITS", "COMBOS", "CHAIN MIN", "CORE SPREADS ICE IN 3 MOVES",
    "MATCH 3 ARCADE", "RECORD", "RULES AND COMBOS", "SOUND AND HINTS",
    "MENU", "RETRY", "QUEST CLEARED", "PERSONAL BEST", "EFFECTS OFF", "SAVE", "SKIP",
    "NEXT", "PLAY",
    "OPENING", "COLOR RUSH", "ICE CAVERN", "FORGE", "GOLD SEAM", "CASCADE DASH",
    "BUILD SCORE WITH BIG MATCHES", "MATCH THE TARGET GEM COLOR",
    "MATCH OR BLAST EVERY ICE TILE", "MAKE FLAMES STARS OR NOVAS",
    "CRACK ORE THEN MATCH THE GOLD", "MAKE CHAINS OF 2 OR MORE",
    "RED GEMS", "ORANGE GEMS", "GREEN GEMS", "BLUE GEMS", "PURPLE GEMS", "WHITE GEMS", "YELLOW GEMS",
    "POINTS", "SPECIALS", "CASCADES", "SECONDS", "RETRY LEVEL",
]

# Sparse pulse bass on its own hardware channel.
BASS = [
    48, 0, 0, 0, 0, 0, 0, 0,
    43, 0, 0, 0, 0, 0, 0, 0,
    48, 0, 0, 0, 0, 0, 0, 0,
    41, 0, 0, 0, 0, 0, 0, 0,
    48, 0, 0, 0, 0, 0, 0, 0,
    43, 0, 0, 0, 0, 0, 0, 0,
    48, 0, 0, 0, 0, 0, 0, 0,
    41, 0, 0, 0, 0, 0, 0, 0,
]


def rgb555(h):
    r = int(h[0:2], 16) >> 3
    g = int(h[2:4], 16) >> 3
    b = int(h[4:6], 16) >> 3
    return r | (g << 5) | (b << 10)


def blank():
    return Image.new("L", (16, 16), 2)


def fit(im):
    src = im.load()
    out = Image.new("L", (20, 20), 0)
    dst = out.load()
    y = 0
    while y < 20:
        sy = (y * 16) // 20
        x = 0
        while x < 20:
            dst[x, y] = src[(x * 16) // 20, sy]
            x += 1
        y += 1
    return out


def diamond(fill, lite, dark):
    im = blank()
    d = ImageDraw.Draw(im)
    d.polygon([(8, 1), (14, 8), (8, 14), (2, 8)], fill=dark)
    d.polygon([(8, 3), (12, 8), (8, 13), (4, 8)], fill=fill)
    d.polygon([(8, 3), (11, 7), (8, 8), (5, 7)], fill=lite)
    d.point((6, 6), fill=7)
    return im


def hexagon(fill, lite, dark):
    im = blank()
    d = ImageDraw.Draw(im)
    d.polygon([(4, 2), (11, 2), (14, 8), (11, 13), (4, 13), (1, 8)], fill=dark)
    d.polygon([(5, 3), (10, 3), (12, 8), (10, 12), (5, 12), (3, 8)], fill=fill)
    d.polygon([(5, 3), (10, 3), (8, 8), (4, 7)], fill=lite)
    d.point((6, 5), fill=7)
    return im


def emerald(fill, lite, dark):
    im = blank()
    d = ImageDraw.Draw(im)
    d.polygon([(5, 1), (10, 1), (14, 5), (14, 10), (10, 14), (5, 14), (1, 10), (1, 5)], fill=dark)
    d.polygon([(5, 3), (10, 3), (12, 6), (12, 9), (10, 12), (5, 12), (3, 9), (3, 6)], fill=fill)
    d.polygon([(5, 3), (10, 3), (9, 6), (6, 6)], fill=lite)
    d.line((5, 6, 10, 6), fill=lite)
    d.point((6, 5), fill=7)
    return im


def square_cut(fill, lite, dark):
    im = blank()
    d = ImageDraw.Draw(im)
    d.rectangle((2, 2, 13, 13), fill=dark)
    d.rectangle((4, 4, 11, 11), fill=fill)
    d.polygon([(4, 4), (11, 4), (8, 8)], fill=lite)
    d.line((4, 4, 11, 11), fill=dark)
    d.line((11, 4, 4, 11), fill=dark)
    d.point((6, 5), fill=7)
    return im


def teardrop(fill, lite, dark):
    im = blank()
    d = ImageDraw.Draw(im)
    d.polygon([(8, 1), (12, 6), (12, 10), (8, 14), (3, 10), (3, 6)], fill=dark)
    d.polygon([(8, 3), (11, 7), (11, 10), (8, 13), (5, 10), (5, 7)], fill=fill)
    d.polygon([(8, 3), (10, 6), (8, 8), (6, 6)], fill=lite)
    d.point((7, 5), fill=7)
    return im


def pearl(fill, lite, dark):
    im = blank()
    d = ImageDraw.Draw(im)
    d.ellipse((2, 2, 13, 13), fill=dark)
    d.ellipse((4, 4, 11, 11), fill=fill)
    d.ellipse((5, 4, 9, 8), fill=lite)
    d.point((6, 5), fill=7)
    return im


def kite(fill, lite, dark):
    im = blank()
    d = ImageDraw.Draw(im)
    d.polygon([(8, 1), (13, 6), (8, 14), (2, 6)], fill=dark)
    d.polygon([(8, 3), (11, 6), (8, 12), (4, 6)], fill=fill)
    d.polygon([(8, 3), (10, 6), (8, 7), (5, 6)], fill=lite)
    d.line((8, 3, 8, 12), fill=dark)
    d.point((7, 5), fill=7)
    return im


SHAPES = [diamond, hexagon, emerald, square_cut, teardrop, pearl, kite]
# Base, light, dark palette index per gem color 1..7.
TONES = [
    (11, 12, 13), (14, 15, 16), (17, 18, 19), (20, 21, 22),
    (23, 24, 25), (26, 27, 28), (29, 30, 31),
]


def add_flame(im):
    d = ImageDraw.Draw(im)
    d.polygon([(11, 1), (14, 5), (12, 5), (15, 9), (10, 9), (12, 6), (9, 5)], fill=32)
    d.point((12, 3), fill=33)
    d.point((13, 7), fill=34)
    return im


def add_star(im):
    d = ImageDraw.Draw(im)
    d.polygon([(8, 1), (9, 4), (13, 4), (10, 6), (11, 10), (8, 8), (5, 10), (6, 6), (3, 4), (7, 4)], fill=33)
    d.point((8, 5), fill=7)
    return im


def hypercube():
    im = blank()
    d = ImageDraw.Draw(im)
    d.polygon([(4, 4), (11, 4), (13, 6), (13, 12), (6, 12), (4, 10)], fill=36)
    d.polygon([(3, 5), (10, 5), (10, 11), (3, 11)], fill=35)
    d.polygon([(5, 3), (12, 3), (12, 9), (10, 11), (10, 5), (5, 5)], fill=34)
    d.rectangle((6, 6, 8, 8), fill=7)
    d.point((7, 4), fill=33)
    return im


def rock():
    im = blank()
    d = ImageDraw.Draw(im)
    d.polygon([(2, 6), (5, 2), (11, 3), (14, 7), (12, 13), (4, 14), (1, 9)], fill=42)
    d.polygon([(4, 6), (8, 4), (12, 7), (10, 11), (5, 11)], fill=43)
    d.point((6, 7), fill=7)
    d.point((10, 8), fill=7)
    d.line((4, 9, 11, 8), fill=42)
    return im


def gold_token():
    im = blank()
    d = ImageDraw.Draw(im)
    d.ellipse((2, 2, 13, 13), fill=31)
    d.ellipse((4, 4, 11, 11), fill=10)
    d.polygon([(8, 3), (9, 7), (13, 8), (9, 9), (8, 13), (7, 9), (3, 8), (7, 7)], fill=30)
    d.point((8, 8), fill=7)
    return im


def ice(thick):
    im = Image.new("L", (16, 16), 0)
    d = ImageDraw.Draw(im)
    c = 38 if thick else 37
    d.rectangle((0, 0, 15, 15), outline=c)
    d.rectangle((1, 1, 14, 14), outline=38 if thick else 37)
    d.line((2, 4, 13, 8), fill=c)
    d.line((3, 12, 12, 3), fill=38)
    if thick:
        d.line((1, 8, 14, 6), fill=7)
    return im


def butterfly():
    im = Image.new("L", (16, 16), 0)
    d = ImageDraw.Draw(im)
    d.polygon([(7, 7), (2, 3), (1, 7), (4, 8)], fill=39)
    d.polygon([(8, 7), (13, 3), (14, 7), (11, 8)], fill=39)
    d.polygon([(7, 8), (3, 12), (2, 9), (5, 8)], fill=36)
    d.polygon([(8, 8), (12, 12), (13, 9), (10, 8)], fill=36)
    d.line((8, 4, 8, 13), fill=40)
    d.point((8, 3), fill=7)
    return im


def build_gems():
    frames = []
    for i, shape in enumerate(SHAPES):
        fill, lite, dark = TONES[i]
        frames.append(shape(fill, lite, dark))
    for i, shape in enumerate(SHAPES):
        fill, lite, dark = TONES[i]
        frames.append(add_flame(shape(fill, lite, dark)))
    for i, shape in enumerate(SHAPES):
        fill, lite, dark = TONES[i]
        frames.append(add_star(shape(fill, lite, dark)))
    frames.append(hypercube())
    frames.append(rock())
    frames.append(gold_token())
    frames.append(ice(False))
    frames.append(ice(True))
    frames.append(butterfly())
    frames = [fit(im) for im in frames]
    blob = b"".join(im.tobytes() for im in frames)
    if len(frames) != 27 or len(blob) != 27 * 400:
        raise SystemExit("gem sheet")
    return blob, frames


def make_title():
    im = Image.new("L", (240, 160), 48)
    d = ImageDraw.Draw(im)
    bands = (48, 49, 50, 58, 59, 60, 59, 58, 50, 49)
    for row, color in enumerate(bands):
        start = row * 6
        d.rectangle((1, start, 238, start + 5), fill=color)
    for x, y in ((12, 13), (28, 47), (42, 10), (63, 14), (179, 13), (212, 49), (228, 15)):
        d.line((x - 1, y, x + 1, y), fill=52)
        d.point((x, y - 1), fill=53)
    d.rectangle((1, 1, 238, 158), outline=52)
    d.rectangle((11, 62, 109, 145), fill=50, outline=52)
    d.rectangle((114, 62, 229, 145), fill=50, outline=52)
    d.line((11, 62, 109, 62), fill=53)
    d.line((114, 62, 229, 62), fill=53)
    return im
def make_board():
    im = Image.new("L", (240, 160), 2)
    d = ImageDraw.Draw(im)
    d.rectangle((160, 0, 239, 159), fill=49)
    d.line((160, 0, 160, 159), fill=53)
    d.line((239, 0, 239, 159), fill=52)
    d.rectangle((161, 0, 238, 22), fill=58)
    d.line((164, 3, 235, 3), fill=53)
    d.line((165, 56, 234, 56), fill=52)
    d.line((165, 122, 234, 122), fill=52)
    d.rectangle((164, 138, 235, 156), fill=58)
    return im


def grid_gems(frames):
    strips = []
    for frame in frames:
        tile = frame.copy()
        d = ImageDraw.Draw(tile)
        d.line((19, 0, 19, 19), fill=57)
        d.line((0, 19, 19, 19), fill=57)
        strips.append(tile.tobytes())
    return b"".join(strips)
def reg(n):
    if not n:
        return 0
    return round(2048 - 131072 / (440 * 2 ** ((n - 69) / 12.0))) & 0x7FF


def env(vol, duty, step, length):
    return length | (duty << 6) | (step << 8) | (vol << 12)


def sfx_blob():
    blip = env(4, 2, 1, 44)
    tap = env(3, 1, 1, 48)
    click = env(2, 1, 1, 54)
    # Each effect reaches zero volume before its length timer stops it.
    seqs = [
        [(58, click), (0, 0), (0, 0), (0, 0)],
        [(64, blip), (67, blip), (0, 0), (0, 0)],
        [(62, tap), (0, 0), (0, 0), (0, 0)],
        [(55, blip), (59, blip), (0, 0), (0, 0)],
        [(48, tap), (0, 0), (0, 0), (0, 0)],
        [(62, blip), (55, tap), (0, 0), (0, 0)],
        [(60, blip), (65, blip), (0, 0), (0, 0)],
        [(50, blip), (0, 0), (0, 0), (0, 0)],
        [(64, blip), (67, tap), (0, 0), (0, 0)],
        [(60, blip), (67, blip), (0, 0), (0, 0)],
        [(60, blip), (67, blip), (0, 0), (0, 0)],
        [(45, tap), (0, 0), (0, 0), (0, 0)],
        [(64, tap), (0, 0), (0, 0), (0, 0)],
        [(50, tap), (55, tap), (0, 0), (0, 0)],
        [(50, tap), (0, 0), (0, 0), (0, 0)],
        [(57, tap), (0, 0), (0, 0), (0, 0)],
    ]
    raw = bytearray()
    for seq in seqs:
        if len(seq) != 4:
            raise SystemExit("sfx steps")
        for note, tone in seq:
            raw.extend(struct.pack("<HH", reg(note), tone))
    return bytes(raw)


# Rows authored with the same seven gem colors as the main board.
# Overlay legend: i=ice, I=two layers, r=rock, g=gold rock,
# v=relic, c=frost core. Combo Lab also pre-places specials.
QUEST_BOARDS = (
    (
        ("31352324", "36163131", "77332535", "53372454",
         "47235725", "74514355", "13141532", "71275217"),
        ("........", "........", "..i.I...", "...c....",
         "..i.i...", "........", "........", "........"),
        (),
    ),
    (
        ("31352324", "36163131", "77332535", "53372454",
         "47235725", "74514355", "13141532", "71275217"),
        ("........", "...v....", "........", "........",
         "..rrr...", "........", "...r....", "........"),
        (),
    ),
    (
        ("31352324", "36163131", "77332535", "53372454",
         "47235725", "74514355", "13141532", "71275217"),
        ("........", "..i.....", "....i...", "........",
         "........", "...ggg..", "...rrr..", "........"),
        (),
    ),
    (
        ("31352324", "36163131", "77332535", "53372454",
         "47235725", "74514355", "13141532", "71275217"),
        ("........", "........", "........", "........",
         "........", "........", "........", "........"),
        ((2, 0, 13), (3, 1, 26)),
    ),
)


def quest_boards():
    overlays = {".": 0, "i": 1, "I": 2, "r": 4, "g": 5, "v": 6, "c": 7}
    data = bytearray()
    for rows, layers, specials in QUEST_BOARDS:
        assert len(rows) == len(layers) == 8
        powers = {(x, y): value for x, y, value in specials}
        for y, (row, layer) in enumerate(zip(rows, layers)):
            assert len(row) == len(layer) == 8
            for x, (gem, overlay) in enumerate(zip(row, layer)):
                data.extend((powers.get((x, y), int(gem)), overlays[overlay]))
    return data


CLASSIC_LEVELS = (
    (850, 24, 10),  # Points
    (10, 24, 12),   # Gems of one color
    (0, 28, 38),    # All ice layers in the layout
    (2, 24, 33),    # Specials created
    (2, 26, 30),    # Gold collected
    (3, 105, 8),    # Cascades, with a time limit in seconds
)

# Coordinates are row-major. A later lap changes both the pattern and its reflection.
CLASSIC_LAYOUTS = (
    ((18, "i"), (19, "i"), (20, "i"), (27, "i"), (35, "i")),
    ((9, "i"), (14, "i"), (26, "i"), (29, "I"), (49, "i"), (54, "i")),
    ((17, "i"), (21, "I"), (28, "i"), (35, "i"), (42, "I"), (46, "i")),
    ((56, "r"), (57, "g"), (58, "g"), (59, "r"), (60, "g"), (61, "r"), (62, "g"), (63, "r")),
    ((48, "r"), (55, "r"), (57, "g"), (58, "r"), (59, "g"), (60, "r"), (61, "g"), (62, "g")),
    ((49, "r"), (54, "r"), (56, "g"), (57, "g"), (59, "r"), (60, "g"), (62, "g"), (63, "r")),
)


def classic_levels():
    data = bytearray()
    for goal, limit, accent in CLASSIC_LEVELS:
        data.extend(struct.pack("<HBB", goal, limit, accent))
    overlays = {"i": 1, "I": 2, "r": 4, "g": 5}
    for layout in CLASSIC_LAYOUTS:
        cells = bytearray(64)
        for cell, overlay in layout:
            cells[cell] = overlays[overlay]
        data.extend(cells)
    assert len(data) <= 0x600
    return data


def assets():
    b = bytearray()

    def put(offset, data):
        if offset + len(data) > len(b):
            b.extend(b"\x00" * (offset + len(data) - len(b)))
        b[offset:offset + len(data)] = data

    pals = b"".join(struct.pack("<H", rgb555(c)) for c in PALETTE)
    pals = pals + b"\x00" * (512 - len(pals))
    put(0, pals)
    patterns = [
        "0E11111F111111", "1E11111E11111E", "0F10101010100F", "1E11111111111E",
        "1F10101E10101F", "1F10101E101010", "0F10101711110F", "1111111F111111",
        "0E04040404040E", "0702020212120C", "11121418141211", "1010101010101F",
        "111B1515111111", "11191915131311", "0E11111111110E", "1E11111E101010",
        "0E11111115120D", "1E11111E141211", "0F10100E01011E", "1F040404040404",
        "1111111111110E", "111111110A0A04", "11111115151B11", "11110A040A1111",
        "11110A04040404", "1F01020408101F",
    ]
    digits = [
        "0E11131519110E", "040C040404040E", "0E11010204081F", "1E01010E01011E",
        "02060A121F0202", "1F10101E01011E", "0E10101E11110E", "1F010204080808",
        "0E11110E11110E", "0E11110F01010E",
    ]
    glyphs = list(zip("ABCDEFGHIJKLMNOPQRSTUVWXYZ", patterns)) + list(zip("0123456789", digits))
    glyphs += [("/", "01020204080810"), ("+", "0004041F040400"), ("-", "00001F00000000"), (":", "00040000040000")]
    for ch, pat in glyphs:
        put(0x200 + ord(ch) * 8, bytes.fromhex(pat))
    allowed = set("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 /+-")
    if 0x1B600 + len(LABELS) * 32 > 0x1D000:
        raise SystemExit("labels overlap the grid sprites")
    for i, s in enumerate(LABELS):
        if len(s) > 31 or any(ch not in allowed for ch in s):
            raise SystemExit("bad label %d %r" % (i, s))
        put(0x1B600 + i * 32, s.encode() + b"\0")
    if len(BASS) != 64:
        raise SystemExit("music")
    music = bytearray()
    for note in BASS:
        music.extend(struct.pack("<H", reg(note)))
    put(0x3500, music)
    put(0x3600, sfx_blob())
    put(0x3800, quest_boards())
    put(0x3A00, classic_levels())
    blob, frames = build_gems()
    put(0x4000, blob)
    put(0x8000, make_title().tobytes())
    put(0x12000, make_board().tobytes())
    put(0x1D000, grid_gems(frames))
    return b


if __name__ == "__main__":
    data = assets()
    print("assets", len(data), "labels", len(LABELS))
    for i, s in enumerate(LABELS):
        print(i, s)
