//! `calculate_detailed_tribe_score` from `polyfish-rs/src/functions.rs` and `score.rs`.

use crate::data::*;
use crate::state::GameState;

pub const CITY_BASE: i32 = 100;
pub const CITY_LEVEL: i32 = 50;
pub const CITY_POP: i32 = 5;
pub const TERRITORY: i32 = 20;
pub const PARK: i32 = 250;
pub const TEMPLE_LEVEL: i32 = 100;
pub const UNIT_COST: i32 = 5;
pub const EXPLORED: i32 = 5;
pub const MONUMENT: i32 = 400;

pub fn city_score(level: i32, population: i32) -> i32 {
    CITY_BASE + (level - 1) * CITY_LEVEL + population * CITY_POP
}

pub fn unit_score(cost: i32, converted: bool) -> i32 {
    if converted { 0 } else { cost * UNIT_COST }
}

pub fn tribe_score(state: &GameState, player: u8) -> i32 {
    let mut score = 0i32;
    for city in &state.cities {
        if city.alive && city.owner == player {
            score += city_score(city.level as i32, city.population as i32);
            score += city.parks as i32 * PARK;
        }
    }
    let n = state.tile_count();
    let mut explored = 0i32;
    for i in 0..n {
        let tile = &state.tiles[i];
        if tile.explored & (1 << player) != 0 {
            explored += 1;
        }
        if tile.owner == player {
            score += TERRITORY;
            if tile.structure.is_temple() {
                let lvl = tile.temple_level.max(1) as i32;
                score += lvl * TEMPLE_LEVEL;
            }
        }
    }
    if state.players[player as usize].tribe.is_luxidoor() {
        score -= 5 * 5;
    }
    score += explored * EXPLORED;
    for unit in &state.units {
        if unit.alive && unit.owner == player {
            let passenger = if unit.kind.has(SK_FLOAT) {unit.passenger.stat().cost} else {0};
            score += unit_score(unit.kind.stat().cost + passenger, unit.converted);
        }
    }
    let bits = state.players[player as usize].techs;
    for tech in 0..N_TECHS {
        if bits & (1 << tech) != 0 {
            score += 100 * TECHS[tech].tier;
        }
    }
    score
}

pub fn resync(state: &mut GameState) {
    for p in 0..2u8 {
        let s = tribe_score(state, p);
        state.players[p as usize].score = s;
    }
}

/// Star exchange from `get_star_exchange` (rules version >= 83):
/// `1 + min(ceil(score / 1000), 5) * 2`.
pub fn star_exchange(score: i32) -> i32 {
    let multiplier = if score <= 0 { 0 } else { ((score - 1) / 1000 + 1).min(5) };
    1 + 2 * multiplier
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::*;

    fn blank() -> GameState {
        let mut g = GameState::empty();
        g.size = 11;
        g.players[0].tribe = Tribe::Imperius;
        g.players[0].alive = true;
        g.players[1].tribe = Tribe::Bardur;
        g.players[1].alive = true;
        g
    }

    #[test]
    fn score_matches_polyfish_components() {
        let mut g = blank();
        g.cities[0] = City {
            tile: 0,
            owner: 0,
            level: 2,
            population: 3,
            progress: 0,
            workshop: 0,
            walls: false,
            parks: 1,
            border: 1,
            capital: true,
            alive: true,
            reward_pending: false,
        };
        g.n_cities = 1;
        g.tiles[0].owner = 0;
        g.tiles[0].explored = 1;
        g.tiles[0].structure = Structure::City;
        g.tiles[0].city = 0;
        g.tiles[1].owner = 0;
        g.tiles[1].explored = 1;
        g.tiles[1].structure = Structure::Temple;
        g.tiles[1].temple_level = 2;
        g.units[0] = Unit {
            home: 255,
            passenger: UnitKind::Warrior,
            kills: 0,
            kind: UnitKind::Warrior,
            owner: 0,
            tile: 0,
            hp: 10,
            moved: false,
            attacked: false,
            veteran: false,
            converted: false,
            alive: true,
        };
        g.n_units = 1;
        g.players[0].techs = 1 << TECH_ORGANIZATION;
        // city 100+50+15 + park 250 + tiles 40 + temple 200 + explored 10 + warrior 10 + tech 100
        let expect = city_score(2, 3) + PARK + 2 * TERRITORY + 2 * TEMPLE_LEVEL + 2 * EXPLORED
            + unit_score(2, false)
            + 100;
        assert_eq!(tribe_score(&g, 0), expect);
        assert_eq!(expect, 100 + 50 + 15 + 250 + 40 + 200 + 10 + 10 + 100);
    }

    #[test]
    fn luxidoor_population_offset_and_exchange() {
        let mut g = blank();
        g.players[0].tribe = Tribe::Luxidoor;
        g.cities[0] = City {
            tile: 4,
            owner: 0,
            level: 3,
            population: 5,
            ..City::empty()
        };
        g.cities[0].alive = true;
        g.cities[0].capital = true;
        g.n_cities = 1;
        g.tiles[4].owner = 0;
        g.tiles[4].explored = 1;
        let raw = city_score(3, 5) + TERRITORY + EXPLORED;
        assert_eq!(tribe_score(&g, 0), raw - 25);
        assert_eq!(star_exchange(0), 1);
        assert_eq!(star_exchange(1), 3);
        assert_eq!(star_exchange(1000), 3);
        assert_eq!(star_exchange(1001), 5);
        assert_eq!(star_exchange(5000), 11);
        assert_eq!(star_exchange(99999), 11);
    }

    #[test]
    fn converted_unit_is_worth_nothing() {
        assert_eq!(unit_score(8, true), 0);
        assert_eq!(unit_score(8, false), 40);
    }
}
