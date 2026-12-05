#![no_std]
#![no_main]

extern crate alloc;

mod gfx;

use agb::{
    display::GraphicsFrame,
    input::{Button, ButtonController},
    save::SaveError,
};
use core::cell::UnsafeCell;
use gfx::Gfx;
use polyfish_core::{
    self as pf, Action, AiPhase, AiThink, Difficulty, GameState, MapSize, MapType, Structure,
    Terrain, Tribe, UnitKind, MAX_CITIES, MAX_TILES, MAX_UNITS,
};

struct Ew<T>(UnsafeCell<T>);
unsafe impl<T> Sync for Ew<T> {}

#[link_section = ".ewram"]
static STATE: Ew<GameState> = Ew(UnsafeCell::new(GameState::empty()));
#[link_section = ".ewram"]
static SCRATCH: Ew<GameState> = Ew(UnsafeCell::new(GameState::empty()));
#[link_section = ".ewram"]
static AI: Ew<AiThink> = Ew(UnsafeCell::new(AiThink::idle()));

fn state() -> &'static mut GameState {
    unsafe { &mut *STATE.0.get() }
}
fn scratch() -> &'static mut GameState {
    unsafe { &mut *SCRATCH.0.get() }
}
fn ai() -> &'static mut AiThink {
    unsafe { &mut *AI.0.get() }
}

const MAGIC: [u8; 32] = *b"POLYFISH-MIGHT-GBA-SAVE-0001!!!!";

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct SaveFile {
    size: u8,
    map_type: u8,
    turn: u16,
    current: u8,
    seed: u32,
    over: u8,
    winner: u8,
    tie: u8,
    n_units: u8,
    n_cities: u8,
    tribe: [u8; 2],
    stars: [i16; 2],
    score: [i32; 2],
    techs: [u32; 2],
    pflags: [u8; 2],
    // serde only implements arrays up to length 32.
    tiles: [[u16; 32]; 6],
    tiles_tail: [u16; 4],
    units: [[u32; 32]; 2],
    unit_hp: [[i16; 32]; 2],
    cities: [u32; 16],
}

fn pack(g: &GameState) -> SaveFile {
    let mut flat = [0u16; MAX_TILES];
    for (i, t) in g.tiles.iter().enumerate() {
        let terr = t.terrain as u16;
        let res = t.resource as u16;
        let st = t.structure as u16;
        let road = if t.road { 1 } else { 0 };
        flat[i] = terr
            | (res << 3)
            | (st << 6)
            | (t.owner as u16) << 11
            | (t.explored as u16) << 13
            | road << 15;
    }
    let mut tiles = [[0u16; 32]; 6];
    for c in 0..6 {
        tiles[c].copy_from_slice(&flat[c * 32..c * 32 + 32]);
    }
    let mut tiles_tail = [0u16; 4];
    tiles_tail.copy_from_slice(&flat[192..196]);
    let mut units = [[0u32; 32]; 2];
    let mut unit_hp = [[0i16; 32]; 2];
    for (i, u) in g.units.iter().enumerate() {
        let word = (u.kind as u32)
            | (u.owner as u32) << 4
            | (u.tile as u32) << 8
            | (u.moved as u32) << 20
            | (u.attacked as u32) << 21
            | (u.veteran as u32) << 22
            | (u.converted as u32) << 23
            | (u.alive as u32) << 24;
        units[i / 32][i % 32] = word;
        unit_hp[i / 32][i % 32] = u.hp;
    }
    SaveFile {
        size: g.size as u8,
        map_type: g.map_type as u8,
        turn: g.turn,
        current: g.current,
        seed: g.seed,
        over: g.over as u8,
        winner: g.winner,
        tie: g.tie as u8,
        n_units: g.n_units,
        n_cities: g.n_cities,
        tribe: [g.players[0].tribe as u8, g.players[1].tribe as u8],
        stars: [g.players[0].stars, g.players[1].stars],
        score: [g.players[0].score, g.players[1].score],
        techs: [g.players[0].techs, g.players[1].techs],
        pflags: [flags_of(g, 0), flags_of(g, 1)],
        tiles,
        tiles_tail,
        units,
        unit_hp,
        cities: pack_cities(g),
    }
}

fn flags_of(g: &GameState, p: usize) -> u8 {
    let pl = &g.players[p];
    (pl.alive as u8) | (pl.opened as u8) << 1 | (pl.capital_lost as u8) << 2
}

fn pack_cities(g: &GameState) -> [u32; MAX_CITIES] {
    let mut cities = [0u32; MAX_CITIES];
    for (i, c) in g.cities.iter().enumerate() {
        cities[i] = (c.tile as u32)
            | (c.owner as u32) << 9
            | (c.level as u32) << 11
            | (c.population as u32) << 15
            | (c.progress as u8 as u32) << 20
            | (c.workshop as u32) << 24
            | (c.walls as u32) << 26
            | (c.parks as u32) << 27
            | (c.border as u32) << 29
            | (c.capital as u32) << 30
            | (c.alive as u32) << 31;
        // reward_pending stored in progress sign? use bit via workshop high. stash in parks unused.
        if c.reward_pending {
            cities[i] |= 1 << 23;
        }
    }
    cities
}

fn unpack(s: &SaveFile) -> GameState {
    let mut g = GameState::empty();
    g.size = if s.size >= 14 { 14 } else { 11 };
    g.map_type = MapType::ALL[(s.map_type as usize) % 6];
    g.turn = s.turn;
    g.current = s.current.min(1);
    g.seed = s.seed;
    g.over = s.over != 0;
    g.winner = s.winner;
    g.tie = s.tie != 0;
    g.n_units = s.n_units;
    g.n_cities = s.n_cities;
    for p in 0..2 {
        g.players[p].tribe = Tribe::from_u8(s.tribe[p]);
        g.players[p].stars = s.stars[p];
        g.players[p].score = s.score[p];
        g.players[p].techs = s.techs[p];
        g.players[p].alive = s.pflags[p] & 1 != 0;
        g.players[p].opened = s.pflags[p] & 2 != 0;
        g.players[p].capital_lost = s.pflags[p] & 4 != 0;
    }
    let n = g.tile_count();
    for i in 0..n {
        let w = if i < 192 {
            s.tiles[i / 32][i % 32]
        } else {
            s.tiles_tail[i - 192]
        };
        let terr = (w & 7) as u8;
        g.tiles[i].terrain = match terr {
            0 => Terrain::Water,
            1 => Terrain::Ocean,
            3 => Terrain::Forest,
            4 => Terrain::Mountain,
            _ => Terrain::Field,
        };
        g.tiles[i].resource = pf::Resource::from_u8(((w >> 3) & 7) as u8);
        let st = ((w >> 6) & 31) as u8;
        g.tiles[i].structure = Structure::from_u8(st);
        g.tiles[i].owner = ((w >> 11) & 3) as u8;
        if g.tiles[i].owner == 3 {
            g.tiles[i].owner = 255;
        }
        g.tiles[i].explored = ((w >> 13) & 3) as u8;
        g.tiles[i].road = w & (1 << 15) != 0;
    }
    for i in 0..MAX_UNITS {
        let w = s.units[i / 32][i % 32];
        g.units[i].kind = UnitKind::from_u8((w & 15) as u8);
        g.units[i].owner = ((w >> 4) & 15) as u8;
        g.units[i].tile = ((w >> 8) & 0x3ff) as u16;
        g.units[i].moved = w & (1 << 20) != 0;
        g.units[i].attacked = w & (1 << 21) != 0;
        g.units[i].veteran = w & (1 << 22) != 0;
        g.units[i].converted = w & (1 << 23) != 0;
        g.units[i].alive = w & (1 << 24) != 0;
        g.units[i].hp = s.unit_hp[i / 32][i % 32];
    }
    for i in 0..MAX_CITIES {
        let w = s.cities[i];
        g.cities[i].tile = (w & 0x1ff) as u16;
        g.cities[i].owner = ((w >> 9) & 3) as u8;
        g.cities[i].level = ((w >> 11) & 15) as u8;
        g.cities[i].population = ((w >> 15) & 31) as u8;
        g.cities[i].progress = ((w >> 20) & 7) as i8;
        g.cities[i].reward_pending = w & (1 << 23) != 0;
        g.cities[i].workshop = ((w >> 24) & 3) as u8;
        g.cities[i].walls = w & (1 << 26) != 0;
        g.cities[i].parks = ((w >> 27) & 3) as u8;
        g.cities[i].border = (((w >> 29) & 1) + 1) as u8;
        g.cities[i].capital = w & (1 << 30) != 0;
        g.cities[i].alive = w & (1 << 31) != 0;
        if g.cities[i].alive {
            let t = g.cities[i].tile as usize;
            if t < MAX_TILES {
                g.tiles[t].city = i as u8;
                g.tiles[t].structure = Structure::City;
            }
        }
    }
    g
}

// Resource::from_u8 may not exist. I'll add it if compile fails.

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Setup,
    Play,
    UnitMenu,
    CityMenu,
    BuildMenu,
    TrainMenu,
    RewardMenu,
    Tech,
    Pause,
    Over,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Aim {
    None,
    Move,
    Attack,
}

struct App {
    mode: Mode,
    field: u8,
    tribe: [u8; 2],
    map: u8,
    size: u8,
    diff: u8,
    seed: u32,
    cursor: i32,
    cam_x: i32,
    cam_y: i32,
    selected: Option<u8>,
    menu_i: u8,
    menu_len: u8,
    aim: Aim,
    hold: u8,
    note: u8,
    human: u8,
}

impl App {
    const fn new() -> Self {
        Self {
            mode: Mode::Setup,
            field: 0,
            tribe: [1, 2],
            map: 3,
            size: 0,
            diff: 1,
            seed: 1,
            cursor: 0,
            cam_x: 0,
            cam_y: 0,
            selected: None,
            menu_i: 0,
            menu_len: 1,
            aim: Aim::None,
            hold: 0,
            note: 0,
            human: 0,
        }
    }
}

#[agb::entry]
fn main(mut gba: agb::Gba) -> ! {
    let gfx = gfx::boot();
    let (p0, p1) = gfx::bg_palettes();
    let mut save = gba.save.init_sram::<()>(1, MAGIC).ok();
    let mut input = ButtonController::new();
    let mut app = App::new();
    let mut gfx = gfx;
    let mut graphics = gba.graphics.get();
    loop {
        input.update();
        let mut frame = graphics.frame();
        frame.set_background_palette(0, &p0);
        frame.set_background_palette(1, &p1);
        if app.mode == Mode::Setup {
            setup_input(&mut app, &input);
        } else if app.mode == Mode::Play && state().current != app.human && !state().over {
            run_ai(&mut app);
        } else {
            play_input(&mut app, &input, save.as_mut());
        }
        draw(&mut app, &mut gfx, &mut frame);
        frame.commit();
    }
}

fn setup_input(app: &mut App, input: &ButtonController) {
    if input.is_just_pressed(Button::Left) {
        app.field = app.field.saturating_sub(1);
    }
    if input.is_just_pressed(Button::Right) {
        app.field = (app.field + 1).min(5);
    }
    let dir = if input.is_just_pressed(Button::Up) {
        1
    } else if input.is_just_pressed(Button::Down) {
        -1
    } else {
        0
    };
    if dir != 0 {
        match app.field {
            0 => app.tribe[0] = (app.tribe[0] as i16 + dir).rem_euclid(12) as u8,
            1 => app.tribe[1] = (app.tribe[1] as i16 + dir).rem_euclid(12) as u8,
            2 => app.map = (app.map as i16 + dir).rem_euclid(6) as u8,
            3 => app.size ^= 1,
            4 => app.diff = (app.diff as i16 + dir).rem_euclid(3) as u8,
            _ => app.seed = app.seed.wrapping_add(dir as u32),
        }
    }
    if input.is_just_pressed(Button::L) {
        app.seed = app.seed.wrapping_sub(1);
    }
    if input.is_just_pressed(Button::R) {
        app.seed = app.seed.wrapping_add(1);
    }
    if input.is_just_pressed(Button::A) || input.is_just_pressed(Button::Start) {
        begin_match(app);
    }
}

fn begin_match(app: &mut App) {
    let size = if app.size == 0 { MapSize::Tiny } else { MapSize::Small };
    let map = MapType::ALL[app.map as usize % 6];
    let tribes = [Tribe::from_u8(app.tribe[0]), Tribe::from_u8(app.tribe[1])];
    *state() = pf::generate(size, map, tribes, app.seed);
    state().players[0].opened = true;
    app.mode = Mode::Play;
    app.cursor = state().cities[0].tile as i32;
    app.selected = None;
    app.aim = Aim::None;
    app.human = 0;
    app.note = 0;
    focus_camera(app);
}

fn play_input(app: &mut App, input: &ButtonController, save: Option<&mut agb::save::SaveSlotManager<()>>) {
    if state().over && app.mode == Mode::Play {
        app.mode = Mode::Over;
    }
    match app.mode {
        Mode::Pause => pause_input(app, input, save),
        Mode::Tech => {
            if input.is_just_pressed(Button::B) || input.is_just_pressed(Button::Select) {
                app.mode = Mode::Play;
            }
        }
        Mode::Over => {
            if input.is_just_pressed(Button::A) || input.is_just_pressed(Button::Start) {
                app.mode = Mode::Setup;
            }
        }
        Mode::UnitMenu | Mode::CityMenu | Mode::BuildMenu | Mode::TrainMenu | Mode::RewardMenu => {
            menu_input(app, input);
        }
        Mode::Play => map_input(app, input),
        Mode::Setup => {}
    }
}

fn map_input(app: &mut App, input: &ButtonController) {
    let dim = state().size;
    let mut cx = app.cursor % dim;
    let mut cy = app.cursor / dim;
    let repeat = {
        app.hold = app.hold.saturating_add(1);
        input.is_just_pressed(Button::Up)
            || input.is_just_pressed(Button::Down)
            || input.is_just_pressed(Button::Left)
            || input.is_just_pressed(Button::Right)
            || (app.hold > 8 && app.hold % 3 == 0)
    };
    if repeat {
        if input.is_pressed(Button::Up) { cy -= 1; }
        if input.is_pressed(Button::Down) { cy += 1; }
        if input.is_pressed(Button::Left) { cx -= 1; }
        if input.is_pressed(Button::Right) { cx += 1; }
    } else if !input.is_pressed(Button::Up | Button::Down | Button::Left | Button::Right) {
        app.hold = 0;
    }
    cx = cx.clamp(0, dim - 1);
    cy = cy.clamp(0, dim - 1);
    app.cursor = cy * dim + cx;
    focus_camera(app);

    if input.is_just_pressed(Button::Start) {
        app.mode = Mode::Pause;
        app.menu_i = 0;
        app.menu_len = 4;
        return;
    }
    if input.is_just_pressed(Button::Select) {
        app.mode = Mode::Tech;
        return;
    }
    if input.is_just_pressed(Button::L) || input.is_just_pressed(Button::R) {
        cycle_unit(app, input.is_just_pressed(Button::R));
        return;
    }
    if input.is_just_pressed(Button::B) {
        if app.aim != Aim::None || app.selected.is_some() {
            app.aim = Aim::None;
            app.selected = None;
        }
        return;
    }
    if input.is_just_pressed(Button::A) {
        confirm_map(app);
    }
}

fn confirm_map(app: &mut App) {
    let g = state();
    let tile = app.cursor as usize;
    if let Some(uid) = app.selected {
        if app.aim == Aim::Move {
            if pf::rules::apply(g, Action::Move { uid, to: tile as u16 }) {
                app.aim = Aim::None;
                app.note = 1;
            }
            return;
        }
        if app.aim == Aim::Attack {
            if pf::rules::apply(g, Action::Attack { uid, to: tile as u16 }) {
                app.aim = Aim::None;
                app.selected = None;
                app.note = 2;
            }
            return;
        }
    }
    if let Some(uid) = g.unit_at(tile) {
        if g.units[uid].owner == g.current && g.units[uid].alive {
            app.selected = Some(uid as u8);
            app.mode = Mode::UnitMenu;
            app.menu_i = 0;
            app.menu_len = 6;
            app.aim = Aim::None;
            return;
        }
    }
    if let Some(cid) = g.city_at(tile) {
        if g.cities[cid].owner == g.current {
            app.selected = Some(cid as u8);
            if g.cities[cid].reward_pending {
                app.mode = Mode::RewardMenu;
                app.menu_len = 4;
            } else {
                app.mode = Mode::CityMenu;
                app.menu_len = 8;
            }
            app.menu_i = 0;
            return;
        }
    }
    app.selected = None;
}

fn menu_input(app: &mut App, input: &ButtonController) {
    if input.is_just_pressed(Button::Up) {
        app.menu_i = if app.menu_i == 0 { app.menu_len - 1 } else { app.menu_i - 1 };
    }
    if input.is_just_pressed(Button::Down) {
        app.menu_i = (app.menu_i + 1) % app.menu_len.max(1);
    }
    if input.is_just_pressed(Button::B) {
        app.mode = Mode::Play;
        app.aim = Aim::None;
        return;
    }
    if !input.is_just_pressed(Button::A) {
        return;
    }
    match app.mode {
        Mode::UnitMenu => unit_menu_confirm(app),
        Mode::CityMenu => city_menu_confirm(app),
        Mode::TrainMenu => {
            let kind = train_kind(app.menu_i);
            if let Some(city) = app.selected {
                if pf::rules::apply(state(), Action::Train { city, kind: kind as u8 }) {
                    app.note = 3;
                }
            }
            app.mode = Mode::Play;
        }
        Mode::BuildMenu => {
            let st = build_kind(app.menu_i);
            if let Some(uid) = app.selected {
                if pf::rules::apply(state(), Action::Build { uid, structure: st as u8 }) {
                    app.note = 4;
                    app.selected = None;
                }
            }
            app.mode = Mode::Play;
        }
        Mode::RewardMenu => {
            if let Some(city) = app.selected {
                let _ = pf::rules::apply(state(), Action::Reward { city, kind: app.menu_i });
            }
            app.mode = Mode::Play;
        }
        _ => app.mode = Mode::Play,
    }
}

fn unit_menu_confirm(app: &mut App) {
    let Some(uid) = app.selected else {
        app.mode = Mode::Play;
        return;
    };
    match app.menu_i {
        0 => {
            app.aim = Aim::Move;
            app.mode = Mode::Play;
        }
        1 => {
            app.aim = Aim::Attack;
            app.mode = Mode::Play;
        }
        2 => {
            let _ = pf::rules::apply(state(), Action::Capture { uid });
            app.mode = Mode::Play;
            app.selected = None;
        }
        3 => {
            let _ = pf::rules::apply(state(), Action::Harvest { uid });
            app.mode = Mode::Play;
        }
        4 => {
            app.mode = Mode::BuildMenu;
            app.menu_i = 0;
            app.menu_len = 8;
        }
        5 => {
            let g = state();
            if g.units[uid as usize].kind == UnitKind::MindBender {
                // convert the first adjacent enemy, else heal
                let from = g.units[uid as usize].tile as usize;
                let (x, y) = pf::xy(from, g.size);
                let mut done = false;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if done || (dx == 0 && dy == 0) || !g.in_bounds(x + dx, y + dy) {
                            continue;
                        }
                        let ni = pf::idx(x + dx, y + dy, g.size);
                        if let Some(o) = g.unit_at(ni) {
                            if g.units[o].owner != g.current {
                                done = pf::rules::apply(g, Action::Convert { uid, to: ni as u16 });
                            }
                        }
                    }
                }
            } else {
                let _ = pf::rules::apply(state(), Action::Recover { uid });
            }
            app.mode = Mode::Play;
        }
        _ => app.mode = Mode::Play,
    }
}

fn city_menu_confirm(app: &mut App) {
    match app.menu_i {
        0 => {
            app.mode = Mode::TrainMenu;
            app.menu_i = 0;
            app.menu_len = 8;
        }
        1 => {
            if let Some(city) = app.selected {
                let _ = pf::rules::apply(state(), Action::Reward { city, kind: 1 });
            }
            app.mode = Mode::Play;
        }
        _ => {
            let tech = city_tech(app.menu_i);
            if pf::rules::apply(state(), Action::Research { tech }) {
                app.note = 5;
            }
            app.mode = Mode::Play;
        }
    }
}

fn train_kind(i: u8) -> UnitKind {
    match i {
        1 => UnitKind::Rider,
        2 => UnitKind::Knight,
        3 => UnitKind::Defender,
        4 => UnitKind::Swordsman,
        5 => UnitKind::Archer,
        6 => UnitKind::Catapult,
        7 => UnitKind::MindBender,
        _ => UnitKind::Warrior,
    }
}

fn build_kind(i: u8) -> Structure {
    match i {
        1 => Structure::Farm,
        2 => Structure::Mine,
        3 => Structure::Lumber,
        4 => Structure::Port,
        5 => Structure::Temple,
        6 => Structure::Road,
        7 => Structure::Market,
        _ => Structure::Windmill,
    }
}

fn city_tech(i: u8) -> u8 {
    match i {
        2 => pf::TECH_RIDING,
        3 => pf::TECH_CLIMBING,
        4 => pf::TECH_HUNTING,
        5 => pf::TECH_FISHING,
        6 => pf::TECH_ORGANIZATION,
        _ => pf::TECH_ARCHERY,
    }
}

fn pause_input(app: &mut App, input: &ButtonController, save: Option<&mut agb::save::SaveSlotManager<()>>) {
    if input.is_just_pressed(Button::Up) {
        app.menu_i = if app.menu_i == 0 { app.menu_len - 1 } else { app.menu_i - 1 };
    }
    if input.is_just_pressed(Button::Down) {
        app.menu_i = (app.menu_i + 1) % app.menu_len;
    }
    if input.is_just_pressed(Button::B) {
        app.mode = Mode::Play;
        return;
    }
    if !input.is_just_pressed(Button::A) {
        return;
    }
    match app.menu_i {
        0 => {
            let _ = pf::rules::apply(state(), Action::EndTurn);
            app.mode = Mode::Play;
            app.selected = None;
            app.aim = Aim::None;
            maybe_ai(app);
        }
        1 => {
            if let Some(slot) = save {
                let file = pack(state());
                app.note = if slot.write(0, &file, &()).is_ok() { 7 } else { 8 };
            }
            app.mode = Mode::Play;
        }
        2 => {
            if let Some(slot) = save {
                match slot.read::<SaveFile>(0) {
                    Ok(file) => {
                        *state() = unpack(&file);
                        app.note = 9;
                        app.mode = Mode::Play;
                        app.cursor = 0;
                    }
                    Err(SaveError::SlotEmpty) => app.note = 8,
                    Err(_) => app.note = 8,
                }
            }
        }
        _ => {
            app.mode = Mode::Setup;
        }
    }
}

fn maybe_ai(app: &mut App) {
    if !state().over && state().current != app.human {
        ai().begin(state(), Difficulty::from_u8(app.diff));
    }
}

fn run_ai(app: &mut App) {
    let thinking = ai();
    if thinking.phase == AiPhase::Idle {
        thinking.begin(state(), Difficulty::from_u8(app.diff));
    }
    if thinking.phase == AiPhase::Thinking {
        thinking.step(state(), scratch());
    }
    if thinking.phase == AiPhase::Ready {
        let action = thinking.ready;
        let _ = pf::rules::apply(state(), action);
        thinking.phase = AiPhase::Idle;
        if !matches!(action, Action::EndTurn) && !state().over && state().current != app.human {
            // continue the same turn next frames
        } else if state().over {
            app.mode = Mode::Over;
        }
    }
}

fn cycle_unit(app: &mut App, next: bool) {
    let g = state();
    let start = app.selected.map(|s| s as i32).unwrap_or(-1);
    let mut found = None;
    if next {
        for i in 0..MAX_UNITS as i32 {
            let id = ((start + 1 + i) as usize) % MAX_UNITS;
            let u = g.units[id];
            if u.alive && u.owner == g.current && !u.moved && !u.attacked {
                found = Some(id);
                break;
            }
        }
    } else {
        for i in 0..MAX_UNITS as i32 {
            let id = ((start - 1 - i).rem_euclid(MAX_UNITS as i32)) as usize;
            let u = g.units[id];
            if u.alive && u.owner == g.current && !u.moved && !u.attacked {
                found = Some(id);
                break;
            }
        }
    }
    if let Some(id) = found {
        app.selected = Some(id as u8);
        app.cursor = g.units[id].tile as i32;
        app.aim = Aim::Move;
        focus_camera(app);
    }
}

fn focus_camera(app: &mut App) {
    let dim = state().size;
    let cx = (app.cursor % dim) * gfx::TILE;
    let cy = (app.cursor / dim) * gfx::TILE;
    let view_w = 240;
    let view_h = 144;
    let map_w = dim * gfx::TILE;
    let map_h = dim * gfx::TILE;
    app.cam_x = (cx - view_w / 2 + 8).clamp(0, (map_w - view_w).max(0));
    app.cam_y = (cy - view_h / 2 + 8).clamp(0, (map_h - view_h).max(0));
}

fn draw(app: &mut App, gfx: &mut Gfx, frame: &mut GraphicsFrame) {
    if app.mode == Mode::Setup {
        draw_setup(app, gfx, frame);
        return;
    }
    let g = state();
    let dim = g.size;
    let viewer = app.human;
    gfx.fill_map(5);
    for y in 0..dim {
        for x in 0..dim {
            let i = (y * dim + x) as usize;
            let tile = &g.tiles[i];
            let seen = tile.explored & (1 << viewer) != 0;
            let terrain = if seen { Some(tile.terrain) } else { None };
            let kind = gfx::terrain_index(terrain, tile.road && seen, false);
            gfx.blit_map_cell(x * 2, y * 2, kind, 0);
        }
    }
    gfx.map.set_scroll_pos((app.cam_x, app.cam_y));
    gfx.map.show(frame);

    let mut sprites = 0;
    if app.aim != Aim::None {
        if let Some(uid) = app.selected {
            mark_range(app, gfx, frame, uid, &mut sprites);
        }
    }
    for y in 0..dim {
        for x in 0..dim {
            if sprites > 90 {
                break;
            }
            let i = (y * dim + x) as usize;
            let sx = x * gfx::TILE - app.cam_x;
            let sy = y * gfx::TILE - app.cam_y;
            if sx < -16 || sy < -16 || sx > 240 || sy > 160 {
                continue;
            }
            let tile = &g.tiles[i];
            if tile.explored & (1 << viewer) == 0 {
                continue;
            }
            if let Some(icon) = gfx::structure_icon(tile.structure) {
                gfx.show_icon(frame, icon, sx, sy);
                sprites += 1;
            }
            if let Some(uid) = g.unit_at(i) {
                let u = g.units[uid];
                if u.owner == viewer || pf::sees(g, viewer, i) {
                    gfx.show_unit(frame, u.kind, u.owner as usize, sx, sy);
                    sprites += 1;
                }
            }
        }
    }
    let cx = (app.cursor % dim) * gfx::TILE - app.cam_x;
    let cy = (app.cursor / dim) * gfx::TILE - app.cam_y;
    gfx.show_cursor(frame, cx, cy);

    gfx.clear_hud();
    draw_hud(app, gfx);
    draw_modal(app, gfx);
    gfx.hud.set_scroll_pos((0, 0));
    gfx.hud.show(frame);
}

fn mark_range(app: &App, gfx: &Gfx, frame: &mut GraphicsFrame, uid: u8, sprites: &mut i32) {
    let g = state();
    let dim = g.size;
    if app.aim == Aim::Move {
        let mut dist = [255u8; MAX_TILES];
        pf::rules::reach(g, uid as usize, &mut dist);
        for i in 0..g.tile_count() {
            if *sprites > 40 {
                break;
            }
            if pf::rules::can_stop(g, uid as usize, i, &dist) {
                let x = (i as i32 % dim) * gfx::TILE - app.cam_x;
                let y = (i as i32 / dim) * gfx::TILE - app.cam_y;
                gfx.show_marker(frame, x, y, false);
                *sprites += 1;
            }
        }
    } else if app.aim == Aim::Attack {
        let from = g.units[uid as usize].tile as usize;
        for i in 0..g.tile_count() {
            if *sprites > 40 {
                break;
            }
            if pf::rules::attack_in_range(g, uid as usize, from, i) {
                let x = (i as i32 % dim) * gfx::TILE - app.cam_x;
                let y = (i as i32 / dim) * gfx::TILE - app.cam_y;
                gfx.show_marker(frame, x, y, true);
                *sprites += 1;
            }
        }
    }
}

fn draw_hud(app: &App, gfx: &mut Gfx) {
    let g = state();
    let p = g.current as usize;
    let spt = pf::rules::income_of(g, g.current);
    let mut line = [0u8; 30];
    let tribe = g.players[p].tribe.name();
    let n = write_hud(&mut line, g.players[p].stars as i32, spt, g.turn, g.players[p].score, tribe);
    let text = core::str::from_utf8(&line[..n]).unwrap_or("POLYFISH");
    gfx.text(0, 0, text);
    if g.current != app.human && !g.over {
        gfx.text(0, 1, "AI THINKING");
    } else if app.note == 7 {
        gfx.text(20, 1, "SAVED");
    } else if app.note == 8 {
        gfx.text(18, 1, "NO SAVE");
    } else if app.note == 9 {
        gfx.text(20, 1, "LOADED");
    }
}

fn write_hud(buf: &mut [u8], stars: i32, spt: i32, turn: u16, score: i32, tribe: &str) -> usize {
    let mut n = 0;
    for b in tribe.bytes().take(8) {
        buf[n] = b;
        n += 1;
    }
    buf[n] = b' ';
    n += 1;
    buf[n] = b'*';
    n += 1;
    n = write_num(buf, n, stars);
    buf[n] = b'+';
    n += 1;
    n = write_num(buf, n, spt);
    buf[n] = b' ';
    n += 1;
    buf[n] = b'T';
    n += 1;
    buf[n] = b':';
    n += 1;
    n = write_num(buf, n, turn as i32);
    buf[n] = b'/';
    n += 1;
    n = write_num(buf, n, 30);
    buf[n] = b' ';
    n += 1;
    n = write_num(buf, n, score);
    n
}

fn write_num(buf: &mut [u8], mut n: usize, mut v: i32) -> usize {
    if n >= buf.len() {
        return n;
    }
    if v < 0 {
        buf[n] = b'-';
        n += 1;
        v = -v;
    }
    let mut tmp = [0u8; 8];
    let mut t = 0;
    if v == 0 {
        tmp[0] = b'0';
        t = 1;
    }
    while v > 0 && t < 8 {
        tmp[t] = b'0' + (v % 10) as u8;
        v /= 10;
        t += 1;
    }
    while t > 0 && n < buf.len() {
        t -= 1;
        buf[n] = tmp[t];
        n += 1;
    }
    n
}

fn draw_setup(app: &App, gfx: &mut Gfx, frame: &mut GraphicsFrame) {
    gfx.clear_hud();
    gfx.text(8, 1, "POLYFISH");
    gfx.text(4, 3, "1V1 MIGHT");
    gfx.text(1, 6, "YOU");
    gfx.text(6, 6, Tribe::from_u8(app.tribe[0]).name());
    gfx.text(1, 8, "FOE");
    gfx.text(6, 8, Tribe::from_u8(app.tribe[1]).name());
    gfx.text(1, 10, "MAP");
    gfx.text(6, 10, MapType::ALL[app.map as usize % 6].name());
    gfx.text(1, 12, "SIZE");
    gfx.text(6, 12, if app.size == 0 { "TINY 11" } else { "SMALL 14" });
    gfx.text(1, 14, "AI");
    gfx.text(6, 14, Difficulty::from_u8(app.diff).name());
    gfx.text(1, 16, "SEED");
    let mut num = [b' '; 8];
    let n = write_num(&mut num, 0, app.seed as i32);
    gfx.text(6, 16, core::str::from_utf8(&num[..n]).unwrap_or("0"));
    let y = 6 + app.field as i32 * 2;
    if y <= 16 {
        gfx.text(0, y, ">");
    }
    gfx.text(2, 18, "A START   LR SEED");
    gfx.fill_map(1);
    gfx.hud.show(frame);
    // Still show an empty map layer so the first mode switch is valid.
    gfx.map.show(frame);
}

fn draw_modal(app: &App, gfx: &mut Gfx) {
    match app.mode {
        Mode::UnitMenu => {
            gfx.panel(16, 4, 14, 10);
            gfx.text(17, 5, "UNIT");
            const ITEMS: [&str; 6] = ["MOVE", "ATTACK", "CAPTURE", "HARVEST", "BUILD", "HEAL/WAIT"];
            for (i, item) in ITEMS.iter().enumerate() {
                if i == app.menu_i as usize {
                    gfx.text(17, 6 + i as i32, ">");
                }
                gfx.text(18, 6 + i as i32, item);
            }
        }
        Mode::CityMenu => {
            gfx.panel(14, 4, 16, 10);
            gfx.text(15, 5, "CITY");
            const ITEMS: [&str; 8] = ["TRAIN", "BORDER", "RIDING", "CLIMB", "HUNT", "FISH", "ORGANIZE", "ARCHERY"];
            for (i, item) in ITEMS.iter().enumerate() {
                if i == app.menu_i as usize {
                    gfx.text(15, 6 + i as i32, ">");
                }
                gfx.text(16, 6 + i as i32, item);
            }
        }
        Mode::TrainMenu => {
            gfx.panel(14, 3, 16, 12);
            gfx.text(15, 4, "TRAIN");
            const ITEMS: [&str; 8] = ["WARRIOR2", "RIDER3", "KNIGHT8", "DEFENDER3", "SWORD5", "ARCHER3", "CATAPULT8", "MIND5"];
            for (i, item) in ITEMS.iter().enumerate() {
                if i == app.menu_i as usize {
                    gfx.text(15, 5 + i as i32, ">");
                }
                gfx.text(16, 5 + i as i32, item);
            }
        }
        Mode::BuildMenu => {
            gfx.panel(14, 3, 16, 12);
            gfx.text(15, 4, "BUILD");
            const ITEMS: [&str; 8] = ["WINDMILL", "FARM", "MINE", "LUMBER", "PORT", "TEMPLE", "ROAD", "MARKET"];
            for (i, item) in ITEMS.iter().enumerate() {
                if i == app.menu_i as usize {
                    gfx.text(15, 5 + i as i32, ">");
                }
                gfx.text(16, 5 + i as i32, item);
            }
        }
        Mode::RewardMenu => {
            gfx.panel(12, 6, 18, 8);
            gfx.text(13, 7, "LEVEL UP");
            const ITEMS: [&str; 4] = ["WORKSHOP", "BORDER", "WALLS", "GIANT"];
            for (i, item) in ITEMS.iter().enumerate() {
                if i == app.menu_i as usize {
                    gfx.text(13, 8 + i as i32, ">");
                }
                gfx.text(14, 8 + i as i32, item);
            }
        }
        Mode::Pause => {
            gfx.panel(8, 6, 16, 8);
            gfx.text(9, 7, "PAUSE");
            const ITEMS: [&str; 4] = ["END TURN", "SAVE SRAM", "LOAD SRAM", "QUIT"];
            for (i, item) in ITEMS.iter().enumerate() {
                if i == app.menu_i as usize {
                    gfx.text(9, 8 + i as i32, ">");
                }
                gfx.text(10, 8 + i as i32, item);
            }
        }
        Mode::Tech => {
            gfx.panel(1, 3, 28, 16);
            gfx.text(2, 4, "TECH AND SCORE");
            let g = state();
            for p in 0..2 {
                let y = 6 + p as i32 * 6;
                gfx.text(2, y, g.players[p].tribe.name());
                let mut buf = [0u8; 20];
                let n = write_num(&mut buf, 0, g.players[p].score);
                gfx.text(12, y, core::str::from_utf8(&buf[..n]).unwrap_or("0"));
                let mut col = 2;
                let mut row = y + 1;
                for t in 0..pf::N_TECHS {
                    if g.players[p].techs & (1 << t) != 0 {
                        gfx.text(col, row, pf::TECHS[t].name);
                        row += 1;
                        if row > y + 4 {
                            row = y + 1;
                            col = 16;
                        }
                    }
                }
            }
            gfx.text(2, 18, "B CLOSE");
        }
        Mode::Over => {
            gfx.panel(6, 6, 18, 6);
            if state().tie {
                gfx.text(8, 8, "TURN LIMIT TIE");
            } else if state().winner == app.human {
                gfx.text(8, 8, "VICTORY");
            } else {
                gfx.text(8, 8, "DEFEAT");
            }
            gfx.text(7, 10, "A NEW MATCH");
        }
        _ => {}
    }
}
