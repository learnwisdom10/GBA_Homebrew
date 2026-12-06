use agb::input::{Button, ButtonController};
use polyfish_core::{self as pf, GameState};

use crate::gfx::{self, Gfx};

const BRANCHES: [(&str, &[u8]); 5] = [
    (
        "HUNT",
        &[
            pf::TECH_HUNTING,
            pf::TECH_ARCHERY,
            pf::TECH_SPIRITUALISM,
            pf::TECH_FORESTRY,
            pf::TECH_MATHEMATICS,
        ],
    ),
    (
        "FARM",
        &[
            pf::TECH_ORGANIZATION,
            pf::TECH_FARMING,
            pf::TECH_CONSTRUCTION,
            pf::TECH_STRATEGY,
            pf::TECH_DIPLOMACY,
        ],
    ),
    (
        "RIDE",
        &[
            pf::TECH_RIDING,
            pf::TECH_ROADS,
            pf::TECH_TRADE,
            pf::TECH_FREESPIRIT,
            pf::TECH_CHIVALRY,
        ],
    ),
    (
        "MINE",
        &[
            pf::TECH_CLIMBING,
            pf::TECH_MINING,
            pf::TECH_SMITHERY,
            pf::TECH_MEDITATION,
            pf::TECH_PHILOSOPHY,
        ],
    ),
    (
        "SAIL",
        &[
            pf::TECH_FISHING,
            pf::TECH_SAILING,
            pf::TECH_NAVIGATION,
            pf::TECH_RAMMING,
            pf::TECH_AQUATISM,
        ],
    ),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Menu {
    branch: usize,
    row: usize,
}

impl Menu {
    pub const fn new() -> Self {
        Self { branch: 0, row: 0 }
    }

    pub fn input(&mut self, input: &ButtonController) -> Option<u8> {
        let count = BRANCHES.len();
        if input.is_just_pressed(Button::Left) || input.is_just_pressed(Button::L) {
            self.branch = (self.branch + count - 1) % count;
            self.row = 0;
        } else if input.is_just_pressed(Button::Right) || input.is_just_pressed(Button::R) {
            self.branch = (self.branch + 1) % count;
            self.row = 0;
        }
        let entries = BRANCHES[self.branch].1;
        if input.is_just_pressed(Button::Up) {
            self.row = (self.row + entries.len() - 1) % entries.len();
        } else if input.is_just_pressed(Button::Down) {
            self.row = (self.row + 1) % entries.len();
        }
        input
            .is_just_pressed(Button::A)
            .then_some(entries[self.row])
    }

    pub fn draw(self, gfx: &mut Gfx, g: &GameState, viewer: u8, researched: bool) {
        let author = g.current == viewer;
        let player = &g.players[viewer as usize];
        let cities = g
            .cities
            .iter()
            .filter(|c| c.alive && c.owner == viewer)
            .count() as i32;
        let entries = BRANCHES[self.branch].1;
        gfx.panel(1, 2, 28, 15);
        gfx.fill(2, 3, 26, 1, gfx::STY_HEADER);
        gfx.text_at(3, 3, "TECH TREE", gfx::STY_HEADER);
        let mut buf = [0; 10];
        gfx.text_at(19, 3, "STARS", gfx::STY_HEADER);
        gfx.text_right(
            27,
            3,
            crate::decimal(player.stars as u32, &mut buf),
            gfx::STY_HEADER,
        );

        for (i, (label, _)) in BRANCHES.iter().enumerate() {
            let x = 3 + i as i32 * 5;
            let style = if i == self.branch {
                gfx::STY_PICK
            } else {
                gfx::STY_LIST
            };
            gfx.fill(x, 5, 4, 1, style);
            gfx.text_at(x, 5, label, style);
        }

        gfx.text_at(3, 6, "TECHNOLOGY", gfx::STY_DIM);
        gfx.text_right(27, 6, "RESEARCH", gfx::STY_DIM);
        for (i, &id) in entries.iter().enumerate() {
            let info = &pf::TECHS[id as usize];
            let cost = pf::tech_cost(cities, info.tier, g.has(viewer, pf::TECH_PHILOSOPHY));
            let known = g.has(viewer, id);
            let locked = info.requires.is_some_and(|req| !g.has(viewer, req));
            let selected = self.row == i;
            let row = 7 + i as i32;
            let ready = !known && !locked && player.stars as i32 >= cost;
            let status = if known {
                "LEARNED"
            } else if locked {
                "LOCKED"
            } else {
                crate::decimal(cost as u32, &mut buf)
            };
            let row_style = if selected {
                gfx::STY_PICK
            } else {
                gfx::STY_LIST
            };
            let status_style = if selected {
                row_style
            } else if known {
                gfx::STY_KNOWN
            } else if ready {
                gfx::STY_READY
            } else {
                gfx::STY_LOCKED
            };
            gfx.fill(2, row, 26, 1, row_style);
            if selected {
                gfx.text_at(2, row, ">", row_style);
            }
            gfx.text_at(3 + info.tier - 1, row, info.name, row_style);
            gfx.text_right(27, row, status, status_style);
        }

        let id = entries[self.row];
        let info = &pf::TECHS[id as usize];
        gfx.text_at(3, 13, SUMMARY[id as usize], gfx::STY_NORM);
        if researched && g.has(viewer, id) {
            gfx.text_at(3, 14, "RESEARCH COMPLETE", gfx::STY_GOOD);
        } else if g.has(viewer, id) {
            gfx.text_at(3, 14, "ALREADY LEARNED", gfx::STY_DIM);
        } else if let Some(prereq) = info.requires.filter(|&t| !g.has(viewer, t)) {
            gfx.text_at(3, 14, "NEEDS", gfx::STY_DIM);
            gfx.text_at(9, 14, pf::TECHS[prereq as usize].name, gfx::STY_GOLD);
        } else if !author {
            gfx.text_at(3, 14, "RESEARCH ON YOUR TURN", gfx::STY_DIM);
        } else if pf::rules::can_research(g, id) {
            gfx.text_at(3, 14, "A  RESEARCH", gfx::STY_GOOD);
        } else {
            gfx.text_at(3, 14, "NEED MORE STARS", gfx::STY_BAD);
        }
        gfx.text_at(3, 15, "B CLOSE   START MENU", gfx::STY_DIM);
        gfx.text_at(1, 19, "L/R BRANCH    UP/DOWN TECH", gfx::STY_HEADER);
    }
}

const SUMMARY: [&str; pf::N_TECHS] = [
    "HARVEST GAME",
    "ARCHERS / FOREST DEFENSE",
    "BUILD LUMBER HUTS",
    "CATAPULTS / SAWMILLS",
    "HARVEST FRUIT",
    "BUILD FARMS",
    "BUILD WINDMILLS",
    "TRAIN DEFENDERS",
    "EXTEND YOUR TECH TREE",
    "TRAIN RIDERS",
    "BUILD ROADS",
    "BUILD MARKETS",
    "BUILD TEMPLES",
    "TRAIN KNIGHTS",
    "CROSS MOUNTAINS",
    "BUILD MINES",
    "SWORDSMEN / FORGES",
    "BUILD MOUNTAIN TEMPLES",
    "MIND BENDERS / DISCOUNT",
    "HARVEST FISH / BUILD PORTS",
    "SCOUTS / CROSS OCEAN",
    "REFIT INTO BOMBERS",
    "REFIT INTO RAMMERS",
    "WATER DEFENSE / TEMPLES",
    "BUILD FOREST TEMPLES",
];
