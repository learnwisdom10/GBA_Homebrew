//! Fixed-capacity, heap-free, float-free port of the Polyfish 1v1 Might rules.
//! Formulas are taken from `polyfish-rs` (`calculate_combat`, `score.rs`,
//! `get_tech_cost`, tribe tables, fog, and the Easy/Normal/Expert heuristics).
#![cfg_attr(not(test), no_std)]

pub mod ai;
pub mod combat;
pub mod data;
pub mod fow;
pub mod mapgen;
pub mod rng;
pub mod rules;
pub mod score;
pub mod state;

pub use ai::{AiPhase, AiThink, Difficulty};
pub use combat::{combat_damage, defense_bonus_hundredths};
pub use data::*;
pub use fow::{reveal, sees, visible_terrain};
pub use mapgen::generate;
pub use rules::Action;
pub use score::tribe_score;
pub use state::GameState;
