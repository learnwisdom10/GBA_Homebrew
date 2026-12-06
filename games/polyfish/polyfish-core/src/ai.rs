//! Model-free opponents from `polyfish-rs/src/research.rs`.
//!
//! * Easy — uniform among the top three heuristic actions.
//! * Normal — the best heuristic score (ties broken by the match seed).
//! * Expert — the same ordering, then a one-ply lookahead over the top few
//!   candidates. `AiThink::step` evaluates a single candidate so the GBA
//!   frame loop never stalls in VBlank.

use crate::data::*;
use crate::rules::{self, Action};
use crate::score::tribe_score;
use crate::state::GameState;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Difficulty {
    Easy = 0,
    Normal = 1,
    Expert = 2,
}

impl Difficulty {
    pub const fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "EASY",
            Difficulty::Normal => "NORMAL",
            Difficulty::Expert => "EXPERT",
        }
    }
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Difficulty::Normal,
            2 => Difficulty::Expert,
            _ => Difficulty::Easy,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AiPhase {
    Idle,
    Thinking,
    Ready,
}

const CAP: usize = 48;

#[derive(Clone, Copy)]
pub struct AiThink {
    pub phase: AiPhase,
    pub difficulty: Difficulty,
    pub count: u8,
    pub index: u8,
    pub best_i: u8,
    pub best_score: i32,
    pub ready: Action,
    actions: [Action; CAP],
    scores: [i16; CAP],
}

impl AiThink {
    pub const fn idle() -> Self {
        Self {
            phase: AiPhase::Idle,
            difficulty: Difficulty::Normal,
            count: 0,
            index: 0,
            best_i: 0,
            best_score: i32::MIN,
            ready: Action::EndTurn,
            actions: [Action::EndTurn; CAP],
            scores: [0; CAP],
        }
    }

    pub fn begin(&mut self, state: &GameState, difficulty: Difficulty) {
        *self = Self::idle();
        self.difficulty = difficulty;
        // Reserve a pass, then retain the highest-scoring legal candidates across the whole board.
        self.actions[0] = Action::EndTurn;
        self.scores[0] = heuristic(state, Action::EndTurn) as i16;
        let mut kept = 1;
        rules::visit_actions(state, |action| {
            let score = heuristic(state, action) as i16;
            let slot = if kept < CAP {
                kept += 1;
                kept - 1
            } else {
                let worst = (1..CAP).min_by_key(|&i| self.scores[i]).unwrap();
                if score <= self.scores[worst] {
                    return;
                }
                worst
            };
            self.actions[slot] = action;
            self.scores[slot] = score;
        });
        self.count = kept as u8;
        self.phase = if kept == 0 {
            AiPhase::Ready
        } else {
            AiPhase::Thinking
        };
        self.best_score = i32::MIN;
        self.index = 0;
        if kept == 0 {
            self.ready = Action::EndTurn;
        }
    }

    /// Evaluate one candidate. Returns true when an action is ready.
    pub fn step(&mut self, state: &GameState, scratch: &mut GameState) -> bool {
        if self.phase != AiPhase::Thinking {
            return self.phase == AiPhase::Ready;
        }
        if self.index >= self.count {
            self.finish(state);
            return true;
        }
        let i = self.index as usize;
        let action = self.actions[i];
        let score = match self.difficulty {
            Difficulty::Expert => {
                *scratch = *state;
                if rules::apply(scratch, action) {
                    lookahead(scratch, state.current) + self.scores[i] as i32
                } else {
                    i32::MIN / 4
                }
            }
            Difficulty::Easy | Difficulty::Normal => self.scores[i] as i32,
        };
        if score > self.best_score {
            self.best_score = score;
            self.best_i = self.index;
        }
        self.index += 1;
        if self.index >= self.count {
            self.finish(state);
            return true;
        }
        false
    }

    fn finish(&mut self, state: &GameState) {
        let pick = match self.difficulty {
            Difficulty::Easy => {
                // Top three heuristic scores, then a deterministic roll.
                let mut order = [0u8; CAP];
                let n = self.count as usize;
                for i in 0..n {
                    order[i] = i as u8;
                }
                for i in 0..n {
                    for j in i + 1..n {
                        if self.scores[order[j] as usize] > self.scores[order[i] as usize] {
                            order.swap(i, j);
                        }
                    }
                }
                let window = n.min(3);
                let salt = (state.seed as usize)
                    .wrapping_add(state.turn as usize * 17)
                    .wrapping_add(state.current as usize * 3);
                order[salt % window]
            }
            Difficulty::Normal => {
                // Best heuristic. Ties take the lowest index, which is the
                // first legal action of that score; salt rotates exact ties.
                let mut best = self.scores[0];
                let mut idxs = [0u8; CAP];
                let mut c = 0usize;
                for i in 0..self.count as usize {
                    if self.scores[i] > best {
                        best = self.scores[i];
                        c = 0;
                        idxs[c] = i as u8;
                        c = 1;
                    } else if self.scores[i] == best {
                        idxs[c] = i as u8;
                        c += 1;
                    }
                }
                let salt = (state.seed as usize).wrapping_add(state.turn as usize * 13);
                idxs[salt % c.max(1)]
            }
            Difficulty::Expert => self.best_i,
        };
        self.ready = self.actions[pick as usize];
        self.phase = AiPhase::Ready;
    }
}

fn lookahead(scratch: &GameState, pov: u8) -> i32 {
    if scratch.over {
        return if scratch.winner == pov {
            50_000
        } else if scratch.tie {
            0
        } else {
            -50_000
        };
    }
    let me = eval(scratch, pov);
    let them = eval(scratch, 1 - pov);
    me - them
}

fn eval(state: &GameState, player: u8) -> i32 {
    let p = &state.players[player as usize];
    let cities = state
        .cities
        .iter()
        .filter(|c| c.alive && c.owner == player)
        .count() as i32;
    let units = state
        .units
        .iter()
        .filter(|u| u.alive && u.owner == player)
        .count() as i32;
    let levels: i32 = state
        .cities
        .iter()
        .filter(|c| c.alive && c.owner == player)
        .map(|c| c.level as i32)
        .sum();
    rules::income_of(state, player) * 20
        + cities * 120
        + units * 15
        + levels * 10
        + p.stars as i32
        + tribe_score(state, player) / 20
}

/// Port of `research::rule_score`, scaled so city and combat choices outrank End Turn.
pub fn heuristic(state: &GameState, action: Action) -> i32 {
    let pov = state.current;
    match action {
        Action::Promote { .. } => 57,
        Action::Upgrade { .. } => 44,
        Action::Capture { .. } => 60,
        Action::Reward { kind, .. } => match kind {
            0 | 1 | 3 => 48,
            _ => 30,
        },
        Action::Attack { uid, to } => {
            let uid = uid as usize;
            if uid >= MAX_UNITS || !state.units[uid].alive {
                return 1;
            }
            match rules::preview(state, uid, to as usize) {
                Some((dealt, taken)) => {
                    let def_hp = state
                        .unit_at(to as usize)
                        .map(|d| state.units[d].hp)
                        .unwrap_or(0);
                    if dealt >= def_hp as i32 {
                        55
                    } else if dealt >= taken {
                        40
                    } else if def_hp <= 5 {
                        36
                    } else {
                        8
                    }
                }
                None => 1,
            }
        }
        Action::Move { uid, to } => {
            let from = state.units[uid as usize].tile as usize;
            if state.tiles[from].structure == Structure::City && state.tiles[from].owner != pov
                || matches!(
                    state.tiles[from].structure,
                    Structure::Village | Structure::Ruin
                )
            {
                return -12;
            }
            let goals = goal_distance(state, pov, to as usize);
            let was = goal_distance(state, pov, from);
            if was == 0 {
                -8
            } else if goals < was {
                42
            } else if reveals_fog(state, pov, to as usize) {
                32
            } else {
                6
            }
        }
        Action::Harvest { .. } => 40,
        Action::Build { .. } => 34,
        Action::Train { .. } => {
            let units = state
                .units
                .iter()
                .filter(|u| u.alive && u.owner == pov)
                .count();
            let cities = state
                .cities
                .iter()
                .filter(|c| c.alive && c.owner == pov)
                .count();
            if units <= cities {
                38
            } else {
                18
            }
        }
        Action::Research { tech } => {
            let tier = TECHS[tech as usize].tier;
            (4 - tier).clamp(1, 3) * 10
        }
        Action::Convert { .. } | Action::Heal { .. } => 36,
        Action::Recover { .. } => 12,
        Action::Disband { .. } => 0,
        Action::EndTurn => 5,
    }
}

fn goal_distance(state: &GameState, pov: u8, tile: usize) -> i32 {
    let mut best = 99i32;
    let n = state.tile_count();
    for i in 0..n {
        let t = &state.tiles[i];
        if t.explored & (1 << pov) == 0 {
            continue;
        }
        let interesting = t.structure == crate::data::Structure::Village
            || t.structure == crate::data::Structure::Ruin
            || state
                .city_at(i)
                .is_some_and(|c| state.cities[c].owner != pov);
        if interesting {
            let d = chebyshev(tile, i, state.size);
            if d < best {
                best = d;
            }
        }
    }
    best
}

fn reveals_fog(state: &GameState, pov: u8, tile: usize) -> bool {
    let (x, y) = xy(tile, state.size);
    for dy in -1..=1 {
        for dx in -1..=1 {
            if !state.in_bounds(x + dx, y + dy) {
                continue;
            }
            let i = idx(x + dx, y + dy, state.size);
            if state.tiles[i].explored & (1 << pov) == 0 {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapgen::generate;

    #[test]
    fn easy_normal_expert_all_return_a_legal_move() {
        let state = generate(
            MapSize::Tiny,
            MapType::Continents,
            [Tribe::Imperius, Tribe::Oumaji],
            4,
        );
        let mut scratch = state;
        for diff in [Difficulty::Easy, Difficulty::Normal, Difficulty::Expert] {
            let mut ai = AiThink::idle();
            ai.begin(&state, diff);
            let mut guard = 0;
            while ai.phase == AiPhase::Thinking && guard < 80 {
                ai.step(&state, &mut scratch);
                guard += 1;
            }
            assert_eq!(ai.phase, AiPhase::Ready);
            let mut buf = [Action::EndTurn; 96];
            let n = rules::legal_actions(&state, &mut buf);
            assert!(buf[..n].contains(&ai.ready) || matches!(ai.ready, Action::EndTurn));
        }
    }
}
