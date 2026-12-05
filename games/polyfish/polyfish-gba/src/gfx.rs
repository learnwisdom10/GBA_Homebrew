//! Isometric 4bpp board. Shared world palette, starfield void, faceted land.

use agb::display::{
    GraphicsFrame, Palette16, Priority, Rgb, Rgb15,
    object::{DynamicSprite16, Object, PaletteVram, Size, SpriteVram},
    tiled::{DynamicTile16, RegularBackground, RegularBackgroundSize, TileEffect, TileFormat},
};
use alloc::boxed::Box;
use polyfish_core::{Resource, Structure, UnitKind};

pub const VIEW_Y: i32 = 8;
pub const VIEW_H: i32 = 136;

pub const STY_NORM: u8 = 0;
pub const STY_PICK: u8 = 1;
pub const STY_GOLD: u8 = 2;
pub const STY_GOOD: u8 = 3;
pub const STY_DIM: u8 = 4;
pub const STY_BAD: u8 = 5;

const COLS: usize = 30;
const ROWS: usize = 20;
const HALF: [i32; 8] = [2, 4, 6, 8, 8, 6, 4, 2];

pub struct Gfx {
    pub map: RegularBackground,
    pub hud: RegularBackground,
    font: [DynamicTile16; 48],
    canvas: Box<[DynamicTile16]>,
    bar: DynamicTile16,
    cursor: SpriteVram,
    unit_spr: [SpriteVram; 13],
    marker: SpriteVram,
    marker_hot: SpriteVram,
    icon: [SpriteVram; 12],
    digit: [SpriteVram; 10],
    palettes: [PaletteVram; 13],
}

/// Explored cell for the isometric rasterizer. `kind` 0 stays starfield.
#[derive(Clone, Copy)]
pub struct IsoCell {
    pub kind: u8,
    pub owner: u8,
    pub road: bool,
}

fn rgb(r: u8, g: u8, b: u8) -> Rgb15 {
    Rgb::new(r, g, b).to_rgb15()
}

fn pal(colors: [Rgb15; 16]) -> Palette16 {
    Palette16::new(colors)
}

fn world_pal() -> Palette16 {
    pal([
        rgb(0, 0, 0),
        rgb(5, 6, 14),
        rgb(232, 238, 248),
        rgb(168, 112, 36),
        rgb(236, 186, 72),
        rgb(132, 170, 204),
        rgb(230, 242, 252),
        rgb(112, 98, 62),
        rgb(186, 164, 104),
        rgb(16, 78, 34),
        rgb(52, 148, 62),
        rgb(248, 252, 255),
        rgb(120, 78, 40),
        rgb(32, 78, 160),
        rgb(140, 196, 230),
        rgb(96, 60, 32),
    ])
}

fn hud_pal(paper: Rgb15, ink: Rgb15) -> Palette16 {
    let mut c = [rgb(0, 0, 0); 16];
    c[1] = paper;
    c[2] = ink;
    pal(c)
}

pub fn apply_bg(frame: &mut GraphicsFrame) {
    let paper = rgb(8, 10, 18);
    let pals = [
        world_pal(),
        hud_pal(paper, rgb(242, 238, 228)),
        hud_pal(rgb(36, 104, 220), rgb(255, 255, 255)),
        hud_pal(paper, rgb(242, 196, 64)),
        hud_pal(paper, rgb(96, 220, 128)),
        hud_pal(paper, rgb(120, 128, 148)),
        hud_pal(paper, rgb(255, 96, 88)),
    ];
    for (i, p) in pals.iter().enumerate() {
        frame.set_background_palette(i as u8, p);
    }
}

/// Top point of map cell `(col, row)`. The diamond is drawn below this point.
pub fn tile_top(col: i32, row: i32, dim: i32) -> (i32, i32) {
    let origin_y = 76 - (dim - 1) * 4;
    (120 + (col - row) * 8, origin_y + (col + row) * 4)
}

/// Top-left of a 16×16 sprite centered on that diamond.
pub fn anchor(col: i32, row: i32, dim: i32) -> (i32, i32) {
    let (x, y) = tile_top(col, row, dim);
    (x - 8, y - 4)
}

pub fn boot() -> Gfx {
    let map = RegularBackground::new(
        Priority::P1,
        RegularBackgroundSize::Background32x32,
        TileFormat::FourBpp,
    );
    let hud = RegularBackground::new(
        Priority::P0,
        RegularBackgroundSize::Background32x32,
        TileFormat::FourBpp,
    );

    let mut font = core::array::from_fn(|_| DynamicTile16::new().fill_with(0));
    for (i, tile) in font.iter_mut().enumerate() {
        draw_glyph(tile, i as u8);
    }

    let mut canvas = alloc::vec::Vec::with_capacity(COLS * ROWS);
    for _ in 0..(COLS * ROWS) {
        canvas.push(DynamicTile16::new().fill_with(1));
    }
    let canvas = canvas.into_boxed_slice();
    let bar = DynamicTile16::new().fill_with(1);

    let tribe_colors: [Rgb15; 12] = [
        rgb(196, 48, 42),
        rgb(46, 96, 214),
        rgb(36, 110, 78),
        rgb(214, 154, 36),
        rgb(32, 156, 176),
        rgb(78, 150, 48),
        rgb(168, 120, 210),
        rgb(88, 90, 104),
        rgb(214, 112, 36),
        rgb(150, 78, 186),
        rgb(36, 140, 96),
        rgb(176, 78, 42),
    ];
    let palettes = core::array::from_fn(|i| {
        let body = if i < 12 { tribe_colors[i] } else { rgb(232, 236, 242) };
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

    let mut cursor_buf = DynamicSprite16::new(Size::S16x16);
    cursor_buf.clear(0);
    paint_ellipse(&mut cursor_buf, 12, true);

    let mut move_ring = DynamicSprite16::new(Size::S16x16);
    move_ring.clear(0);
    paint_ellipse(&mut move_ring, 8, false);
    let mut hot_ring = DynamicSprite16::new(Size::S16x16);
    hot_ring.clear(0);
    paint_ellipse(&mut hot_ring, 2, false);

    let mut unit_buf: [DynamicSprite16; 13] = core::array::from_fn(|_| DynamicSprite16::new(Size::S16x16));
    for (i, s) in unit_buf.iter_mut().enumerate() {
        s.clear(0);
        paint_unit(s, UnitKind::from_u8(i as u8));
    }
    let mut icon_buf: [DynamicSprite16; 12] = core::array::from_fn(|_| DynamicSprite16::new(Size::S16x16));
    for (i, s) in icon_buf.iter_mut().enumerate() {
        s.clear(0);
        paint_icon(s, i as u8);
    }
    let mut digit_buf: [DynamicSprite16; 10] = core::array::from_fn(|_| DynamicSprite16::new(Size::S8x8));
    for (i, s) in digit_buf.iter_mut().enumerate() {
        s.clear(0);
        paint_digit(s, i as u8);
    }

    let mut gfx = Gfx {
        map,
        hud,
        font,
        canvas,
        bar,
        cursor: cursor_buf.to_vram(ui.clone()),
        unit_spr: core::array::from_fn(|i| unit_buf[i].to_vram(palettes[12].clone().single().expect("pal"))),
        marker: move_ring.to_vram(ui.clone()),
        marker_hot: hot_ring.to_vram(ui.clone()),
        icon: core::array::from_fn(|i| icon_buf[i].to_vram(ui.clone())),
        digit: core::array::from_fn(|i| digit_buf[i].to_vram(ui.clone())),
        palettes,
    };
    gfx.attach();
    gfx.clear_stars();
    gfx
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

fn figure(s: &mut DynamicSprite16, wide: bool) {
    srect(s, 6, 2, 4, 3, 5);
    spx(s, 7, 3, 6);
    spx(s, 9, 3, 6);
    let body_w = if wide { 6 } else { 4 };
    let body_x = 8 - body_w / 2;
    srect(s, body_x, 5, body_w, 4, 4);
    srect(s, body_x, 9, 2, 4, 4);
    srect(s, body_x + body_w - 2, 9, 2, 4, 4);
    spx(s, body_x - 1, 6, 4);
    spx(s, body_x + body_w, 6, 4);
    srect(s, body_x, 13, 2, 1, 10);
    srect(s, body_x + body_w - 2, 13, 2, 1, 10);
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
        0 => {
            for i in 0..5 {
                spx(s, 8 - i, 6 - i, 13);
                spx(s, 8 + i, 6 - i, 13);
                spx(s, 8 - i, 7 - i, 13);
                spx(s, 8 + i, 7 - i, 13);
            }
            srect(s, 4, 7, 8, 6, 7);
            srect(s, 7, 9, 2, 4, 6);
        }
        1 => {
            srect(s, 3, 6, 10, 8, 9);
            srect(s, 4, 3, 8, 3, 13);
            spx(s, 8, 1, 12);
            spx(s, 7, 2, 12);
            spx(s, 9, 2, 12);
            spx(s, 8, 2, 12);
            srect(s, 7, 9, 2, 5, 6);
            spx(s, 5, 8, 15);
            spx(s, 10, 8, 15);
        }
        2 => {
            srect(s, 4, 8, 3, 5, 9);
            srect(s, 9, 6, 3, 7, 9);
            srect(s, 3, 12, 10, 2, 10);
            spx(s, 6, 5, 11);
        }
        3 => {
            srect(s, 6, 5, 4, 4, 2);
            spx(s, 7, 4, 14);
            spx(s, 8, 9, 14);
            spx(s, 5, 7, 1);
        }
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
        5 => {
            srect(s, 5, 7, 6, 3, 15);
            spx(s, 11, 8, 15);
            spx(s, 4, 8, 11);
            spx(s, 7, 8, 6);
        }
        6 => {
            srect(s, 4, 7, 7, 3, 7);
            srect(s, 9, 5, 3, 3, 7);
            spx(s, 11, 6, 6);
            srect(s, 5, 10, 1, 3, 6);
            srect(s, 8, 10, 1, 3, 6);
        }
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
        Structure::Temple | Structure::ForestTemple | Structure::MountainTemple | Structure::WaterTemple => {
            Some(10)
        }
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
    &[0x00, 0x04, 0x00, 0x04, 0x04, 0x04, 0x04],
    &[0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
    &[0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
    &[0x04, 0x0E, 0x1F, 0x04, 0x04, 0x04, 0x04],
    &[0x01, 0x02, 0x04, 0x08, 0x10, 0x00, 0x00],
    &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
    &[0x0A, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00],
    &[0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F],
    &[0, 0, 0, 0, 0, 0, 0],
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
                tile.set_pixel(x + 1, y, 2);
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
        _ => 1,
    }
}

fn fill_solid(tile: &mut DynamicTile16, colour: u8) {
    let colour_index = u32::from(colour & 15);
    let mut value = 0u32;
    for i in 0..8 {
        value |= colour_index << (i * 4);
    }
    tile.data_mut().fill(value);
}

impl Gfx {
    fn attach(&mut self) {
        let effect = TileEffect::new(false, false, 0);
        for y in 0..ROWS {
            for x in 0..COLS {
                let tile = &self.canvas[y * COLS + x] as *const DynamicTile16;
                self.map.set_tile_dynamic16((x as i32, y as i32), unsafe { &*tile }, effect);
            }
        }
    }

    pub fn clear_stars(&mut self) {
        for (i, tile) in self.canvas.iter_mut().enumerate() {
            fill_solid(tile, 1);
            let h = (i as u32).wrapping_mul(1103515245).wrapping_add(12345);
            if h % 11 == 0 {
                tile.set_pixel(((h >> 8) & 7) as usize, ((h >> 16) & 7) as usize, 2);
            }
            if h % 29 == 0 {
                tile.set_pixel(((h >> 4) & 7) as usize, ((h >> 12) & 7) as usize, 2);
            }
        }
    }

    fn px(&mut self, x: i32, y: i32, c: u8) {
        if (0..240).contains(&x) && (0..160).contains(&y) {
            let ti = (y as usize / 8) * COLS + (x as usize / 8);
            self.canvas[ti].set_pixel((x as usize) % 8, (y as usize) % 8, c);
        }
    }

    pub fn redraw(&mut self, dim: i32, cells: &[IsoCell]) {
        self.clear_stars();
        let n = dim;
        if n <= 0 || cells.len() < (n * n) as usize {
            return;
        }
        for sum in 0..(n * 2) {
            for row in 0..n {
                let col = sum - row;
                if !(0..n).contains(&col) {
                    continue;
                }
                let cell = &cells[(row * n + col) as usize];
                if cell.kind == 0 {
                    continue;
                }
                self.diamond(col, row, n, cell);
                self.road(col, row, n, cells);
            }
        }
        for sum in 0..(n * 2) {
            for row in 0..n {
                let col = sum - row;
                if !(0..n).contains(&col) {
                    continue;
                }
                let cell = &cells[(row * n + col) as usize];
                self.feature(col, row, n, cell);
            }
        }
    }

    fn diamond(&mut self, col: i32, row: i32, dim: i32, cell: &IsoCell) {
        let (shade, light) = match cell.kind {
            1 => (13, 14),
            2 => (13, 13),
            _ => match cell.owner {
                0 => (3, 4),
                1 => (5, 6),
                _ => (7, 8),
            },
        };
        let (tx, ty) = tile_top(col, row, dim);
        let flip = (col * 3 + row) & 1 == 0;
        for y in 0..8 {
            let half = HALF[y as usize];
            for dx in -half..half {
                let edge = dx == -half || dx == half - 1 || y == 0 || y == 7;
                let lit = if flip { dx >= 0 } else { dx < 0 };
                let c = if edge { shade } else if lit { light } else { shade };
                self.px(tx + dx, ty + y, c);
            }
        }
        let land = cell.kind >= 3;
        if land && (col == dim - 1 || row == dim - 1) {
            for extra in 1..=3 {
                let c = if extra == 3 { 12 } else { 15 };
                for dx in -2..2 {
                    self.px(tx + dx, ty + 7 + extra, c);
                }
            }
        }
    }

    fn road(&mut self, col: i32, row: i32, dim: i32, cells: &[IsoCell]) {
        let here = &cells[(row * dim + col) as usize];
        if !here.road {
            return;
        }
        let (tx, ty) = tile_top(col, row, dim);
        let x0 = tx;
        let y0 = ty + 4;
        self.px(x0, y0, 12);
        let steps = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        for (dc, dr) in steps {
            let nc = col + dc;
            let nr = row + dr;
            if !(0..dim).contains(&nc) || !(0..dim).contains(&nr) {
                continue;
            }
            if !cells[(nr * dim + nc) as usize].road {
                continue;
            }
            let x1 = x0 + (dc - dr) * 8;
            let y1 = y0 + (dc + dr) * 4;
            let steps_n = 4;
            for i in 1..=steps_n {
                self.px(x0 + (x1 - x0) * i / (steps_n * 2), y0 + (y1 - y0) * i / (steps_n * 2), 12);
            }
        }
    }

    fn feature(&mut self, col: i32, row: i32, dim: i32, cell: &IsoCell) {
        let (tx, ty) = tile_top(col, row, dim);
        match cell.kind {
            4 => {
                self.pine(tx - 3, ty - 1);
                self.pine(tx + 3, ty + 1);
            }
            5 => {
                let (body, tip) = match cell.owner {
                    0 => (3, 4),
                    1 => (6, 11),
                    _ => (7, 8),
                };
                self.peak(tx, ty - 2, body, tip);
            }
            3 if cell.owner == 0 && (col * 5 + row * 3) % 4 == 0 => self.palm(tx, ty + 3),
            _ => {}
        }
    }

    fn pine(&mut self, x: i32, y: i32) {
        for i in 0..5 {
            let h = i / 2;
            for dx in -h..=h {
                self.px(x + dx, y + i, if dx < 0 { 9 } else { 10 });
            }
        }
        self.px(x, y + 5, 15);
    }

    fn peak(&mut self, x: i32, y: i32, body: u8, tip: u8) {
        for i in 0..6 {
            let h = (5 - i) / 2;
            for dx in -h..=h {
                self.px(x + dx, y + i, if i < 2 { tip } else { body });
            }
        }
    }

    fn palm(&mut self, x: i32, y: i32) {
        self.px(x, y, 15);
        self.px(x, y - 1, 15);
        self.px(x - 2, y - 2, 10);
        self.px(x + 2, y - 2, 10);
        self.px(x, y - 2, 9);
        self.px(x - 1, y - 3, 10);
        self.px(x + 1, y - 3, 10);
    }

    pub fn clear_hud(&mut self) {
        let effect = TileEffect::new(false, false, 1);
        let blank = &self.font[0] as *const DynamicTile16;
        for y in 0..20 {
            for x in 0..30 {
                self.hud.set_tile_dynamic16((x, y), unsafe { &*blank }, effect);
            }
        }
    }

    pub fn solid(&mut self) {
        let effect = TileEffect::new(false, false, 1);
        let bar = &self.bar as *const DynamicTile16;
        for y in 0..20 {
            for x in 0..30 {
                self.hud.set_tile_dynamic16((x, y), unsafe { &*bar }, effect);
            }
        }
    }

    pub fn bar_row(&mut self, row: i32) {
        let effect = TileEffect::new(false, false, 1);
        let bar = &self.bar as *const DynamicTile16;
        for x in 0..30 {
            self.hud.set_tile_dynamic16((x, row), unsafe { &*bar }, effect);
        }
    }

    pub fn panel(&mut self, x0: i32, y0: i32, w: i32, h: i32) {
        let effect = TileEffect::new(false, false, 1);
        let bar = &self.bar as *const DynamicTile16;
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                self.hud.set_tile_dynamic16((x, y), unsafe { &*bar }, effect);
            }
        }
    }

    pub fn text_at(&mut self, mut col: i32, row: i32, s: &str, style: u8) -> i32 {
        let effect = TileEffect::new(false, false, style_palette(style));
        for ch in s.bytes() {
            if col >= 30 {
                break;
            }
            let g = glyph_index(ch);
            let tile = &self.font[g] as *const DynamicTile16;
            self.hud.set_tile_dynamic16((col, row), unsafe { &*tile }, effect);
            col += 1;
        }
        col
    }

    pub fn text(&mut self, col: i32, row: i32, s: &str) {
        self.text_at(col, row, s, STY_NORM);
    }

    fn show(obj: Object, frame: &mut GraphicsFrame) {
        let mut obj = obj;
        obj.set_priority(Priority::P1);
        obj.show(frame);
    }

    pub fn show_cursor(&self, frame: &mut GraphicsFrame, x: i32, y: i32) {
        let mut obj = Object::new(self.cursor.clone());
        obj.set_pos((x, y));
        Self::show(obj, frame);
    }

    pub fn show_unit(&self, frame: &mut GraphicsFrame, kind: UnitKind, tribe: usize, x: i32, y: i32) {
        let mut obj = Object::new(self.unit_spr[kind as usize].clone());
        obj.set_palette(self.palettes[tribe.min(11)].clone());
        obj.set_pos((x, y));
        Self::show(obj, frame);
    }

    pub fn show_icon(&self, frame: &mut GraphicsFrame, icon: usize, x: i32, y: i32) {
        let mut obj = Object::new(self.icon[icon.min(11)].clone());
        obj.set_pos((x, y));
        Self::show(obj, frame);
    }

    pub fn show_marker(&self, frame: &mut GraphicsFrame, x: i32, y: i32, attack: bool) {
        let spr = if attack { self.marker_hot.clone() } else { self.marker.clone() };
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
