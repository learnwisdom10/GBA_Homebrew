//! Code-generated 4bpp tiles, a bitmap font, and tribe-coloured sprites.

use agb::display::{
    Palette16, Rgb, Rgb15,
    object::{DynamicSprite16, Object, PaletteVram, Size, SpriteVram},
    tiled::{DynamicTile16, RegularBackground, RegularBackgroundSize, TileEffect, TileFormat},
    Priority,
};
use polyfish_core::{Structure, Terrain, UnitKind};

pub const TILE: i32 = 16;

pub struct Gfx {
    pub map: RegularBackground,
    pub hud: RegularBackground,
    pub font: [DynamicTile16; 48],
    pub terrain: [[DynamicTile16; 4]; 8],
    pub cursor: SpriteVram,
    pub unit_spr: [SpriteVram; 13],
    pub marker: SpriteVram,
    pub icon: [SpriteVram; 8],
    pub palettes: [PaletteVram; 13],
    pub bar: DynamicTile16,
}

fn rgb(r: u8, g: u8, b: u8) -> Rgb15 {
    Rgb::new(r, g, b).to_rgb15()
}

fn pal(colors: [Rgb15; 16]) -> Palette16 {
    Palette16::new(colors)
}

pub fn boot() -> Gfx {
    let mut bg0 = pal([
        rgb(0, 0, 0),
        rgb(8, 12, 28),
        rgb(232, 236, 240),
        rgb(48, 104, 196),
        rgb(16, 48, 120),
        rgb(72, 156, 64),
        rgb(28, 92, 40),
        rgb(120, 116, 112),
        rgb(168, 132, 72),
        rgb(92, 88, 128),
        rgb(196, 164, 96),
        rgb(196, 64, 48),
        rgb(240, 208, 72),
        rgb(240, 240, 248),
        rgb(40, 160, 72),
        rgb(20, 24, 36),
    ]);
    let bg1 = pal([
        rgb(0, 0, 0),
        rgb(12, 18, 36),
        rgb(240, 236, 220),
        rgb(240, 208, 72),
        rgb(96, 196, 255),
        rgb(220, 84, 72),
        rgb(120, 220, 120),
        rgb(180, 180, 200),
        rgb(0, 0, 0),
        rgb(0, 0, 0),
        rgb(0, 0, 0),
        rgb(0, 0, 0),
        rgb(0, 0, 0),
        rgb(0, 0, 0),
        rgb(0, 0, 0),
        rgb(0, 0, 0),
    ]);

    let mut map = RegularBackground::new(Priority::P1, RegularBackgroundSize::Background32x32, TileFormat::FourBpp);
    let mut hud = RegularBackground::new(Priority::P0, RegularBackgroundSize::Background32x32, TileFormat::FourBpp);

    let mut font = core::array::from_fn(|_| DynamicTile16::new().fill_with(0));
    for (i, tile) in font.iter_mut().enumerate() {
        draw_glyph(tile, i as u8);
    }
    let mut terrain = core::array::from_fn(|_| core::array::from_fn(|_| DynamicTile16::new().fill_with(0)));
    for kind in 0..8 {
        paint_terrain(&mut terrain[kind], kind as u8);
    }

    // Background palettes are applied on the first frame. Stash nothing here.
    let _ = (&mut bg0, &bg1);

    let cursor_buf = {
        let mut s = DynamicSprite16::new(Size::S16x16);
        s.clear(0);
        for i in 0..16 {
            s.set_pixel(i, 0, 12);
            s.set_pixel(i, 15, 12);
            s.set_pixel(0, i, 12);
            s.set_pixel(15, i, 12);
            if i > 1 && i < 14 {
                s.set_pixel(i, 1, 13);
                s.set_pixel(i, 14, 13);
            }
        }
        s
    };
    let marker_buf = {
        let mut s = DynamicSprite16::new(Size::S8x8);
        s.clear(0);
        for y in 2..6 {
            for x in 2..6 {
                s.set_pixel(x, y, 1);
            }
        }
        s
    };
    let mut unit_buf: [DynamicSprite16; 13] =
        core::array::from_fn(|_| DynamicSprite16::new(Size::S16x16));
    for (i, s) in unit_buf.iter_mut().enumerate() {
        s.clear(0);
        paint_unit(s, UnitKind::from_u8(i as u8));
    }
    let mut icon_buf: [DynamicSprite16; 8] =
        core::array::from_fn(|_| DynamicSprite16::new(Size::S16x16));
    for (i, s) in icon_buf.iter_mut().enumerate() {
        s.clear(0);
        paint_icon(s, i as u8);
    }

    let tribe_colors: [Rgb15; 12] = [
        rgb(180, 40, 40),
        rgb(48, 88, 200),
        rgb(40, 110, 70),
        rgb(210, 150, 40),
        rgb(40, 150, 170),
        rgb(90, 140, 50),
        rgb(180, 140, 60),
        rgb(70, 70, 90),
        rgb(200, 120, 40),
        rgb(150, 90, 180),
        rgb(40, 130, 90),
        rgb(190, 90, 50),
    ];
    let mut palettes = core::array::from_fn(|i| {
        let body = if i < 12 { tribe_colors[i] } else { rgb(220, 220, 230) };
        let p = pal([
            rgb(0, 0, 0),
            rgb(80, 220, 90),
            rgb(220, 60, 50),
            rgb(250, 220, 80),
            body,
            rgb(240, 236, 220),
            rgb(20, 16, 24),
            rgb(120, 80, 40),
            rgb(90, 160, 220),
            rgb(200, 200, 210),
            rgb(40, 40, 48),
            rgb(255, 255, 255),
            rgb(240, 208, 64),
            rgb(16, 16, 16),
            rgb(0, 0, 0),
            rgb(0, 0, 0),
        ]);
        PaletteVram::new_single(&p).expect("obj pal")
    });
    let ui = palettes[12].clone().single().expect("single pal");
    let cursor = cursor_buf.to_vram(ui.clone());
    let marker = marker_buf.to_vram(ui.clone());
    let unit_spr = core::array::from_fn(|i| unit_buf[i].to_vram(ui.clone()));
    let icon = core::array::from_fn(|i| icon_buf[i].to_vram(ui.clone()));

    let bar = DynamicTile16::new().fill_with(1);
    // Store background palette colours by painting through the first frame in `main`.
    // We keep the palette values by re-setting them from `bg_palettes()`.
    Gfx {
        map,
        hud,
        font,
        terrain,
        cursor,
        unit_spr,
        marker,
        icon,
        palettes,
        bar,
    }
}

pub fn bg_palettes() -> (Palette16, Palette16) {
    (
        pal([
            rgb(0, 0, 0),
            rgb(8, 12, 28),
            rgb(232, 236, 240),
            rgb(48, 104, 196),
            rgb(16, 48, 120),
            rgb(72, 156, 64),
            rgb(28, 92, 40),
            rgb(120, 116, 112),
            rgb(168, 132, 72),
            rgb(92, 88, 128),
            rgb(196, 164, 96),
            rgb(196, 64, 48),
            rgb(240, 208, 72),
            rgb(240, 240, 248),
            rgb(40, 160, 72),
            rgb(20, 24, 36),
        ]),
        pal([
            rgb(0, 0, 0),
            rgb(12, 18, 36),
            rgb(240, 236, 220),
            rgb(240, 208, 72),
            rgb(96, 196, 255),
            rgb(220, 84, 72),
            rgb(120, 220, 120),
            rgb(180, 180, 200),
            rgb(0, 0, 0),
            rgb(0, 0, 0),
            rgb(0, 0, 0),
            rgb(0, 0, 0),
            rgb(0, 0, 0),
            rgb(0, 0, 0),
            rgb(0, 0, 0),
            rgb(0, 0, 0),
        ]),
    )
}

fn set_px(tile: &mut DynamicTile16, x: usize, y: usize, c: u8) {
    if x < 8 && y < 8 {
        tile.set_pixel(x, y, c);
    }
}

fn paint_terrain(quad: &mut [DynamicTile16; 4], kind: u8) {
    // kind: 0 water 1 ocean 2 field 3 forest 4 mountain 5 fog 6 road 7 city-ground
    for ty in 0..2 {
        for tx in 0..2 {
            let tile = &mut quad[ty * 2 + tx];
            for y in 0..8 {
                for x in 0..8 {
                    let gx = tx * 8 + x;
                    let gy = ty * 8 + y;
                    let c = terrain_pixel(kind, gx, gy);
                    tile.set_pixel(x, y, c);
                }
            }
        }
    }
}

fn terrain_pixel(kind: u8, x: usize, y: usize) -> u8 {
    let edge = x == 0 || y == 0 || x == 15 || y == 15;
    match kind {
        0 => {
            if (x + y) % 7 == 0 { 13 } else { 3 }
        }
        1 => {
            if (x * 3 + y) % 9 == 0 { 3 } else { 4 }
        }
        2 => {
            if edge { 6 } else if (x + y) % 8 == 0 { 14 } else { 5 }
        }
        3 => {
            if edge { 6 } else if (x % 4 == 1 && y % 4 == 1) { 6 } else { 5 }
        }
        4 => {
            if y > 10 || edge { 15 } else if y + x / 3 > 8 { 7 } else { 2 }
        }
        5 => {
            if (x / 2 + y / 2) % 2 == 0 { 9 } else { 15 }
        }
        6 => {
            if y > 5 && y < 10 || x > 5 && x < 10 { 10 } else { 5 }
        }
        _ => {
            if edge { 12 } else { 8 }
        }
    }
}

fn paint_unit(s: &mut DynamicSprite16, kind: UnitKind) {
    // Body block with a silhouette so the twelve units read differently.
    for y in 3..13 {
        for x in 3..13 {
            s.set_pixel(x, y, 4);
        }
    }
    match kind {
        UnitKind::Warrior => {
            for y in 2..8 { s.set_pixel(8, y, 5); }
        }
        UnitKind::Rider => {
            for x in 2..14 { s.set_pixel(x, 11, 6); }
        }
        UnitKind::Knight => {
            for x in 5..11 { s.set_pixel(x, 2, 12); }
        }
        UnitKind::Defender => {
            for y in 4..12 { s.set_pixel(4, y, 5); s.set_pixel(11, y, 5); }
        }
        UnitKind::Swordsman => {
            for y in 1..12 { s.set_pixel(12, y, 11); }
        }
        UnitKind::Archer => {
            for x in 3..13 { s.set_pixel(x, 4, 5); }
        }
        UnitKind::Catapult => {
            for x in 4..12 { s.set_pixel(x, 12, 6); }
        }
        UnitKind::MindBender => {
            s.set_pixel(6, 6, 12);
            s.set_pixel(9, 6, 12);
        }
        UnitKind::Giant => {
            for y in 1..15 { for x in 2..14 { if x < 4 || x > 11 || y < 4 { s.set_pixel(x, y, 4); } } }
        }
        UnitKind::Raft | UnitKind::Scout | UnitKind::Rammer | UnitKind::Bomber => {
            for x in 3..13 { s.set_pixel(x, 12, 8); s.set_pixel(x, 13, 6); }
        }
    }
    s.set_pixel(6, 6, 6);
    s.set_pixel(9, 6, 6);
}

fn paint_icon(s: &mut DynamicSprite16, kind: u8) {
    match kind {
        0 => {
            // village
            for y in 6..13 { for x in 4..12 { s.set_pixel(x, y, 7); } }
            for i in 0..5 { s.set_pixel(8 - i, 6 - i, 2); s.set_pixel(8 + i, 6 - i, 2); }
        }
        1 => {
            // city
            for y in 5..14 { for x in 3..13 { s.set_pixel(x, y, 5); } }
            for x in 5..11 { s.set_pixel(x, 3, 12); }
        }
        2 => {
            // ruin
            for y in 8..14 { for x in 3..13 { s.set_pixel(x, y, 7); } }
            s.set_pixel(6, 6, 9);
            s.set_pixel(9, 5, 9);
        }
        3 => {
            for y in 4..12 { for x in 6..10 { s.set_pixel(x, y, 1); } }
        }
        4 => {
            for x in 3..13 { s.set_pixel(x, 8, 12); }
        }
        _ => {
            for y in 4..12 { for x in 4..12 { s.set_pixel(x, y, 3); } }
        }
    }
}

pub fn terrain_index(terrain: Option<Terrain>, road: bool, city: bool) -> usize {
    if terrain.is_none() {
        return 5;
    }
    if city {
        return 7;
    }
    if road {
        return 6;
    }
    match terrain.unwrap() {
        Terrain::Water => 0,
        Terrain::Ocean => 1,
        Terrain::Field => 2,
        Terrain::Forest => 3,
        Terrain::Mountain => 4,
    }
}

pub fn structure_icon(structure: Structure) -> Option<usize> {
    match structure {
        Structure::Village => Some(0),
        Structure::City => Some(1),
        Structure::Ruin => Some(2),
        Structure::Farm | Structure::Lumber | Structure::Windmill => Some(3),
        Structure::Mine | Structure::Forge | Structure::Sawmill | Structure::Market => Some(4),
        Structure::Port | Structure::Temple | Structure::ForestTemple | Structure::MountainTemple | Structure::WaterTemple => Some(5),
        _ => None,
    }
}

const GLYPHS: [&[u8]; 48] = [
    &[0, 0, 0, 0, 0, 0, 0],                         // space
    &[0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],     // A
    &[0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],     // B
    &[0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],     // C
    &[0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],     // D
    &[0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],     // E
    &[0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],     // F
    &[0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0E],     // G
    &[0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],     // H
    &[0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],     // I
    &[0x01, 0x01, 0x01, 0x01, 0x11, 0x11, 0x0E],     // J
    &[0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],     // K
    &[0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],     // L
    &[0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],     // M
    &[0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],     // N
    &[0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],     // O
    &[0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],     // P
    &[0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],     // Q
    &[0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],     // R
    &[0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],     // S
    &[0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],     // T
    &[0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],     // U
    &[0x11, 0x11, 0x11, 0x11, 0x0A, 0x0A, 0x04],     // V
    &[0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],     // W
    &[0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],     // X
    &[0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],     // Y
    &[0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],     // Z
    &[0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],     // 0
    &[0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],     // 1
    &[0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],     // 2
    &[0x0E, 0x11, 0x01, 0x06, 0x01, 0x11, 0x0E],     // 3
    &[0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],     // 4
    &[0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],     // 5
    &[0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],     // 6
    &[0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],     // 7
    &[0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],     // 8
    &[0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],     // 9
    &[0x00, 0x00, 0x04, 0x00, 0x04, 0x00, 0x00],     // :
    &[0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],     // !
    &[0x00, 0x04, 0x00, 0x04, 0x04, 0x04, 0x04],     // +
    &[0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],     // -
    &[0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],     // .
    &[0x04, 0x0E, 0x1F, 0x04, 0x04, 0x04, 0x04],     // star-ish
    &[0x01, 0x02, 0x04, 0x08, 0x10, 0x00, 0x00],     // /
    &[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],     // _
    &[0x0A, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00],     // "
    &[0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F],     // question-ish unused
    &[0, 0, 0, 0, 0, 0, 0],                         // pad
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
            if row & (1 << (4 - x)) != 0 {
                set_px(tile, x + 1, y, 2);
            }
        }
    }
}

impl Gfx {
    pub fn fill_map(&mut self, kind: usize) {
        let effect = TileEffect::new(false, false, 0);
        let tile = &self.terrain[kind.min(7)][0] as *const DynamicTile16;
        for y in 0..32 {
            for x in 0..32 {
                // terrain and the background are separate; the tile stays live for the loop.
                self.map.set_tile_dynamic16((x, y), unsafe { &*tile }, effect);
            }
        }
    }

    pub fn blit_map_cell(&mut self, hx: i32, hy: i32, kind: usize, pal: u8) {
        let effect = TileEffect::new(false, false, pal);
        let quad = &self.terrain[kind.min(7)];
        self.map.set_tile_dynamic16((hx, hy), &quad[0], effect);
        self.map.set_tile_dynamic16((hx + 1, hy), &quad[1], effect);
        self.map.set_tile_dynamic16((hx, hy + 1), &quad[2], effect);
        self.map.set_tile_dynamic16((hx + 1, hy + 1), &quad[3], effect);
    }

    pub fn clear_hud(&mut self) {
        let blank = &self.font[0];
        let effect = TileEffect::new(false, false, 1);
        for y in 0..20 {
            for x in 0..30 {
                self.hud.set_tile_dynamic16((x, y), blank, effect);
            }
        }
    }

    pub fn text(&mut self, col: i32, row: i32, s: &str) {
        let effect = TileEffect::new(false, false, 1);
        let mut x = col;
        for ch in s.bytes() {
            if x >= 30 {
                break;
            }
            let g = glyph_index(ch);
            self.hud.set_tile_dynamic16((x, row), &self.font[g], effect);
            x += 1;
        }
    }

    pub fn panel(&mut self, x0: i32, y0: i32, w: i32, h: i32) {
        let effect = TileEffect::new(false, false, 1);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                self.hud.set_tile_dynamic16((x, y), &self.bar, effect);
            }
        }
    }

    pub fn show_cursor(&self, frame: &mut agb::display::GraphicsFrame, x: i32, y: i32) {
        let mut obj = Object::new(self.cursor.clone());
        obj.set_pos((x, y));
        obj.show(frame);
    }

    pub fn show_unit(&self, frame: &mut agb::display::GraphicsFrame, kind: UnitKind, tribe: usize, x: i32, y: i32) {
        let mut obj = Object::new(self.unit_spr[kind as usize].clone());
        obj.set_palette(self.palettes[tribe.min(11)].clone());
        obj.set_pos((x, y));
        obj.show(frame);
    }

    pub fn show_icon(&self, frame: &mut agb::display::GraphicsFrame, icon: usize, x: i32, y: i32) {
        let mut obj = Object::new(self.icon[icon.min(7)].clone());
        obj.set_pos((x, y));
        obj.show(frame);
    }

    pub fn show_marker(&self, frame: &mut agb::display::GraphicsFrame, x: i32, y: i32, attack: bool) {
        let mut obj = Object::new(self.marker.clone());
        obj.set_pos((x + 4, y + 4));
        if attack {
            obj.set_palette(self.palettes[0].clone());
        }
        obj.show(frame);
    }
}
