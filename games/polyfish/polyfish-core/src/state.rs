//! Fixed-capacity match state. Sized for a 14×14 board, 64 units and 16 cities
//! so a pair of copies fits in EWRAM with room to spare.

use crate::data::*;

#[derive(Clone, Copy)]
pub struct Tile {
    pub terrain: Terrain,
    pub resource: Resource,
    pub structure: Structure,
    pub owner: u8,
    pub explored: u8,
    pub road: bool,
    pub temple_level: u8,
    pub city: u8,
    pub extra_age: u8,
}

impl Tile {
    pub const fn empty() -> Self {
        Self {
            terrain: Terrain::Ocean,
            resource: Resource::None,
            structure: Structure::None,
            owner: 255,
            explored: 0,
            road: false,
            temple_level: 0,
            city: 255,
            extra_age: 0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Unit {
    pub kind: UnitKind,
    pub passenger: UnitKind,
    pub home: u8,
    pub kills: u8,
    pub owner: u8,
    pub tile: u16,
    pub hp: i16,
    pub moved: bool,
    pub attacked: bool,
    pub veteran: bool,
    pub converted: bool,
    pub alive: bool,
}

impl Unit {
    pub const fn empty() -> Self {
        Self {
            kind: UnitKind::Warrior,
            passenger: UnitKind::Warrior,
            home: 255,
            kills: 0,
            owner: 0,
            tile: 0,
            hp: 0,
            moved: false,
            attacked: false,
            veteran: false,
            converted: false,
            alive: false,
        }
    }
    pub fn max_hp(self) -> i32 {
        self.passenger.stat().health + if self.veteran { 5 } else { 0 }
    }
}

#[derive(Clone, Copy)]
pub struct City {
    pub tile: u16,
    pub owner: u8,
    pub level: u8,
    pub population: u8,
    pub progress: i8,
    pub workshop: u8,
    pub walls: bool,
    pub parks: u8,
    pub border: u8,
    pub capital: bool,
    pub alive: bool,
    pub reward_pending: bool,
}

impl City {
    pub const fn empty() -> Self {
        Self {
            tile: 0,
            owner: 0,
            level: 1,
            population: 0,
            progress: 0,
            workshop: 0,
            walls: false,
            parks: 0,
            border: 1,
            capital: false,
            alive: false,
            reward_pending: false,
        }
    }
    pub fn base_spt(self) -> i32 {
        self.level as i32 + self.parks as i32 + self.workshop as i32 + if self.capital { 1 } else { 0 }
    }
}

#[derive(Clone, Copy)]
pub struct Player {
    pub tribe: Tribe,
    pub stars: i16,
    pub score: i32,
    pub techs: u32,
    pub alive: bool,
    pub opened: bool,
    pub capital_lost: bool,
}

impl Player {
    pub const fn empty() -> Self {
        Self {
            tribe: Tribe::Imperius,
            stars: 0,
            score: 0,
            techs: 0,
            alive: false,
            opened: false,
            capital_lost: false,
        }
    }
}

#[derive(Clone, Copy)]
pub struct GameState {
    pub size: i32,
    pub map_type: MapType,
    pub turn: u16,
    pub current: u8,
    pub seed: u32,
    pub max_turns: u16,
    pub over: bool,
    pub winner: u8,
    pub tie: bool,
    pub n_units: u8,
    pub n_cities: u8,
    pub tiles: [Tile; MAX_TILES],
    pub units: [Unit; MAX_UNITS],
    pub cities: [City; MAX_CITIES],
    pub players: [Player; 2],
}

impl GameState {
    pub const fn empty() -> Self {
        Self {
            size: 11,
            map_type: MapType::Continents,
            turn: 1,
            current: 0,
            seed: 0,
            max_turns: MAX_TURNS,
            over: false,
            winner: 255,
            tie: false,
            n_units: 0,
            n_cities: 0,
            tiles: [Tile::empty(); MAX_TILES],
            units: [Unit::empty(); MAX_UNITS],
            cities: [City::empty(); MAX_CITIES],
            players: [Player::empty(); 2],
        }
    }

    pub fn dim(&self) -> i32 {
        self.size
    }
    pub fn tile_count(&self) -> usize {
        (self.size * self.size) as usize
    }
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.size && y < self.size
    }
    pub fn tile(&self, i: usize) -> &Tile {
        &self.tiles[i]
    }
    pub fn tile_mut(&mut self, i: usize) -> &mut Tile {
        &mut self.tiles[i]
    }
    pub fn has(&self, player: u8, tech: u8) -> bool {
        has_tech(self.players[player as usize].techs, tech)
    }
    pub fn unit_at(&self, tile: usize) -> Option<usize> {
        self.units[..self.n_units as usize].iter().position(|u| u.alive && u.tile as usize == tile)
    }
    pub fn city_at(&self, tile: usize) -> Option<usize> {
        let id = self.tiles[tile].city;
        if id == 255 {
            None
        } else if self.cities[id as usize].alive && self.cities[id as usize].tile as usize == tile {
            Some(id as usize)
        } else {
            None
        }
    }
    pub fn enemy(&self, owner: u8) -> u8 {
        1 - owner
    }
    pub fn stars(&self, player: u8) -> i32 {
        self.players[player as usize].stars as i32
    }
}
