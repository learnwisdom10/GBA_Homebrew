//! Isometric 4bpp board. Shared world palette, starfield void, faceted land.

use agb::display::{
    object::{DynamicSprite16, Object, PaletteVram, Size, SpriteVram},
    tiled::{DynamicTile16, RegularBackground, RegularBackgroundSize, TileEffect, TileFormat},
    GraphicsFrame, Palette16, Priority, Rgb, Rgb15,
};
use agb::{
    external::portable_atomic::{AtomicU32, Ordering},
    interrupt::{self, Interrupt, InterruptHandler},
};
use alloc::{boxed::Box, vec, vec::Vec};
use polyfish_core::{Resource, Structure, Tribe, UnitKind};

pub const STY_NORM: u8 = 0;
pub const STY_PICK: u8 = 1;
pub const STY_GOLD: u8 = 2;
pub const STY_GOOD: u8 = 3;
pub const STY_DIM: u8 = 4;
pub const STY_BAD: u8 = 5;
pub const STY_HEADER: u8 = 6;
pub const STY_LIST: u8 = 7;
pub const STY_READY: u8 = 8;
pub const STY_LOCKED: u8 = 9;
pub const STY_KNOWN: u8 = 10;

const COLS: usize = 30;
const ROWS: usize = 20;
const HALF: [i32; 16] = [1, 3, 5, 7, 9, 11, 13, 15, 16, 14, 12, 10, 8, 6, 4, 2];

pub struct Gfx {
    world: WorldCache,
    hud: RegularBackground,
    font: [DynamicTile16; 48],
    chrome: [DynamicTile16; 5],
    hud_cells: Box<[u16]>,
    last_hud: Box<[u16]>,

    spark: SpriteVram,
    cursor: SpriteVram,
    unit_spr: [SpriteVram; 13],
    marker: SpriteVram,
    marker_hot: SpriteVram,
    icon: [SpriteVram; 12],
    digit: [SpriteVram; 10],
    palettes: [PaletteVram; 14],
    palette_key: Option<Option<[Tribe; 2]>>,
    last_commit: u32,
    _vblank_handler: InterruptHandler,
}

/// Explored cell for the isometric rasterizer. `kind` 0 stays starfield.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct IsoCell {
    pub kind: u8,
    pub owner: u8,
    pub road: bool,
    pub occupied: bool,
    pub climate: u8,
    pub town_level: u8,
}

fn rgb(r: u8, g: u8, b: u8) -> Rgb15 {
    Rgb::new(r, g, b).to_rgb15()
}

fn pal(colors: [Rgb15; 16]) -> Palette16 {
    Palette16::new(colors)
}

fn climate_colors(tribe: Tribe) -> (Rgb15, Rgb15) {
    let (shade, light) = match tribe {
        Tribe::Bardur => ((142, 179, 194), (214, 234, 231)),
        Tribe::Oumaji => ((196, 151, 72), (250, 213, 116)),
        Tribe::Vengir => ((77, 70, 89), (124, 112, 126)),
        Tribe::Zebasi => ((166, 147, 69), (216, 198, 99)),
        Tribe::Quetzali | Tribe::Kickoo => ((75, 144, 109), (133, 194, 129)),
        Tribe::Hoodrick | Tribe::Yadakk => ((144, 137, 71), (200, 185, 101)),
        _ => ((110, 151, 74), (175, 203, 118)),
    };
    (
        rgb(shade.0, shade.1, shade.2),
        rgb(light.0, light.1, light.2),
    )
}

fn world_pal(tribes: Option<[Tribe; 2]>) -> Palette16 {
    let [a, b] = tribes
        .map(|[a, b]| [climate_colors(a), climate_colors(b)])
        .unwrap_or([
            (rgb(194, 148, 87), rgb(239, 203, 139)),
            (rgb(143, 174, 184), rgb(211, 228, 223)),
        ]);
    pal([
        rgb(0, 0, 0),
        rgb(13, 24, 38),
        rgb(46, 64, 77),
        a.0,
        a.1,
        b.0,
        b.1,
        if tribes.is_some() {
            rgb(50, 63, 84)
        } else {
            rgb(115, 144, 90)
        },
        if tribes.is_some() {
            rgb(65, 80, 100)
        } else {
            rgb(166, 187, 118)
        },
        rgb(34, 69, 65),
        rgb(69, 125, 89),
        rgb(252, 240, 211),
        rgb(98, 98, 108),
        rgb(39, 85, 113),
        rgb(92, 161, 175),
        rgb(133, 93, 68),
    ])
}

fn hud_pal(paper: Rgb15, ink: Rgb15) -> Palette16 {
    let mut c = [rgb(0, 0, 0); 16];
    c[1] = paper;
    c[2] = ink;
    c[3] = rgb(71, 122, 138);
    pal(c)
}

fn apply_bg(frame: &mut GraphicsFrame, tribes: Option<[Tribe; 2]>) {
    let paper = rgb(15, 25, 40);
    let rail = rgb(29, 48, 65);
    let pals = [
        world_pal(tribes),
        hud_pal(paper, rgb(235, 244, 243)),
        hud_pal(rgb(248, 197, 103), rgb(23, 35, 48)),
        hud_pal(paper, rgb(255, 212, 125)),
        hud_pal(paper, rgb(143, 223, 183)),
        hud_pal(paper, rgb(154, 178, 196)),
        hud_pal(paper, rgb(255, 144, 129)),
        hud_pal(rail, rgb(231, 246, 247)),
        hud_pal(rgb(23, 38, 55), rgb(213, 230, 234)),
        hud_pal(rgb(23, 38, 55), rgb(119, 225, 196)),
        hud_pal(rgb(23, 38, 55), rgb(149, 169, 185)),
        hud_pal(rgb(23, 38, 55), rgb(220, 201, 144)),
    ];
    frame.set_background_palettes(&pals);
}

/// Top point of map cell `(col, row)`. The diamond is drawn below this point.
pub const fn tile_top(col: i32, row: i32, dim: i32) -> (i32, i32) {
    let origin_y = 70 - (dim - 1) * 8;
    (120 + (col - row) * 16, origin_y + (col + row) * 8)
}

/// Top-left of a 16×16 sprite centered on that diamond.
pub fn anchor(col: i32, row: i32, dim: i32) -> (i32, i32) {
    let (x, y) = tile_top(col, row, dim);
    (x - 8, y)
}

static VBLANKS: AtomicU32 = AtomicU32::new(0);

fn scanline() -> u16 {
    // VCOUNT is a read-only display register on GBA.
    unsafe { (0x0400_0006 as *const u16).read_volatile() }
}

pub fn boot() -> Gfx {
    let hud = RegularBackground::new(
        Priority::P0,
        RegularBackgroundSize::Background32x32,
        TileFormat::FourBpp,
    );

    let mut font = core::array::from_fn(|_| DynamicTile16::new().fill_with(0));
    for (i, tile) in font.iter_mut().enumerate() {
        draw_glyph(tile, i as u8);
    }

    let mut chrome = core::array::from_fn(|_| DynamicTile16::new().fill_with(1));
    chrome[1].data_mut()[0] = 0x33333333;
    chrome[2].data_mut()[7] = 0x33333333;
    for word in chrome[3].data_mut() {
        *word = 0x11111113;
    }
    for word in chrome[4].data_mut() {
        *word = 0x31111111;
    }

    let tribe_colors: [Rgb15; 12] = [
        rgb(196, 48, 42),
        rgb(46, 96, 214),
        rgb(68, 79, 91),
        rgb(214, 154, 36),
        rgb(32, 156, 176),
        rgb(78, 150, 48),
        rgb(193, 148, 44),
        rgb(88, 90, 104),
        rgb(214, 112, 36),
        rgb(150, 78, 186),
        rgb(36, 140, 96),
        rgb(176, 78, 42),
    ];
    let palettes = core::array::from_fn(|i| {
        let body = if i < 12 {
            tribe_colors[i]
        } else if i == 13 {
            rgb(209, 85, 139)
        } else {
            rgb(232, 236, 242)
        };
        let p = pal([
            rgb(0, 0, 0),
            rgb(70, 190, 78),
            rgb(220, 56, 48),
            rgb(240, 196, 64),
            body,
            rgb(244, 220, 186),
            rgb(16, 14, 22),
            rgb(138, 86, 48),
            rgb(70, 160, 255),
            rgb(154, 164, 176),
            rgb(36, 32, 28),
            rgb(248, 248, 252),
            rgb(255, 214, 72),
            rgb(196, 72, 52),
            rgb(28, 110, 48),
            rgb(56, 130, 210),
        ]);
        PaletteVram::new_single(&p).expect("obj pal")
    });
    let ui = palettes[12].clone().single().expect("single pal");

    let mut cursor_buf = DynamicSprite16::new(Size::S32x16);
    cursor_buf.clear(0);
    for (x, y, dx, dy) in [
        (0, 8, 1, -1),
        (31, 8, -1, -1),
        (15, 0, 1, 1),
        (16, 15, -1, -1),
    ] {
        for i in 0..6 {
            for side in [-1, 1] {
                let px = if x == 0 || x == 31 {
                    x + dx * i
                } else {
                    x + side * i
                };
                let py = if x == 0 || x == 31 {
                    y + side * (i / 2)
                } else {
                    y + dy * (i / 2)
                };
                if (0..32).contains(&px) && (0..16).contains(&py) {
                    if py + 1 < 16 {
                        cursor_buf.set_pixel(px as usize, (py + 1) as usize, 6);
                    }
                    cursor_buf.set_pixel(px as usize, py as usize, if i < 2 { 11 } else { 12 });
                }
            }
        }
    }

    let mut move_ring = DynamicSprite16::new(Size::S16x16);
    move_ring.clear(0);
    paint_ellipse(&mut move_ring, 8, false);
    let mut hot_ring = DynamicSprite16::new(Size::S16x16);
    hot_ring.clear(0);
    paint_ellipse(&mut hot_ring, 2, false);

    for i in 0..5 {
        spx(&mut hot_ring, 6 + i, 6 + i, 2);
        spx(&mut hot_ring, 10 - i, 6 + i, 2);
    }
    let mut burst = DynamicSprite16::new(Size::S16x16);
    burst.clear(0);
    for i in 0..5 {
        for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            spx(
                &mut burst,
                8 + dx * (3 + i),
                8 + dy * (3 + i),
                if i % 2 == 0 { 11 } else { 12 },
            );
        }
    }
    let mut unit_buf: [DynamicSprite16; 13] =
        core::array::from_fn(|_| DynamicSprite16::new(Size::S16x16));
    for (i, s) in unit_buf.iter_mut().enumerate() {
        s.clear(0);
        paint_unit(s, UnitKind::from_u8(i as u8));
    }
    let mut icon_buf: [DynamicSprite16; 12] =
        core::array::from_fn(|_| DynamicSprite16::new(Size::S16x16));
    for (i, s) in icon_buf.iter_mut().enumerate() {
        s.clear(0);
        paint_icon(s, i as u8);
    }
    let mut digit_buf: [DynamicSprite16; 10] =
        core::array::from_fn(|_| DynamicSprite16::new(Size::S8x8));
    for (i, s) in digit_buf.iter_mut().enumerate() {
        s.clear(0);
        paint_digit(s, i as u8);
    }

    Gfx {
        world: WorldCache::new(),
        palette_key: None,
        last_commit: VBLANKS.load(Ordering::Relaxed),
        // The interrupt handler only updates a counter in RAM.
        _vblank_handler: unsafe {
            interrupt::add_interrupt_handler(Interrupt::VBlank, |_| {
                VBLANKS.store(
                    VBLANKS.load(Ordering::Relaxed).wrapping_add(1),
                    Ordering::Relaxed,
                );
            })
        },
        hud,
        hud_cells: alloc::vec![0u16;COLS*ROWS].into_boxed_slice(),
        last_hud: alloc::vec![u16::MAX;COLS*ROWS].into_boxed_slice(),
        spark: burst.to_vram(ui.clone()),

        font,
        chrome,
        cursor: cursor_buf.to_vram(ui.clone()),
        unit_spr: core::array::from_fn(|i| unit_buf[i].to_vram(ui.clone())),
        marker: move_ring.to_vram(ui.clone()),
        marker_hot: hot_ring.to_vram(ui.clone()),
        icon: core::array::from_fn(|i| icon_buf[i].to_vram(ui.clone())),
        digit: core::array::from_fn(|i| digit_buf[i].to_vram(ui.clone())),
        palettes,
    }
}

fn spx(s: &mut DynamicSprite16, x: i32, y: i32, c: u8) {
    if (0..16).contains(&x) && (0..16).contains(&y) {
        s.set_pixel(x as usize, y as usize, c);
    }
}

fn srect(s: &mut DynamicSprite16, x: i32, y: i32, w: i32, h: i32, c: u8) {
    for yy in y..y + h {
        for xx in x..x + w {
            spx(s, xx, yy, c);
        }
    }
}

fn paint_ellipse(s: &mut DynamicSprite16, color: u8, thick: bool) {
    for y in 0..16 {
        for x in 0..16 {
            let dx = x as i32 - 8;
            let dy = y as i32 - 8;
            let v = dx * dx * 16 + dy * dy * 49;
            let lo = if thick { 360 } else { 520 };
            if (lo..=980).contains(&v) {
                s.set_pixel(x, y, color);
            }
        }
    }
}

fn paint_digit(s: &mut DynamicSprite16, n: u8) {
    const ROWS: [[u8; 5]; 10] = [
        [0x0E, 0x11, 0x11, 0x11, 0x0E],
        [0x04, 0x0C, 0x04, 0x04, 0x0E],
        [0x0E, 0x01, 0x0E, 0x10, 0x1F],
        [0x0E, 0x01, 0x06, 0x01, 0x0E],
        [0x12, 0x12, 0x1F, 0x02, 0x02],
        [0x1F, 0x10, 0x1E, 0x01, 0x1E],
        [0x0E, 0x10, 0x1E, 0x11, 0x0E],
        [0x1F, 0x01, 0x02, 0x04, 0x04],
        [0x0E, 0x11, 0x0E, 0x11, 0x0E],
        [0x0E, 0x11, 0x0F, 0x01, 0x0E],
    ];
    let rows = ROWS[n as usize % 10];
    for (y, row) in rows.iter().enumerate() {
        for x in 0..5 {
            if row & (1 << (4 - x)) != 0 {
                let px = x + 1;
                let py = y + 1;
                for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let nx = px as i32 + ox;
                    let ny = py as i32 + oy;
                    if (0..8).contains(&nx) && (0..8).contains(&ny) {
                        s.set_pixel(nx as usize, ny as usize, 6);
                    }
                }
            }
        }
    }
    for (y, row) in rows.iter().enumerate() {
        for x in 0..5 {
            if row & (1 << (4 - x)) != 0 {
                s.set_pixel(x + 1, y + 1, 11);
            }
        }
    }
}

fn paint_unit(s: &mut DynamicSprite16, kind: UnitKind) {
    match kind {
        UnitKind::Warrior => figure(s, false),
        UnitKind::Rider => mount(s, false),
        UnitKind::Knight => mount(s, true),
        UnitKind::Defender => {
            figure(s, false);
            srect(s, 3, 5, 3, 7, 9);
            srect(s, 4, 6, 1, 5, 11);
        }
        UnitKind::Swordsman => {
            figure(s, true);
            for y in 1..13 {
                spx(s, 13, y, 11);
            }
            spx(s, 12, 1, 12);
            spx(s, 14, 1, 12);
        }
        UnitKind::Archer => {
            figure(s, false);
            for y in 4..11 {
                spx(s, 3, y, 7);
            }
            spx(s, 4, 4, 7);
            spx(s, 4, 10, 7);
            spx(s, 5, 7, 12);
        }
        UnitKind::Catapult => {
            srect(s, 3, 9, 10, 3, 7);
            srect(s, 4, 12, 2, 2, 6);
            srect(s, 10, 12, 2, 2, 6);
            srect(s, 6, 6, 4, 3, 9);
            for i in 0..5 {
                spx(s, 8 + i, 5 - i, 6);
            }
            spx(s, 13, 2, 2);
        }
        UnitKind::MindBender => {
            for y in 2..13 {
                let w = if y < 6 { 2 } else { 3 + (y - 6) / 3 };
                srect(s, 8 - w, y, w * 2, 1, 4);
            }
            spx(s, 7, 4, 12);
            spx(s, 9, 4, 12);
        }
        UnitKind::Giant => {
            srect(s, 5, 1, 6, 4, 5);
            srect(s, 4, 5, 8, 6, 4);
            srect(s, 5, 11, 2, 3, 4);
            srect(s, 9, 11, 2, 3, 4);
            srect(s, 2, 6, 2, 5, 7);
            spx(s, 6, 2, 6);
            spx(s, 9, 2, 6);
        }
        UnitKind::Raft => boat(s, false, false),
        UnitKind::Scout => boat(s, true, false),
        UnitKind::Rammer => boat(s, true, true),
        UnitKind::Bomber => {
            boat(s, true, false);
            srect(s, 7, 4, 3, 3, 2);
        }
    }
}

fn stamp(s: &mut DynamicSprite16, x: i32, y: i32, rows: &[&str]) {
    for (dy, row) in rows.iter().enumerate() {
        for (dx, ch) in row.bytes().enumerate() {
            let ink = match ch {
                b'1'..=b'9' => ch - b'0',
                b'a'..=b'f' => ch - b'a' + 10,
                _ => continue,
            };
            spx(s, x + dx as i32, y + dy as i32, ink);
        }
    }
}

fn figure(s: &mut DynamicSprite16, wide: bool) {
    stamp(
        s,
        1,
        0,
        &[
            "      4444    ",
            "     4bbbb4   ",
            "     444444   ",
            "    6555556   ",
            "    6556566   ",
            "     755576   ",
            "   444bb444   ",
            "  64544b4446  ",
            "  65544b4456  ",
            "   579997556  ",
            "    4444446   ",
            "    444 446   ",
            "    777 776   ",
            "   6666 666   ",
        ],
    );
    if !wide {
        spx(s, 3, 7, 7);
        srect(s, 2, 4, 2, 5, 7);
        spx(s, 2, 3, 12);
    }
}

fn mount(s: &mut DynamicSprite16, knight: bool) {
    srect(s, 2, 8, 11, 4, 7);
    srect(s, 11, 6, 3, 3, 7);
    spx(s, 13, 7, 6);
    srect(s, 3, 12, 2, 2, 6);
    srect(s, 9, 12, 2, 2, 6);
    srect(s, 5, 4, 3, 4, 4);
    srect(s, 5, 2, 3, 2, 5);
    spx(s, 6, 3, 6);
    if knight {
        spx(s, 5, 1, 12);
        spx(s, 6, 0, 12);
        spx(s, 7, 1, 11);
        srect(s, 12, 8, 3, 2, 9);
    }
}

fn boat(s: &mut DynamicSprite16, sail: bool, ram: bool) {
    srect(s, 3, 10, 10, 3, 7);
    spx(s, 2, 11, 7);
    spx(s, 13, 11, 7);
    srect(s, 4, 9, 8, 1, 15);
    if sail {
        srect(s, 7, 2, 1, 8, 11);
        srect(s, 8, 3, 3, 4, 11);
    }
    if ram {
        srect(s, 13, 10, 2, 2, 9);
    }
    srect(s, 6, 6, 2, 3, 4);
}

fn paint_icon(s: &mut DynamicSprite16, kind: u8) {
    match kind {
        0 => stamp(
            s,
            1,
            2,
            &[
                "       c      ",
                "      c7c     ",
                "     c737c    ",
                "    c73737c   ",
                "   c7777737c  ",
                "  cccccccccc  ",
                "   55559997   ",
                "   5a559a97   ",
                "   5a57aa97   ",
                "   7777aa77   ",
                "    666666    ",
            ],
        ),
        1 => stamp(
            s,
            0,
            0,
            &[
                "       6        ",
                "       6444     ",
                "       644      ",
                "      ddd       ",
                "     dccdd      ",
                "  9  99999  9   ",
                " 9b9 9b599 9b9  ",
                " 99999b5999999  ",
                " 9b995bb599b99  ",
                " 9a995bb595a99  ",
                " 9b995aaa95b99  ",
                " 95595aaa95599  ",
                "  9997aaa7999   ",
                "   666666666    ",
            ],
        ),
        2 => {
            srect(s, 4, 8, 3, 5, 9);
            srect(s, 9, 6, 3, 7, 9);
            srect(s, 3, 12, 10, 2, 10);
            spx(s, 6, 5, 11);
        }
        3 => stamp(
            s,
            2,
            4,
            &[
                "     e1e   ",
                "  e1 7e    ",
                "  7 dd2d   ",
                " d2db22d e ",
                " db2d227d7 ",
                " d22777db2d",
                " 77   dd22d",
                "       777 ",
            ],
        ),
        4 => {
            for x in 4..12 {
                spx(s, x, 12, 1);
                if x % 2 == 0 {
                    spx(s, x, 8, 12);
                    spx(s, x, 9, 1);
                    spx(s, x, 10, 1);
                    spx(s, x, 11, 14);
                }
            }
        }
        5 => stamp(
            s,
            1,
            5,
            &[
                "      b8     ",
                "     8888   8",
                "   8bbb888 88",
                "  8b6b8888888",
                "  88888ff8 88",
                "    ffff    f",
                "      f      ",
            ],
        ),
        6 => stamp(
            s,
            1,
            3,
            &[
                "         7 7 ",
                "        7c77 ",
                "        7757 ",
                "   7ccc77767 ",
                "  7755577557 ",
                " 7c7777777   ",
                "  7777777    ",
                "   7a  77    ",
                "   7   7a    ",
                "  aa   aa    ",
            ],
        ),
        7 => {
            srect(s, 5, 7, 6, 4, 9);
            spx(s, 6, 6, 11);
            spx(s, 9, 8, 12);
            spx(s, 8, 11, 10);
        }
        8 => {
            srect(s, 4, 8, 8, 5, 7);
            srect(s, 5, 5, 6, 3, 1);
            spx(s, 8, 4, 14);
        }
        9 => {
            srect(s, 2, 10, 12, 2, 7);
            srect(s, 4, 6, 2, 4, 9);
            srect(s, 10, 7, 2, 3, 9);
            srect(s, 3, 9, 10, 1, 15);
        }
        10 => {
            srect(s, 4, 4, 2, 8, 11);
            srect(s, 10, 4, 2, 8, 11);
            srect(s, 3, 3, 10, 2, 12);
            srect(s, 3, 12, 10, 2, 9);
        }
        _ => {
            srect(s, 4, 8, 8, 5, 9);
            spx(s, 6, 7, 12);
            spx(s, 9, 6, 11);
            spx(s, 8, 9, 6);
        }
    }
}

pub fn structure_icon(structure: Structure) -> Option<usize> {
    match structure {
        Structure::Village => Some(0),
        Structure::City => Some(1),
        Structure::Ruin => Some(2),
        Structure::Farm | Structure::Lumber | Structure::Windmill | Structure::Sawmill => Some(8),
        Structure::Port => Some(9),
        Structure::Temple
        | Structure::ForestTemple
        | Structure::MountainTemple
        | Structure::WaterTemple => Some(10),
        Structure::Mine | Structure::Forge | Structure::Market => Some(11),
        _ => None,
    }
}

pub fn resource_icon(resource: Resource) -> Option<usize> {
    match resource {
        Resource::Fruit => Some(3),
        Resource::Crop => Some(4),
        Resource::Fish => Some(5),
        Resource::Game => Some(6),
        Resource::Metal => Some(7),
        Resource::None => None,
    }
}

const GLYPHS: [&[u8]; 48] = [
    &[0, 0, 0, 0, 0, 0, 0],
    &[0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
    &[0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
    &[0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
    &[0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
    &[0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
    &[0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
    &[0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],
    &[0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
    &[0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
    &[0x01, 0x01, 0x01, 0x01, 0x11, 0x11, 0x0E],
    &[0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
    &[0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
    &[0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
    &[0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
    &[0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
    &[0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
    &[0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
    &[0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
    &[0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
    &[0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
    &[0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
    &[0x11, 0x11, 0x11, 0x11, 0x0A, 0x0A, 0x04],
    &[0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
    &[0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
    &[0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
    &[0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
    &[0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
    &[0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
    &[0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],
    &[0x0E, 0x11, 0x01, 0x06, 0x01, 0x11, 0x0E],
    &[0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
    &[0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
    &[0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
    &[0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
    &[0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
    &[0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
    &[0x00, 0x00, 0x04, 0x00, 0x04, 0x00, 0x00],
    &[0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
    &[0x00, 0x04, 0x04, 0x1f, 0x04, 0x04, 0x00],
    &[0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
    &[0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
    &[0x00, 0x04, 0x0E, 0x1F, 0x0E, 0x1B, 0x00],
    &[0x01, 0x02, 0x04, 0x08, 0x10, 0x00, 0x00],
    &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
    &[0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02],
    &[0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F],
    &[0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
];

fn glyph_index(ch: u8) -> usize {
    match ch {
        b' ' => 0,
        b'A'..=b'Z' => (ch - b'A') as usize + 1,
        b'0'..=b'9' => (ch - b'0') as usize + 27,
        b':' => 37,
        b'!' => 38,
        b'+' => 39,
        b'-' => 40,
        b'.' => 41,
        b'*' => 42,
        b'/' => 43,
        b'_' => 44,
        b'>' => 47,
        b'<' => 45,
        _ => 0,
    }
}

fn draw_glyph(tile: &mut DynamicTile16, index: u8) {
    if index != 0 {
        for y in 0..8 {
            for x in 0..8 {
                tile.set_pixel(x, y, 1);
            }
        }
    }
    let rows = GLYPHS.get(index as usize).copied().unwrap_or(GLYPHS[0]);
    for (y, row) in rows.iter().enumerate() {
        for x in 0..5 {
            if row & (1 << (4 - x)) != 0 && x + 1 < 8 && y < 8 {
                tile.set_pixel(x + 1, y + 1, 2);
            }
        }
    }
}

fn style_palette(style: u8) -> u8 {
    match style {
        STY_PICK => 2,
        STY_GOLD => 3,
        STY_GOOD => 4,
        STY_DIM => 5,
        STY_BAD => 6,
        STY_HEADER => 7,
        STY_LIST => 8,
        STY_READY => 9,
        STY_LOCKED => 10,
        STY_KNOWN => 11,
        _ => 1,
    }
}

type Pattern = [u32; 8];

// Tile-aligned world coordinates cover both board sizes and tall terrain.
// The star texture repeats outside that rectangle without consuming cache space.
const WORLD_X: i32 = -112;
const WORLD_Y: i32 = -48;
const WORLD_COLS: usize = 58;
const WORLD_ROWS: usize = 32;
const STREAM_COLS: usize = 32;
const STREAM_ROWS: usize = 21;
const STREAM_LEN: usize = STREAM_COLS * STREAM_ROWS;

const WIDTH: i32 = WORLD_COLS as i32 * 8;
const HEIGHT: i32 = WORLD_ROWS as i32 * 8;
type Backdrop = [Pattern; WORLD_COLS * WORLD_ROWS];

#[derive(Clone, Copy)]
struct DrawBounds {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

const FULL_BOARD: DrawBounds = DrawBounds {
    left: 0,
    top: 0,
    right: WIDTH,
    bottom: HEIGHT,
};
static STARS: Backdrop = backdrop(0);
static TINY_FOG: Backdrop = backdrop(11);
static SMALL_FOG: Backdrop = backdrop(14);

const fn stars(x: i32, y: i32) -> Pattern {
    let hash = (x as u32).wrapping_mul(0x9e3779b1) ^ (y as u32).wrapping_mul(0x7feb352d);
    let mut pattern = [0x11111111; 8];
    if (hash ^ (hash >> 16)) % 13 == 0 {
        pattern[(hash & 7) as usize] ^= 3 << (((hash >> 8) & 7) * 4);
    }
    pattern
}

// Baking the undisturbed fog in ROM avoids rasterizing up to 196 diamonds
// on every reveal. The runtime draws discovered terrain over this background.
const fn backdrop(dim: i32) -> Backdrop {
    let mut art = [[0; 8]; WORLD_COLS * WORLD_ROWS];
    let mut i = 0;
    while i < art.len() {
        art[i] = stars(
            WORLD_X / 8 + (i % WORLD_COLS) as i32,
            WORLD_Y / 8 + (i / WORLD_COLS) as i32,
        );
        i += 1;
    }
    let mut row = 0;
    while row < dim {
        let mut col = 0;
        while col < dim {
            let (x, y) = tile_top(col, row, dim);
            let peak = (col * 5 + row * 3) % 7 - 3;
            let mut dy = 0i32;
            while dy < 16 {
                let half = HALF[dy as usize];
                let mut dx = -half;
                while dx < half {
                    let ink = if dy < 7 && dx < peak {
                        8
                    } else if dx > peak + (dy - 6).abs() {
                        2
                    } else {
                        7
                    };
                    let px = (x + dx - WORLD_X) as usize;
                    let py = (y + dy - WORLD_Y) as usize;
                    let word = &mut art[(py / 8) * WORLD_COLS + px / 8][py & 7];
                    let shift = (px & 7) * 4;
                    *word = (*word & !(15 << shift)) | ((ink as u32) << shift);
                    dx += 1;
                }
                dy += 1;
            }
            col += 1;
        }
        row += 1;
    }
    art
}

struct Upload {
    slot: usize,
    destination: *mut u32,
    words: usize,
}

struct WorldCache {
    map: RegularBackground,
    pixels: Box<[Pattern]>,
    tiles: Box<[DynamicTile16]>,
    resident: Box<[Pattern]>,
    dirty: Box<[bool]>,
    view: Option<(i32, i32)>,
    changed: bool,
    pending_upload: bool,
    uploads: Vec<Upload>,
    clip: DrawBounds,
    board: Option<(i32, Box<[IsoCell]>)>,
}

impl WorldCache {
    fn new() -> Self {
        Self {
            map: RegularBackground::new(
                Priority::P1,
                RegularBackgroundSize::Background32x32,
                TileFormat::FourBpp,
            ),
            pixels: vec![[0; 8]; WORLD_COLS * WORLD_ROWS].into_boxed_slice(),
            tiles: (0..STREAM_LEN)
                .map(|_| DynamicTile16::new().fill_with(0))
                .collect(),
            resident: vec![[0; 8]; STREAM_LEN].into_boxed_slice(),
            dirty: vec![false; STREAM_LEN].into_boxed_slice(),
            view: None,
            changed: true,
            pending_upload: false,
            uploads: Vec::with_capacity(STREAM_LEN / 2),
            clip: FULL_BOARD,
            board: None,
        }
    }

    fn pattern(&self, tile_x: i32, tile_y: i32) -> Pattern {
        let col = tile_x - WORLD_X / 8;
        let row = tile_y - WORLD_Y / 8;
        if (0..WORLD_COLS as i32).contains(&col) && (0..WORLD_ROWS as i32).contains(&row) {
            self.pixels[row as usize * WORLD_COLS + col as usize]
        } else {
            stars(tile_x, tile_y)
        }
    }

    fn show(&mut self, frame: &mut GraphicsFrame, camera: (i32, i32)) {
        let origin = (camera.0.div_euclid(8), camera.1.div_euclid(8));
        let previous = self.view;
        if self.changed || previous != Some(origin) {
            for y in origin.1..origin.1 + STREAM_ROWS as i32 {
                let new_row = previous
                    .is_none_or(|(_, old_y)| !(old_y..old_y + STREAM_ROWS as i32).contains(&y));
                let row_slot = y.rem_euclid(STREAM_ROWS as i32) as usize * STREAM_COLS;
                let mut start_x = origin.0;
                let mut end_x = origin.0 + STREAM_COLS as i32;
                if !new_row && !self.changed {
                    let (old_x, _) = previous.unwrap();
                    if origin.0 >= old_x {
                        start_x = start_x.max(old_x + STREAM_COLS as i32);
                    } else {
                        end_x = end_x.min(old_x);
                    }
                }
                for x in start_x..end_x {
                    let slot = row_slot + (x & 31) as usize;
                    if new_row {
                        self.map.set_tile_dynamic16(
                            (x & 31, y & 31),
                            &self.tiles[slot],
                            TileEffect::new(false, false, 0),
                        );
                    }
                    let pattern = self.pattern(x, y);
                    if self.resident[slot] != pattern {
                        self.resident[slot] = pattern;
                        self.dirty[slot] = true;
                        self.pending_upload = true;
                    }
                }
            }
            self.view = Some(origin);
            self.changed = false;
        }
        self.map
            .set_scroll_pos((camera.0 & 255, camera.1 & 255))
            .show(frame);
    }

    fn prepare_uploads(&mut self) {
        // Find contiguous VRAM runs before VBlank so only DMA work remains.
        if !self.pending_upload {
            return;
        }
        self.pending_upload = false;
        let mut slot = 0;
        while slot < STREAM_LEN {
            if !self.dirty[slot] {
                slot += 1;
                continue;
            }
            let first = slot;
            let dest = self.tiles[first].data_mut().as_mut_ptr();
            slot += 1;
            while slot < STREAM_LEN
                && self.dirty[slot]
                && self.tiles[slot].data().as_ptr() == dest.wrapping_add((slot - first) * 8)
            {
                slot += 1;
            }
            self.uploads.push(Upload {
                slot: first,
                destination: dest,
                words: (slot - first) * 8,
            });
            self.dirty[first..slot].fill(false);
        }
    }

    fn upload(&mut self) {
        for transfer in self.uploads.drain(..) {
            // DMA3 is idle after agb's frame commit. Each run consists of
            // adjacent tiles verified by prepare_uploads, and stays in VRAM.
            unsafe {
                (0x0400_00d4 as *mut u32)
                    .write_volatile(self.resident[transfer.slot].as_ptr() as u32);
                (0x0400_00d8 as *mut u32).write_volatile(transfer.destination as u32);
                (0x0400_00dc as *mut u32).write_volatile(0x8400_0000 | transfer.words as u32);
                while (0x0400_00dc as *const u32).read_volatile() & (1 << 31) != 0 {}
            }
        }
    }

    fn px(&mut self, x: i32, y: i32, c: u8) {
        let x = x - WORLD_X;
        let y = y - WORLD_Y;
        if (self.clip.left..self.clip.right).contains(&x)
            && (self.clip.top..self.clip.bottom).contains(&y)
        {
            let (x, y) = (x as usize, y as usize);
            let word = &mut self.pixels[(y / 8) * WORLD_COLS + x / 8][y & 7];
            let shift = (x & 7) * 4;
            *word = (*word & !(15 << shift)) | (u32::from(c) << shift);
        }
    }

    fn span(&mut self, left: i32, right: i32, y: i32, c: u8) {
        let start = (left - WORLD_X).max(self.clip.left);
        let end = (right - WORLD_X).min(self.clip.right);
        let y = y - WORLD_Y;
        if start >= end || !(self.clip.top..self.clip.bottom).contains(&y) {
            return;
        }
        let (start, end, y) = (start as usize, end as usize, y as usize);
        let base = y / 8 * WORLD_COLS;
        let colour = u32::from(c) * 0x11111111;
        for col in start / 8..=(end - 1) / 8 {
            let lo = start.saturating_sub(col * 8);
            let hi = (end - col * 8).min(8);
            let mask = (u32::MAX << (lo * 4)) & (u32::MAX >> ((8 - hi) * 4));
            let word = &mut self.pixels[base + col][y & 7];
            *word = (*word & !mask) | (colour & mask);
        }
    }

    fn redraw(&mut self, dim: i32, cells: &[IsoCell], bounds: DrawBounds) {
        self.changed = true;
        self.clip = bounds;
        let backdrop = match dim {
            11 => &TINY_FOG,
            14 => &SMALL_FOG,
            _ => &STARS,
        };
        for row in bounds.top as usize / 8..bounds.bottom as usize / 8 {
            let start = row * WORLD_COLS + bounds.left as usize / 8;
            let end = row * WORLD_COLS + bounds.right as usize / 8;
            self.pixels[start..end].copy_from_slice(&backdrop[start..end]);
        }
        for depth in 0..dim * 2 - 1 {
            for row in 0..dim {
                let col = depth - row;
                if !(0..dim).contains(&col) {
                    continue;
                }
                let (x, y) = tile_top(col, row, dim);
                let c = cells[(row * dim + col) as usize];
                if c.kind == 255 || c.kind == 0 {
                    continue;
                }
                let wx = x - WORLD_X;
                let wy = y - WORLD_Y;
                if wx + 16 <= bounds.left
                    || wx - 16 >= bounds.right
                    || wy + 20 <= bounds.top
                    || wy - 4 >= bounds.bottom
                {
                    continue;
                }
                let (shade, light) = match c.kind {
                    1 => (13, 14),
                    2 => (2, 13),
                    _ => match c.climate {
                        0 => (3, 4),
                        1 => (5, 6),
                        _ => (7, 8),
                    },
                };
                // Side faces are drawn first; adjacent front tiles cover interior faces.
                for dx in -16i32..16 {
                    let bottom = y + 15 - (dx.abs() / 2);
                    for d in 1..=4 {
                        self.px(
                            x + dx,
                            bottom + d,
                            if c.kind <= 2 {
                                13
                            } else if d == 4 {
                                2
                            } else if dx < 0 {
                                15
                            } else {
                                12
                            },
                        );
                    }
                }
                for (h, &half) in HALF.iter().enumerate() {
                    let py = y + h as i32;
                    self.span(x - half, x + half, py, shade);
                    if half > 1 && h != 15 {
                        self.span(x - half + 1, x + half - 1, py, light);
                    }
                }
                let seed = (col * 59 + row * 37) as usize;
                if c.kind <= 2 {
                    let ox = (seed % 7) as i32 - 5;
                    for (dx, dy) in [(0, 0), (1, 0), (2, 0), (3, -1), (4, -1), (-4, 4), (-3, 4)] {
                        self.px(x + ox + dx, y + 7 + dy, if c.kind == 1 { 11 } else { 14 });
                    }
                } else {
                    for (dx, dy) in [(-6, 1), (-5, 1), (6, 2), (7, 1)] {
                        self.px(x + dx + (seed % 3) as i32, y + 7 + dy, shade);
                    }
                }
                if c.road {
                    self.px(x, y + 8, 15);
                    for (dc, dr) in [
                        (1, 0),
                        (-1, 0),
                        (0, 1),
                        (0, -1),
                        (1, 1),
                        (-1, -1),
                        (1, -1),
                        (-1, 1),
                    ] {
                        let (nc, nr) = (col + dc, row + dr);
                        if (0..dim).contains(&nc)
                            && (0..dim).contains(&nr)
                            && cells[(nr * dim + nc) as usize].road
                        {
                            for j in 0..=8 {
                                self.px(x + (dc - dr) * j, y + 8 + (dc + dr) * j / 2, 15);
                            }
                        }
                    }
                }
                // Mark the territory perimeter independently of the underlying climate.
                if c.owner < 2 {
                    for (dc, dr, ex, ey, dir) in [
                        (0, -1, 0, 0, 1),
                        (1, 0, 15, 8, -1),
                        (0, 1, 0, 15, -1),
                        (-1, 0, -15, 8, 1),
                    ] {
                        let (nc, nr) = (col + dc, row + dr);
                        if (0..dim).contains(&nc) && (0..dim).contains(&nr) {
                            let next = cells[(nr * dim + nc) as usize];
                            if next.kind != 0 && next.owner == c.owner {
                                continue;
                            }
                        }
                        let ink = if c.owner == 0 { 11 } else { 9 };
                        for j in 1..15 {
                            self.px(
                                x + ex + dir * j,
                                y + ey + if dr == 1 || dc == -1 { -j / 2 } else { j / 2 },
                                ink,
                            );
                        }
                    }
                }
                for &(dx, dy) in [(-8, 8), (7, 8), (-4, 13), (3, 4)]
                    .iter()
                    .take(c.town_level.saturating_sub(1) as usize)
                {
                    for j in 0..3 {
                        for k in 0..4 {
                            self.px(x + dx + k, y + dy + j, if k < 2 { 11 } else { 12 });
                        }
                    }
                    for k in -1..5 {
                        self.px(x + dx + k, y + dy - 1, 15);
                    }
                    self.px(x + dx + 1, y + dy - 2, 3);
                }
                match c.kind {
                    4 => {
                        self.pine(x - 7, y + 5, 5);
                        if !c.occupied {
                            self.pine(x + 2, y + 7, 8);
                        }
                        self.pine(x + 8, y + 9, 5);
                    }
                    5 => {
                        self.peak(x - 5, y + 8, 7);
                        self.peak(x + 2, y + 10, if c.occupied { 9 } else { 13 });
                    }
                    _ => {}
                }
            }
        }
    }

    fn pine(&mut self, x: i32, base: i32, h: i32) {
        self.px(x, base + 1, 15);
        for r in 0..h {
            let spread = (r * 3 / h + if r == h - 1 { 1 } else { 0 }).min(4);
            for dx in -spread..=spread {
                self.px(
                    x + dx,
                    base - h + r + 1,
                    if dx < 0 || (r + 1) % 4 == 0 { 9 } else { 10 },
                );
            }
        }
    }

    fn peak(&mut self, x: i32, base: i32, h: i32) {
        for r in 0..h {
            for dx in -r * 2 / 3..=r * 2 / 3 {
                let snow = r < 3 || (r < 5 && (dx + r) % 3 != 0);
                self.px(
                    x + dx,
                    base - h + r,
                    if snow {
                        if dx <= 0 {
                            11
                        } else {
                            14
                        }
                    } else if dx <= 0 {
                        12
                    } else {
                        2
                    },
                );
            }
        }
    }

    fn title_art(&mut self) {
        self.board = None;
        // A little coastal kingdom drawn with the same terrain and perspective as a match.
        let mut cells = [IsoCell {
            kind: 0,
            owner: 255,
            road: false,
            occupied: false,
            climate: 255,
            town_level: 0,
        }; 25];
        let kinds = [
            0, 2, 1, 2, 0, 2, 4, 5, 1, 2, 1, 5, 3, 3, 1, 2, 4, 3, 4, 2, 0, 1, 1, 2, 0,
        ];
        for (c, kind) in cells.iter_mut().zip(kinds) {
            c.kind = if kind == 0 { 255 } else { kind };
            if kind == 3 {
                c.climate = 0;
            }
        }
        self.redraw(5, &cells, FULL_BOARD);
        for (i, ch) in b"POLYFISH".iter().enumerate() {
            for (y, bits) in GLYPHS[glyph_index(*ch)].iter().enumerate() {
                for x in 0..5 {
                    if bits & (1 << (4 - x)) != 0 {
                        for dy in 0..2 {
                            for dx in 0..2 {
                                self.px(
                                    68 + i as i32 * 13 + x * 2 + dx,
                                    3 + y as i32 * 2 + dy,
                                    if y < 3 { 11 } else { 4 },
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

impl Gfx {
    pub fn show_world(
        &mut self,
        frame: &mut GraphicsFrame,
        camera: (i32, i32),
        tribes: Option<[Tribe; 2]>,
    ) {
        if self.palette_key != Some(tribes) {
            self.palette_key = Some(tribes);
            apply_bg(frame, tribes);
        }
        self.world.show(frame, camera);
    }

    pub fn finish_frame(&mut self, frame: GraphicsFrame) {
        self.world.prepare_uploads();
        // agb can reuse a VBlank that fired while this frame was being built.
        // If it has nearly ended, wait for a fresh one before publishing any
        // sprite, map or palette changes.
        let elapsed = VBLANKS.load(Ordering::Relaxed) != self.last_commit;
        if elapsed && !(160..=164).contains(&scanline()) {
            agb::display::busy_wait_for_vblank();
        }
        frame.commit();
        self.last_commit = VBLANKS.load(Ordering::Relaxed);
        self.world.upload();
    }

    pub fn redraw(&mut self, dim: i32, cells: &[IsoCell]) {
        let bounds = if let Some((old_dim, old)) = &self.world.board {
            if *old_dim == dim {
                let mut bounds = DrawBounds {
                    left: WIDTH,
                    top: HEIGHT,
                    right: 0,
                    bottom: 0,
                };
                for (i, (before, after)) in old.iter().zip(cells).enumerate() {
                    if before == after {
                        continue;
                    }
                    let (x, y) = tile_top(i as i32 % dim, i as i32 / dim, dim);
                    // Adjacent tiles also respond to a road, fog or border change.
                    let (wx, wy) = (x - WORLD_X, y - WORLD_Y);
                    bounds.left = bounds.left.min((wx - 48).max(0) & !7);
                    bounds.top = bounds.top.min((wy - 24).max(0) & !7);
                    bounds.right = bounds.right.max((wx + 55).min(WIDTH) & !7);
                    bounds.bottom = bounds.bottom.max((wy + 43).min(HEIGHT) & !7);
                }
                if bounds.left >= bounds.right {
                    return;
                }
                bounds
            } else {
                FULL_BOARD
            }
        } else {
            FULL_BOARD
        };
        self.world.redraw(dim, cells, bounds);
        if let Some((old_dim, old)) = &mut self.world.board {
            if *old_dim == dim {
                old.copy_from_slice(cells);
                return;
            }
        }
        self.world.board = Some((dim, cells.into()));
    }

    pub fn title_art(&mut self) {
        self.world.title_art();
    }

    pub fn clear_hud(&mut self) {
        self.hud_cells.fill(0);
    }

    pub fn bar_row(&mut self, row: i32) {
        self.fill(0, row, 30, 1, STY_NORM);
    }

    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, style: u8) {
        let cell = (u16::from(style_palette(style)) << 8) | 48;
        for row in y..y + h {
            let start = (row * 30 + x) as usize;
            self.hud_cells[start..start + w as usize].fill(cell);
        }
    }

    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.fill(x + 1, y + 1, w, h, STY_NORM);
        self.fill(x, y, w, h, STY_NORM);
        let edge = u16::from(style_palette(STY_HEADER)) << 8;
        let top = (y * 30 + x) as usize;
        let bottom = ((y + h - 1) * 30 + x) as usize;
        self.hud_cells[top..top + w as usize].fill(edge | 49);
        self.hud_cells[bottom..bottom + w as usize].fill(edge | 50);
        for row in y + 1..y + h - 1 {
            self.hud_cells[(row * 30 + x) as usize] = edge | 51;
            self.hud_cells[(row * 30 + x + w - 1) as usize] = edge | 52;
        }
    }

    pub fn text_right(&mut self, edge: i32, row: i32, text: &str, style: u8) {
        self.text_at(edge - text.len() as i32, row, text, style);
    }

    pub fn text_at(&mut self, mut col: i32, row: i32, s: &str, style: u8) -> i32 {
        let palette = (style_palette(style) as u16) << 8;
        for ch in s.bytes() {
            if col >= 30 {
                break;
            }
            let glyph = if ch == b' ' { 48 } else { glyph_index(ch) };
            self.hud_cells[(row * 30 + col) as usize] = palette | glyph as u16;
            col += 1;
        }
        col
    }

    pub fn show_hud(&mut self, frame: &mut GraphicsFrame) {
        for (i, (&cell, previous)) in self
            .hud_cells
            .iter()
            .zip(self.last_hud.iter_mut())
            .enumerate()
        {
            if cell == *previous {
                continue;
            }
            let g = (cell & 255) as usize;
            let tile = if g >= 48 {
                &self.chrome[g - 48]
            } else {
                &self.font[g]
            };
            self.hud.set_tile_dynamic16(
                ((i % COLS) as i32, (i / COLS) as i32),
                tile,
                TileEffect::new(false, false, (cell >> 8) as u8),
            );
            *previous = cell;
        }
        self.hud.show(frame);
    }

    pub fn show_spark(&self, frame: &mut GraphicsFrame, x: i32, y: i32) {
        let mut obj = Object::new(self.spark.clone());
        obj.set_pos((x, y));
        Self::show(obj, frame);
    }

    fn show(obj: Object, frame: &mut GraphicsFrame) {
        let mut obj = obj;
        obj.set_priority(Priority::P1);
        obj.show(frame);
    }

    pub fn show_cursor(&self, frame: &mut GraphicsFrame, x: i32, y: i32) {
        let mut obj = Object::new(self.cursor.clone());
        obj.set_pos((x - 8, y));
        Self::show(obj, frame);
    }

    pub fn show_unit(
        &self,
        frame: &mut GraphicsFrame,
        kind: UnitKind,
        tribe: usize,
        x: i32,
        y: i32,
    ) {
        let mut obj = Object::new(self.unit_spr[kind as usize].clone());
        obj.set_palette(self.palettes[tribe.min(13)].clone());
        obj.set_pos((x, y));
        Self::show(obj, frame);
    }

    pub fn show_icon(
        &self,
        frame: &mut GraphicsFrame,
        icon: usize,
        x: i32,
        y: i32,
        tribe: Option<usize>,
    ) {
        let mut obj = Object::new(self.icon[icon.min(11)].clone());
        if let Some(t) = tribe {
            obj.set_palette(self.palettes[t].clone());
        }
        obj.set_pos((x, y));
        Self::show(obj, frame);
    }

    pub fn show_marker(&self, frame: &mut GraphicsFrame, x: i32, y: i32, attack: bool) {
        let spr = if attack {
            self.marker_hot.clone()
        } else {
            self.marker.clone()
        };
        let mut obj = Object::new(spr);
        obj.set_pos((x, y));
        Self::show(obj, frame);
    }

    pub fn show_hp(&self, frame: &mut GraphicsFrame, hp: i32, x: i32, y: i32) {
        let hp = hp.clamp(0, 99);
        let y = y - 6;
        if hp >= 10 {
            self.show_digit(frame, (hp / 10) as u8, x + 1, y);
            self.show_digit(frame, (hp % 10) as u8, x + 7, y);
        } else {
            self.show_digit(frame, hp as u8, x + 4, y);
        }
    }

    fn show_digit(&self, frame: &mut GraphicsFrame, d: u8, x: i32, y: i32) {
        let mut obj = Object::new(self.digit[d as usize % 10].clone());
        obj.set_pos((x, y));
        Self::show(obj, frame);
    }
}
