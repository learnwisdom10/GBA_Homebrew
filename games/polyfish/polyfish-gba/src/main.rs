#![no_std]
#![no_main]

extern crate alloc;

mod audio;
mod gfx;
mod save;
mod tech;
use audio::Cue;

use agb::{
    display::GraphicsFrame,
    input::{Button, ButtonController},
};
use core::cell::UnsafeCell;
use gfx::Gfx;
use polyfish_core::{
    self as pf, Action, AiPhase, AiThink, Difficulty, GameState, MapSize, MapType, Resource,
    Structure, Terrain, Tribe, UnitKind, MAX_TILES,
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
    Reward(u8),
    Heal,
    Promote,
    Upgrade,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Setup,
    Play,
    Pick,
    Pause,
    Tech,
    Score,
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
    Upgrade,
}

#[derive(Clone, Copy)]
struct Decoration {
    x: i16,
    y: i16,
    icon: u8,
    palette: u8,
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
    board_dirty: bool,
    decorations: alloc::vec::Vec<Decoration>,
    range_key: Option<(u8, Aim)>,
    targets: alloc::vec::Vec<u16>,
    void: bool,
    selected: Option<u8>,
    menu_i: u8,
    aim: Aim,
    hold: u8,
    note: u8,
    human: u8,
    cmds: [Cmd; 16],
    cue: Option<Cue>,
    ticks: u16,
    effect: Option<(Action, u16, u8)>,
    camera: (i32, i32),
    cmd_n: u8,
    pick: Pick,
    opts: [u8; pf::N_TECHS],
    opt_n: u8,
    tech: tech::Menu,
    pause_i: u8,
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
            board_dirty: true,
            decorations: alloc::vec::Vec::new(),
            range_key: None,
            targets: alloc::vec::Vec::new(),
            void: false,
            selected: None,
            menu_i: 0,
            aim: Aim::None,
            hold: 0,
            note: 0,
            human: 0,
            cmds: [Cmd::Wait; 16],
            cue: None,
            ticks: 0,
            effect: None,
            camera: (0, 0),
            cmd_n: 0,
            pick: Pick::Train,
            opts: [0; pf::N_TECHS],
            opt_n: 0,
            tech: tech::Menu::new(),
            pause_i: 0,
        }
    }
}

#[agb::entry]
fn main(mut gba: agb::Gba) -> ! {
    let gfx = gfx::boot();
    let mut save = gba.save.init_sram::<()>(1, save::MAGIC).ok();
    let mut input = ButtonController::new();
    let mut app = App::new();
    let mut gfx = gfx;
    let mut sound = audio::Voice::new();
    let mut graphics = gba.graphics.get();
    loop {
        input.update();
        app.ticks = app.ticks.wrapping_add(1);
        if let Some((a, from, t)) = app.effect {
            app.effect = if t > 1 { Some((a, from, t - 1)) } else { None };
        }
        sound.tick();
        let before = (app.mode, app.menu_i, app.aim, app.field, app.cmd_n);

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
        if app.mode == Mode::Setup {
            setup_input(&mut app, &input);
        } else if app.mode == Mode::Play && state().current != app.human && !state().over {
            if input.is_just_pressed(Button::Select) {
                clear_select(&mut app);
                open_tech(&mut app);
            } else {
                run_ai(&mut app);
            }
        } else {
            play_input(&mut app, &input, save.as_mut());
        }
        if app.mode == Mode::Over && before.0 != Mode::Over {
            app.cue = Some(if state().tie {
                Cue::Draw
            } else if state().winner == app.human {
                Cue::Win
            } else {
                Cue::Loss
            });
        }
        if let Some(cue) = app.cue.take() {
            sound.play(cue);
        } else if before != (app.mode, app.menu_i, app.aim, app.field, app.cmd_n)
            && state().current == app.human
        {
            sound.play(Cue::Select);
        }
        draw(&mut app, &mut gfx, &mut frame);
        gfx.finish_frame(frame);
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
    let size = if app.size == 0 {
        MapSize::Tiny
    } else {
        MapSize::Small
    };
    let map = MapType::ALL[app.map as usize % 6];
    let tribes = [Tribe::from_u8(app.tribe[0]), Tribe::from_u8(app.tribe[1])];
    *state() = pf::generate(size, map, tribes, app.seed);
    state().players[0].opened = true;
    app.effect = None;
    app.cue = Some(Cue::Turn);
    *ai() = AiThink::idle();
    app.mode = Mode::Play;
    app.cursor = state().cities[0].tile as i32;
    center_camera(app);
    app.tech = tech::Menu::new();
    app.selected = None;
    app.aim = Aim::None;
    app.cmd_n = 0;
    app.human = 0;
    app.note = 0;
    app.board_dirty = true;
}

fn play_input(
    app: &mut App,
    input: &ButtonController,
    save: Option<&mut agb::save::SaveSlotManager<()>>,
) {
    if state().over && matches!(app.mode, Mode::Play | Mode::Pick) {
        app.mode = Mode::Over;
    }
    match app.mode {
        Mode::Pause => pause_input(app, input, save),
        Mode::Tech => {
            if input.is_just_pressed(Button::B) || input.is_just_pressed(Button::Select) {
                app.mode = Mode::Play;
            } else if input.is_just_pressed(Button::Start) {
                app.pause_i = 0;
                app.mode = Mode::Pause;
            } else {
                let prior = app.tech;
                if let Some(id) = app.tech.input(input) {
                    let g = state();
                    if g.current == app.human && pf::rules::can_research(g, id) {
                        if perform(app, Action::Research { tech: id }) {
                            refresh_selection(app);
                        }
                    } else {
                        app.cue = Some(Cue::Deny);
                    }
                } else if prior != app.tech {
                    app.cue = Some(Cue::Select);
                    app.note = 0;
                }
            }
        }
        Mode::Score => {
            if input.is_just_pressed(Button::B) {
                app.mode = Mode::Pause;
            }
            if input.is_just_pressed(Button::Select) {
                app.mode = Mode::Play;
            }
        }
        Mode::Over => {
            if input.is_just_pressed(Button::A) || input.is_just_pressed(Button::Start) {
                app.mode = Mode::Setup;
                app.void = false;
            }
        }
        Mode::Pick if input.is_just_pressed(Button::Select) => {
            select_tile(app);
            open_tech(app);
        }
        Mode::Pick => pick_input(app, input),
        Mode::Play => map_input(app, input),
        Mode::Setup => {}
    }
}

fn open_tech(app: &mut App) {
    app.mode = Mode::Tech;
    app.note = 0;
}

fn refresh_selection(app: &mut App) {
    if app.aim == Aim::None && app.cmd_n > 0 {
        let previous = app.cmds[app.menu_i as usize];
        select_tile(app);
        if let Some(index) = app.cmds[..app.cmd_n as usize]
            .iter()
            .position(|&cmd| cmd == previous)
        {
            app.menu_i = index as u8;
        }
    }
}

fn map_input(app: &mut App, input: &ButtonController) {
    let choosing = app.cmd_n > 0 && app.aim == Aim::None;
    if choosing {
        if input.is_just_pressed(Button::Left) {
            app.menu_i = if app.menu_i == 0 {
                app.cmd_n - 1
            } else {
                app.menu_i - 1
            };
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
    if input.is_just_pressed(Button::Select) {
        open_tech(app);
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
                app.cursor = state().units[uid as usize].tile as i32;
            }
            select_tile(app);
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
    let keys = [Button::Up, Button::Down, Button::Left, Button::Right];
    if !keys.iter().any(|&k| input.is_pressed(k)) {
        app.hold = 0;
        return;
    }
    if keys.iter().any(|&k| input.is_just_pressed(k)) {
        app.hold = 0;
    }
    let repeat = app.hold == 0 || app.hold >= 10;
    if app.hold >= 10 {
        app.hold = 7;
    }
    app.hold += 1;
    if !repeat {
        return;
    }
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

    cx = cx.clamp(0, dim - 1);
    cy = cy.clamp(0, dim - 1);
    app.cursor = cy * dim + cx;
}

fn confirm_map(app: &mut App) {
    if app.aim != Aim::None {
        let Some(uid) = app.selected else { return };
        let to = app.cursor as u16;
        let action = match app.aim {
            Aim::Move => Action::Move { uid, to },
            Aim::Attack => Action::Attack { uid, to },
            Aim::Bend => Action::Convert { uid, to },
            Aim::None => return,
        };
        if perform(app, action) {
            clear_select(app);
            if state().units[uid as usize].alive {
                app.cursor = state().units[uid as usize].tile as i32;
                select_tile(app);
            }
        }
    } else if app.cmd_n > 0 {
        run_cmd(app, app.cmds[app.menu_i as usize]);
    } else {
        select_tile(app);
        if app.cmd_n == 0 {
            app.note = 15;
            app.cue = Some(Cue::Deny);
        }
    }
}

fn perform(app: &mut App, action: Action) -> bool {
    let g = state();
    let (from, focus) = match action {
        Action::Move { uid, to } | Action::Attack { uid, to } | Action::Convert { uid, to } => {
            (g.units[uid as usize].tile, to)
        }
        Action::Train { city, .. } | Action::Reward { city, .. } => {
            (g.cities[city as usize].tile, g.cities[city as usize].tile)
        }
        Action::Harvest { tile } | Action::Build { tile, .. } => (tile, tile),
        Action::Capture { uid }
        | Action::Heal { uid }
        | Action::Upgrade { uid, .. }
        | Action::Recover { uid }
        | Action::Promote { uid }
        | Action::Disband { uid } => (g.units[uid as usize].tile, g.units[uid as usize].tile),
        _ => (app.cursor as u16, app.cursor as u16),
    };
    let human = g.current == app.human;
    let visible = human || g.tiles[focus as usize].explored & (1 << app.human) != 0;
    let defender = g.unit_at(focus as usize);
    let was_ruin = g.tiles[focus as usize].structure == Structure::Ruin;
    if !pf::rules::apply(g, action) {
        if human {
            app.note = 6;
            app.cue = Some(Cue::Deny);
        }
        return false;
    }
    app.range_key = None;
    app.board_dirty |= !matches!(
        action,
        Action::Recover { .. } | Action::Promote { .. } | Action::Heal { .. } | Action::EndTurn
    );
    if action == Action::EndTurn {
        app.note = 0;
        if g.current == app.human {
            app.board_dirty = true;
            app.cue = Some(Cue::Turn);
        }
        return true;
    }
    if visible && (human || !matches!(action, Action::Research { .. })) {
        let (cue, note) = match action {
            Action::Move { .. } => (Cue::Step, 0),
            Action::Attack { .. } if defender.is_some_and(|i| !g.units[i].alive) => (Cue::Fall, 14),
            Action::Attack { .. } => (Cue::Strike, 2),
            Action::Capture { .. } if was_ruin => (Cue::Buy, 17),
            Action::Capture { .. } => (Cue::Claim, 1),
            Action::Reward { .. } => (Cue::Grow, 11),
            Action::Harvest { .. } => (Cue::Buy, 12),
            Action::Build { .. } => (Cue::Buy, 4),
            Action::Research { .. } => (Cue::Buy, 5),
            Action::Train { .. } => (Cue::Claim, 3),
            Action::Heal { .. } | Action::Recover { .. } => (Cue::Grow, 13),
            Action::Promote { .. } | Action::Upgrade { .. } => (Cue::Grow, 18),
            Action::Convert { .. } => (Cue::Claim, 16),
            _ => (Cue::Select, 0),
        };
        app.effect = Some((action, from, 8));
        app.cue = Some(cue);
        if human {
            app.note = note;
            if matches!(action, Action::Harvest { .. } | Action::Build { .. }) {
                let cid = g.tiles[focus as usize].city as usize;
                if g.cities.get(cid).is_some_and(|c| c.reward_pending) {
                    app.cursor = g.cities[cid].tile as i32;
                    app.note = 19;
                    app.cue = Some(Cue::Grow);
                }
            }
        }
    }
    true
}

fn run_cmd(app: &mut App, cmd: Cmd) {
    let tile = app.cursor as u16;
    let uid = app.selected.unwrap_or(255);
    let action = match cmd {
        Cmd::Move => {
            app.aim = Aim::Move;
            return;
        }
        Cmd::Attack => {
            app.aim = Aim::Attack;
            return;
        }
        Cmd::Bend => {
            app.aim = Aim::Bend;
            return;
        }
        Cmd::Capture => Action::Capture { uid },
        Cmd::Heal => Action::Heal { uid },
        Cmd::Promote => Action::Promote { uid },
        Cmd::Wait => Action::Recover { uid },
        Cmd::Harvest => Action::Harvest { tile },
        Cmd::Reward(kind) => Action::Reward {
            city: state().tiles[tile as usize].city,
            kind,
        },
        Cmd::Build => {
            open_pick(app, Pick::Build);
            return;
        }
        Cmd::Train => {
            open_pick(app, Pick::Train);
            return;
        }
        Cmd::Study => {
            open_tech(app);
            return;
        }
        Cmd::Upgrade => {
            open_pick(app, Pick::Upgrade);
            return;
        }
    };
    if perform(app, action) {
        clear_select(app);
        if app.note == 19 {
            select_tile(app);
        }
    }
}

fn open_pick(app: &mut App, pick: Pick) {
    let tile = app.cursor as usize;
    app.pick = pick;
    app.opt_n = match pick {
        Pick::Train => fill_train(state(), state().tiles[tile].city, &mut app.opts),
        Pick::Build => fill_build(state(), tile, &mut app.opts),
        Pick::Upgrade => fill_upgrade(state(), app.selected.unwrap() as usize, &mut app.opts),
    };
    if app.opt_n > 0 {
        app.menu_i = 0;
        app.mode = Mode::Pick;
    }
}

fn pick_input(app: &mut App, input: &ButtonController) {
    if input.is_just_pressed(Button::Up) || input.is_just_pressed(Button::Left) {
        app.menu_i = (app.menu_i + app.opt_n - 1) % app.opt_n;
    }
    if input.is_just_pressed(Button::Down) || input.is_just_pressed(Button::Right) {
        app.menu_i = (app.menu_i + 1) % app.opt_n;
    }
    if input.is_just_pressed(Button::B) {
        app.mode = Mode::Play;
        select_tile(app);
        return;
    }
    if !input.is_just_pressed(Button::A) {
        return;
    }
    let opt = app.opts[app.menu_i as usize];
    let tile = app.cursor as u16;
    let action = match app.pick {
        Pick::Train => Action::Train {
            city: state().tiles[tile as usize].city,
            kind: opt,
        },
        Pick::Build => Action::Build {
            tile,
            structure: opt,
        },
        Pick::Upgrade => Action::Upgrade {
            uid: app.selected.unwrap(),
            kind: opt,
        },
    };
    perform(app, action);
    app.mode = Mode::Play;
    clear_select(app);
    if app.note == 19 {
        select_tile(app);
    }
}

fn clear_select(app: &mut App) {
    app.selected = None;
    app.cmd_n = 0;
    app.aim = Aim::None;
    app.menu_i = 0;
}

fn select_tile(app: &mut App) {
    clear_select(app);
    let g = state();
    let tile = app.cursor as usize;
    let t = g.tiles[tile];
    if t.explored & (1 << g.current) == 0 {
        return;
    }
    let city = g.city_at(tile).filter(|&c| g.cities[c].owner == g.current);
    let unit = g.unit_at(tile).filter(|&i| g.units[i].owner == g.current);
    app.selected = unit.map(|i| i as u8);
    let mut push = |cmd| {
        app.cmds[app.cmd_n as usize] = cmd;
        app.cmd_n += 1;
    };
    if let Some(cid) = city {
        if g.cities[cid].reward_pending {
            for kind in pf::rules::reward_choices(g.cities[cid].level) {
                if pf::rules::reward_available(g, cid, kind) {
                    push(Cmd::Reward(kind));
                }
            }
        }
    }
    if let Some(i) = unit {
        if pf::rules::can_capture(g, i) {
            push(Cmd::Capture);
        }
        if pf::rules::can_promote(g, i) {
            push(Cmd::Promote);
        }
        if any_attack(g, i) {
            push(Cmd::Attack);
        }
        if can_move(g, i) {
            push(Cmd::Move);
        }
        if can_bend(g, i) {
            push(Cmd::Bend);
        }
        if pf::rules::can_heal(g, i) {
            push(Cmd::Heal);
        }
        if fill_upgrade(g, i, &mut [0; 3]) > 0 {
            push(Cmd::Upgrade);
        }
        let u = g.units[i];
        if !u.moved && !u.attacked && (u.hp as i32) < u.max_hp() {
            push(Cmd::Wait);
        }
    }
    if pf::rules::can_harvest(g, tile) {
        push(Cmd::Harvest);
    }
    if fill_build(g, tile, &mut [0; 16]) > 0 {
        push(Cmd::Build);
    }
    if let Some(cid) = city {
        if fill_train(g, cid as u8, &mut [0; 16]) > 0 {
            push(Cmd::Train);
        }
        push(Cmd::Study);
    }
    if app.cmd_n == 0 {
        app.selected = None;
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

fn can_bend(g: &GameState, uid: usize) -> bool {
    let u = g.units[uid];
    if u.kind != UnitKind::MindBender || u.moved || u.attacked {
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
                if g.units[o].owner != g.current {
                    return true;
                }
            }
        }
    }
    false
}

fn fill_build(g: &GameState, tile: usize, out: &mut [u8]) -> u8 {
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
        if n < out.len() && pf::rules::can_build(g, tile, s) {
            out[n] = s as u8;
            n += 1;
        }
    }
    n as u8
}

fn fill_train(g: &GameState, city: u8, out: &mut [u8]) -> u8 {
    options(
        out,
        (0..8).filter(|&k| pf::rules::can_train(g, city as usize, UnitKind::from_u8(k))),
    )
}

fn fill_upgrade(g: &GameState, uid: usize, out: &mut [u8]) -> u8 {
    options(
        out,
        (10..=12).filter(|&k| pf::rules::can_upgrade(g, uid, UnitKind::from_u8(k))),
    )
}

fn options(out: &mut [u8], iter: impl Iterator<Item = u8>) -> u8 {
    let mut n = 0;
    for (dst, value) in out.iter_mut().zip(iter) {
        *dst = value;
        n += 1;
    }
    n
}

fn end_turn(app: &mut App) {
    perform(app, Action::EndTurn);
    clear_select(app);
    if state().over {
        app.mode = Mode::Over;
    }
}

fn pause_input(
    app: &mut App,
    input: &ButtonController,
    save: Option<&mut agb::save::SaveSlotManager<()>>,
) {
    if input.is_just_pressed(Button::Up) {
        app.pause_i = if app.pause_i == 0 { 5 } else { app.pause_i - 1 };
    }
    if input.is_just_pressed(Button::Down) {
        app.pause_i = (app.pause_i + 1) % 6;
    }
    if input.is_just_pressed(Button::B)
        || input.is_just_pressed(Button::Start)
        || input.is_just_pressed(Button::Select)
    {
        app.mode = Mode::Tech;
        return;
    }
    if !input.is_just_pressed(Button::A) {
        return;
    }
    match app.pause_i {
        0 => app.mode = Mode::Tech,
        1 => {
            app.note = if save
                .is_some_and(|slot| save::write(slot, state(), app.cursor as u16, app.diff))
            {
                7
            } else {
                8
            };
            app.mode = Mode::Play;
        }
        2 => {
            if let Some((cursor, diff)) = save.and_then(|slot| save::load(slot, state())) {
                app.cursor = cursor;
                center_camera(app);
                app.tech = tech::Menu::new();
                app.diff = diff;
                app.effect = None;
                app.seed = state().seed;
                app.map = state().map_type as u8;
                app.size = u8::from(state().size == 14);
                app.tribe = [
                    state().players[0].tribe as u8,
                    state().players[1].tribe as u8,
                ];
                *ai() = AiThink::idle();
                clear_select(app);
                app.note = 9;
                app.board_dirty = true;
            } else {
                app.note = 8;
            }
            app.mode = Mode::Play;
        }
        3 => {
            app.mode = Mode::Setup;
            app.void = false;
            app.board_dirty = true;
        }
        4 => app.mode = Mode::Score,
        _ => app.mode = Mode::Play,
    }
}

fn run_ai(app: &mut App) {
    if app.effect.is_some() {
        return;
    }
    let thinking = ai();
    if thinking.phase == AiPhase::Idle {
        thinking.begin(state(), Difficulty::from_u8(app.diff));
    }
    if thinking.phase == AiPhase::Thinking {
        let budget = if app.diff == 2 { 2 } else { 48 };
        for _ in 0..budget {
            if thinking.step(state(), scratch()) {
                break;
            }
        }
    }
    if thinking.phase == AiPhase::Ready {
        let action = thinking.ready;
        if !perform(app, action) {
            perform(app, Action::EndTurn);
        }
        thinking.phase = AiPhase::Idle;
        if state().over {
            app.mode = Mode::Over;
        }
    }
}

fn cycle_unit(app: &mut App, next: bool) {
    let g = state();
    let start = app.selected.map(|s| s as i32).unwrap_or(-1);
    for offset in 1..=g.n_units as i32 {
        let id = (if next {
            start + offset
        } else {
            start.max(0) - offset
        })
        .rem_euclid(g.n_units as i32) as usize;
        let u = g.units[id];
        if u.alive
            && u.owner == g.current
            && (can_move(g, id)
                || any_attack(g, id)
                || pf::rules::can_capture(g, id)
                || can_bend(g, id)
                || pf::rules::can_heal(g, id)
                || pf::rules::can_promote(g, id))
        {
            app.cursor = u.tile as i32;
            select_tile(app);
            return;
        }
    }
    app.note = 20;
}

fn resource_seen(g: &GameState, i: usize, viewer: u8) -> Resource {
    let res = g.tiles[i].resource;
    let visible = match res {
        Resource::Crop => g.has(viewer, pf::TECH_ORGANIZATION) || g.has(viewer, pf::TECH_FARMING),
        Resource::Metal => g.has(viewer, pf::TECH_CLIMBING),
        Resource::Game => g.has(viewer, pf::TECH_HUNTING),
        Resource::Fish => g.has(viewer, pf::TECH_FISHING),
        _ => true,
    };
    if visible {
        res
    } else {
        Resource::None
    }
}

fn livery(g: &GameState, owner: u8) -> usize {
    if owner == 1 && g.players[0].tribe == g.players[1].tribe {
        13
    } else {
        g.players[owner as usize].tribe as usize
    }
}

fn center_camera(app: &mut App) {
    let dim = state().size;
    let (x, y) = gfx::anchor(app.cursor % dim, app.cursor / dim, dim);
    app.camera = (x - 112, y - 70);
    app.range_key = None;
}

fn track_camera(app: &mut App, dim: i32) {
    let (x, y) = gfx::anchor(app.cursor % dim, app.cursor / dim, dim);
    let (sx, sy) = (x - app.camera.0, y - app.camera.1);
    if !(49..=175).contains(&sx) || !(38..=105).contains(&sy) {
        let dx = sx - sx.clamp(49, 175);
        let dy = sy - sy.clamp(38, 105);
        app.camera.0 += if dx.abs() > 80 { dx } else { dx.clamp(-12, 12) };
        app.camera.1 += if dy.abs() > 64 { dy } else { dy.clamp(-8, 8) };
    }
}

fn draw(app: &mut App, gfx: &mut Gfx, frame: &mut GraphicsFrame) {
    if app.mode == Mode::Setup {
        draw_setup(app, gfx, frame);
        return;
    }
    let g = state();
    let dim = g.size;
    let viewer = app.human;
    track_camera(app, dim);
    if app.board_dirty {
        let mut cells = [gfx::IsoCell {
            kind: 0,
            owner: 255,
            road: false,
            occupied: false,
            climate: 255,
            town_level: 0,
        }; MAX_TILES];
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
            if !seen {
                continue;
            }
            cells[i].owner = tile.owner;
            cells[i].climate = u8::from(
                pf::manhattan(i, g.cities[1].tile as usize, dim)
                    < pf::manhattan(i, g.cities[0].tile as usize, dim),
            );
            cells[i].town_level = g.city_at(i).map_or(0, |cid| g.cities[cid].level);
            cells[i].road = seen
                && (tile.road || matches!(tile.structure, Structure::City | Structure::Village));
            cells[i].occupied =
                tile.structure != Structure::None || resource_seen(g, i, viewer) != Resource::None;
        }
        gfx.redraw(dim, &cells[..g.tile_count()]);
        rebuild_decorations(&mut app.decorations, g, viewer);
        app.board_dirty = false;
        app.void = false;
    }
    gfx.show_world(frame, app.camera, Some(g.players.map(|p| p.tribe)));

    let (cx, cy) = screen_of(app, app.cursor as usize, dim);
    gfx.show_cursor(frame, cx, cy);
    if let Some((action, from, t)) = app.effect {
        let target = match action {
            Action::Attack { to, .. } | Action::Convert { to, .. } => Some(to),
            Action::Harvest { tile } | Action::Build { tile, .. } => Some(tile),
            Action::Capture { .. } | Action::Reward { .. } | Action::Train { .. } => Some(from),
            _ => None,
        };
        if let Some(tile) = target {
            let (x, y) = screen_of(app, tile as usize, dim);
            if on_view(x, y) && t % 3 != 0 {
                gfx.show_spark(frame, x, y - 5 - (8 - t) as i32 / 2);
            }
        }
    }
    // Reserve OAM for every visible unit before spending any on scenery.
    let mut sprites = 2i32;
    for unit in g.units[..g.n_units as usize].iter().filter(|u| u.alive) {
        let i = unit.tile as usize;
        let (x, y) = screen_of(app, i, dim);
        if !on_view(x, y) || g.tiles[i].explored & (1 << viewer) == 0 {
            continue;
        }
        let (mut ux, mut uy) = (x, y - 7);
        if let Some((Action::Move { uid, .. }, from, t)) = app.effect {
            if g.units[uid as usize].tile == unit.tile {
                let (ox, oy) = screen_of(app, from as usize, dim);
                ux += (ox - x) * t as i32 / 8;
                uy += (oy - y) * t as i32 / 8 - if (2..=6).contains(&t) { 2 } else { 0 };
            }
        }
        let highlighted = app.cursor as usize == i;
        if (highlighted || (unit.hp as i32) < unit.max_hp()) && sprites < 56 {
            gfx.show_hp(frame, unit.hp as i32, ux, uy);
            sprites += 2;
        }
        let tribe = livery(g, unit.owner);
        gfx.show_unit(frame, unit.kind, tribe, ux, uy);
        sprites += 1;
    }
    mark_range(app, gfx, frame, &mut sprites);
    for decoration in &app.decorations {
        if sprites >= 126 {
            break;
        }
        let (x, y) = (
            decoration.x as i32 - app.camera.0,
            decoration.y as i32 - app.camera.1,
        );
        if on_view(x, y) {
            gfx.show_icon(
                frame,
                decoration.icon as usize,
                x,
                y,
                (decoration.palette != 255).then_some(decoration.palette as usize),
            );
            sprites += 1;
        }
    }

    gfx.clear_hud();
    gfx.fill(0, 0, 30, 1, gfx::STY_HEADER);
    gfx.bar_row(1);
    gfx.bar_row(17);
    gfx.bar_row(18);
    gfx.fill(0, 19, 30, 1, gfx::STY_HEADER);
    draw_top(app, gfx);
    match app.mode {
        Mode::Pause => draw_pause(app, gfx),
        Mode::Tech => app.tech.draw(gfx, g, app.human, app.note == 5),
        Mode::Over => draw_over(app, gfx),
        Mode::Score => draw_score(gfx, g),
        Mode::Pick => draw_pick(app, gfx),
        _ => draw_bottom(app, gfx),
    }
    gfx.show_hud(frame);
}

fn rebuild_decorations(list: &mut alloc::vec::Vec<Decoration>, g: &GameState, viewer: u8) {
    list.clear();
    let dim = g.size;
    for depth in (0..dim * 2 - 1).rev() {
        for row in (depth - dim + 1).max(0)..=depth.min(dim - 1) {
            let col = depth - row;
            let i = (row * dim + col) as usize;
            let tile = &g.tiles[i];
            if tile.explored & (1 << viewer) == 0 {
                continue;
            }
            let icon = gfx::structure_icon(tile.structure)
                .or_else(|| gfx::resource_icon(resource_seen(g, i, viewer)));
            if let Some(icon) = icon {
                let (x, y) = gfx::anchor(col, row, dim);
                let palette = if tile.structure == Structure::City {
                    livery(g, tile.owner) as u8
                } else {
                    255
                };
                let dx = if tile.structure == Structure::None {
                    4
                } else {
                    6
                };
                list.push(Decoration {
                    x: (x + dx) as i16,
                    y: (y - 4) as i16,
                    icon: icon as u8,
                    palette,
                });
            }
        }
    }
}

fn display_aim(app: &App) -> Aim {
    if app.mode != Mode::Play {
        return Aim::None;
    }
    if app.aim != Aim::None {
        return app.aim;
    }
    if app.mode == Mode::Play && app.selected.is_some() && app.cmd_n > 0 {
        return match app.cmds[app.menu_i as usize % app.cmd_n as usize] {
            Cmd::Move => Aim::Move,
            Cmd::Attack => Aim::Attack,
            Cmd::Bend => Aim::Bend,
            _ => Aim::None,
        };
    }
    Aim::None
}

fn mark_range(app: &mut App, gfx: &Gfx, frame: &mut GraphicsFrame, sprites: &mut i32) {
    let aim = display_aim(app);
    let Some(uid) = app.selected else {
        return;
    };
    if aim == Aim::None {
        return;
    }
    let g = state();
    let id = uid as usize;
    if app.range_key != Some((uid, aim)) {
        app.range_key = Some((uid, aim));
        app.targets.clear();
        match aim {
            Aim::Move => {
                let mut dist = [255u8; MAX_TILES];
                pf::rules::reach(g, id, &mut dist);
                for i in 0..g.tile_count() {
                    if pf::rules::can_stop(g, id, i, &dist) {
                        app.targets.push(i as u16);
                    }
                }
            }
            Aim::Attack | Aim::Bend => {
                let from = g.units[id].tile as usize;
                for target in &g.units[..g.n_units as usize] {
                    if !target.alive || target.owner == g.current {
                        continue;
                    }
                    let tile = target.tile as usize;
                    let valid = if aim == Aim::Attack {
                        pf::rules::attack_in_range(g, id, from, tile)
                    } else {
                        pf::chebyshev(from, tile, g.size) == 1
                    };
                    if valid {
                        app.targets.push(target.tile);
                    }
                }
            }
            Aim::None => {}
        }
    }
    for &target in &app.targets {
        if *sprites >= 122 {
            break;
        }
        let (x, y) = screen_of(app, target as usize, g.size);
        if on_view(x, y) {
            gfx.show_marker(frame, x, y, aim != Aim::Move);
            *sprites += 1;
        }
    }
}

fn screen_of(app: &App, i: usize, dim: i32) -> (i32, i32) {
    let (x, y) = gfx::anchor(i as i32 % dim, i as i32 / dim, dim);
    (x - app.camera.0, y - app.camera.1)
}

fn on_view(x: i32, y: i32) -> bool {
    x > -16 && y > -8 && x < 240 && y < 150
}

fn draw_top(app: &App, gfx: &mut Gfx) {
    let g = state();
    let player = &g.players[app.human as usize];
    gfx.text_at(1, 0, player.tribe.name(), gfx::STY_HEADER);
    gfx.text_at(
        13,
        0,
        if g.current == app.human {
            "YOUR TURN"
        } else {
            "RIVAL TURN"
        },
        gfx::STY_HEADER,
    );
    let x = write_styled(gfx, 24, 0, g.turn as i32, gfx::STY_HEADER);
    let x = gfx.text_at(x, 0, "/", gfx::STY_HEADER);
    write_styled(gfx, x, 0, g.max_turns as i32, gfx::STY_HEADER);
    gfx.text_at(1, 1, "STARS", gfx::STY_DIM);
    let x = write_styled(gfx, 7, 1, player.stars as i32, gfx::STY_GOLD);
    let x = gfx.text_at(x, 1, " +", gfx::STY_DIM);
    write_styled(gfx, x, 1, pf::rules::income_of(g, app.human), gfx::STY_GOOD);
    gfx.text_at(19, 1, "SCORE", gfx::STY_DIM);
    write_styled(gfx, 25, 1, player.score, gfx::STY_NORM);
}

fn draw_bottom(app: &App, gfx: &mut Gfx) {
    let g = state();
    if g.current != app.human && !g.over {
        gfx.text_at(1, 17, "RIVAL IS PLANNING", gfx::STY_GOLD);
        gfx.text_at(1, 19, "SELECT  TECH", gfx::STY_HEADER);
        return;
    }
    if app.note != 0 {
        gfx.text_at(
            1,
            17,
            note_text(app.note),
            if matches!(app.note, 6 | 8 | 10 | 15) {
                gfx::STY_BAD
            } else {
                gfx::STY_GOLD
            },
        );
    } else if app.aim != Aim::None {
        draw_aim_line(app, gfx);
    } else if app.cmd_n > 0 {
        draw_selected_line(app, gfx);
    } else {
        draw_cursor_line(app, gfx);
    }
    let hint = if app.aim != Aim::None {
        gfx.text_at(
            1,
            18,
            match app.aim {
                Aim::Move => "BLUE RINGS   MOVE",
                Aim::Attack => "RED RINGS   STRIKE",
                Aim::Bend => "RED RINGS   CONVERT",
                _ => "",
            },
            gfx::STY_DIM,
        );
        "A ACT  B BACK   SELECT TECH"
    } else if app.cmd_n > 0 {
        draw_cmds(app, gfx);
        "A ACT  B BACK   SELECT TECH"
    } else {
        if app.note == 0 {
            gfx.text_at(1, 18, "L/R  READY UNITS", gfx::STY_DIM);
        }
        "A ACT  START END  SELECT TECH"
    };
    gfx.text_at(1, 19, hint, gfx::STY_HEADER);
}

fn draw_aim_line(app: &App, gfx: &mut Gfx) {
    let g = state();
    let Some(uid) = app.selected else {
        return;
    };
    if app.aim == Aim::Attack {
        if pf::rules::attack_in_range(
            g,
            uid as usize,
            g.units[uid as usize].tile as usize,
            app.cursor as usize,
        ) {
            if let Some((hit, back)) = pf::rules::preview(g, uid as usize, app.cursor as usize) {
                let mut x = gfx.text_at(1, 17, "HIT ", gfx::STY_GOOD);
                x = write_styled(gfx, x, 17, hit, gfx::STY_GOOD);
                x = gfx.text_at(x, 17, "  BACK ", gfx::STY_BAD);
                let _ = write_styled(gfx, x, 17, back, gfx::STY_BAD);
                return;
            }
        }
        gfx.text_at(1, 17, "CHOOSE A RED RING", gfx::STY_BAD);
    } else if app.aim == Aim::Move {
        gfx.text_at(1, 17, "BLUE RING, THEN A", gfx::STY_NORM);
    } else {
        gfx.text_at(1, 17, "CHOOSE A NEIGHBOR", gfx::STY_NORM);
    }
}

fn draw_selected_line(app: &App, gfx: &mut Gfx) {
    let g = state();
    let cmd = app.cmds[app.menu_i as usize];
    if matches!(cmd, Cmd::Train | Cmd::Study | Cmd::Reward(_)) {
        let c = g.cities[g.tiles[app.cursor as usize].city as usize];

        let mut x = gfx.text_at(
            1,
            17,
            if c.capital { "CAPITAL LV" } else { "CITY LV" },
            gfx::STY_NORM,
        );
        x = write_styled(gfx, x, 17, c.level as i32, gfx::STY_GOLD);
        if c.reward_pending {
            let _ = gfx.text_at(x, 17, "  CHOOSE REWARD", gfx::STY_GOLD);
        } else {
            let x = gfx.text_at(x, 17, "  POP ", gfx::STY_DIM);
            let x = write_styled(gfx, x, 17, c.progress as i32, gfx::STY_GOOD);
            let x = gfx.text_at(x, 17, "/", gfx::STY_DIM);
            write_styled(gfx, x, 17, c.level as i32 + 1, gfx::STY_NORM);
        }
    } else if cmd == Cmd::Harvest {
        gfx.text_at(1, 17, "2 STARS   +1 POPULATION", gfx::STY_GOLD);
    } else if cmd == Cmd::Build {
        gfx.text_at(1, 17, "DEVELOP THIS TILE", gfx::STY_NORM);
    } else if let Some(id) = app.selected {
        let u = g.units[id as usize];
        let mut x = gfx.text_at(1, 17, u.kind.name(), gfx::STY_NORM);
        x = gfx.text_at(x, 17, " ", gfx::STY_NORM);
        x = write_styled(gfx, x, 17, u.hp as i32, gfx::STY_GOOD);
        x = gfx.text_at(x, 17, "/", gfx::STY_DIM);
        x = write_styled(gfx, x, 17, u.max_hp(), gfx::STY_DIM);
        let _ = gfx.text_at(x, 17, "  B BACK", gfx::STY_DIM);
    }
}

fn draw_cursor_line(app: &App, gfx: &mut Gfx) {
    let g = state();
    let tile_i = app.cursor as usize;
    let tile = &g.tiles[tile_i];
    if tile.explored & (1 << app.human) == 0 {
        gfx.text_at(1, 17, "UNEXPLORED", gfx::STY_DIM);
        return;
    }
    if let Some(uid) = g.unit_at(tile_i) {
        let u = g.units[uid];
        {
            let style = if u.owner == app.human {
                gfx::STY_NORM
            } else {
                gfx::STY_BAD
            };
            let mut x = gfx.text_at(
                1,
                17,
                if u.owner == app.human {
                    "YOUR "
                } else {
                    "FOE "
                },
                style,
            );
            x = gfx.text_at(x, 17, u.kind.name(), style);
            x = gfx.text_at(x, 17, " ", gfx::STY_NORM);
            x = write_styled(gfx, x, 17, u.hp as i32, gfx::STY_GOOD);
            x = gfx.text_at(x, 17, "/", gfx::STY_DIM);
            let _ = write_styled(gfx, x, 17, u.max_hp(), gfx::STY_DIM);
            return;
        }
    }
    if let Some(cid) = g.city_at(tile_i) {
        let c = &g.cities[cid];
        let mut x = gfx.text_at(
            1,
            17,
            if c.capital { "CAPITAL LV" } else { "CITY LV" },
            gfx::STY_NORM,
        );
        x = write_styled(gfx, x, 17, c.level as i32, gfx::STY_GOLD);
        x = gfx.text_at(x, 17, " POP ", gfx::STY_DIM);
        let _ = write_styled(gfx, x, 17, c.population as i32, gfx::STY_NORM);
        return;
    }
    let res = resource_seen(g, tile_i, app.human);
    if let Some(tech) = pf::rules::harvest_tech(res) {
        let name = match res {
            Resource::Fruit => "FRUIT",
            Resource::Fish => "FISH",
            _ => "GAME",
        };
        let x = gfx.text_at(1, 17, name, gfx::STY_NORM);
        if tile.owner == g.current {
            if !g.has(g.current, tech) {
                let x = gfx.text_at(x, 17, "  NEED ", gfx::STY_DIM);
                gfx.text_at(x, 17, pf::TECHS[tech as usize].name, gfx::STY_GOLD);
            } else {
                gfx.text_at(x, 17, "  HARVEST 2 STARS", gfx::STY_GOLD);
            }
        }
        return;
    }
    let name = match tile.structure {
        Structure::Village => "VILLAGE",
        Structure::Ruin => "RUIN",
        Structure::Farm => "FARM",
        Structure::Mine => "MINE",
        Structure::Port => "PORT",
        Structure::Temple
        | Structure::ForestTemple
        | Structure::MountainTemple
        | Structure::WaterTemple => "TEMPLE",
        Structure::Lumber => "LUMBER",
        Structure::Market => "MARKET",
        _ if res == Resource::Metal => "METAL",
        _ if res == Resource::Crop => "CROPS",
        _ => match tile.terrain {
            Terrain::Water => "WATER",
            Terrain::Ocean => "OCEAN",
            Terrain::Forest => "FOREST",
            Terrain::Mountain => "MOUNTAIN",
            Terrain::Field => match res {
                Resource::Fruit => "FRUIT",
                Resource::Crop => "CROPS",
                Resource::Fish => "FISH",
                Resource::Game => "GAME",
                Resource::Metal => "METAL",
                Resource::None => "FIELD",
            },
        },
    };
    gfx.text_at(1, 17, name, gfx::STY_NORM);
}

fn draw_cmds(app: &App, gfx: &mut Gfx) {
    let count = app.cmd_n as usize;
    let selected = app.menu_i as usize;
    let mut start = selected;
    let mut used = cmd_label(app.cmds[selected]).len() + 2;
    while start > 0 {
        let width = cmd_label(app.cmds[start - 1]).len() + 3;
        if used + width > 26 {
            break;
        }
        start -= 1;
        used += width;
    }
    let mut x = 2;
    if start > 0 {
        gfx.text_at(1, 18, "<", gfx::STY_DIM);
    }
    for i in start..count {
        let text = cmd_label(app.cmds[i]);
        let width = text.len() as i32 + 2;
        if x + width > 29 {
            gfx.text_at(29, 18, ">", gfx::STY_DIM);
            break;
        }
        let style = if i == selected {
            gfx::STY_PICK
        } else {
            gfx::STY_LIST
        };
        gfx.fill(x, 18, width, 1, style);
        gfx.text_at(x + 1, 18, text, style);
        x += width + 1;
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
        Cmd::Reward(k) => [
            "WORKSHOP", "BORDER", "WALLS", "GIANT", "EXPLORER", "+5 STARS", "+3 POP", "PARK",
        ][k as usize],
        Cmd::Heal => "HEAL",
        Cmd::Promote => "VETERAN",
        Cmd::Upgrade => "REFIT",
    }
}

fn draw_pick(app: &App, gfx: &mut Gfx) {
    let title = match app.pick {
        Pick::Train => "TRAIN UNIT",
        Pick::Build => "BUILD STRUCTURE",
        Pick::Upgrade => "REFIT VESSEL",
    };
    gfx.panel(4, 3, 22, 13);
    gfx.fill(5, 4, 20, 1, gfx::STY_HEADER);
    gfx.text_at(6, 4, title, gfx::STY_HEADER);
    gfx.text_at(6, 6, "CHOICE", gfx::STY_DIM);
    gfx.text_right(24, 6, "STARS", gfx::STY_DIM);
    let selected = app.menu_i as usize;
    let start = selected
        .saturating_sub(3)
        .min((app.opt_n as usize).saturating_sub(6));
    for (row, i) in (start..app.opt_n as usize).take(6).enumerate() {
        let row = 7 + row as i32;
        let style = if i == selected {
            gfx::STY_PICK
        } else {
            gfx::STY_LIST
        };
        let id = app.opts[i];
        let (name, cost) = match app.pick {
            Pick::Train | Pick::Upgrade => {
                let unit = UnitKind::from_u8(id);
                (unit.name(), unit.stat().cost)
            }
            Pick::Build => {
                let item = Structure::from_u8(id);
                (structure_name(item), item.cost())
            }
        };
        gfx.fill(5, row, 20, 1, style);
        if i == selected {
            gfx.text_at(5, row, ">", style);
        }
        gfx.text_at(6, row, name, style);
        let mut buf = [0; 10];
        gfx.text_right(24, row, decimal(cost as u32, &mut buf), style);
    }
    gfx.text_at(6, 14, "A BUY       B BACK", gfx::STY_DIM);
}

fn draw_pause(app: &App, gfx: &mut Gfx) {
    gfx.panel(4, 3, 22, 13);
    gfx.fill(5, 4, 20, 1, gfx::STY_HEADER);
    gfx.text_at(6, 4, "MATCH MENU", gfx::STY_HEADER);
    const ITEMS: [&str; 6] = [
        "TECH TREE",
        "SAVE GAME",
        "LOAD GAME",
        "NEW MATCH",
        "SCOREBOARD",
        "RESUME MATCH",
    ];
    for (i, title) in ITEMS.iter().enumerate() {
        let row = 7 + i as i32;
        let selected = i == app.pause_i as usize;
        let style = if selected {
            gfx::STY_PICK
        } else {
            gfx::STY_LIST
        };
        gfx.fill(5, row, 20, 1, style);
        if selected {
            gfx.text_at(5, row, ">", style);
        }
        gfx.text_at(6, row, title, style);
    }
    gfx.text_at(6, 14, "A OPEN      B BACK", gfx::STY_DIM);
}

fn draw_score(gfx: &mut Gfx, g: &GameState) {
    gfx.panel(4, 3, 22, 13);
    gfx.fill(5, 4, 20, 1, gfx::STY_HEADER);
    gfx.text_at(6, 4, "SCOREBOARD", gfx::STY_HEADER);
    gfx.text_at(6, 6, "TRIBE", gfx::STY_DIM);
    gfx.text_right(24, 6, "POINTS", gfx::STY_DIM);
    let mut buf = [0; 10];
    for (i, player) in g.players.iter().enumerate() {
        let y = 8 + i as i32 * 2;
        gfx.fill(5, y, 20, 1, gfx::STY_LIST);
        gfx.text_at(6, y, player.tribe.name(), gfx::STY_LIST);
        gfx.text_right(
            24,
            y,
            decimal(player.score.max(0) as u32, &mut buf),
            gfx::STY_KNOWN,
        );
    }
    gfx.text_at(6, 14, "B BACK", gfx::STY_DIM);
}

fn draw_over(app: &App, gfx: &mut Gfx) {
    gfx.panel(5, 5, 20, 8);
    let g = state();
    if g.tie {
        gfx.text_at(8, 6, "TURN LIMIT", gfx::STY_GOLD);
        gfx.text_at(12, 7, "DRAW", gfx::STY_GOLD);
    } else if g.winner == app.human {
        gfx.text_at(11, 6, "VICTORY", gfx::STY_GOOD);
    } else {
        gfx.text_at(11, 6, "DEFEAT", gfx::STY_BAD);
    }
    if !g.tie {
        gfx.text_at(7, 7, "CAPITAL CAPTURED", gfx::STY_DIM);
    }
    let mut x = gfx.text_at(7, 9, "YOU ", gfx::STY_NORM);
    x = write_styled(
        gfx,
        x,
        9,
        g.players[app.human as usize].score,
        gfx::STY_GOLD,
    );
    x = gfx.text_at(x, 9, " FOE ", gfx::STY_DIM);
    let _ = write_styled(
        gfx,
        x,
        9,
        g.players[1 - app.human as usize].score,
        gfx::STY_BAD,
    );
    gfx.text_at(8, 11, "A NEW MATCH", gfx::STY_PICK);
}

fn draw_setup(app: &mut App, gfx: &mut Gfx, frame: &mut GraphicsFrame) {
    if !app.void {
        gfx.title_art();
        app.void = true;
    }
    gfx.show_world(frame, (56, -14), None);
    gfx.clear_hud();
    gfx.text_at(2, 5, "1V1 MIGHT", gfx::STY_GOLD);
    gfx.show_icon(frame, 1, 56, 80, Some(app.tribe[0] as usize));
    gfx.show_unit(frame, UnitKind::Warrior, app.tribe[0] as usize, 42, 86);
    gfx.panel(16, 1, 13, 15);
    let fields = [
        ("YOUR TRIBE", Tribe::from_u8(app.tribe[0]).name()),
        ("RIVAL", Tribe::from_u8(app.tribe[1]).name()),
        ("TERRAIN", MapType::ALL[app.map as usize].name()),
        (
            "MAP SIZE",
            if app.size == 0 {
                "TINY 11X11"
            } else {
                "SMALL 14X14"
            },
        ),
        ("OPPONENT", Difficulty::from_u8(app.diff).name()),
        ("SEED", ""),
    ];
    for (i, (name, value)) in fields.iter().enumerate() {
        let row = 2 + i as i32 * 2;
        let style = if app.field as usize == i {
            gfx::STY_PICK
        } else {
            gfx::STY_NORM
        };
        gfx.text_at(17, row, name, gfx::STY_DIM);
        gfx.fill(17, row + 1, 11, 1, style);
        if i == 5 {
            let mut buf = [0; 10];
            let text = decimal(app.seed, &mut buf);
            gfx.text_at(17, row + 1, text, style);
        } else {
            gfx.text_at(17, row + 1, value, style);
        }
    }
    gfx.bar_row(16);
    gfx.text_at(1, 16, "CAPTURE THE ENEMY CAPITAL", gfx::STY_GOLD);
    gfx.bar_row(18);
    gfx.bar_row(19);
    gfx.text_at(1, 18, "D-PAD  FIELD / VALUE", gfx::STY_DIM);
    gfx.text_at(1, 19, "L/R SEED", gfx::STY_DIM);
    gfx.text_at(19, 19, " A  BEGIN ", gfx::STY_PICK);
    gfx.show_hud(frame);
}

fn decimal(mut n: u32, buf: &mut [u8; 10]) -> &str {
    let mut i = buf.len();
    loop {
        i -= 1;
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

fn note_text(note: u8) -> &'static str {
    match note {
        1 => "CITY CLAIMED",
        2 => "STRUCK",
        3 => "TRAINED",
        4 => "BUILT",
        5 => "RESEARCHED",
        7 => "SAVED",
        8 => "NO SAVE",
        9 => "LOADED",
        10 => "NO ROOM OR STARS",
        11 => "CITY UPGRADED",
        12 => "+1 POPULATION",
        13 => "HEALTH RESTORED",
        14 => "UNIT DEFEATED",
        15 => "NO ACTION ON THIS TILE",
        16 => "UNIT CONVERTED",
        17 => "RUINS EXPLORED",
        18 => "UNIT UPGRADED",
        19 => "LEVEL UP   CHOOSE A REWARD",
        20 => "NO READY UNITS",
        _ => "CANNOT DO THAT",
    }
}

fn structure_name(s: Structure) -> &'static str {
    match s {
        Structure::Road => "ROAD",
        Structure::Farm => "FARM",
        Structure::Mine => "MINE",
        Structure::Lumber => "LUMBER HUT",
        Structure::Windmill => "WINDMILL",
        Structure::Forge => "FORGE",
        Structure::Sawmill => "SAWMILL",
        Structure::Port => "PORT",
        Structure::Temple => "TEMPLE",
        Structure::Market => "MARKET",
        Structure::ForestTemple => "FOREST TEMPLE",
        Structure::MountainTemple => "MOUNTAIN TEMPLE",
        Structure::WaterTemple => "WATER TEMPLE",
        _ => "?",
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
