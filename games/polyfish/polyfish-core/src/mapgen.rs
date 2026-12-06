//! Integer map generator for Tiny (11×11) and Small (14×14).
//!
//! The shape follows `polyfish-rs/src/mapgen.rs`: tribe biome rates, two capitals
//! forced to field, villages and ruins, starting tech/stars/unit, and a square
//! capital border. Water is stamped from the map type's wetness. The Knuth
//! generator is the same `DotNetRandom` core; tile rolls use its integer stream
//! because the GBA build cannot use the original `f64` `Sample()`.

use crate::data::*;
use crate::fow::reveal;
use crate::rng::DotNetRng;
use crate::score::resync;
use crate::state::*;

pub fn generate(size: MapSize, map_type: MapType, tribes: [Tribe; 2], seed: u32) -> GameState {
    let mut g = GameState::empty();
    g.size = size.dim();
    g.map_type = map_type;
    g.seed = seed;
    g.turn = 1;
    g.current = 0;
    g.max_turns = MAX_TURNS;
    let n = g.tile_count();
    let dim = g.size;
    let mut rng = DotNetRng::new(seed as i32);

    for t in g.tiles.iter_mut().take(n) {
        *t = Tile::empty();
        t.terrain = Terrain::Ocean;
    }

    let water_target = (n as i32 * map_type.water_permille()) / 1000;
    let land_target = (n as i32 - water_target).clamp(20, n as i32);

    let (c0, c1) = place_capitals(&mut rng, dim);
    let caps = [c0, c1];

    // Grow land from each capital until the wetness budget is met.
    let mut land = [false; MAX_TILES];
    let mut land_count = 0i32;
    for &cap in &caps {
        land[cap] = true;
        land_count += 1;
        g.tiles[cap].terrain = Terrain::Field;
    }
    let mut frontier = [0u16; MAX_TILES];
    let mut flen = 2usize;
    frontier[0] = c0 as u16;
    frontier[1] = c1 as u16;
    let mut guard = 0;
    while land_count < land_target && flen > 0 && guard < 4000 {
        guard += 1;
        let pick = rng.gen_index(flen);
        let cur = frontier[pick] as usize;
        let (x, y) = xy(cur, dim);
        let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let (dx, dy) = dirs[rng.gen_index(4)];
        let nx = x + dx;
        let ny = y + dy;
        if !g.in_bounds(nx, ny) {
            continue;
        }
        let ni = idx(nx, ny, dim);
        if land[ni] {
            continue;
        }
        // Keep a one-tile ocean moat chance so archipelago/water world stay wet.
        if map_type as u8 >= MapType::Archipelago as u8 && rng.chance(35, 100) {
            continue;
        }
        land[ni] = true;
        land_count += 1;
        g.tiles[ni].terrain = Terrain::Field;
        if flen < MAX_TILES {
            frontier[flen] = ni as u16;
            flen += 1;
        }
    }

    // Shallow water is water adjacent to land; the rest stays ocean.
    for i in 0..n {
        if land[i] {
            continue;
        }
        let (x, y) = xy(i, dim);
        let mut shore = false;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let nx = x + dx;
            let ny = y + dy;
            if g.in_bounds(nx, ny) && land[idx(nx, ny, dim)] {
                shore = true;
            }
        }
        g.tiles[i].terrain = if shore { Terrain::Water } else { Terrain::Ocean };
    }

    // Biomes: nearest capital's tribe rates.
    for i in 0..n {
        if !land[i] || caps.contains(&i) {
            continue;
        }
        let d0 = manhattan(i, caps[0], dim);
        let d1 = manhattan(i, caps[1], dim);
        let tribe = if d0 <= d1 { tribes[0] } else { tribes[1] };
        let (m, f, field) = biome_rates(tribe);
        let roll = rng.gen_range(0, (m + f + field).max(1));
        g.tiles[i].terrain = if roll < m {
            Terrain::Mountain
        } else if roll < m + f {
            Terrain::Forest
        } else {
            Terrain::Field
        };
    }

    // Resources.
    for i in 0..n {
        if caps.contains(&i) {
            continue;
        }
        let terrain = g.tiles[i].terrain;
        let near = manhattan(i, caps[0], dim).min(manhattan(i, caps[1], dim)) <= 2;
        match terrain {
            Terrain::Field => {
                if rng.chance(if near { 22 } else { 14 }, 100) {
                    g.tiles[i].resource = if rng.chance(1, 2) { Resource::Fruit } else { Resource::Crop };
                }
            }
            Terrain::Forest => {
                if rng.chance(if near { 28 } else { 18 }, 100) {
                    g.tiles[i].resource = if rng.chance(1, 2) { Resource::Fruit } else { Resource::Game };
                }
            }
            Terrain::Mountain => {
                if rng.chance(18, 100) {
                    g.tiles[i].resource = Resource::Metal;
                }
            }
            Terrain::Water => {
                if rng.chance(16, 100) {
                    g.tiles[i].resource = Resource::Fish;
                }
            }
            Terrain::Ocean => {}
        }
    }

    // Villages and ruins on open land, away from capitals.
    for i in 0..n {
        if !land[i] || caps.contains(&i) {
            continue;
        }
        if g.tiles[i].resource != Resource::None {
            continue;
        }
        let far = manhattan(i, caps[0], dim) > 3 && manhattan(i, caps[1], dim) > 3;
        if !far || g.tiles[i].terrain == Terrain::Mountain {
            continue;
        }
        if rng.chance(7, 100) {
            g.tiles[i].structure = Structure::Village;
        } else if rng.chance(4, 100) {
            g.tiles[i].structure = Structure::Ruin;
        }
    }

    for (p, tribe) in tribes.iter().enumerate() {
        let p = p as u8;
        g.players[p as usize].tribe = *tribe;
        g.players[p as usize].alive = true;
        g.players[p as usize].stars = tribe.starting_stars() as i16;
        g.players[p as usize].techs = starting_techs(*tribe);
        g.players[p as usize].opened = p == 0;
        let cap = caps[p as usize];
        let mut city = City::empty();
        city.alive = true;
        city.tile = cap as u16;
        city.owner = p;
        city.capital = true;
        city.border = 1;
        if tribe.is_luxidoor() {
            city.level = 3;
            city.population = 5;
            city.progress = 0;
        } else {
            city.level = 1;
            city.population = 0;
        }
        let cid = g.n_cities;
        g.cities[cid as usize] = city;
        g.n_cities += 1;
        g.tiles[cap].structure = Structure::City;
        g.tiles[cap].city = cid;
        g.tiles[cap].terrain = Terrain::Field;
        g.tiles[cap].resource = Resource::None;
        claim_border(&mut g, cid as usize);

        provision_capital(&mut g, cap, *tribe, &mut rng);
        let kind = starting_unit(*tribe);
        spawn_unit(&mut g, p, kind, cap);
    }

    reveal(&mut g, 0);
    reveal(&mut g, 1);
    resync(&mut g);
    g
}

fn provision_capital(g: &mut GameState, cap: usize, tribe: Tribe, rng: &mut DotNetRng) {
    let (resource, terrain, count) = match tribe {
        Tribe::Imperius => (Resource::Fruit, Terrain::Field, 2),
        Tribe::Bardur => (Resource::Game, Terrain::Forest, 2),
        Tribe::Kickoo => (Resource::Fish, Terrain::Water, 2),
        Tribe::Zebasi => (Resource::Crop, Terrain::Field, 1),
        _ => return,
    };
    let (x,y) = xy(cap, g.size);
    let mut candidates = [0usize; 8];
    let mut n = 0;
    let mut have = 0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx,dy)==(0,0) || !g.in_bounds(x+dx,y+dy) { continue; }
            let i = idx(x+dx,y+dy,g.size);
            let tile = &g.tiles[i];
            if tile.city != g.tiles[cap].city || tile.structure != Structure::None { continue; }
            if tile.resource == resource { have += 1; } else { candidates[n] = i; n += 1; }
        }
    }
    while have < count && n > 0 {
        let pick = rng.gen_index(n);
        let t = &mut g.tiles[candidates[pick]];
        t.terrain = terrain;
        t.resource = resource;
        n -= 1;
        candidates[pick] = candidates[n];
        have += 1;
    }
}

fn place_capitals(rng: &mut DotNetRng, dim: i32) -> (usize, usize) {
    let margin = 1;
    let mut best = (idx(margin, margin, dim), idx(dim - 1 - margin, dim - 1 - margin, dim));
    let mut best_d = 0;
    for _ in 0..12 {
        let x0 = rng.gen_range(margin, dim - margin);
        let y0 = rng.gen_range(margin, dim / 2);
        let x1 = rng.gen_range(margin, dim - margin);
        let y1 = rng.gen_range(dim / 2, dim - margin);
        let a = idx(x0, y0, dim);
        let b = idx(x1, y1, dim);
        let d = manhattan(a, b, dim);
        if d > best_d {
            best_d = d;
            best = (a, b);
        }
    }
    best
}

fn claim_border(g: &mut GameState, city_i: usize) {
    let city = g.cities[city_i];
    let (cx, cy) = xy(city.tile as usize, g.size);
    let r = city.border as i32;
    let owner = city.owner;
    for y in (cy - r)..=(cy + r) {
        for x in (cx - r)..=(cx + r) {
            if !g.in_bounds(x, y) {
                continue;
            }
            let i = idx(x, y, g.size);
            let tile = &mut g.tiles[i];
            if tile.owner == 255 {
                tile.owner = owner;
                if tile.city == 255 {
                    tile.city = city_i as u8;
                }
            }
        }
    }
    // City tile itself.
    let t = city.tile as usize;
    g.tiles[t].owner = owner;
    g.tiles[t].city = city_i as u8;
}

pub fn spawn_unit(g: &mut GameState, owner: u8, kind: UnitKind, tile: usize) -> Option<usize> {
    if g.unit_at(tile).is_some() {
        return None;
    }
    let slot = g.units.iter().position(|u| !u.alive)?;
    if slot >= MAX_UNITS {
        return None;
    }
    g.units[slot] = Unit {
        kind,
        passenger: kind,
        home: g.tiles[tile].city,
        kills: 0,
        owner,
        tile: tile as u16,
        hp: kind.stat().health as i16,
        moved: false,
        attacked: false,
        veteran: false,
        converted: false,
        alive: true,
    };
    if slot + 1 > g.n_units as usize {
        g.n_units = (slot + 1) as u8;
    }
    Some(slot)
}

/// `255` is neutral. Otherwise the value is the player index.
pub fn tile_owner_player(tile_owner: u8) -> Option<u8> {
    if tile_owner < 2 { Some(tile_owner) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_and_determinism() {
        let a = generate(MapSize::Tiny, MapType::Drylands, [Tribe::Imperius, Tribe::Bardur], 99);
        let b = generate(MapSize::Tiny, MapType::Drylands, [Tribe::Imperius, Tribe::Bardur], 99);
        assert_eq!(a.tile_count(), 121);
        assert_eq!(a.tiles[0].terrain, b.tiles[0].terrain);
        assert_eq!(a.players[0].stars, b.players[0].stars);
        let s = generate(MapSize::Small, MapType::Lakes, [Tribe::Kickoo, Tribe::Zebasi], 3);
        assert_eq!(s.tile_count(), 196);
        assert!(s.n_cities >= 2);
        assert!(s.units.iter().filter(|u| u.alive).count() >= 2);
    }

    #[test]
    fn wetness_orders_map_types() {
        let tribes = [Tribe::Imperius, Tribe::Kickoo];
        let mut waters = [0i32; 6];
        for (i, map) in MapType::ALL.iter().enumerate() {
            let mut sum = 0;
            for seed in 0..6 {
                let g = generate(MapSize::Small, *map, tribes, seed);
                sum += g.tiles.iter().take(g.tile_count()).filter(|t| {
                    matches!(t.terrain, Terrain::Water | Terrain::Ocean)
                }).count() as i32;
            }
            waters[i] = sum;
        }
        assert!(waters[0] < waters[1], "drylands < lakes {waters:?}");
        assert!(waters[1] < waters[4], "lakes < archipelago {waters:?}");
        assert!(waters[4] < waters[5], "archipelago < water world {waters:?}");
    }

    #[test]
    fn every_regular_tribe_spawns() {
        for tribe in Tribe::ALL {
            let g = generate(MapSize::Tiny, MapType::Pangea, [tribe, Tribe::Imperius], 11);
            assert_eq!(g.players[0].tribe, tribe);
            assert_eq!(g.players[0].stars as i32, tribe.starting_stars());
            assert!(g.players[0].techs == starting_techs(tribe) || tribe == Tribe::Luxidoor);
            let unit = g.units.iter().find(|u| u.alive && u.owner == 0).unwrap();
            assert_eq!(unit.kind as u8, starting_unit(tribe) as u8);
            if tribe.is_luxidoor() {
                assert_eq!(g.cities[0].level, 3);
                assert_eq!(g.cities[0].population, 5);
            }
        }
    }
}
