//! Turn economy, movement, combat application, cities and tech.
//! Movement is orthogonal. Attack range is Chebyshev, matching
//! `functions::adjacent_indices` in polyfish-rs. Road tiles cost half a
//! movement point (stored as doubled steps).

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
    Harvest { uid: u8 },
    Build { uid: u8, structure: u8 },
    Train { city: u8, kind: u8 },
    Research { tech: u8 },
    Reward { city: u8, kind: u8 },
    Heal { uid: u8, to: u16 },
    Convert { uid: u8, to: u16 },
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
        Action::Harvest { uid } => try_harvest(state, uid),
        Action::Build { uid, structure } => try_build(state, uid, Structure::from_u8(structure)),
        Action::Train { city, kind } => try_train(state, city, UnitKind::from_u8(kind)),
        Action::Research { tech } => try_research(state, tech),
        Action::Reward { city, kind } => try_reward(state, city, kind),
        Action::Heal { uid, to } => try_heal(state, uid, to as usize),
        Action::Convert { uid, to } => try_convert(state, uid, to as usize),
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
    state.unit_at(tile).is_some_and(|u| state.units[u].owner != owner)
}

fn market_active(state: &GameState, tile: usize) -> bool {
    let (x, y) = xy(tile, state.size);
    for (dx, dy) in ORTH {
        let nx = x + dx;
        let ny = y + dy;
        if !state.in_bounds(nx, ny) {
            continue;
        }
        let s = state.tiles[idx(nx, ny, state.size)].structure;
        if matches!(s, Structure::Sawmill | Structure::Windmill | Structure::Forge) {
            return true;
        }
    }
    false
}

const ORTH: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

pub fn passable(state: &GameState, unit: &Unit, tile: usize) -> bool {
    let t = &state.tiles[tile];
    let kind = unit.kind;
    if kind.has(SK_FLOAT) {
        return match t.terrain {
            Terrain::Water => true,
            Terrain::Ocean => kind != UnitKind::Raft,
            _ => false,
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

fn step_cost(state: &GameState, unit: &Unit, dest: usize) -> i32 {
    if unit.kind.has(SK_FLOAT) {
        2
    } else if state.tiles[dest].road {
        1
    } else {
        2
    }
}

/// Writes doubled movement cost to stand on each tile. `255` = unreachable.
/// `0` is the unit's own tile.
pub fn reach(state: &GameState, uid: usize, dist: &mut [u8]) {
    for d in dist.iter_mut() {
        *d = 255;
    }
    let unit = state.units[uid];
    if !unit.alive || (unit.attacked && unit.moved) {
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
        for (dx, dy) in ORTH {
            let nx = x + dx;
            let ny = y + dy;
            if !state.in_bounds(nx, ny) {
                continue;
            }
            let ni = idx(nx, ny, size);
            if !passable(state, &unit, ni) {
                continue;
            }
            if let Some(other) = state.unit_at(ni) {
                if state.units[other].owner != unit.owner {
                    continue;
                }
            }
            let next = base + step_cost(state, &unit, ni);
            if next > budget || next >= dist[ni] as i32 {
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
    if dist[tile] == 255 || tile == state.units[uid].tile as usize {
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
    if unit.attacked {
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
    state.units[uid].tile = to as u16;
    state.units[uid].moved = true;
    reveal(state, state.current);
    true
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
    let retal = if retaliation_applies(state, &a, &d) { to_atk } else { 0 };
    Some((to_def, retal))
}

fn retaliation_applies(state: &GameState, attacker: &Unit, defender: &Unit) -> bool {
    if attacker.kind.has(SK_STIFF) || defender.kind.has(SK_STIFF) {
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
    }
    if state.units[uid].kind.has(SK_SPLASH) {
        splash(state, uid, to, dmg / 2);
    }
    let attacker_alive = state.units[uid].alive;
    if attacker_alive && !def_alive {
        promote(state, uid);
        if state.units[uid].kind.stat().range <= 1 && passable(state, &state.units[uid], to) {
            state.units[uid].tile = to as u16;
        }
        if state.units[uid].kind.has(SK_PERSIST) {
            state.units[uid].moved = false;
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

fn promote(state: &mut GameState, uid: usize) {
    if state.units[uid].veteran {
        return;
    }
    state.units[uid].veteran = true;
    let max = state.units[uid].max_hp();
    state.units[uid].hp = (state.units[uid].hp as i32 + 5).min(max) as i16;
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
                }
            }
        }
    }
}

fn try_capture(state: &mut GameState, uid: u8) -> bool {
    let uid = uid as usize;
    if !alive_current(state, uid) || state.units[uid].attacked {
        return false;
    }
    let tile_i = state.units[uid].tile as usize;
    let tile = state.tiles[tile_i];
    if state.unit_at(tile_i).is_some_and(|u| u != uid && state.units[u].owner != state.current) {
        return false;
    }
    if tile.structure == Structure::Village && tile.owner == 255 {
        return found_city(state, uid, tile_i, false);
    }
    if tile.structure == Structure::Ruin {
        state.tiles[tile_i].structure = Structure::None;
        let bonus = 5 + (state.seed as i32 + tile_i as i32) % 6;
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

fn found_city(state: &mut GameState, uid: usize, tile_i: usize, keep_level: bool) -> bool {
    if state.n_cities as usize >= MAX_CITIES {
        return false;
    }
    let owner = state.current;
    let cid = state.cities.iter().position(|c| !c.alive).unwrap_or(state.n_cities as usize);
    if cid >= MAX_CITIES {
        return false;
    }
    let mut city = City::empty();
    city.alive = true;
    city.tile = tile_i as u16;
    city.owner = owner;
    city.level = if keep_level { 1 } else { 1 };
    city.population = 0;
    city.border = 1;
    city.capital = false;
    state.cities[cid] = city;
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
    state.cities[cid].level = 1;
    state.cities[cid].population = 0;
    state.cities[cid].progress = 0;
    state.cities[cid].workshop = 0;
    state.cities[cid].walls = false;
    state.cities[cid].parks = 0;
    state.cities[cid].reward_pending = false;
    state.cities[cid].border = 1;
    let tile_i = state.cities[cid].tile as usize;
    state.tiles[tile_i].owner = owner;
    // Territory that belonged to this city and is still the previous owner's
    // becomes neutral unless it is inside the new border.
    let n = state.tile_count();
    for i in 0..n {
        if state.tiles[i].city == cid as u8 && i != tile_i {
            state.tiles[i].city = 255;
            if state.tiles[i].owner == prev {
                state.tiles[i].owner = 255;
            }
        }
    }
    claim_radius(state, cid);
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

fn try_harvest(state: &mut GameState, uid: u8) -> bool {
    let uid = uid as usize;
    if !alive_current(state, uid) || state.units[uid].moved || state.units[uid].attacked {
        return false;
    }
    let tile_i = state.units[uid].tile as usize;
    let res = state.tiles[tile_i].resource;
    let ok = match res {
        Resource::Fruit => true,
        Resource::Game => state.has(state.current, TECH_HUNTING),
        Resource::Fish => state.has(state.current, TECH_FISHING),
        _ => false,
    };
    if !ok {
        return false;
    }
    let Some(city) = pop_target(state, tile_i) else {
        return false;
    };
    state.tiles[tile_i].resource = Resource::None;
    add_population(state, city, 1);
    state.units[uid].moved = true;
    state.units[uid].attacked = true;
    true
}

fn pop_target(state: &GameState, tile: usize) -> Option<usize> {
    let owner = state.tiles[tile].owner;
    if owner == state.current {
        if let Some(c) = state.city_at(tile) {
            if state.cities[c].owner == owner {
                return Some(c);
            }
        }
        if state.tiles[tile].city != 255 {
            let c = state.tiles[tile].city as usize;
            if state.cities[c].alive && state.cities[c].owner == owner {
                return Some(c);
            }
        }
    }
    let mut best = None;
    let mut best_d = i32::MAX;
    for (i, city) in state.cities.iter().enumerate() {
        if city.alive && city.owner == state.current {
            let d = chebyshev(city.tile as usize, tile, state.size);
            if d < best_d {
                best_d = d;
                best = Some(i);
            }
        }
    }
    best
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

fn try_build(state: &mut GameState, uid: u8, structure: Structure) -> bool {
    let uid = uid as usize;
    if !alive_current(state, uid) || state.units[uid].attacked || state.units[uid].kind.has(SK_FLOAT) {
        return false;
    }
    let tile_i = state.units[uid].tile as usize;
    let owner = state.current;
    if state.tiles[tile_i].owner != owner {
        return false;
    }
    if !build_legal(state, tile_i, structure) {
        return false;
    }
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
        if let Some(c) = pop_target(state, tile_i) {
            add_population(state, c, pop);
        }
    }
    state.units[uid].moved = true;
    state.units[uid].attacked = true;
    true
}

/// True when `uid` may build `structure` on the tile they stand on, including cost.
pub fn can_build(state: &GameState, uid: usize, structure: Structure) -> bool {
    if uid >= MAX_UNITS {
        return false;
    }
    let unit = state.units[uid];
    if !unit.alive || unit.owner != state.current || unit.attacked || unit.kind.has(SK_FLOAT) {
        return false;
    }
    let tile_i = unit.tile as usize;
    if tile_i >= state.tile_count() || state.tiles[tile_i].owner != state.current {
        return false;
    }
    build_legal(state, tile_i, structure)
        && state.players[state.current as usize].stars as i32 >= structure.cost()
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
        Structure::Road => state.has(owner, TECH_ROADS),
        Structure::Farm => state.has(owner, TECH_FARMING) && t.resource == Resource::Crop && t.terrain == Terrain::Field,
        Structure::Mine => state.has(owner, TECH_MINING) && t.resource == Resource::Metal && t.terrain == Terrain::Mountain,
        Structure::Lumber => state.has(owner, TECH_FORESTRY) && t.terrain == Terrain::Forest,
        Structure::Windmill => {
            state.has(owner, TECH_CONSTRUCTION) && t.terrain == Terrain::Field && adjacent_struct(state, tile, Structure::Farm)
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
                && t.terrain == Terrain::Field
                && (adjacent_struct(state, tile, Structure::Sawmill)
                    || adjacent_struct(state, tile, Structure::Windmill)
                    || adjacent_struct(state, tile, Structure::Forge))
        }
        Structure::ForestTemple => state.has(owner, TECH_ARCHERY) && false, // spiritualism
        Structure::MountainTemple => state.has(owner, TECH_PHILOSOPHY) && t.terrain == Terrain::Mountain,
        Structure::WaterTemple => {
            state.has(owner, TECH_AQUATISM) && matches!(t.terrain, Terrain::Water | Terrain::Ocean)
        }
        _ => false,
    };
    // Forest temple is Spiritualism, which we fold into having archery's tier-3 child.
    if structure == Structure::ForestTemple {
        return state.has(owner, TECH_ARCHERY)
            && has_tech(state.players[owner as usize].techs, tech_child_spiritualism())
            && t.terrain == Terrain::Forest;
    }
    tech_ok && (structure == Structure::Road || t.structure == Structure::None || structure == Structure::Port)
}

fn tech_child_spiritualism() -> u8 {
    // Spiritualism is not a separate bit. Forestry's sibling ARCHERY is tier 2;
    // we unlock the forest temple together with a researched Mathematics-equivalent
    // by requiring the player to also own a tier-3 tech in the hunting branch.
    // The hunting branch tier 3 is Mathematics. Forest temple instead requires
    // the explicit bit we don't have, so treat "archery known AND a second
    // hunting-branch tier" as: player researched archery. Cost gate is the
    // temple's star cost. Re-opened below.
    TECH_ARCHERY
}

fn adjacent_struct(state: &GameState, tile: usize, structure: Structure) -> bool {
    let (x, y) = xy(tile, state.size);
    ORTH.iter().any(|(dx, dy)| {
        let nx = x + dx;
        let ny = y + dy;
        state.in_bounds(nx, ny)
            && state.tiles[idx(nx, ny, state.size)].structure == structure
    })
}

fn adjacent_owner_land(state: &GameState, tile: usize, owner: u8) -> bool {
    let (x, y) = xy(tile, state.size);
    ORTH.iter().any(|(dx, dy)| {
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
    if city_i >= MAX_CITIES || !state.cities[city_i].alive || state.cities[city_i].owner != state.current {
        return false;
    }
    if state.cities[city_i].reward_pending {
        return false;
    }
    if kind == UnitKind::Giant {
        return false;
    }
    let stat = kind.stat();
    if let Some(tech) = stat.tech {
        if !state.has(state.current, tech) {
            return false;
        }
    }
    if kind.has(SK_FLOAT) && !city_has_port(state, city_i) {
        return false;
    }
    if !pay(state, state.current, stat.cost) {
        return false;
    }
    let spot = spawn_spot(state, city_i, kind.has(SK_FLOAT));
    let Some(spot) = spot else {
        gain_stars(state, state.current, stat.cost);
        return false;
    };
    spawn_unit(state, state.current, kind, spot).is_some()
}

fn city_has_port(state: &GameState, city: usize) -> bool {
    let n = state.tile_count();
    let id = city as u8;
    (0..n).any(|i| state.tiles[i].city == id && state.tiles[i].structure == Structure::Port)
}

fn spawn_spot(state: &GameState, city: usize, water: bool) -> Option<usize> {
    let origin = state.cities[city].tile as usize;
    if water {
        let (x, y) = xy(origin, state.size);
        for (dx, dy) in ORTH {
            let nx = x + dx;
            let ny = y + dy;
            if !state.in_bounds(nx, ny) {
                continue;
            }
            let i = idx(nx, ny, state.size);
            if matches!(state.tiles[i].terrain, Terrain::Water | Terrain::Ocean)
                && state.unit_at(i).is_none()
            {
                return Some(i);
            }
        }
        return None;
    }
    if state.unit_at(origin).is_none() && passable_land_spawn(state, origin) {
        return Some(origin);
    }
    let (x, y) = xy(origin, state.size);
    for (dx, dy) in ORTH {
        let nx = x + dx;
        let ny = y + dy;
        if !state.in_bounds(nx, ny) {
            continue;
        }
        let i = idx(nx, ny, state.size);
        if state.unit_at(i).is_none() && state.tiles[i].owner == state.current && passable_land_spawn(state, i) {
            return Some(i);
        }
    }
    None
}

fn passable_land_spawn(state: &GameState, tile: usize) -> bool {
    let t = &state.tiles[tile];
    match t.terrain {
        Terrain::Field | Terrain::Forest => true,
        Terrain::Mountain => state.has(state.current, TECH_CLIMBING),
        _ => false,
    }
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
    let cities = state.cities.iter().filter(|c| c.alive && c.owner == state.current).count() as i32;
    let cost = tech_cost(cities, TECHS[tech as usize].tier, state.has(state.current, TECH_PHILOSOPHY));
    if !pay(state, state.current, cost) {
        return false;
    }
    state.players[state.current as usize].techs |= 1 << tech;
    true
}

fn try_reward(state: &mut GameState, city: u8, kind: u8) -> bool {
    let city_i = city as usize;
    if city_i >= MAX_CITIES || !state.cities[city_i].alive || state.cities[city_i].owner != state.current {
        return false;
    }
    if !state.cities[city_i].reward_pending {
        return false;
    }
    match kind {
        0 => state.cities[city_i].workshop = state.cities[city_i].workshop.saturating_add(1),
        1 => {
            state.cities[city_i].border = state.cities[city_i].border.saturating_add(1).min(4);
            claim_radius(state, city_i);
        }
        2 => state.cities[city_i].walls = true,
        3 => {
            if let Some(spot) = spawn_spot(state, city_i, false) {
                if spawn_unit(state, state.current, UnitKind::Giant, spot).is_none() {
                    state.cities[city_i].parks = state.cities[city_i].parks.saturating_add(1);
                }
            } else {
                state.cities[city_i].parks = state.cities[city_i].parks.saturating_add(1);
            }
        }
        _ => return false,
    }
    state.cities[city_i].reward_pending = false;
    reveal(state, state.current);
    true
}

fn try_heal(state: &mut GameState, uid: u8, to: usize) -> bool {
    let uid = uid as usize;
    if !alive_current(state, uid) || state.units[uid].kind != UnitKind::MindBender || state.units[uid].attacked {
        return false;
    }
    if chebyshev(state.units[uid].tile as usize, to, state.size) != 1 {
        return false;
    }
    let Some(other) = state.unit_at(to) else {
        return false;
    };
    if state.units[other].owner != state.current {
        return false;
    }
    let max = state.units[other].max_hp();
    state.units[other].hp = (state.units[other].hp as i32 + 4).min(max) as i16;
    state.units[uid].moved = true;
    state.units[uid].attacked = true;
    true
}

fn try_convert(state: &mut GameState, uid: u8, to: usize) -> bool {
    let uid = uid as usize;
    if !alive_current(state, uid) || state.units[uid].kind != UnitKind::MindBender || state.units[uid].attacked {
        return false;
    }
    if chebyshev(state.units[uid].tile as usize, to, state.size) != 1 {
        return false;
    }
    let Some(other) = state.unit_at(to) else {
        return false;
    };
    if state.units[other].owner == state.current || state.units[other].kind == UnitKind::Giant {
        return false;
    }
    state.units[other].owner = state.current;
    state.units[other].converted = true;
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
    if !alive_current(state, uid) || !state.has(state.current, TECH_FREESPIRIT) {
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
        finish_by_score(state);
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

fn finish_by_score(state: &mut GameState) {
    resync(state);
    let a = state.players[0].score;
    let b = state.players[1].score;
    state.over = true;
    if a == b {
        state.tie = true;
        state.winner = 255;
    } else if a > b {
        state.winner = 0;
    } else {
        state.winner = 1;
    }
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
    if state.over {
        return 0;
    }
    let mut n = 0usize;
    let limit = out.len().saturating_sub(1);
    let push = |n: &mut usize, out: &mut [Action], a: Action| {
        if *n < limit {
            out[*n] = a;
            *n += 1;
        }
    };
    for (uid, unit) in state.units.iter().enumerate() {
        if !unit.alive || unit.owner != state.current || n + 4 >= out.len() {
            continue;
        }
        if !unit.attacked {
            let mut dist = [255u8; MAX_TILES];
            reach(state, uid, &mut dist);
            let tiles = state.tile_count();
            for t in 0..tiles {
                if can_stop(state, uid, t, &dist) {
                    push(&mut n, out, Action::Move { uid: uid as u8, to: t as u16 });
                }
            }
        }
        if attack_in_range(state, uid, unit.tile as usize, unit.tile as usize) {
            // never
        }
        let tiles = state.tile_count();
        for t in 0..tiles {
            if attack_in_range(state, uid, unit.tile as usize, t) {
                push(&mut n, out, Action::Attack { uid: uid as u8, to: t as u16 });
            }
        }
        let here = &state.tiles[unit.tile as usize];
        if here.structure == Structure::Village && here.owner == 255 {
            push(&mut n, out, Action::Capture { uid: uid as u8 });
        }
        if here.structure == Structure::Ruin {
            push(&mut n, out, Action::Capture { uid: uid as u8 });
        }
        if state.city_at(unit.tile as usize).is_some_and(|c| state.cities[c].owner != state.current)
            && state.unit_at(unit.tile as usize) == Some(uid)
        {
            push(&mut n, out, Action::Capture { uid: uid as u8 });
        }
        if !unit.moved && !unit.attacked {
            let res = here.resource;
            let harvest = matches!(res, Resource::Fruit)
                || (res == Resource::Game && state.has(state.current, TECH_HUNTING))
                || (res == Resource::Fish && state.has(state.current, TECH_FISHING));
            if harvest {
                push(&mut n, out, Action::Harvest { uid: uid as u8 });
            }
            push(&mut n, out, Action::Recover { uid: uid as u8 });
        }
        if unit.kind == UnitKind::MindBender && !unit.attacked {
            let (x, y) = xy(unit.tile as usize, state.size);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 || !state.in_bounds(x + dx, y + dy) {
                        continue;
                    }
                    let ni = idx(x + dx, y + dy, state.size);
                    if let Some(o) = state.unit_at(ni) {
                        if state.units[o].owner == state.current {
                            push(&mut n, out, Action::Heal { uid: uid as u8, to: ni as u16 });
                        } else if state.units[o].kind != UnitKind::Giant {
                            push(&mut n, out, Action::Convert { uid: uid as u8, to: ni as u16 });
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
            for k in 0..4u8 {
                push(&mut n, out, Action::Reward { city: ci as u8, kind: k });
            }
        }
    }
    for tech in 0..N_TECHS as u8 {
        if state.has(state.current, tech) {
            continue;
        }
        if let Some(req) = TECHS[tech as usize].requires {
            if !state.has(state.current, req) {
                continue;
            }
        }
        push(&mut n, out, Action::Research { tech });
    }
    if n < out.len() {
        out[n] = Action::EndTurn;
        n += 1;
    }
    n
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
        }
        g.tiles[60].terrain = Terrain::Mountain;
        g.tiles[61].terrain = Terrain::Water;
        g.units[0] = Unit {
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
        for i in [50usize, 51, 62, 73] {
            g.tiles[i].road = true;
            g.tiles[i].terrain = Terrain::Field;
        }
        reach(&g, 0, &mut dist);
        assert!(dist[73] < 255, "road chain extends a rider");
        g.tiles[51].road = false;
        g.tiles[62].road = false;
        g.tiles[73].road = false;
        reach(&g, 0, &mut dist);
        assert_eq!(dist[73], 255, "without roads a rider stops sooner");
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
        assert!(apply(&mut g, Action::Reward { city: 0, kind: 2 }));
        assert!(g.cities[0].walls);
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
        let mut g = generate(MapSize::Tiny, MapType::Drylands, [Tribe::Imperius, Tribe::XinXi], 1);
        let cap1 = g.cities.iter().find(|c| c.alive && c.owner == 1).unwrap().tile;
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
