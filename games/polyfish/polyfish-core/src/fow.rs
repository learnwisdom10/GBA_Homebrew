//! Fog of war. Explored terrain stays revealed (`tile.explorers` in polyfish).
//! Units and cities are only visible inside the current vision radius.
//! Unexplored tiles report as fog to the viewer, matching `research::observation`.

use crate::data::*;
use crate::state::GameState;

pub fn vision_radius_unit(kind: UnitKind) -> i32 {
    if kind.has(SK_SCOUT) { 2 } else { 1 }
}

pub fn sees(state: &GameState, player: u8, tile: usize) -> bool {
    let size = state.size;
    for city in &state.cities {
        if city.alive && city.owner == player && chebyshev(city.tile as usize, tile, size) <= city.border as i32 {
            return true;
        }
    }
    for unit in &state.units {
        if unit.alive && unit.owner == player {
            let r = vision_radius_unit(unit.kind);
            if chebyshev(unit.tile as usize, tile, size) <= r {
                return true;
            }
        }
    }
    false
}

pub fn reveal(state: &mut GameState, player: u8) {
    for i in 0..state.n_cities as usize {
        let c = state.cities[i];
        if c.alive && c.owner == player { reveal_area(state, player, c.tile as usize, c.border as i32); }
    }
    for i in 0..state.n_units as usize {
        let u = state.units[i];
        if u.alive && u.owner == player {
            let r = if state.tiles[u.tile as usize].terrain == Terrain::Mountain { 2 } else { vision_radius_unit(u.kind) };
            reveal_area(state, player, u.tile as usize, r);
        }
    }
}

pub fn reveal_area(state: &mut GameState, player: u8, tile: usize, radius: i32) {
    let (x,y) = xy(tile, state.size);
    for row in (y-radius).max(0)..=(y+radius).min(state.size-1) {
        for col in (x-radius).max(0)..=(x+radius).min(state.size-1) {
            state.tiles[idx(col,row,state.size)].explored |= 1 << player;
        }
    }
}

/// Terrain a player is allowed to know. Fog when the tile was never explored.
pub fn visible_terrain(state: &GameState, player: u8, tile: usize) -> Option<Terrain> {
    if state.tiles[tile].explored & (1 << player) == 0 {
        None
    } else {
        Some(state.tiles[tile].terrain)
    }
}

pub fn unit_visible_to(state: &GameState, viewer: u8, tile: usize) -> bool {
    sees(state, viewer, tile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapgen::generate;
    use crate::state::GameState;

    #[test]
    fn opening_fog_hides_the_far_side() {
        let g = generate(MapSize::Tiny, MapType::Continents, [Tribe::Imperius, Tribe::Bardur], 7);
        let n = g.tile_count();
        let mut hidden = 0;
        for i in 0..n {
            if g.tiles[i].explored & 1 == 0 {
                hidden += 1;
                assert!(visible_terrain(&g, 0, i).is_none());
            }
        }
        assert!(hidden > 0, "tiny map should start with fog");
        assert!(g.tiles[g.cities[0].tile as usize].explored & 1 != 0);
    }

    #[test]
    fn moving_into_fog_reveals_it() {
        let mut g = GameState::empty();
        g.size = 11;
        g.players[0].alive = true;
        g.players[0].tribe = Tribe::Imperius;
        for t in g.tiles.iter_mut() {
            t.terrain = Terrain::Field;
        }
        g.units[0].alive = true;
        g.units[0].owner = 0;
        g.units[0].kind = UnitKind::Warrior;
        g.units[0].tile = 0;
        g.units[0].hp = 10;
        g.n_units = 1;
        reveal(&mut g, 0);
        assert!(g.tiles[1].explored & 1 != 0);
        assert_eq!(g.tiles[5].explored & 1, 0);
        g.units[0].tile = 4;
        reveal(&mut g, 0);
        assert!(sees(&g, 0, 5));
        assert!(g.tiles[5].explored & 1 != 0);
    }
}
