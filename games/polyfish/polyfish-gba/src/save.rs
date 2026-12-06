use polyfish_core::{
    self as pf, GameState, MapType, Structure, Terrain, Tribe, UnitKind, MAX_CITIES, MAX_TILES,
    MAX_UNITS,
};

pub const MAGIC: [u8; 32] = *b"POLYFISH-MIGHT-GBA-SAVE-0001!!!!";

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
            | (u16::from(t.owner.min(3))) << 11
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
            | (u32::from(c.population) & 31) << 15
            | (c.progress as u32 & 7) << 20
            | (c.workshop as u32 & 3) << 24
            | (c.walls as u32) << 26
            | (c.parks as u32 & 3) << 27
            | (u32::from(c.border > 1)) << 29
            | (c.capital as u32) << 30
            | (c.alive as u32) << 31;
        // Bit 23 holds the pending reward. Extended counters are stored alongside this record.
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

// The first port stored the board but omitted ruling cities, temple age and match options.
// Keep its wire record readable and extend it for lossless new saves.
#[derive(serde::Serialize, serde::Deserialize)]
struct Campaign {
    board: SaveFile,
    tile_meta: [[(u8, u8); 28]; 7],
    city_counters: [[u8; 5]; MAX_CITIES],
    unit_meta: [[(u8, u8, u8); 32]; 2],
    cursor: u16,
    difficulty: u8,
}

pub fn write(
    slot: &mut agb::save::SaveSlotManager<()>,
    g: &GameState,
    cursor: u16,
    difficulty: u8,
) -> bool {
    let file = Campaign {
        board: pack(g),
        tile_meta: core::array::from_fn(|row| {
            core::array::from_fn(|col| {
                let t = g.tiles[row * 28 + col];
                (t.city, t.extra_age)
            })
        }),
        city_counters: core::array::from_fn(|i| {
            let c = g.cities[i];
            [
                c.population,
                c.progress as u8,
                c.workshop,
                c.parks,
                c.border,
            ]
        }),
        unit_meta: core::array::from_fn(|row| {
            core::array::from_fn(|col| {
                let u = g.units[row * 32 + col];
                (u.home, u.passenger as u8, u.kills)
            })
        }),
        cursor,
        difficulty,
    };
    slot.write(0, &file, &()).is_ok()
}

pub fn load(slot: &mut agb::save::SaveSlotManager<()>, g: &mut GameState) -> Option<(i32, u8)> {
    if let Ok(f) = slot.read::<Campaign>(0) {
        *g = unpack(&f.board);
        for (i, t) in g.tiles.iter_mut().enumerate() {
            (t.city, t.extra_age) = f.tile_meta[i / 28][i % 28];
            if t.structure.is_temple() {
                t.temple_level = (1 + t.extra_age / 3).min(5);
            }
        }
        for (c, values) in g.cities.iter_mut().zip(f.city_counters) {
            let [pop, progress, workshop, parks, border] = values;
            c.population = pop;
            c.progress = progress as i8;
            c.workshop = workshop;
            c.parks = parks;
            c.border = border;
        }
        for (i, u) in g.units.iter_mut().enumerate() {
            let (home, kind, kills) = f.unit_meta[i / 32][i % 32];
            u.home = home;
            u.passenger = UnitKind::from_u8(kind);
            u.kills = kills;
        }
        return Some((
            (f.cursor as i32).clamp(0, g.size * g.size - 1),
            f.difficulty.min(2),
        ));
    }
    let old = slot.read::<SaveFile>(0).ok()?;
    *g = unpack(&old);
    for (i, c) in g.cities.iter_mut().enumerate() {
        if c.alive {
            // V1 shifted border into the capital bit. The first two cities are the original capitals.
            c.capital = i < 2;
            c.border = if old.cities[i] & (1 << 29) != 0 { 1 } else { 2 };
        }
    }
    for i in 0..g.tile_count() {
        let t = g.tiles[i];
        if t.owner == 255 {
            // V1 encoded neutral as 255 in a two-bit field, overwriting fog and road.
            g.tiles[i].explored = 0;
            g.tiles[i].road = false;
        } else if t.city == 255 {
            g.tiles[i].city = nearest_city(g, t.owner, i);
        }
        if t.structure.is_temple() {
            g.tiles[i].temple_level = 1;
        }
    }
    for i in 0..g.n_units as usize {
        let u = g.units[i];
        g.units[i].home = nearest_city(g, u.owner, u.tile as usize);
        g.units[i].passenger = if u.kind.has(pf::SK_FLOAT) {
            UnitKind::Warrior
        } else {
            u.kind
        };
    }
    pf::reveal(g, 0);
    pf::reveal(g, 1);
    pf::score::resync(g);
    Some((g.cities[0].tile as i32, 1))
}

fn nearest_city(g: &GameState, owner: u8, tile: usize) -> u8 {
    g.cities
        .iter()
        .enumerate()
        .filter(|(_, c)| c.alive && c.owner == owner)
        .min_by_key(|(_, c)| pf::chebyshev(tile, c.tile as usize, g.size))
        .map_or(255, |(i, _)| i as u8)
}
