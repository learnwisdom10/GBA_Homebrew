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
    self as pf, Action, AiPhase, AiThink, Difficulty, GameState, MapSize, MapType, Resource,
    Structure, Terrain, Tribe, UnitKind, MAX_CITIES, MAX_TILES, MAX_UNITS,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cmd {
    Move,
    Attack,
    Capture,
    Harvest,
    Build,
    Wait,
    Bend,
    Train,
    Study,
    Workshop,
    Border,
    Walls,
    Giant,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Setup,
    Play,
    Pick,
    Pause,
    Tech,
    Over,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Aim {
    None,
    Move,
    Attack,
    Bend,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Train,
    Build,
    Tech,
    Reward,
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
    map_stamp: u32,
    void: bool,
    selected: Option<u8>,
    menu_i: u8,
    aim: Aim,
    hold: u8,
    note: u8,
    human: u8,
    cmds: [Cmd; 8],
    cmd_n: u8,
    pick: Pick,
    opts: [u8; 16],
    opt_n: u8,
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
            map_stamp: u32::MAX,
            void: true,
            selected: None,
            menu_i: 0,
            aim: Aim::None,
            hold: 0,
            note: 0,
            human: 0,
            cmds: [Cmd::Wait; 8],
            cmd_n: 0,
            pick: Pick::Train,
            opts: [0; 16],
            opt_n: 0,
        }
    }
}

#[agb::entry]
fn main(mut gba: agb::Gba) -> ! {
    let gfx = gfx::boot();
    let mut save = gba.save.init_sram::<()>(1, MAGIC).ok();
    let mut input = ButtonController::new();
    let mut app = App::new();
    let mut gfx = gfx;
    let mut graphics = gba.graphics.get();
    loop {
        input.update();
        if app.note != 0
            && (input.is_just_pressed(Button::A)
                || input.is_just_pressed(Button::B)
                || input.is_just_pressed(Button::Left)
                || input.is_just_pressed(Button::Right)
                || input.is_just_pressed(Button::Up)
                || input.is_just_pressed(Button::Down))
        {
            app.note = 0;
        }
        let mut frame = graphics.frame();
        gfx::apply_bg(&mut frame);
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
    app.cmd_n = 0;
    app.human = 0;
    app.note = 0;
    app.map_stamp = u32::MAX;
}

fn play_input(app: &mut App, input: &ButtonController, save: Option<&mut agb::save::SaveSlotManager<()>>) {
    if state().over && matches!(app.mode, Mode::Play | Mode::Pick) {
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
                app.void = false;
            }
        }
        Mode::Pick => pick_input(app, input),
        Mode::Play => map_input(app, input),
        Mode::Setup => {}
    }
}

fn map_input(app: &mut App, input: &ButtonController) {
    let choosing = app.cmd_n > 0 && app.aim == Aim::None;
    if choosing {
        if input.is_just_pressed(Button::Left) {
            app.menu_i = if app.menu_i == 0 { app.cmd_n - 1 } else { app.menu_i - 1 };
        }
        if input.is_just_pressed(Button::Right) {
            app.menu_i = (app.menu_i + 1) % app.cmd_n;
        }
    } else {
        nudge_cursor(app, input);
    }

    if input.is_just_pressed(Button::Start) && app.aim == Aim::None {
        end_turn(app);
        return;
    }
    if input.is_just_pressed(Button::Select) && app.aim == Aim::None {
        app.mode = Mode::Pause;
        app.menu_i = 0;
        return;
    }
    if input.is_just_pressed(Button::L) || input.is_just_pressed(Button::R) {
        cycle_unit(app, input.is_just_pressed(Button::R));
        return;
    }
    if input.is_just_pressed(Button::B) {
        if app.aim != Aim::None {
            app.aim = Aim::None;
            if let Some(uid) = app.selected {
                fill_unit_cmds(app, uid);
            }
        } else {
            app.selected = None;
            app.cmd_n = 0;
        }
        return;
    }
    if input.is_just_pressed(Button::A) {
        confirm_map(app);
    }
}

fn nudge_cursor(app: &mut App, input: &ButtonController) {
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
        if input.is_pressed(Button::Up) {
            cy -= 1;
        }
        if input.is_pressed(Button::Down) {
            cy += 1;
        }
        if input.is_pressed(Button::Left) {
            cx -= 1;
        }
        if input.is_pressed(Button::Right) {
            cx += 1;
        }
    } else if !input.is_pressed(Button::Up | Button::Down | Button::Left | Button::Right) {
        app.hold = 0;
    }
    cx = cx.clamp(0, dim - 1);
    cy = cy.clamp(0, dim - 1);
    app.cursor = cy * dim + cx;
}

fn confirm_map(app: &mut App) {
    let g = state();
    let tile = app.cursor as usize;
    if let Some(uid) = app.selected {
        if app.aim == Aim::Move {
            if pf::rules::apply(g, Action::Move { uid, to: tile as u16 }) {
                after_unit(app, uid);
            } else {
                app.note = 6;
            }
            return;
        }
        if app.aim == Aim::Attack {
            if pf::rules::apply(g, Action::Attack { uid, to: tile as u16 }) {
                clear_select(app);
                app.note = 2;
            } else {
                app.note = 6;
            }
            return;
        }
        if app.aim == Aim::Bend {
            if pf::rules::apply(g, Action::Convert { uid, to: tile as u16 }) {
                clear_select(app);
                app.note = 2;
            } else {
                app.note = 6;
            }
            return;
        }
        if app.cmd_n > 0 {
            run_cmd(app, app.cmds[app.menu_i as usize]);
            return;
        }
    }
    if let Some(uid) = g.unit_at(tile) {
        if g.units[uid].owner == g.current && g.units[uid].alive {
            fill_unit_cmds(app, uid as u8);
            if app.cmd_n == 0 {
                app.note = 6;
                app.selected = None;
            } else {
                app.selected = Some(uid as u8);
                app.menu_i = 0;
                app.aim = Aim::None;
            }
            return;
        }
    }
    if let Some(cid) = g.city_at(tile) {
        if g.cities[cid].owner == g.current {
            fill_city_cmds(app, cid as u8);
            if app.cmd_n == 0 {
                app.note = 6;
            } else {
                app.selected = Some(cid as u8);
                app.menu_i = 0;
            }
            return;
        }
    }
    clear_select(app);
}

fn run_cmd(app: &mut App, cmd: Cmd) {
    let Some(id) = app.selected else {
        return;
    };
    match cmd {
        Cmd::Move => app.aim = Aim::Move,
        Cmd::Attack => app.aim = Aim::Attack,
        Cmd::Bend => app.aim = Aim::Bend,
        Cmd::Capture => {
            if pf::rules::apply(state(), Action::Capture { uid: id }) {
                clear_select(app);
                app.note = 1;
            } else {
                app.note = 6;
            }
        }
        Cmd::Harvest => {
            if pf::rules::apply(state(), Action::Harvest { uid: id }) {
                after_unit(app, id);
                app.note = 1;
            } else {
                app.note = 6;
            }
        }
        Cmd::Wait => {
            if pf::rules::apply(state(), Action::Recover { uid: id }) {
                clear_select(app);
            } else {
                app.note = 6;
            }
        }
        Cmd::Build => open_pick(app, Pick::Build),
        Cmd::Train => open_pick(app, Pick::Train),
        Cmd::Study => open_pick(app, Pick::Tech),
        Cmd::Workshop | Cmd::Border | Cmd::Walls | Cmd::Giant => {
            let kind = match cmd {
                Cmd::Border => 1,
                Cmd::Walls => 2,
                Cmd::Giant => 3,
                _ => 0,
            };
            if pf::rules::apply(state(), Action::Reward { city: id, kind }) {
                clear_select(app);
                app.note = 11;
            } else {
                app.note = 6;
            }
        }
        _ => {}
    }
}

fn open_pick(app: &mut App, pick: Pick) {
    let Some(id) = app.selected else {
        return;
    };
    app.pick = pick;
    app.opt_n = match pick {
        Pick::Train => fill_train(state(), id, &mut app.opts),
        Pick::Build => fill_build(state(), id, &mut app.opts),
        Pick::Tech => fill_tech(state(), &mut app.opts),
        Pick::Reward => 0,
    };
    if app.opt_n == 0 {
        app.note = 6;
        return;
    }
    app.menu_i = 0;
    app.mode = Mode::Pick;
}

fn pick_input(app: &mut App, input: &ButtonController) {
    if input.is_just_pressed(Button::Left) {
        app.menu_i = if app.menu_i == 0 { app.opt_n - 1 } else { app.menu_i - 1 };
    }
    if input.is_just_pressed(Button::Right) {
        app.menu_i = (app.menu_i + 1) % app.opt_n.max(1);
    }
    if input.is_just_pressed(Button::B) {
        app.mode = Mode::Play;
        return;
    }
    if !input.is_just_pressed(Button::A) {
        return;
    }
    let Some(id) = app.selected else {
        app.mode = Mode::Play;
        return;
    };
    let opt = app.opts[app.menu_i as usize];
    let ok = match app.pick {
        Pick::Train => pf::rules::apply(state(), Action::Train { city: id, kind: opt }),
        Pick::Build => pf::rules::apply(state(), Action::Build { uid: id, structure: opt }),
        Pick::Tech => pf::rules::apply(state(), Action::Research { tech: opt }),
        Pick::Reward => false,
    };
    if ok {
        app.note = match app.pick {
            Pick::Train => 3,
            Pick::Build => 4,
            Pick::Tech => 5,
            Pick::Reward => 11,
        };
        clear_select(app);
    } else {
        app.note = 10;
    }
    app.mode = Mode::Play;
}

fn after_unit(app: &mut App, uid: u8) {
    app.aim = Aim::None;
    let u = state().units[uid as usize];
    if u.alive && u.owner == state().current {
        fill_unit_cmds(app, uid);
        if app.cmd_n > 0 {
            app.selected = Some(uid);
            app.menu_i = 0;
            return;
        }
    }
    clear_select(app);
}

fn clear_select(app: &mut App) {
    app.selected = None;
    app.cmd_n = 0;
    app.aim = Aim::None;
    app.menu_i = 0;
}

fn fill_unit_cmds(app: &mut App, uid: u8) {
    app.cmd_n = 0;
    app.menu_i = 0;
    let g = state();
    let id = uid as usize;
    if id >= MAX_UNITS || !g.units[id].alive {
        return;
    }
    let push = |app: &mut App, c: Cmd| {
        if (app.cmd_n as usize) < app.cmds.len() {
            app.cmds[app.cmd_n as usize] = c;
            app.cmd_n += 1;
        }
    };
    if can_move(g, id) {
        push(app, Cmd::Move);
    }
    if any_attack(g, id) {
        push(app, Cmd::Attack);
    }
    if can_capture(g, id) {
        push(app, Cmd::Capture);
    }
    if can_harvest(g, id) {
        push(app, Cmd::Harvest);
    }
    if fill_build(g, uid, &mut [0; 16]) > 0 {
        push(app, Cmd::Build);
    }
    if can_bend(g, id) {
        push(app, Cmd::Bend);
    }
    let u = g.units[id];
    if !u.moved && !u.attacked {
        push(app, Cmd::Wait);
    }
}

fn fill_city_cmds(app: &mut App, city: u8) {
    app.cmd_n = 0;
    app.menu_i = 0;
    let g = state();
    let c = &g.cities[city as usize];
    if !c.alive || c.owner != g.current {
        return;
    }
    let push = |app: &mut App, cmd: Cmd| {
        if (app.cmd_n as usize) < app.cmds.len() {
            app.cmds[app.cmd_n as usize] = cmd;
            app.cmd_n += 1;
        }
    };
    if c.reward_pending {
        push(app, Cmd::Workshop);
        push(app, Cmd::Border);
        push(app, Cmd::Walls);
        push(app, Cmd::Giant);
        return;
    }
    if fill_train(g, city, &mut [0; 16]) > 0 {
        push(app, Cmd::Train);
    }
    if fill_tech(g, &mut [0; 16]) > 0 {
        push(app, Cmd::Study);
    }
}

fn can_move(g: &GameState, uid: usize) -> bool {
    if g.units[uid].moved {
        return false;
    }
    let mut dist = [255u8; MAX_TILES];
    pf::rules::reach(g, uid, &mut dist);
    (0..g.tile_count()).any(|t| pf::rules::can_stop(g, uid, t, &dist))
}

fn any_attack(g: &GameState, uid: usize) -> bool {
    let from = g.units[uid].tile as usize;
    (0..g.tile_count()).any(|t| pf::rules::attack_in_range(g, uid, from, t))
}

fn can_capture(g: &GameState, uid: usize) -> bool {
    let u = g.units[uid];
    if u.attacked {
        return false;
    }
    let t = &g.tiles[u.tile as usize];
    if t.structure == Structure::Village && t.owner == 255 {
        return true;
    }
    if t.structure == Structure::Ruin {
        return true;
    }
    g.city_at(u.tile as usize).is_some_and(|c| {
        g.cities[c].owner != g.current && g.unit_at(u.tile as usize) == Some(uid)
    })
}

fn can_harvest(g: &GameState, uid: usize) -> bool {
    let u = g.units[uid];
    if u.moved || u.attacked {
        return false;
    }
    let res = g.tiles[u.tile as usize].resource;
    matches!(res, Resource::Fruit)
        || (res == Resource::Game && g.has(g.current, pf::TECH_HUNTING))
        || (res == Resource::Fish && g.has(g.current, pf::TECH_FISHING))
}

fn can_bend(g: &GameState, uid: usize) -> bool {
    let u = g.units[uid];
    if u.kind != UnitKind::MindBender || u.attacked {
        return false;
    }
    let (x, y) = pf::xy(u.tile as usize, g.size);
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 || !g.in_bounds(x + dx, y + dy) {
                continue;
            }
            let ni = pf::idx(x + dx, y + dy, g.size);
            if let Some(o) = g.unit_at(ni) {
                if g.units[o].owner != g.current && g.units[o].kind != UnitKind::Giant {
                    return true;
                }
            }
        }
    }
    false
}

fn fill_build(g: &GameState, uid: u8, out: &mut [u8]) -> u8 {
    const ALL: [Structure; 13] = [
        Structure::Road,
        Structure::Farm,
        Structure::Mine,
        Structure::Lumber,
        Structure::Windmill,
        Structure::Forge,
        Structure::Sawmill,
        Structure::Port,
        Structure::Temple,
        Structure::Market,
        Structure::ForestTemple,
        Structure::MountainTemple,
        Structure::WaterTemple,
    ];
    let mut n = 0;
    for s in ALL {
        if n < out.len() && pf::rules::can_build(g, uid as usize, s) {
            out[n] = s as u8;
            n += 1;
        }
    }
    n as u8
}

fn fill_train(g: &GameState, city: u8, out: &mut [u8]) -> u8 {
    let c = &g.cities[city as usize];
    if !c.alive || c.reward_pending || c.owner != g.current {
        return 0;
    }
    let stars = g.players[g.current as usize].stars as i32;
    let mut n = 0;
    for kind in 0..13u8 {
        let uk = UnitKind::from_u8(kind);
        if uk == UnitKind::Giant {
            continue;
        }
        let stat = uk.stat();
        if let Some(tech) = stat.tech {
            if !g.has(g.current, tech) {
                continue;
            }
        }
        if uk.has(pf::SK_FLOAT) && !city_has_port(g, city) {
            continue;
        }
        if stars < stat.cost {
            continue;
        }
        if n < out.len() {
            out[n] = kind;
            n += 1;
        }
    }
    n as u8
}

fn city_has_port(g: &GameState, city: u8) -> bool {
    (0..g.tile_count()).any(|i| g.tiles[i].city == city && g.tiles[i].structure == Structure::Port)
}

fn fill_tech(g: &GameState, out: &mut [u8]) -> u8 {
    let stars = g.players[g.current as usize].stars as i32;
    let cities = g.cities.iter().filter(|c| c.alive && c.owner == g.current).count() as i32;
    let phil = g.has(g.current, pf::TECH_PHILOSOPHY);
    let mut n = 0;
    for t in 0..pf::N_TECHS as u8 {
        if g.has(g.current, t) {
            continue;
        }
        if let Some(req) = pf::TECHS[t as usize].requires {
            if !g.has(g.current, req) {
                continue;
            }
        }
        let cost = pf::tech_cost(cities, pf::TECHS[t as usize].tier, phil);
        if stars < cost {
            continue;
        }
        if n < out.len() {
            out[n] = t;
            n += 1;
        }
    }
    n as u8
}

fn end_turn(app: &mut App) {
    let _ = pf::rules::apply(state(), Action::EndTurn);
    clear_select(app);
    if state().over {
        app.mode = Mode::Over;
    }
}

fn pause_input(app: &mut App, input: &ButtonController, save: Option<&mut agb::save::SaveSlotManager<()>>) {
    if input.is_just_pressed(Button::Up) {
        app.menu_i = if app.menu_i == 0 { 4 } else { app.menu_i - 1 };
    }
    if input.is_just_pressed(Button::Down) {
        app.menu_i = (app.menu_i + 1) % 5;
    }
    if input.is_just_pressed(Button::B) {
        app.mode = Mode::Play;
        return;
    }
    if !input.is_just_pressed(Button::A) {
        return;
    }
    match app.menu_i {
        0 => app.mode = Mode::Tech,
        1 => {
            if let Some(slot) = save {
                let file = pack(state());
                app.note = if slot.write(0, &file, &()).is_ok() { 7 } else { 8 };
            } else {
                app.note = 8;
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
                        clear_select(app);
                        app.map_stamp = u32::MAX;
                    }
                    Err(_) => {
                        app.note = 8;
                        app.mode = Mode::Play;
                    }
                }
            }
        }
        3 => {
            app.mode = Mode::Setup;
            app.void = false;
            app.map_stamp = u32::MAX;
        }
        _ => app.mode = Mode::Play,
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
        if state().over {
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
            if u.alive && u.owner == g.current && (!u.moved || !u.attacked) {
                found = Some(id);
                break;
            }
        }
    } else {
        for i in 0..MAX_UNITS as i32 {
            let id = ((start - 1 - i).rem_euclid(MAX_UNITS as i32)) as usize;
            let u = g.units[id];
            if u.alive && u.owner == g.current && (!u.moved || !u.attacked) {
                found = Some(id);
                break;
            }
        }
    }
    if let Some(id) = found {
        app.cursor = g.units[id].tile as i32;
        fill_unit_cmds(app, id as u8);
        app.selected = Some(id as u8);
        app.aim = Aim::None;
    }
}

fn board_stamp(g: &GameState) -> u32 {
    let mut h: u32 = 2166136261;
    h = h.wrapping_mul(16777619) ^ g.turn as u32 ^ ((g.current as u32) << 16);
    h ^= g.players[0].stars as u32 ^ ((g.players[1].stars as u32) << 8);
    for i in 0..g.tile_count() {
        let t = &g.tiles[i];
        h = h.wrapping_mul(16777619)
            ^ t.explored as u32
            ^ ((t.owner as u32) << 8)
            ^ ((t.terrain as u32) << 16)
            ^ ((t.structure as u32) << 20)
            ^ ((t.resource as u32) << 26);
        if t.road {
            h ^= 0xA5A5_A5A5;
        }
    }
    for u in &g.units {
        if u.alive {
            h = h.wrapping_mul(16777619)
                ^ u.tile as u32
                ^ ((u.hp as u16 as u32) << 12)
                ^ ((u.owner as u32) << 28)
                ^ ((u.kind as u32) << 22);
        }
    }
    h
}

fn draw(app: &mut App, gfx: &mut Gfx, frame: &mut GraphicsFrame) {
    if app.mode == Mode::Setup {
        draw_setup(app, gfx, frame);
        return;
    }
    let g = state();
    let dim = g.size;
    let viewer = app.human;
    let stamp = board_stamp(g);
    if stamp != app.map_stamp {
        let mut cells = [gfx::IsoCell { kind: 0, owner: 255, road: false }; MAX_TILES];
        for i in 0..g.tile_count() {
            let tile = &g.tiles[i];
            let seen = tile.explored & (1 << viewer) != 0;
            cells[i].kind = if !seen {
                0
            } else {
                match tile.terrain {
                    Terrain::Water => 1,
                    Terrain::Ocean => 2,
                    Terrain::Field => 3,
                    Terrain::Forest => 4,
                    Terrain::Mountain => 5,
                }
            };
            cells[i].owner = tile.owner;
            cells[i].road = seen && tile.road;
        }
        gfx.redraw(dim, &cells[..g.tile_count()]);
        app.map_stamp = stamp;
        app.void = false;
    }
    gfx.map.set_scroll_pos((0, 0));
    gfx.map.show(frame);

    let mut sprites = 0i32;
    let aim = display_aim(app);
    if aim != Aim::None {
        if let Some(uid) = app.selected {
            mark_range(app, gfx, frame, uid, aim, &mut sprites);
        }
    }
    for sum in 0..dim * 2 {
        for row in 0..dim {
            if sprites > 100 {
                break;
            }
            let col = sum - row;
            if !(0..dim).contains(&col) {
                continue;
            }
            let i = (row * dim + col) as usize;
            let (sx, sy) = gfx::anchor(col, row, dim);
            if !on_view(sx, sy) {
                continue;
            }
            let tile = &g.tiles[i];
            if tile.explored & (1 << viewer) == 0 {
                continue;
            }
            let unit_here = g.unit_at(i);
            if unit_here.is_none() {
                if let Some(icon) = gfx::structure_icon(tile.structure).or_else(|| gfx::resource_icon(tile.resource)) {
                    gfx.show_icon(frame, icon, sx, sy - 4);
                    sprites += 1;
                }
            } else if let Some(icon) = gfx::structure_icon(tile.structure) {
                gfx.show_icon(frame, icon, sx, sy - 4);
                sprites += 1;
            }
            if let Some(uid) = unit_here {
                let u = g.units[uid];
                if u.owner == viewer || pf::sees(g, viewer, i) {
                    let tribe = g.players[u.owner as usize].tribe as usize;
                    gfx.show_unit(frame, u.kind, tribe, sx, sy - 8);
                    sprites += 1;
                    if sprites < 90 {
                        gfx.show_hp(frame, u.hp as i32, sx, sy - 8);
                        sprites += 1;
                    }
                }
            }
        }
    }
    let (cx, cy) = gfx::anchor(app.cursor % dim, app.cursor / dim, dim);
    if on_view(cx, cy) {
        gfx.show_cursor(frame, cx, cy);
    }

    gfx.clear_hud();
    gfx.bar_row(0);
    gfx.bar_row(18);
    gfx.bar_row(19);
    draw_top(app, gfx);
    match app.mode {
        Mode::Pause => draw_pause(app, gfx),
        Mode::Tech => draw_tech(gfx),
        Mode::Over => draw_over(app, gfx),
        Mode::Pick => draw_pick(app, gfx),
        _ => draw_bottom(app, gfx),
    }
    gfx.hud.set_scroll_pos((0, 0));
    gfx.hud.show(frame);
}

fn display_aim(app: &App) -> Aim {
    if app.aim != Aim::None {
        return app.aim;
    }
    if app.selected.is_some() && app.cmd_n > 0 {
        return match app.cmds[app.menu_i as usize % app.cmd_n as usize] {
            Cmd::Move => Aim::Move,
            Cmd::Attack => Aim::Attack,
            Cmd::Bend => Aim::Bend,
            _ => Aim::None,
        };
    }
    Aim::None
}

fn mark_range(app: &App, gfx: &Gfx, frame: &mut GraphicsFrame, uid: u8, aim: Aim, sprites: &mut i32) {
    let g = state();
    let dim = g.size;
    let id = uid as usize;
    if aim == Aim::Move {
        let mut dist = [255u8; MAX_TILES];
        pf::rules::reach(g, id, &mut dist);
        for i in 0..g.tile_count() {
            if *sprites > 36 {
                break;
            }
            if pf::rules::can_stop(g, id, i, &dist) {
                let (x, y) = screen_of(app, i, dim);
                if on_view(x, y) {
                    gfx.show_marker(frame, x, y, false);
                    *sprites += 1;
                }
            }
        }
    } else if aim == Aim::Attack {
        let from = g.units[id].tile as usize;
        for i in 0..g.tile_count() {
            if *sprites > 36 {
                break;
            }
            if pf::rules::attack_in_range(g, id, from, i) {
                let (x, y) = screen_of(app, i, dim);
                if on_view(x, y) {
                    gfx.show_marker(frame, x, y, true);
                    *sprites += 1;
                }
            }
        }
    } else if aim == Aim::Bend {
        let from = g.units[id].tile as usize;
        let (fx, fy) = pf::xy(from, dim);
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 || !g.in_bounds(fx + dx, fy + dy) {
                    continue;
                }
                let i = pf::idx(fx + dx, fy + dy, dim);
                if g.unit_at(i).is_some_and(|o| g.units[o].owner != g.current) {
                    let (x, y) = screen_of(app, i, dim);
                    gfx.show_marker(frame, x, y, true);
                    *sprites += 1;
                }
            }
        }
    }
}

fn screen_of(_app: &App, i: usize, dim: i32) -> (i32, i32) {
    gfx::anchor(i as i32 % dim, i as i32 / dim, dim)
}

fn on_view(x: i32, y: i32) -> bool {
    x > -16 && y > -8 && x < 240 && y < 150
}

fn draw_top(app: &App, gfx: &mut Gfx) {
    let g = state();
    let p = g.current as usize;
    let spt = pf::rules::income_of(g, g.current);
    let mut x = gfx.text_at(0, 0, g.players[p].tribe.name(), gfx::STY_NORM);
    x = gfx.text_at(x, 0, " *", gfx::STY_GOLD);
    x = write_styled(gfx, x, 0, g.players[p].stars as i32, gfx::STY_GOLD);
    x = gfx.text_at(x, 0, "+", gfx::STY_GOOD);
    x = write_styled(gfx, x, 0, spt, gfx::STY_GOOD);
    x = gfx.text_at(x, 0, " #", gfx::STY_GOLD);
    x = write_styled(gfx, x, 0, g.players[p].score, gfx::STY_NORM);
    let turn = g.turn as i32;
    if x < 24 {
        x = gfx.text_at(x, 0, " T", gfx::STY_DIM);
        x = write_styled(gfx, x, 0, turn, gfx::STY_DIM);
        let _ = gfx.text_at(x, 0, "/30", gfx::STY_DIM);
    }
}

fn draw_bottom(app: &App, gfx: &mut Gfx) {
    let g = state();
    if g.current != app.human && !g.over {
        gfx.text_at(0, 18, "OPPONENT TURN", gfx::STY_GOLD);
        gfx.text_at(0, 19, "PLEASE WAIT", gfx::STY_DIM);
        return;
    }
    if app.note != 0 {
        gfx.text_at(0, 18, note_text(app.note), gfx::STY_GOLD);
    } else if app.aim != Aim::None {
        draw_aim_line(app, gfx);
    } else if app.cmd_n > 0 {
        draw_selected_line(app, gfx);
    } else {
        draw_cursor_line(app, gfx);
    }
    if app.aim != Aim::None {
        let hint = match app.aim {
            Aim::Move => "A CONFIRM   B BACK",
            Aim::Attack => "A STRIKE    B BACK",
            Aim::Bend => "A CONVERT   B BACK",
            Aim::None => "",
        };
        gfx.text_at(0, 19, hint, gfx::STY_NORM);
    } else if app.cmd_n > 0 {
        draw_cmds(app, gfx);
    } else {
        gfx.text_at(0, 19, "A SELECT   SELECT MENU", gfx::STY_DIM);
    }
    gfx.text_at(27, 19, "END", gfx::STY_PICK);
}

fn draw_aim_line(app: &App, gfx: &mut Gfx) {
    let g = state();
    let Some(uid) = app.selected else {
        return;
    };
    if app.aim == Aim::Attack {
        if let Some((hit, back)) = pf::rules::preview(g, uid as usize, app.cursor as usize) {
            let mut x = gfx.text_at(0, 18, "HIT ", gfx::STY_GOOD);
            x = write_styled(gfx, x, 18, hit, gfx::STY_GOOD);
            x = gfx.text_at(x, 18, "  BACK ", gfx::STY_BAD);
            let _ = write_styled(gfx, x, 18, back, gfx::STY_BAD);
            return;
        }
        gfx.text_at(0, 18, "CHOOSE A RED RING", gfx::STY_BAD);
    } else if app.aim == Aim::Move {
        gfx.text_at(0, 18, "BLUE RING, THEN A", gfx::STY_NORM);
    } else {
        gfx.text_at(0, 18, "CHOOSE A NEIGHBOR", gfx::STY_NORM);
    }
}

fn draw_selected_line(app: &App, gfx: &mut Gfx) {
    let g = state();
    let Some(id) = app.selected else {
        return;
    };
    let city_cmd = matches!(
        app.cmds[0],
        Cmd::Train | Cmd::Study | Cmd::Workshop | Cmd::Border | Cmd::Walls | Cmd::Giant
    );
    if city_cmd {
        let c = g.cities[id as usize];
        let mut x = gfx.text_at(
            0,
            18,
            if c.capital { "CAPITAL LV" } else { "CITY LV" },
            gfx::STY_NORM,
        );
        x = write_styled(gfx, x, 18, c.level as i32, gfx::STY_GOLD);
        if c.reward_pending {
            let _ = gfx.text_at(x, 18, " LEVEL UP", gfx::STY_GOLD);
        } else {
            let _ = gfx.text_at(x, 18, "  B BACK", gfx::STY_DIM);
        }
    } else {
        let u = g.units[id as usize];
        let mut x = gfx.text_at(0, 18, u.kind.name(), gfx::STY_NORM);
        x = gfx.text_at(x, 18, " ", gfx::STY_NORM);
        x = write_styled(gfx, x, 18, u.hp as i32, gfx::STY_GOOD);
        x = gfx.text_at(x, 18, "/", gfx::STY_DIM);
        x = write_styled(gfx, x, 18, u.max_hp(), gfx::STY_DIM);
        let _ = gfx.text_at(x, 18, "  B BACK", gfx::STY_DIM);
    }
}

fn draw_cursor_line(app: &App, gfx: &mut Gfx) {
    let g = state();
    let tile_i = app.cursor as usize;
    let tile = &g.tiles[tile_i];
    if tile.explored & (1 << app.human) == 0 {
        gfx.text_at(0, 18, "UNEXPLORED", gfx::STY_DIM);
        return;
    }
    if let Some(uid) = g.unit_at(tile_i) {
        let u = g.units[uid];
        if u.owner == app.human || pf::sees(g, app.human, tile_i) {
            let style = if u.owner == app.human { gfx::STY_NORM } else { gfx::STY_BAD };
            let mut x = gfx.text_at(0, 18, if u.owner == app.human { "YOUR " } else { "FOE " }, style);
            x = gfx.text_at(x, 18, u.kind.name(), style);
            x = gfx.text_at(x, 18, " ", gfx::STY_NORM);
            x = write_styled(gfx, x, 18, u.hp as i32, gfx::STY_GOOD);
            x = gfx.text_at(x, 18, "/", gfx::STY_DIM);
            let _ = write_styled(gfx, x, 18, u.max_hp(), gfx::STY_DIM);
            return;
        }
    }
    if let Some(cid) = g.city_at(tile_i) {
        let c = &g.cities[cid];
        let mut x = gfx.text_at(
            0,
            18,
            if c.capital { "CAPITAL LV" } else { "CITY LV" },
            gfx::STY_NORM,
        );
        x = write_styled(gfx, x, 18, c.level as i32, gfx::STY_GOLD);
        x = gfx.text_at(x, 18, " POP ", gfx::STY_DIM);
        let _ = write_styled(gfx, x, 18, c.population as i32, gfx::STY_NORM);
        return;
    }
    let name = match tile.structure {
        Structure::Village => "VILLAGE",
        Structure::Ruin => "RUIN",
        Structure::Farm => "FARM",
        Structure::Mine => "MINE",
        Structure::Port => "PORT",
        Structure::Temple | Structure::ForestTemple | Structure::MountainTemple | Structure::WaterTemple => "TEMPLE",
        Structure::Lumber => "LUMBER",
        Structure::Market => "MARKET",
        _ => match tile.terrain {
            Terrain::Water => "WATER",
            Terrain::Ocean => "OCEAN",
            Terrain::Forest => "FOREST",
            Terrain::Mountain => "MOUNTAIN",
            Terrain::Field => match tile.resource {
                Resource::Fruit => "FRUIT",
                Resource::Crop => "CROPS",
                Resource::Fish => "FISH",
                Resource::Game => "GAME",
                Resource::Metal => "METAL",
                Resource::None => "FIELD",
            },
        },
    };
    gfx.text_at(0, 18, name, gfx::STY_NORM);
}

fn draw_cmds(app: &App, gfx: &mut Gfx) {
    let n = app.cmd_n as usize;
    let sel = app.menu_i as usize % n.max(1);
    let mut start = 0;
    while start < n {
        let mut w = 0;
        let mut saw = false;
        let mut last = start;
        while last < n {
            let need = cmd_label(app.cmds[last]).len() as i32 + 1;
            if w + need > 26 {
                break;
            }
            w += need;
            if last == sel {
                saw = true;
            }
            last += 1;
        }
        if saw || start >= sel {
            break;
        }
        start += 1;
    }
    let mut x = 0;
    for i in start..n {
        let lab = cmd_label(app.cmds[i]);
        if x + lab.len() as i32 > 26 {
            break;
        }
        let style = if i == sel { gfx::STY_PICK } else { gfx::STY_NORM };
        x = gfx.text_at(x, 19, lab, style);
        if x < 30 {
            x = gfx.text_at(x, 19, " ", gfx::STY_NORM);
        }
    }
}

fn cmd_label(c: Cmd) -> &'static str {
    match c {
        Cmd::Move => "MOVE",
        Cmd::Attack => "HIT",
        Cmd::Capture => "CAP",
        Cmd::Harvest => "HARVEST",
        Cmd::Build => "BUILD",
        Cmd::Wait => "REST",
        Cmd::Bend => "MIND",
        Cmd::Train => "TRAIN",
        Cmd::Study => "TECH",
        Cmd::Workshop => "SHOP",
        Cmd::Border => "GROW",
        Cmd::Walls => "WALL",
        Cmd::Giant => "GIANT",
    }
}

fn draw_pick(app: &App, gfx: &mut Gfx) {
    let title = match app.pick {
        Pick::Train => "TRAIN",
        Pick::Build => "BUILD",
        Pick::Tech => "RESEARCH",
        Pick::Reward => "LEVEL UP",
    };
    let mut x = gfx.text_at(0, 18, title, gfx::STY_GOLD);
    let _ = gfx.text_at(x + 1, 18, "B BACK", gfx::STY_DIM);
    let n = app.opt_n as usize;
    if n == 0 {
        return;
    }
    let sel = app.menu_i as usize % n;
    let mut start = 0;
    while start < n {
        let mut w = 0;
        let mut saw = false;
        let mut last = start;
        while last < n {
            let need = opt_width(app, last);
            if w + need > 30 {
                break;
            }
            w += need;
            if last == sel {
                saw = true;
            }
            last += 1;
        }
        if saw || start >= sel {
            break;
        }
        start += 1;
    }
    x = 0;
    for i in start..n {
        if x >= 30 {
            break;
        }
        let style = if i == sel { gfx::STY_PICK } else { gfx::STY_NORM };
        let before = x;
        x = draw_opt(app, gfx, x, i, style);
        if x == before {
            break;
        }
    }
}

fn opt_width(app: &App, i: usize) -> i32 {
    let (name, cost) = opt_parts(app, i);
    name.len() as i32 + 1 + if cost < 0 { 0 } else { digits(cost) } + 1
}

fn opt_parts(app: &App, i: usize) -> (&'static str, i32) {
    let id = app.opts[i];
    match app.pick {
        Pick::Train => {
            let k = UnitKind::from_u8(id);
            (unit_short(k), k.stat().cost)
        }
        Pick::Build => {
            let s = Structure::from_u8(id);
            (struct_short(s), s.cost())
        }
        Pick::Tech => {
            let cities = state()
                .cities
                .iter()
                .filter(|c| c.alive && c.owner == state().current)
                .count() as i32;
            let cost = pf::tech_cost(
                cities,
                pf::TECHS[id as usize].tier,
                state().has(state().current, pf::TECH_PHILOSOPHY),
            );
            (tech_short(id), cost)
        }
        Pick::Reward => ("", -1),
    }
}

fn draw_opt(app: &App, gfx: &mut Gfx, x: i32, i: usize, style: u8) -> i32 {
    let (name, cost) = opt_parts(app, i);
    if x + name.len() as i32 >= 30 {
        return x;
    }
    let mut x = gfx.text_at(x, 19, name, style);
    if cost >= 0 && x < 30 {
        x = write_styled(gfx, x, 19, cost, style);
    }
    if x < 30 {
        x = gfx.text_at(x, 19, " ", gfx::STY_NORM);
    }
    x
}

fn draw_pause(app: &App, gfx: &mut Gfx) {
    gfx.panel(7, 4, 16, 12);
    gfx.text_at(11, 5, "MENU", gfx::STY_GOLD);
    const ITEMS: [&str; 5] = ["TECH TREE", "SAVE GAME", "LOAD GAME", "NEW MATCH", "BACK"];
    for (i, item) in ITEMS.iter().enumerate() {
        let style = if i == app.menu_i as usize { gfx::STY_PICK } else { gfx::STY_NORM };
        gfx.text_at(8, 7 + i as i32, item, style);
    }
}

fn draw_tech(gfx: &mut Gfx) {
    gfx.panel(1, 2, 28, 15);
    gfx.text_at(2, 3, "TECH AND SCORE", gfx::STY_GOLD);
    let g = state();
    for p in 0..2 {
        let y = 5 + p as i32 * 6;
        let mut x = gfx.text_at(2, y, g.players[p].tribe.name(), gfx::STY_NORM);
        x = gfx.text_at(x, y, " ", gfx::STY_DIM);
        let _ = write_styled(gfx, x, y, g.players[p].score, gfx::STY_GOLD);
        let mut col = 2;
        let mut row = y + 1;
        for t in 0..pf::N_TECHS {
            if g.players[p].techs & (1 << t) != 0 {
                let name = tech_short(t as u8);
                if col + name.len() as i32 > 27 {
                    row += 1;
                    col = 2;
                }
                if row > y + 4 {
                    break;
                }
                col = gfx.text_at(col, row, name, gfx::STY_GOOD);
                col = gfx.text_at(col, row, " ", gfx::STY_NORM);
            }
        }
    }
    gfx.text_at(2, 16, "B BACK", gfx::STY_DIM);
}

fn draw_over(app: &App, gfx: &mut Gfx) {
    gfx.panel(5, 5, 20, 8);
    let g = state();
    if g.tie {
        gfx.text_at(8, 6, "TURN LIMIT", gfx::STY_GOLD);
        gfx.text_at(12, 7, "TIE", gfx::STY_GOLD);
    } else if g.winner == app.human {
        gfx.text_at(11, 6, "VICTORY", gfx::STY_GOOD);
    } else {
        gfx.text_at(11, 6, "DEFEAT", gfx::STY_BAD);
    }
    let mut x = gfx.text_at(7, 9, "YOU ", gfx::STY_NORM);
    x = write_styled(gfx, x, 9, g.players[app.human as usize].score, gfx::STY_GOLD);
    x = gfx.text_at(x, 9, " FOE ", gfx::STY_DIM);
    let _ = write_styled(gfx, x, 9, g.players[1 - app.human as usize].score, gfx::STY_BAD);
    gfx.text_at(8, 11, "A NEW MATCH", gfx::STY_PICK);
}

fn draw_setup(app: &mut App, gfx: &mut Gfx, frame: &mut GraphicsFrame) {
    if !app.void {
        gfx.clear_stars();
        app.void = true;
    }
    gfx.map.set_scroll_pos((0, 0));
    gfx.clear_hud();
    gfx.panel(1, 0, 28, 20);
    gfx.text_at(11, 1, "POLYFISH", gfx::STY_GOLD);
    gfx.text_at(10, 2, "1V1 MIGHT", gfx::STY_DIM);
    let rows: [(&str, &str, u8); 6] = [
        ("YOU", Tribe::from_u8(app.tribe[0]).name(), 0),
        ("FOE", Tribe::from_u8(app.tribe[1]).name(), 1),
        ("MAP", MapType::ALL[app.map as usize % 6].name(), 2),
        ("SIZE", if app.size == 0 { "TINY 11" } else { "SMALL 14" }, 3),
        ("AI", Difficulty::from_u8(app.diff).name(), 4),
        ("SEED", "", 5),
    ];
    for (i, (label, value, field)) in rows.iter().enumerate() {
        let y = 5 + i as i32 * 2;
        let on = app.field == *field;
        gfx.text_at(2, y, label, if on { gfx::STY_PICK } else { gfx::STY_DIM });
        if *field == 5 {
            let mut buf = [b' '; 8];
            let n = write_num(&mut buf, 0, app.seed as i32);
            let text = core::str::from_utf8(&buf[..n]).unwrap_or("0");
            gfx.text_at(8, y, text, if on { gfx::STY_PICK } else { gfx::STY_NORM });
        } else {
            gfx.text_at(8, y, value, if on { gfx::STY_PICK } else { gfx::STY_NORM });
        }
    }
    gfx.text_at(1, 17, "L R FIELD    UP DOWN VALUE", gfx::STY_DIM);
    gfx.text_at(1, 18, "SELECT MENU   START ENDS", gfx::STY_DIM);
    gfx.text_at(10, 19, "A BEGIN", gfx::STY_PICK);
    gfx.hud.show(frame);
    gfx.map.show(frame);
}

fn note_text(note: u8) -> &'static str {
    match note {
        1 => "DONE",
        2 => "STRUCK",
        3 => "TRAINED",
        4 => "BUILT",
        5 => "RESEARCHED",
        7 => "SAVED",
        8 => "NO SAVE",
        9 => "LOADED",
        10 => "NO ROOM OR STARS",
        11 => "CITY GREW",
        _ => "CANNOT DO THAT",
    }
}

fn unit_short(k: UnitKind) -> &'static str {
    match k {
        UnitKind::Warrior => "WAR",
        UnitKind::Rider => "RID",
        UnitKind::Knight => "KNI",
        UnitKind::Defender => "DEF",
        UnitKind::Swordsman => "SWD",
        UnitKind::Archer => "ARC",
        UnitKind::Catapult => "CAT",
        UnitKind::MindBender => "MND",
        UnitKind::Giant => "GNT",
        UnitKind::Raft => "RFT",
        UnitKind::Scout => "SCT",
        UnitKind::Rammer => "RAM",
        UnitKind::Bomber => "BOM",
    }
}

fn struct_short(s: Structure) -> &'static str {
    match s {
        Structure::Road => "ROAD",
        Structure::Farm => "FARM",
        Structure::Mine => "MINE",
        Structure::Lumber => "WOOD",
        Structure::Windmill => "MILL",
        Structure::Forge => "FORGE",
        Structure::Sawmill => "SAW",
        Structure::Port => "PORT",
        Structure::Temple => "TMPL",
        Structure::Market => "MKT",
        Structure::ForestTemple => "GROVE",
        Structure::MountainTemple => "PEAK",
        Structure::WaterTemple => "AQUA",
        _ => "?",
    }
}

fn tech_short(t: u8) -> &'static str {
    match t {
        0 => "HUNT",
        1 => "ARCH",
        2 => "FRST",
        3 => "MATH",
        4 => "ORGN",
        5 => "FARM",
        6 => "CSTR",
        7 => "STGY",
        8 => "DIPL",
        9 => "RIDE",
        10 => "ROAD",
        11 => "TRAD",
        12 => "FREE",
        13 => "CHIV",
        14 => "CLMB",
        15 => "MINE",
        16 => "SMTH",
        17 => "MEDT",
        18 => "PHIL",
        19 => "FISH",
        20 => "SAIL",
        21 => "NAVI",
        22 => "RAM",
        23 => "AQUA",
        _ => "?",
    }
}

fn digits(n: i32) -> i32 {
    let n = n.abs();
    if n >= 1000 {
        4
    } else if n >= 100 {
        3
    } else if n >= 10 {
        2
    } else {
        1
    }
}

fn write_styled(gfx: &mut Gfx, col: i32, row: i32, v: i32, style: u8) -> i32 {
    let mut buf = [0u8; 8];
    let n = write_num(&mut buf, 0, v);
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("0");
    gfx.text_at(col, row, text, style)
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
