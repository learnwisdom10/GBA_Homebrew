//! Turn economy, movement, combat application, cities and tech.
//! Eight-neighbor movement uses half-steps for connected roads.

use crate::combat::{combat_damage, defense_bonus_hundredths};
use crate::data::*;
use crate::fow::reveal;
use crate::mapgen::spawn_unit;
use crate::score::resync;
use crate::state::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    EndTurn,
    Move { uid: u8, to: u16 },
    Attack { uid: u8, to: u16 },
    Capture { uid: u8 },
    Harvest { tile: u16 },
    Build { tile: u16, structure: u8 },
    Train { city: u8, kind: u8 },
    Research { tech: u8 },
    Reward { city: u8, kind: u8 },
    Heal { uid: u8 },
    Convert { uid: u8, to: u16 },
    Promote { uid: u8 },
    Upgrade { uid: u8, kind: u8 },
    Recover { uid: u8 },
    Disband { uid: u8 },
}

pub fn apply(state: &mut GameState, action: Action) -> bool {
    if state.over {
        return false;
    }
    let ok = match action {
        Action::EndTurn => {
            end_turn(state);
            true
        }
        Action::Move { uid, to } => try_move(state, uid, to as usize),
        Action::Attack { uid, to } => try_attack(state, uid, to as usize),
        Action::Capture { uid } => try_capture(state, uid),
        Action::Harvest { tile } => try_harvest(state, tile as usize),
        Action::Build { tile, structure } => {
            try_build(state, tile as usize, Structure::from_u8(structure))
        }
        Action::Train { city, kind } => try_train(state, city, UnitKind::from_u8(kind)),
        Action::Research { tech } => try_research(state, tech),
        Action::Reward { city, kind } => try_reward(state, city, kind),
        Action::Heal { uid } => try_heal(state, uid),
        Action::Convert { uid, to } => try_convert(state, uid, to as usize),
        Action::Promote { uid } if can_promote(state, uid as usize) => {
            let u = &mut state.units[uid as usize];
            u.veteran = true;
            u.hp = u.max_hp() as i16;
            true
        }
        Action::Promote { .. } => false,
        Action::Upgrade { uid, kind } => upgrade(state, uid as usize, UnitKind::from_u8(kind)),
        Action::Recover { uid } => try_recover(state, uid),
        Action::Disband { uid } => try_disband(state, uid),
    };
    if ok {
        resync(state);
        check_winner(state);
    }
    ok
}

impl Structure {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            4 => Structure::Road,
            5 => Structure::Farm,
            6 => Structure::Mine,
            7 => Structure::Windmill,
            8 => Structure::Forge,
            9 => Structure::Lumber,
            10 => Structure::Sawmill,
            11 => Structure::Port,
            12 => Structure::Temple,
            13 => Structure::Market,
            14 => Structure::ForestTemple,
            15 => Structure::MountainTemple,
            16 => Structure::WaterTemple,
            1 => Structure::Village,
            2 => Structure::Ruin,
            3 => Structure::City,
            _ => Structure::None,
        }
    }
}

fn pay(state: &mut GameState, player: u8, cost: i32) -> bool {
    if cost < 0 {
        return false;
    }
    let have = state.players[player as usize].stars as i32;
    if have < cost {
        return false;
    }
    state.players[player as usize].stars = (have - cost) as i16;
    true
}

fn gain_stars(state: &mut GameState, player: u8, amount: i32) {
    let next = (state.players[player as usize].stars as i32 + amount).clamp(0, STAR_CAP);
    state.players[player as usize].stars = next as i16;
}

pub fn income_of(state: &GameState, player: u8) -> i32 {
    let mut stars = 0i32;
    for city in &state.cities {
        if !city.alive || city.owner != player {
            continue;
        }
        if besieged(state, city.tile as usize, player) {
            continue;
        }
        stars += city.base_spt();
    }
    let n = state.tile_count();
    for i in 0..n {
        let tile = &state.tiles[i];
        if tile.owner != player || tile.structure != Structure::Market {
            continue;
        }
        if market_active(state, i) {
            stars += 1;
        }
    }
    stars
}

fn besieged(state: &GameState, tile: usize, owner: u8) -> bool {
    state
        .unit_at(tile)
        .is_some_and(|u| state.units[u].owner != owner)
}

fn market_active(state: &GameState, tile: usize) -> bool {
    let (x, y) = xy(tile, state.size);
    for (dx, dy) in NEIGHBORS {
        let nx = x + dx;
        let ny = y + dy;
        if !state.in_bounds(nx, ny) {
            continue;
        }
        let s = state.tiles[idx(nx, ny, state.size)].structure;
        if matches!(
            s,
            Structure::Sawmill | Structure::Windmill | Structure::Forge
        ) {
            return true;
        }
    }
    false
}

pub fn passable(state: &GameState, unit: &Unit, tile: usize) -> bool {
    let t = &state.tiles[tile];
    let kind = unit.kind;
    if kind.has(SK_FLOAT) {
        return match t.terrain {
            Terrain::Water => true,
            Terrain::Ocean => state.has(unit.owner, TECH_SAILING),
            Terrain::Mountain => state.has(unit.owner, TECH_CLIMBING),
            _ => true,
        };
    }
    if t.structure == Structure::Port && t.owner == unit.owner {
        return matches!(t.terrain, Terrain::Water | Terrain::Ocean);
    }
    match t.terrain {
        Terrain::Water | Terrain::Ocean => false,
        Terrain::Mountain => state.has(unit.owner, TECH_CLIMBING),
        Terrain::Field | Terrain::Forest => true,
    }
}

const NEIGHBORS: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

fn road(state: &GameState, unit: &Unit, i: usize) -> bool {
    let t = state.tiles[i];
    (t.road || matches!(t.structure, Structure::Village | Structure::City))
        && (t.owner == 255 || t.owner == unit.owner)
}

fn terminal(state: &GameState, unit: &Unit, i: usize) -> bool {
    let t = state.tiles[i];
    t.terrain == Terrain::Mountain
        || (t.terrain == Terrain::Forest && !road(state, unit, i))
        || (unit.kind.has(SK_FLOAT) != matches!(t.terrain, Terrain::Water | Terrain::Ocean))
        || state.units[..state.n_units as usize].iter().any(|u| {
            u.alive && u.owner != unit.owner && chebyshev(u.tile as usize, i, state.size) == 1
        })
}

/// Writes doubled movement cost to stand on each tile. `255` = unreachable.
/// `0` is the unit's own tile.
pub fn reach(state: &GameState, uid: usize, dist: &mut [u8]) {
    for d in dist.iter_mut() {
        *d = 255;
    }
    let unit = state.units[uid];
    if !unit.alive || unit.moved {
        return;
    }
    let budget = unit.kind.stat().movement * 2;
    let start = unit.tile as usize;
    dist[start] = 0;
    let mut queue = [0u16; MAX_TILES];
    let mut qh = 0usize;
    let mut qt = 1usize;
    queue[0] = start as u16;
    let size = state.size;
    while qh < qt {
        let cur = queue[qh] as usize;
        qh += 1;
        let base = dist[cur] as i32;
        let (x, y) = xy(cur, size);
        if base >= budget || (cur != start && terminal(state, &unit, cur)) {
            continue;
        }
        for (dx, dy) in NEIGHBORS {
            let nx = x + dx;
            let ny = y + dy;
            if !state.in_bounds(nx, ny) {
                continue;
            }
            let ni = idx(nx, ny, size);
            if state.tiles[ni].explored & (1 << unit.owner) == 0 {
                continue;
            }
            if !passable(state, &unit, ni) {
                continue;
            }
            if let Some(other) = state.unit_at(ni) {
                if state.units[other].owner != unit.owner {
                    continue;
                }
            }
            let linked =
                !unit.kind.has(SK_FLOAT) && road(state, &unit, cur) && road(state, &unit, ni);
            let next = base + if linked { 1 } else { 2 };
            if next >= dist[ni] as i32 {
                continue;
            }
            dist[ni] = next as u8;
            if qt < MAX_TILES {
                queue[qt] = ni as u16;
                qt += 1;
            }
        }
    }
}

pub fn can_stop(state: &GameState, uid: usize, tile: usize, dist: &[u8]) -> bool {
    if tile >= state.tile_count() || dist[tile] == 255 || tile == state.units[uid].tile as usize {
        return false;
    }
    state.unit_at(tile).is_none()
}

pub fn attack_in_range(state: &GameState, uid: usize, from: usize, target: usize) -> bool {
    let unit = state.units[uid];
    let range = unit.kind.stat().range;
    if range <= 0 || unit.kind.stat().attack <= 0 {
        return false;
    }
    if unit.moved && !unit.kind.has(SK_DASH) {
        return false;
    }
    if unit.attacked
        || target >= state.tile_count()
        || state.tiles[target].explored & (1 << unit.owner) == 0
    {
        return false;
    }
    if chebyshev(from, target, state.size) > range || chebyshev(from, target, state.size) == 0 {
        return false;
    }
    match state.unit_at(target) {
        Some(other) => state.units[other].owner != unit.owner && state.units[other].alive,
        None => false,
    }
}

fn try_move(state: &mut GameState, uid: u8, to: usize) -> bool {
    let uid = uid as usize;
    if uid >= MAX_UNITS || !state.units[uid].alive {
        return false;
    }
    if state.units[uid].owner != state.current {
        return false;
    }
    let mut dist = [255u8; MAX_TILES];
    reach(state, uid, &mut dist);
    if !can_stop(state, uid, to, &dist) {
        return false;
    }
    move_to(state, uid, to);
    reveal(state, state.current);
    true
}

fn move_to(state: &mut GameState, uid: usize, to: usize) {
    let water = matches!(state.tiles[to].terrain, Terrain::Water | Terrain::Ocean);
    let u = &mut state.units[uid];
    if water && !u.kind.has(SK_FLOAT) {
        u.passenger = u.kind;
        u.kind = UnitKind::Raft;
        u.attacked = true;
    } else if !water && u.kind.has(SK_FLOAT) {
        u.kind = u.passenger;
        u.attacked = true;
    }
    u.tile = to as u16;
    u.moved = true;
}

fn defender_bonus(state: &GameState, unit: &Unit) -> i32 {
    let tile = &state.tiles[unit.tile as usize];
    let on_city = state.city_at(unit.tile as usize).is_some();
    let walls = state
        .city_at(unit.tile as usize)
        .map(|c| state.cities[c].walls)
        .unwrap_or(false);
    let friendly = tile.owner == unit.owner;
    defense_bonus_hundredths(
        tile.terrain,
        on_city,
        walls,
        unit.kind.has(SK_FORTIFY),
        friendly,
        state.has(unit.owner, TECH_ARCHERY),
        state.has(unit.owner, TECH_CLIMBING),
        state.has(unit.owner, TECH_AQUATISM),
    )
}

pub fn preview(state: &GameState, attacker: usize, defender_tile: usize) -> Option<(i32, i32)> {
    let a = state.units[attacker];
    let d_i = state.unit_at(defender_tile)?;
    let d = state.units[d_i];
    if d.owner == a.owner {
        return None;
    }
    let (to_def, to_atk) = combat_damage(
        a.kind.stat().attack,
        a.hp as i32,
        a.max_hp(),
        d.kind.stat().defense,
        d.hp as i32,
        d.max_hp(),
        defender_bonus(state, &d),
    );
    let retal = if retaliation_applies(state, &a, &d) {
        to_atk
    } else {
        0
    };
    Some((to_def, retal))
}

fn retaliation_applies(state: &GameState, attacker: &Unit, defender: &Unit) -> bool {
    if defender.kind.has(SK_STIFF) {
        return false;
    }
    let range = defender.kind.stat().range;
    range > 0 && chebyshev(attacker.tile as usize, defender.tile as usize, state.size) <= range
}

fn try_attack(state: &mut GameState, uid: u8, to: usize) -> bool {
    let uid = uid as usize;
    if uid >= MAX_UNITS || !state.units[uid].alive || state.units[uid].owner != state.current {
        return false;
    }
    let from = state.units[uid].tile as usize;
    if !attack_in_range(state, uid, from, to) {
        return false;
    }
    let Some(def_i) = state.unit_at(to) else {
        return false;
    };
    let (dmg, retal_raw) = preview(state, uid, to).unwrap_or((0, 0));
    hurt(state, def_i, dmg, state.units[uid].owner);
    let def_alive = state.units[def_i].alive;
    let retal = if def_alive { retal_raw } else { 0 };
    if retal > 0 {
        hurt(state, uid, retal, state.units[def_i].owner);
        if !state.units[uid].alive {
            state.units[def_i].kills = state.units[def_i].kills.saturating_add(1);
        }
    }
    if state.units[uid].kind.has(SK_SPLASH) {
        splash(state, uid, to, dmg / 2);
    }
    let attacker_alive = state.units[uid].alive;
    if attacker_alive && !def_alive {
        state.units[uid].kills = state.units[uid].kills.saturating_add(1);
        if state.units[uid].kind.stat().range <= 1
            && passable(state, &state.units[uid], to)
            && (!state.units[uid].kind.has(SK_FLOAT)
                || matches!(state.tiles[to].terrain, Terrain::Water | Terrain::Ocean))
        {
            state.units[uid].tile = to as u16;
        }
        if state.units[uid].kind.has(SK_PERSIST) {
            state.units[uid].moved = true;
            state.units[uid].attacked = false;
            reveal(state, state.current);
            return true;
        }
    }
    if attacker_alive && state.units[uid].kind.has(SK_ESCAPE) {
        state.units[uid].attacked = true;
        state.units[uid].moved = false;
    } else if attacker_alive {
        state.units[uid].attacked = true;
        state.units[uid].moved = true;
    }
    reveal(state, state.current);
    true
}

fn hurt(state: &mut GameState, uid: usize, dmg: i32, killer: u8) {
    if !state.units[uid].alive || dmg <= 0 {
        return;
    }
    let hp = state.units[uid].hp as i32 - dmg;
    if hp <= 0 {
        state.units[uid].alive = false;
        state.units[uid].hp = 0;
        let _ = killer;
    } else {
        state.units[uid].hp = hp as i16;
    }
}

pub fn can_promote(state: &GameState, uid: usize) -> bool {
    alive_current(state, uid)
        && state.units[uid].kills >= 3
        && !state.units[uid].veteran
        && !state.units[uid].kind.has(SK_FLOAT)
        && state.units[uid].kind != UnitKind::Giant
}

pub fn can_upgrade(state: &GameState, uid: usize, kind: UnitKind) -> bool {
    alive_current(state, uid)
        && state.units[uid].kind == UnitKind::Raft
        && matches!(kind, UnitKind::Scout | UnitKind::Rammer | UnitKind::Bomber)
        && state.has(state.current, kind.stat().tech.unwrap())
        && state.stars(state.current) >= kind.stat().cost
        && state.tiles[state.units[uid].tile as usize].owner == state.current
}

fn upgrade(state: &mut GameState, uid: usize, kind: UnitKind) -> bool {
    if !can_upgrade(state, uid, kind) {
        return false;
    }
    pay(state, state.current, kind.stat().cost);
    state.units[uid].kind = kind;
    true
}

fn splash(state: &mut GameState, attacker: usize, target: usize, dmg: i32) {
    if dmg <= 0 {
        return;
    }
    let owner = state.units[attacker].owner;
    let (x, y) = xy(target, state.size);
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let nx = x + dx;
            let ny = y + dy;
            if !state.in_bounds(nx, ny) {
                continue;
            }
            let ni = idx(nx, ny, state.size);
            if let Some(u) = state.unit_at(ni) {
                if state.units[u].owner != owner {
                    hurt(state, u, dmg, owner);
                    if !state.units[u].alive {
                        state.units[attacker].kills = state.units[attacker].kills.saturating_add(1);
                    }
                }
            }
        }
    }
}

pub fn can_capture(state: &GameState, uid: usize) -> bool {
    if !alive_current(state, uid) {
        return false;
    }
    let u = state.units[uid];
    let t = state.tiles[u.tile as usize];
    !u.moved
        && !u.attacked
        && (t.structure == Structure::Ruin
            || (t.structure == Structure::Village
                && t.owner != state.current
                && (state.n_cities as usize) < MAX_CITIES)
            || state
                .city_at(u.tile as usize)
                .is_some_and(|c| state.cities[c].owner != state.current))
}

fn try_capture(state: &mut GameState, uid: u8) -> bool {
    let uid = uid as usize;
    if !can_capture(state, uid) {
        return false;
    }

    let tile_i = state.units[uid].tile as usize;
    let tile = state.tiles[tile_i];
    if state
        .unit_at(tile_i)
        .is_some_and(|u| u != uid && state.units[u].owner != state.current)
    {
        return false;
    }
    if tile.structure == Structure::Village {
        return found_city(state, uid, tile_i);
    }
    if tile.structure == Structure::Ruin {
        state.tiles[tile_i].structure = Structure::None;
        let bonus = 5 + (state.seed.wrapping_add(tile_i as u32) % 6) as i32;
        gain_stars(state, state.current, bonus);
        state.units[uid].moved = true;
        state.units[uid].attacked = true;
        reveal(state, state.current);
        return true;
    }
    if let Some(cid) = state.city_at(tile_i) {
        if state.cities[cid].owner != state.current && state.unit_at(tile_i) == Some(uid) {
            return capture_city(state, uid, cid);
        }
    }
    false
}

fn found_city(state: &mut GameState, uid: usize, tile_i: usize) -> bool {
    if state.n_cities as usize >= MAX_CITIES {
        return false;
    }
    let owner = state.current;
    let cid = state
        .cities
        .iter()
        .position(|c| !c.alive)
        .unwrap_or(state.n_cities as usize);
    if cid >= MAX_CITIES {
        return false;
    }
    let mut city = City::empty();
    city.alive = true;
    city.tile = tile_i as u16;
    city.owner = owner;
    city.level = 1;
    city.population = 0;
    city.border = 1;
    city.capital = false;
    state.cities[cid] = city;
    state.units[uid].home = cid as u8;
    if cid + 1 > state.n_cities as usize {
        state.n_cities = (cid + 1) as u8;
    }
    state.tiles[tile_i].structure = Structure::City;
    state.tiles[tile_i].owner = owner;
    state.tiles[tile_i].city = cid as u8;
    state.tiles[tile_i].resource = Resource::None;
    claim_radius(state, cid);
    state.units[uid].moved = true;
    state.units[uid].attacked = true;
    reveal(state, owner);
    true
}

fn capture_city(state: &mut GameState, uid: usize, cid: usize) -> bool {
    let owner = state.current;
    let prev = state.cities[cid].owner;
    let was_capital = state.cities[cid].capital;
    state.cities[cid].owner = owner;
    for tile in &mut state.tiles {
        if tile.city == cid as u8 {
            tile.owner = owner;
        }
    }
    state.units[uid].home = cid as u8;

    if was_capital {
        state.players[prev as usize].capital_lost = true;
        state.players[prev as usize].alive = false;
        state.winner = owner;
        state.over = true;
    }
    state.units[uid].moved = true;
    state.units[uid].attacked = true;
    reveal(state, owner);
    true
}

fn claim_radius(state: &mut GameState, cid: usize) {
    let city = state.cities[cid];
    let (cx, cy) = xy(city.tile as usize, state.size);
    let r = city.border as i32;
    for y in (cy - r)..=(cy + r) {
        for x in (cx - r)..=(cx + r) {
            if !state.in_bounds(x, y) {
                continue;
            }
            let i = idx(x, y, state.size);
            if state.tiles[i].owner == 255 || state.tiles[i].city == cid as u8 {
                state.tiles[i].owner = city.owner;
                if state.tiles[i].city == 255 || state.tiles[i].city == cid as u8 {
                    state.tiles[i].city = cid as u8;
                }
            }
        }
    }
    let t = city.tile as usize;
    state.tiles[t].owner = city.owner;
    state.tiles[t].city = cid as u8;
}

pub fn harvest_tech(res: Resource) -> Option<u8> {
    match res {
        Resource::Fruit => Some(TECH_ORGANIZATION),
        Resource::Game => Some(TECH_HUNTING),
        Resource::Fish => Some(TECH_FISHING),
        _ => None,
    }
}

fn city_for_tile(state: &GameState, i: usize) -> Option<usize> {
    if i >= state.tile_count() {
        return None;
    }
    let tile = state.tiles[i];
    let city = state.cities.get(tile.city as usize)?;
    (tile.owner == state.current
        && city.alive
        && city.owner == state.current
        && !city.reward_pending
        && !besieged(state, i, state.current))
    .then_some(tile.city as usize)
}

pub fn can_harvest(state: &GameState, tile: usize) -> bool {
    city_for_tile(state, tile).is_some()
        && state.stars(state.current) >= 2
        && harvest_tech(state.tiles[tile].resource)
            .is_some_and(|tech| state.has(state.current, tech))
}

fn try_harvest(state: &mut GameState, tile: usize) -> bool {
    if !can_harvest(state, tile) {
        return false;
    }
    pay(state, state.current, 2);
    state.tiles[tile].resource = Resource::None;
    add_population(state, state.tiles[tile].city as usize, 1);
    true
}

pub fn add_population(state: &mut GameState, city_i: usize, amount: i32) {
    if amount == 0 || !state.cities[city_i].alive {
        return;
    }
    let pop = state.cities[city_i].population as i32 + amount;
    state.cities[city_i].population = pop.clamp(0, 250) as u8;
    state.cities[city_i].progress += amount as i8;
    while state.cities[city_i].progress >= state.cities[city_i].level as i8 + 1 {
        let next = state.cities[city_i].level as i8 + 1;
        state.cities[city_i].level = state.cities[city_i].level.saturating_add(1).min(8);
        state.cities[city_i].progress -= next;
        state.cities[city_i].reward_pending = true;
    }
}

fn try_build(state: &mut GameState, tile_i: usize, structure: Structure) -> bool {
    if !can_build(state, tile_i, structure) {
        return false;
    }
    let owner = state.current;

    let cost = structure.cost();
    if !pay(state, owner, cost) {
        return false;
    }
    if structure == Structure::Road {
        state.tiles[tile_i].road = true;
    } else {
        state.tiles[tile_i].structure = structure;
        state.tiles[tile_i].resource = Resource::None;
        if structure.is_temple() {
            state.tiles[tile_i].temple_level = 1;
            state.tiles[tile_i].extra_age = 0;
        }
    }
    let pop = structure.pop();
    if pop > 0 {
        add_population(state, state.tiles[tile_i].city as usize, pop);
    }
    true
}

pub fn can_build(state: &GameState, tile: usize, structure: Structure) -> bool {
    city_for_tile(state, tile).is_some()
        && build_legal(state, tile, structure)
        && state.stars(state.current) >= structure.cost()
}

fn build_legal(state: &GameState, tile: usize, structure: Structure) -> bool {
    let t = &state.tiles[tile];
    let owner = state.current;
    if t.road && structure == Structure::Road {
        return false;
    }
    if t.structure != Structure::None && structure != Structure::Road {
        return false;
    }
    let tech_ok = match structure {
        Structure::Road => {
            state.has(owner, TECH_ROADS)
                && matches!(t.terrain, Terrain::Field | Terrain::Forest)
                && !matches!(t.structure, Structure::Village | Structure::City)
        }
        Structure::Farm => {
            state.has(owner, TECH_FARMING)
                && t.resource == Resource::Crop
                && t.terrain == Terrain::Field
        }
        Structure::Mine => {
            state.has(owner, TECH_MINING)
                && t.resource == Resource::Metal
                && t.terrain == Terrain::Mountain
        }
        Structure::Lumber => state.has(owner, TECH_FORESTRY) && t.terrain == Terrain::Forest,
        Structure::Windmill => {
            state.has(owner, TECH_CONSTRUCTION)
                && t.terrain == Terrain::Field
                && adjacent_struct(state, tile, Structure::Farm)
                && !city_has(state, tile, Structure::Windmill)
        }
        Structure::Forge => {
            state.has(owner, TECH_SMITHERY)
                && matches!(t.terrain, Terrain::Field | Terrain::Forest)
                && adjacent_struct(state, tile, Structure::Mine)
                && !city_has(state, tile, Structure::Forge)
        }
        Structure::Sawmill => {
            state.has(owner, TECH_MATHEMATICS)
                && t.terrain == Terrain::Field
                && adjacent_struct(state, tile, Structure::Lumber)
                && !city_has(state, tile, Structure::Sawmill)
        }
        Structure::Port => {
            state.has(owner, TECH_FISHING)
                && t.terrain == Terrain::Water
                && adjacent_owner_land(state, tile, owner)
        }
        Structure::Temple => state.has(owner, TECH_FREESPIRIT) && t.terrain == Terrain::Field,
        Structure::Market => {
            state.has(owner, TECH_TRADE)
                && !city_has(state, tile, Structure::Market)
                && t.terrain == Terrain::Field
                && (adjacent_struct(state, tile, Structure::Sawmill)
                    || adjacent_struct(state, tile, Structure::Windmill)
                    || adjacent_struct(state, tile, Structure::Forge))
        }
        Structure::ForestTemple => {
            state.has(owner, TECH_SPIRITUALISM) && t.terrain == Terrain::Forest
        }
        Structure::MountainTemple => {
            state.has(owner, TECH_MEDITATION) && t.terrain == Terrain::Mountain
        }
        Structure::WaterTemple => {
            state.has(owner, TECH_AQUATISM) && matches!(t.terrain, Terrain::Water | Terrain::Ocean)
        }
        _ => false,
    };
    tech_ok
}

fn adjacent_struct(state: &GameState, tile: usize, structure: Structure) -> bool {
    let (x, y) = xy(tile, state.size);
    NEIGHBORS.iter().any(|(dx, dy)| {
        let nx = x + dx;
        let ny = y + dy;
        state.in_bounds(nx, ny) && state.tiles[idx(nx, ny, state.size)].structure == structure
    })
}

fn adjacent_owner_land(state: &GameState, tile: usize, owner: u8) -> bool {
    let (x, y) = xy(tile, state.size);
    NEIGHBORS.iter().any(|(dx, dy)| {
        let nx = x + dx;
        let ny = y + dy;
        if !state.in_bounds(nx, ny) {
            return false;
        }
        let t = &state.tiles[idx(nx, ny, state.size)];
        t.owner == owner && !matches!(t.terrain, Terrain::Water | Terrain::Ocean)
    })
}

fn city_has(state: &GameState, tile: usize, structure: Structure) -> bool {
    let cid = state.tiles[tile].city;
    if cid == 255 {
        return false;
    }
    let n = state.tile_count();
    (0..n).any(|i| state.tiles[i].city == cid && state.tiles[i].structure == structure)
}

fn try_train(state: &mut GameState, city: u8, kind: UnitKind) -> bool {
    let city_i = city as usize;
    if city_i >= MAX_CITIES
        || !state.cities[city_i].alive
        || state.cities[city_i].owner != state.current
    {
        return false;
    }
    if !can_train(state, city_i, kind) {
        return false;
    }
    let spot = state.cities[city_i].tile as usize;
    let Some(uid) = spawn_unit(state, state.current, kind, spot) else {
        return false;
    };
    state.units[uid].moved = true;
    state.units[uid].attacked = true;
    pay(state, state.current, kind.stat().cost)
}

pub fn can_train(state: &GameState, cid: usize, kind: UnitKind) -> bool {
    let Some(c) = state.cities.get(cid) else {
        return false;
    };
    c.alive
        && c.owner == state.current
        && !c.reward_pending
        && state.unit_at(c.tile as usize).is_none()
        && kind != UnitKind::Giant
        && !kind.has(SK_FLOAT)
        && state.stars(state.current) >= kind.stat().cost
        && kind
            .stat()
            .tech
            .is_none_or(|tech| state.has(state.current, tech))
        && state.units.iter().any(|u| !u.alive)
        && state
            .units
            .iter()
            .filter(|u| u.alive && u.owner == state.current && u.home == cid as u8)
            .count()
            <= c.level as usize
}

fn giant_destination(state: &GameState, city: usize) -> Option<usize> {
    let origin = state.cities[city].tile as usize;
    let Some(id) = state.unit_at(origin) else {
        return Some(origin);
    };
    let (x, y) = xy(origin, state.size);
    NEIGHBORS.iter().find_map(|&(dx, dy)| {
        if !state.in_bounds(x + dx, y + dy) {
            return None;
        }
        let tile = idx(x + dx, y + dy, state.size);
        (state.unit_at(tile).is_none() && passable(state, &state.units[id], tile)).then_some(tile)
    })
}

pub fn reward_available(state: &GameState, city: usize, kind: u8) -> bool {
    let Some(c) = state.cities.get(city) else {
        return false;
    };
    c.alive
        && c.owner == state.current
        && c.reward_pending
        && reward_choices(c.level).contains(&kind)
        && (kind != 3
            || state.units.iter().any(|u| !u.alive)
            || giant_destination(state, city).is_none())
}

pub fn can_research(state: &GameState, tech: u8) -> bool {
    let Some(info) = TECHS.get(tech as usize) else {
        return false;
    };
    let p = state.current;
    let cities = state
        .cities
        .iter()
        .filter(|c| c.alive && c.owner == p)
        .count() as i32;
    !state.has(p, tech)
        && info.requires.is_none_or(|req| state.has(p, req))
        && state.stars(p) >= tech_cost(cities, info.tier, state.has(p, TECH_PHILOSOPHY))
}

fn try_research(state: &mut GameState, tech: u8) -> bool {
    if tech as usize >= N_TECHS || state.has(state.current, tech) {
        return false;
    }
    if let Some(req) = TECHS[tech as usize].requires {
        if !state.has(state.current, req) {
            return false;
        }
    }
    let cities = state
        .cities
        .iter()
        .filter(|c| c.alive && c.owner == state.current)
        .count() as i32;
    let cost = tech_cost(
        cities,
        TECHS[tech as usize].tier,
        state.has(state.current, TECH_PHILOSOPHY),
    );
    if !pay(state, state.current, cost) {
        return false;
    }
    state.players[state.current as usize].techs |= 1 << tech;
    true
}

pub fn reward_choices(level: u8) -> [u8; 2] {
    match level {
        2 => [0, 4],
        3 => [2, 5],
        4 => [1, 6],
        _ => [3, 7],
    }
}

fn try_reward(state: &mut GameState, city: u8, kind: u8) -> bool {
    let city_i = city as usize;
    if city_i >= MAX_CITIES
        || !state.cities[city_i].alive
        || state.cities[city_i].owner != state.current
    {
        return false;
    }
    if !reward_available(state, city_i, kind) {
        return false;
    }
    state.cities[city_i].reward_pending = false;
    match kind {
        4 => {
            // Walk a seeded scout path and reveal each surrounding ring.
            let mut pos = state.cities[city_i].tile as usize;
            let mut rng = crate::rng::DotNetRng::new((state.seed ^ pos as u32) as i32);
            for _ in 0..15 {
                let (x, y) = xy(pos, state.size);
                let start = rng.gen_index(8);
                for k in 0..8 {
                    let (dx, dy) = NEIGHBORS[(start + k) % 8];
                    if state.in_bounds(x + dx, y + dy) {
                        pos = idx(x + dx, y + dy, state.size);
                        break;
                    }
                }
                crate::fow::reveal_area(state, state.current, pos, 1);
            }
        }
        5 => gain_stars(state, state.current, 5),
        6 => add_population(state, city_i, 3),
        7 => state.cities[city_i].parks += 1,
        0 => state.cities[city_i].workshop = state.cities[city_i].workshop.saturating_add(1),
        1 => {
            state.cities[city_i].border = state.cities[city_i].border.saturating_add(1).min(4);
            claim_radius(state, city_i);
        }
        2 => state.cities[city_i].walls = true,
        3 => {
            let origin = state.cities[city_i].tile as usize;
            if let Some(id) = state.unit_at(origin) {
                if let Some(dest) = giant_destination(state, city_i) {
                    move_to(state, id, dest);
                } else {
                    state.units[id].alive = false;
                    state.units[id].hp = 0;
                }
            }
            let id = spawn_unit(state, state.current, UnitKind::Giant, origin).unwrap();
            state.units[id].moved = true;
            state.units[id].attacked = true;
        }
        _ => return false,
    }
    reveal(state, state.current);
    true
}

pub fn can_heal(state: &GameState, uid: usize) -> bool {
    if !alive_current(state, uid) {
        return false;
    }
    let u = state.units[uid];
    u.kind == UnitKind::MindBender
        && !u.moved
        && !u.attacked
        && state.units[..state.n_units as usize].iter().any(|ally| {
            ally.alive
                && ally.owner == u.owner
                && (ally.hp as i32) < ally.max_hp()
                && chebyshev(ally.tile as usize, u.tile as usize, state.size) == 1
        })
}

fn try_heal(state: &mut GameState, uid: u8) -> bool {
    let uid = uid as usize;
    if !can_heal(state, uid) {
        return false;
    }
    let origin = state.units[uid].tile as usize;
    for ally in &mut state.units {
        if ally.alive
            && ally.owner == state.current
            && chebyshev(ally.tile as usize, origin, state.size) == 1
        {
            ally.hp = (ally.hp as i32 + 4).min(ally.max_hp()) as i16;
        }
    }
    state.units[uid].moved = true;
    state.units[uid].attacked = true;
    true
}

fn try_convert(state: &mut GameState, uid: u8, to: usize) -> bool {
    let uid = uid as usize;
    if !alive_current(state, uid)
        || state.units[uid].kind != UnitKind::MindBender
        || state.units[uid].moved
        || state.units[uid].attacked
    {
        return false;
    }
    if chebyshev(state.units[uid].tile as usize, to, state.size) != 1 {
        return false;
    }
    let Some(other) = state.unit_at(to) else {
        return false;
    };
    if state.units[other].owner == state.current {
        return false;
    }
    state.units[other].owner = state.current;
    state.units[other].converted = true;
    state.units[other].home = 255;
    state.units[other].moved = true;
    state.units[other].attacked = true;
    state.units[uid].moved = true;
    state.units[uid].attacked = true;
    true
}

fn try_recover(state: &mut GameState, uid: u8) -> bool {
    let uid = uid as usize;
    if !alive_current(state, uid) || state.units[uid].moved || state.units[uid].attacked {
        return false;
    }
    heal_unit(state, uid);
    state.units[uid].moved = true;
    state.units[uid].attacked = true;
    true
}

fn heal_unit(state: &mut GameState, uid: usize) {
    let tile = state.units[uid].tile as usize;
    let own = state.tiles[tile].owner == state.units[uid].owner;
    let amount = if own { 4 } else { 2 };
    let max = state.units[uid].max_hp();
    state.units[uid].hp = (state.units[uid].hp as i32 + amount).min(max) as i16;
}

fn try_disband(state: &mut GameState, uid: u8) -> bool {
    let uid = uid as usize;
    if !alive_current(state, uid)
        || state.units[uid].moved
        || state.units[uid].attacked
        || !state.has(state.current, TECH_FREESPIRIT)
    {
        return false;
    }
    let refund = state.units[uid].kind.stat().cost / 2;
    state.units[uid].alive = false;
    gain_stars(state, state.current, refund);
    true
}

fn alive_current(state: &GameState, uid: usize) -> bool {
    uid < MAX_UNITS && state.units[uid].alive && state.units[uid].owner == state.current
}

fn end_turn(state: &mut GameState) {
    let player = state.current;
    for uid in 0..MAX_UNITS {
        let u = state.units[uid];
        if u.alive && u.owner == player && !u.moved && !u.attacked {
            heal_unit(state, uid);
        }
    }
    grow_temples(state, player);
    let next = state.enemy(player);
    if next == 0 {
        state.turn = state.turn.saturating_add(1);
    }
    if state.turn > state.max_turns {
        state.turn = state.max_turns;
        state.over = true;
        state.tie = true;
        state.winner = 255;
        return;
    }
    if !state.players[next as usize].alive {
        state.winner = player;
        state.over = true;
        return;
    }
    state.current = next;
    begin_turn(state);
}

fn grow_temples(state: &mut GameState, player: u8) {
    let n = state.tile_count();
    for i in 0..n {
        if state.tiles[i].owner != player || !state.tiles[i].structure.is_temple() {
            continue;
        }
        state.tiles[i].extra_age = state.tiles[i].extra_age.saturating_add(1);
        let lvl = 1 + state.tiles[i].extra_age / 3;
        state.tiles[i].temple_level = lvl.min(5);
    }
}

fn begin_turn(state: &mut GameState) {
    let player = state.current;
    if state.players[player as usize].opened {
        let spt = income_of(state, player);
        gain_stars(state, player, spt);
    } else {
        state.players[player as usize].opened = true;
    }
    for unit in state.units.iter_mut() {
        if unit.alive && unit.owner == player {
            unit.moved = false;
            unit.attacked = false;
        }
    }
    reveal(state, player);
}

fn check_winner(state: &mut GameState) {
    if state.over {
        return;
    }
    for p in 0..2u8 {
        if state.players[p as usize].capital_lost {
            state.over = true;
            state.winner = 1 - p;
        }
    }
}

/// Fills `out` with up to its length of legal actions for the current player.
pub fn legal_actions(state: &GameState, out: &mut [Action]) -> usize {
    let mut n = 0;
    visit_actions(state, |action| {
        if n < out.len().saturating_sub(1) {
            out[n] = action;
            n += 1;
        }
    });
    if !state.over && !out.is_empty() {
        out[n] = Action::EndTurn;
        n += 1;
    }
    n
}

/// Visit non-pass actions without truncating late units, cities or research on crowded boards.
pub fn visit_actions(state: &GameState, mut push: impl FnMut(Action)) {
    if state.over {
        return;
    }
    for (uid, unit) in state.units.iter().enumerate() {
        if !unit.alive || unit.owner != state.current {
            continue;
        }
        if !unit.moved {
            let mut dist = [255u8; MAX_TILES];
            reach(state, uid, &mut dist);
            let tiles = state.tile_count();
            for t in 0..tiles {
                if can_stop(state, uid, t, &dist) {
                    push(Action::Move {
                        uid: uid as u8,
                        to: t as u16,
                    });
                }
            }
        }

        let tiles = state.tile_count();
        for t in 0..tiles {
            if attack_in_range(state, uid, unit.tile as usize, t) {
                push(Action::Attack {
                    uid: uid as u8,
                    to: t as u16,
                });
            }
        }
        if can_capture(state, uid) {
            push(Action::Capture { uid: uid as u8 });
        }
        if can_promote(state, uid) {
            push(Action::Promote { uid: uid as u8 });
        }
        for kind in [UnitKind::Scout, UnitKind::Rammer, UnitKind::Bomber] {
            if can_upgrade(state, uid, kind) {
                push(Action::Upgrade {
                    uid: uid as u8,
                    kind: kind as u8,
                });
            }
        }
        if !unit.moved && !unit.attacked && (unit.hp as i32) < unit.max_hp() {
            push(Action::Recover { uid: uid as u8 });
        }

        if can_heal(state, uid) {
            push(Action::Heal { uid: uid as u8 });
        }
        if unit.kind == UnitKind::MindBender && !unit.moved && !unit.attacked {
            let (x, y) = xy(unit.tile as usize, state.size);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 || !state.in_bounds(x + dx, y + dy) {
                        continue;
                    }
                    let ni = idx(x + dx, y + dy, state.size);
                    if let Some(o) = state.unit_at(ni) {
                        if state.units[o].owner != state.current {
                            push(Action::Convert {
                                uid: uid as u8,
                                to: ni as u16,
                            });
                        }
                    }
                }
            }
        }
    }
    for (ci, city) in state.cities.iter().enumerate() {
        if !city.alive || city.owner != state.current {
            continue;
        }
        if city.reward_pending {
            for k in reward_choices(city.level) {
                if reward_available(state, ci, k) {
                    push(Action::Reward {
                        city: ci as u8,
                        kind: k,
                    });
                }
            }
        } else {
            for stat in &UNITS[..8] {
                if can_train(state, ci, stat.kind) {
                    push(Action::Train {
                        city: ci as u8,
                        kind: stat.kind as u8,
                    });
                }
            }
        }
    }
    for tile in 0..state.tile_count() {
        if state.tiles[tile].owner != state.current {
            continue;
        }
        if can_harvest(state, tile) {
            push(Action::Harvest { tile: tile as u16 });
        }
        for st in [
            Structure::Farm,
            Structure::Mine,
            Structure::Lumber,
            Structure::Port,
        ] {
            if can_build(state, tile, st) {
                push(Action::Build {
                    tile: tile as u16,
                    structure: st as u8,
                });
            }
        }
    }
    for tech in 0..N_TECHS as u8 {
        if !can_research(state, tech) {
            continue;
        }

        push(Action::Research { tech });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapgen::generate;

    fn field_duel() -> GameState {
        let mut g = GameState::empty();
        g.size = 11;
        g.players[0] = Player {
            tribe: Tribe::Imperius,
            stars: 10,
            score: 0,
            techs: starting_techs(Tribe::Imperius),
            alive: true,
            opened: true,
            capital_lost: false,
        };
        g.players[1] = Player {
            tribe: Tribe::Bardur,
            stars: 10,
            score: 0,
            techs: starting_techs(Tribe::Bardur),
            alive: true,
            opened: true,
            capital_lost: false,
        };
        for t in g.tiles.iter_mut().take(121) {
            t.terrain = Terrain::Field;
            t.explored = 3;
        }
        g.tiles[60].terrain = Terrain::Mountain;
        g.tiles[61].terrain = Terrain::Water;
        g.units[0] = Unit {
            home: 255,
            passenger: UnitKind::Warrior,
            kills: 0,
            kind: UnitKind::Warrior,
            owner: 0,
            tile: 50,
            hp: 10,
            moved: false,
            attacked: false,
            veteran: false,
            converted: false,
            alive: true,
        };
        g.units[1] = Unit {
            home: 255,
            passenger: UnitKind::Warrior,
            kills: 0,
            kind: UnitKind::Warrior,
            owner: 1,
            tile: 52,
            hp: 10,
            moved: false,
            attacked: false,
            veteran: false,
            converted: false,
            alive: true,
        };
        g.n_units = 2;
        g.cities[0] = City {
            tile: 40,
            owner: 0,
            level: 1,
            capital: true,
            alive: true,
            border: 1,
            ..City::empty()
        };
        g.n_cities = 1;
        g.tiles[40].structure = Structure::City;
        g.tiles[40].owner = 0;
        g.tiles[40].city = 0;
        g.current = 0;
        g
    }

    #[test]
    fn a_harvest_pays_the_ruling_city_without_spending_a_unit_action() {
        let mut g = field_duel();
        g.tiles[41].owner = 0;
        g.tiles[41].city = 0;
        g.tiles[41].resource = Resource::Fruit;
        let stars = g.stars(0);
        assert!(apply(&mut g, Action::Harvest { tile: 41 }));
        assert_eq!(g.stars(0), stars - 2);
        assert_eq!(g.cities[0].progress, 1);
        assert!(!g.units[0].moved);
        assert!(!apply(&mut g, Action::Harvest { tile: 41 }));
    }

    #[test]
    fn a_new_arrival_must_hold_the_village_until_its_next_turn() {
        let mut g = field_duel();
        g.tiles[38].structure = Structure::Village;
        assert!(apply(&mut g, Action::Move { uid: 0, to: 38 }));
        assert!(!apply(&mut g, Action::Capture { uid: 0 }));
        assert!(!apply(&mut g, Action::Move { uid: 0, to: 50 }));
        apply(&mut g, Action::EndTurn);
        apply(&mut g, Action::EndTurn);
        assert!(apply(&mut g, Action::Capture { uid: 0 }));
    }

    #[test]
    fn warrior_cannot_enter_water_or_mountain_without_climbing() {
        let g = field_duel();
        let mut dist = [255u8; MAX_TILES];
        reach(&g, 0, &mut dist);
        assert_eq!(dist[61], 255, "water blocked");
        assert_eq!(dist[60], 255, "mountain blocked");
        assert!(dist[51] < 255, "field is open");
        assert!(can_stop(&g, 0, 51, &dist));
        assert!(!can_stop(&g, 0, 50, &dist));
    }

    #[test]
    fn climbing_opens_mountains_and_roads_double_range() {
        let mut g = field_duel();
        g.players[0].techs |= 1 << TECH_CLIMBING;
        g.tiles[51].terrain = Terrain::Mountain;
        let mut dist = [255u8; MAX_TILES];
        reach(&g, 0, &mut dist);
        assert!(dist[51] < 255, "climbing opens the mountain");
        g.tiles[51].terrain = Terrain::Field;
        // Rider with a road can travel further than a clear field.
        g.units[0].kind = UnitKind::Rider;
        g.units[0].hp = 10;
        g.units[1].alive = false;
        for i in [50usize, 51, 63, 75] {
            g.tiles[i].road = true;
            g.tiles[i].terrain = Terrain::Field;
        }
        reach(&g, 0, &mut dist);
        assert!(dist[75] < 255, "road chain extends a rider");
        g.tiles[51].road = false;
        g.tiles[63].road = false;
        g.tiles[75].road = false;
        reach(&g, 0, &mut dist);
        assert_eq!(dist[75], 255, "without roads a rider stops sooner");
    }

    #[test]
    fn full_health_warriors_trade_five() {
        let mut g = field_duel();
        // Place them adjacent.
        g.units[1].tile = 51;
        let (d, r) = preview(&g, 0, 51).unwrap();
        assert_eq!((d, r), (5, 5));
        assert!(apply(&mut g, Action::Attack { uid: 0, to: 51 }));
        assert_eq!(g.units[1].hp, 5);
        assert_eq!(g.units[0].hp, 5);
        assert!(g.units[0].attacked);
    }

    #[test]
    fn non_dash_cannot_attack_after_moving() {
        let mut g = field_duel();
        g.units[0].kind = UnitKind::Defender;
        g.units[0].hp = 15;
        g.units[1].tile = 61;
        g.tiles[61].terrain = Terrain::Field;
        assert!(apply(&mut g, Action::Move { uid: 0, to: 51 }));
        assert!(g.units[0].moved);
        assert!(!attack_in_range(&g, 0, 51, 61));
    }

    #[test]
    fn city_levels_on_population_threshold() {
        let mut g = field_duel();
        add_population(&mut g, 0, 1);
        assert_eq!(g.cities[0].level, 1);
        add_population(&mut g, 0, 1);
        assert_eq!(g.cities[0].level, 2);
        assert!(g.cities[0].reward_pending);
        assert!(!apply(&mut g, Action::Reward { city: 0, kind: 2 }));
        assert!(apply(&mut g, Action::Reward { city: 0, kind: 0 }));
        assert_eq!(g.cities[0].workshop, 1);
        assert!(!g.cities[0].reward_pending);
    }

    #[test]
    fn tech_cost_matches_polyfish() {
        assert_eq!(tech_cost(1, 1, false), 5);
        assert_eq!(tech_cost(3, 2, false), 10);
        assert_eq!(tech_cost(3, 2, true), 7);
        assert_eq!(tech_cost(1, 3, true), 5);
    }

    #[test]
    fn might_capture_of_capital_ends_the_match() {
        let mut g = generate(
            MapSize::Tiny,
            MapType::Drylands,
            [Tribe::Imperius, Tribe::XinXi],
            1,
        );
        let cap1 = g
            .cities
            .iter()
            .find(|c| c.alive && c.owner == 1)
            .unwrap()
            .tile;
        // Park a warrior of player 0 on the enemy capital and remove defenders.
        for u in g.units.iter_mut() {
            if u.owner == 1 {
                u.alive = false;
            }
        }
        g.units[0].alive = true;
        g.units[0].owner = 0;
        g.units[0].kind = UnitKind::Warrior;
        g.units[0].hp = 10;
        g.units[0].tile = cap1;
        g.units[0].moved = false;
        g.units[0].attacked = false;
        g.current = 0;
        assert!(apply(&mut g, Action::Capture { uid: 0 }));
        assert!(g.over);
        assert_eq!(g.winner, 0);
    }

    #[test]
    fn turn_income_uses_level_plus_capital() {
        let mut g = field_duel();
        g.players[0].opened = true;
        g.players[0].stars = 0;
        g.current = 1;
        g.players[1].opened = true;
        // End player 1 immediately so player 0 begins a paid turn.
        g.units[1].alive = false;
        apply(&mut g, Action::EndTurn);
        assert_eq!(g.current, 0);
        // level 1 capital => 2
        assert_eq!(g.players[0].stars, 2);
    }
}
