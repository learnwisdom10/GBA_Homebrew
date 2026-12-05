//! Static rule tables distilled from `polyfish-rs/src/settings` and `research.rs`.
//! Only the 12 regular tribes and the vanilla Might tech/unit/structure set.

pub const MAX_SIZE: i32 = 14;
pub const MAX_TILES: usize = 196;
pub const MAX_UNITS: usize = 64;
pub const MAX_CITIES: usize = 16;
pub const MAX_TURNS: u16 = 30;
pub const STAR_CAP: i32 = 50;
pub const N_TECHS: usize = 24;
pub const N_TRIBES: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MapSize {
    Tiny = 11,
    Small = 14,
}

impl MapSize {
    pub const fn dim(self) -> i32 {
        self as i32
    }
    pub const fn tiles(self) -> usize {
        (self as usize) * (self as usize)
    }
    pub const fn from_dim(dim: i32) -> Self {
        if dim >= 14 { MapSize::Small } else { MapSize::Tiny }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MapType {
    Drylands = 0,
    Lakes = 1,
    Pangea = 2,
    Continents = 3,
    Archipelago = 4,
    WaterWorld = 5,
}

impl MapType {
    pub const ALL: [MapType; 6] = [
        MapType::Drylands,
        MapType::Lakes,
        MapType::Pangea,
        MapType::Continents,
        MapType::Archipelago,
        MapType::WaterWorld,
    ];
    pub const fn name(self) -> &'static str {
        match self {
            MapType::Drylands => "DRYLANDS",
            MapType::Lakes => "LAKES",
            MapType::Pangea => "PANGEA",
            MapType::Continents => "CONTINENTS",
            MapType::Archipelago => "ARCHIPELAGO",
            MapType::WaterWorld => "WATER WORLD",
        }
    }
    /// Water share in thousandths, used by the integer map generator.
    pub const fn water_permille(self) -> i32 {
        match self {
            MapType::Drylands => 80,
            MapType::Lakes => 220,
            MapType::Pangea => 300,
            MapType::Continents => 400,
            MapType::Archipelago => 580,
            MapType::WaterWorld => 740,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tribe {
    XinXi = 0,
    Imperius = 1,
    Bardur = 2,
    Oumaji = 3,
    Kickoo = 4,
    Hoodrick = 5,
    Luxidoor = 6,
    Vengir = 7,
    Zebasi = 8,
    AiMo = 9,
    Quetzali = 10,
    Yadakk = 11,
}

impl Tribe {
    pub const ALL: [Tribe; 12] = [
        Tribe::XinXi,
        Tribe::Imperius,
        Tribe::Bardur,
        Tribe::Oumaji,
        Tribe::Kickoo,
        Tribe::Hoodrick,
        Tribe::Luxidoor,
        Tribe::Vengir,
        Tribe::Zebasi,
        Tribe::AiMo,
        Tribe::Quetzali,
        Tribe::Yadakk,
    ];
    pub const fn from_u8(v: u8) -> Self {
        Self::ALL[(v as usize) % 12]
    }
    pub const fn name(self) -> &'static str {
        match self {
            Tribe::XinXi => "XIN-XI",
            Tribe::Imperius => "IMPERIUS",
            Tribe::Bardur => "BARDUR",
            Tribe::Oumaji => "OUMAJI",
            Tribe::Kickoo => "KICKOO",
            Tribe::Hoodrick => "HOODRICK",
            Tribe::Luxidoor => "LUXIDOOR",
            Tribe::Vengir => "VENGIR",
            Tribe::Zebasi => "ZEBASI",
            Tribe::AiMo => "AI-MO",
            Tribe::Quetzali => "QUETZALI",
            Tribe::Yadakk => "YADAKK",
        }
    }
    /// Starting stars from `mapgen.rs`.
    pub const fn starting_stars(self) -> i32 {
        match self {
            Tribe::Luxidoor => 2,
            Tribe::Oumaji => 6,
            Tribe::Hoodrick | Tribe::XinXi | Tribe::Quetzali | Tribe::Yadakk => 7,
            _ => 5,
        }
    }
    pub const fn is_luxidoor(self) -> bool {
        matches!(self, Tribe::Luxidoor)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Terrain {
    Water = 0,
    Ocean = 1,
    Field = 2,
    Forest = 3,
    Mountain = 4,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Resource {
    None = 0,
    Fruit = 1,
    Crop = 2,
    Fish = 3,
    Game = 4,
    Metal = 5,
}

impl Resource {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Resource::Fruit,
            2 => Resource::Crop,
            3 => Resource::Fish,
            4 => Resource::Game,
            5 => Resource::Metal,
            _ => Resource::None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Structure {
    None = 0,
    Village = 1,
    Ruin = 2,
    City = 3,
    Road = 4,
    Farm = 5,
    Mine = 6,
    Windmill = 7,
    Forge = 8,
    Lumber = 9,
    Sawmill = 10,
    Port = 11,
    Temple = 12,
    Market = 13,
    ForestTemple = 14,
    MountainTemple = 15,
    WaterTemple = 16,
}

impl Structure {
    pub const fn cost(self) -> i32 {
        match self {
            Structure::Road => 3,
            Structure::Farm | Structure::Mine | Structure::Windmill | Structure::Forge
            | Structure::Sawmill | Structure::Market => 5,
            Structure::Lumber => 3,
            Structure::Port => 7,
            Structure::Temple | Structure::MountainTemple | Structure::WaterTemple => 20,
            Structure::ForestTemple => 15,
            _ => 0,
        }
    }
    pub const fn pop(self) -> i32 {
        match self {
            Structure::Farm | Structure::Mine | Structure::Forge => 2,
            Structure::Windmill | Structure::Lumber | Structure::Sawmill | Structure::Port
            | Structure::Temple | Structure::ForestTemple | Structure::MountainTemple
            | Structure::WaterTemple => 1,
            _ => 0,
        }
    }
    pub const fn is_temple(self) -> bool {
        matches!(
            self,
            Structure::Temple
                | Structure::ForestTemple
                | Structure::MountainTemple
                | Structure::WaterTemple
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnitKind {
    Warrior = 0,
    Rider = 1,
    Knight = 2,
    Defender = 3,
    Swordsman = 4,
    Archer = 5,
    Catapult = 6,
    MindBender = 7,
    Giant = 8,
    Raft = 9,
    Scout = 10,
    Rammer = 11,
    Bomber = 12,
}

pub const SK_DASH: u8 = 1;
pub const SK_FORTIFY: u8 = 2;
pub const SK_ESCAPE: u8 = 4;
pub const SK_PERSIST: u8 = 8;
pub const SK_STIFF: u8 = 16;
pub const SK_FLOAT: u8 = 32;
pub const SK_SCOUT: u8 = 64;
pub const SK_SPLASH: u8 = 128;

pub struct UnitStat {
    pub kind: UnitKind,
    pub cost: i32,
    pub attack: i32,
    pub defense: i32,
    pub movement: i32,
    pub range: i32,
    pub health: i32,
    pub skills: u8,
    pub tech: Option<u8>,
}

const fn us(
    kind: UnitKind,
    cost: i32,
    attack: i32,
    defense: i32,
    movement: i32,
    range: i32,
    health: i32,
    skills: u8,
    tech: Option<u8>,
) -> UnitStat {
    UnitStat {
        kind,
        cost,
        attack,
        defense,
        movement,
        range,
        health,
        skills,
        tech,
    }
}

pub const UNITS: [UnitStat; 13] = [
    us(UnitKind::Warrior, 2, 20, 20, 1, 1, 10, SK_DASH | SK_FORTIFY, None),
    us(UnitKind::Rider, 3, 20, 10, 2, 1, 10, SK_DASH | SK_ESCAPE | SK_FORTIFY, Some(TECH_RIDING)),
    us(UnitKind::Knight, 8, 35, 10, 3, 1, 10, SK_DASH | SK_PERSIST | SK_FORTIFY, Some(TECH_CHIVALRY)),
    us(UnitKind::Defender, 3, 10, 30, 1, 1, 15, SK_FORTIFY, Some(TECH_STRATEGY)),
    us(UnitKind::Swordsman, 5, 30, 30, 1, 1, 15, SK_DASH, Some(TECH_SMITHERY)),
    us(UnitKind::Archer, 3, 20, 10, 1, 2, 10, SK_DASH | SK_FORTIFY, Some(TECH_ARCHERY)),
    us(UnitKind::Catapult, 8, 40, 0, 1, 3, 10, SK_STIFF, Some(TECH_MATHEMATICS)),
    us(UnitKind::MindBender, 5, 0, 10, 1, 1, 10, SK_STIFF, Some(TECH_PHILOSOPHY)),
    us(UnitKind::Giant, 10, 50, 40, 1, 1, 40, 0, None),
    us(UnitKind::Raft, 0, 0, 10, 2, 0, 10, SK_FLOAT | SK_STIFF, Some(TECH_FISHING)),
    us(UnitKind::Scout, 5, 20, 10, 3, 2, 10, SK_FLOAT | SK_DASH | SK_SCOUT, Some(TECH_SAILING)),
    us(UnitKind::Rammer, 5, 30, 30, 3, 1, 10, SK_FLOAT | SK_DASH, Some(TECH_RAMMING)),
    us(UnitKind::Bomber, 15, 30, 20, 2, 3, 10, SK_FLOAT | SK_SPLASH | SK_STIFF, Some(TECH_NAVIGATION)),
];

impl UnitKind {
    pub const fn stat(self) -> &'static UnitStat {
        &UNITS[self as usize]
    }
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => UnitKind::Rider,
            2 => UnitKind::Knight,
            3 => UnitKind::Defender,
            4 => UnitKind::Swordsman,
            5 => UnitKind::Archer,
            6 => UnitKind::Catapult,
            7 => UnitKind::MindBender,
            8 => UnitKind::Giant,
            9 => UnitKind::Raft,
            10 => UnitKind::Scout,
            11 => UnitKind::Rammer,
            12 => UnitKind::Bomber,
            _ => UnitKind::Warrior,
        }
    }
    pub const fn name(self) -> &'static str {
        match self {
            UnitKind::Warrior => "WARRIOR",
            UnitKind::Rider => "RIDER",
            UnitKind::Knight => "KNIGHT",
            UnitKind::Defender => "DEFENDER",
            UnitKind::Swordsman => "SWORD",
            UnitKind::Archer => "ARCHER",
            UnitKind::Catapult => "CATAPULT",
            UnitKind::MindBender => "MIND BEND",
            UnitKind::Giant => "GIANT",
            UnitKind::Raft => "RAFT",
            UnitKind::Scout => "SCOUT",
            UnitKind::Rammer => "RAMMER",
            UnitKind::Bomber => "BOMBER",
        }
    }
    pub const fn has(self, skill: u8) -> bool {
        self.stat().skills & skill != 0
    }
}

pub const TECH_HUNTING: u8 = 0;
pub const TECH_ARCHERY: u8 = 1;
pub const TECH_FORESTRY: u8 = 2;
pub const TECH_MATHEMATICS: u8 = 3;
pub const TECH_ORGANIZATION: u8 = 4;
pub const TECH_FARMING: u8 = 5;
pub const TECH_CONSTRUCTION: u8 = 6;
pub const TECH_STRATEGY: u8 = 7;
pub const TECH_DIPLOMACY: u8 = 8;
pub const TECH_RIDING: u8 = 9;
pub const TECH_ROADS: u8 = 10;
pub const TECH_TRADE: u8 = 11;
pub const TECH_FREESPIRIT: u8 = 12;
pub const TECH_CHIVALRY: u8 = 13;
pub const TECH_CLIMBING: u8 = 14;
pub const TECH_MINING: u8 = 15;
pub const TECH_SMITHERY: u8 = 16;
pub const TECH_MEDITATION: u8 = 17;
pub const TECH_PHILOSOPHY: u8 = 18;
pub const TECH_FISHING: u8 = 19;
pub const TECH_SAILING: u8 = 20;
pub const TECH_NAVIGATION: u8 = 21;
pub const TECH_RAMMING: u8 = 22;
pub const TECH_AQUATISM: u8 = 23;

pub struct TechInfo {
    pub name: &'static str,
    pub tier: i32,
    pub requires: Option<u8>,
}

pub const TECHS: [TechInfo; N_TECHS] = [
    TechInfo { name: "HUNTING", tier: 1, requires: None },
    TechInfo { name: "ARCHERY", tier: 2, requires: Some(TECH_HUNTING) },
    TechInfo { name: "FORESTRY", tier: 2, requires: Some(TECH_HUNTING) },
    TechInfo { name: "MATH", tier: 3, requires: Some(TECH_FORESTRY) },
    TechInfo { name: "ORGANIZATION", tier: 1, requires: None },
    TechInfo { name: "FARMING", tier: 2, requires: Some(TECH_ORGANIZATION) },
    TechInfo { name: "CONSTRUCTION", tier: 3, requires: Some(TECH_FARMING) },
    TechInfo { name: "STRATEGY", tier: 2, requires: Some(TECH_ORGANIZATION) },
    TechInfo { name: "DIPLOMACY", tier: 3, requires: Some(TECH_STRATEGY) },
    TechInfo { name: "RIDING", tier: 1, requires: None },
    TechInfo { name: "ROADS", tier: 2, requires: Some(TECH_RIDING) },
    TechInfo { name: "TRADE", tier: 3, requires: Some(TECH_ROADS) },
    TechInfo { name: "FREE SPIRIT", tier: 2, requires: Some(TECH_RIDING) },
    TechInfo { name: "CHIVALRY", tier: 3, requires: Some(TECH_FREESPIRIT) },
    TechInfo { name: "CLIMBING", tier: 1, requires: None },
    TechInfo { name: "MINING", tier: 2, requires: Some(TECH_CLIMBING) },
    TechInfo { name: "SMITHERY", tier: 3, requires: Some(TECH_MINING) },
    TechInfo { name: "MEDITATION", tier: 2, requires: Some(TECH_CLIMBING) },
    TechInfo { name: "PHILOSOPHY", tier: 3, requires: Some(TECH_MEDITATION) },
    TechInfo { name: "FISHING", tier: 1, requires: None },
    TechInfo { name: "SAILING", tier: 2, requires: Some(TECH_FISHING) },
    TechInfo { name: "NAVIGATION", tier: 3, requires: Some(TECH_SAILING) },
    TechInfo { name: "RAMMING", tier: 2, requires: Some(TECH_FISHING) },
    TechInfo { name: "AQUATISM", tier: 3, requires: Some(TECH_RAMMING) },
];

/// `4 + cities * tier`, with Philosophy's 33% discount (`ceil(cost * 0.66)`).
pub fn tech_cost(cities: i32, tier: i32, philosophy: bool) -> i32 {
    let cost = 4 + cities * tier;
    if philosophy {
        (cost * 66 + 99) / 100
    } else {
        cost
    }
}

/// Starting tech chain. Prerequisites are included so the tree stays usable;
/// each link is scored by its tier the same way `calculate_detailed_tribe_score` does.
pub fn starting_techs(tribe: Tribe) -> u32 {
    let mut bits = 0u32;
    let leafs: &[u8] = match tribe {
        Tribe::Imperius => &[TECH_ORGANIZATION],
        Tribe::Bardur => &[TECH_HUNTING],
        Tribe::Kickoo => &[TECH_FISHING],
        Tribe::Oumaji => &[TECH_RIDING],
        Tribe::XinXi => &[TECH_CLIMBING],
        Tribe::Zebasi => &[TECH_FARMING],
        Tribe::AiMo => &[TECH_PHILOSOPHY],
        Tribe::Hoodrick => &[TECH_ARCHERY],
        Tribe::Vengir => &[TECH_SMITHERY],
        Tribe::Quetzali => &[TECH_STRATEGY],
        Tribe::Yadakk => &[TECH_ROADS],
        Tribe::Luxidoor => &[],
    };
    for &leaf in leafs {
        grant_chain(&mut bits, leaf);
    }
    bits
}

fn grant_chain(bits: &mut u32, tech: u8) {
    if let Some(req) = TECHS[tech as usize].requires {
        grant_chain(bits, req);
    }
    *bits |= 1 << tech;
}

pub fn has_tech(bits: u32, tech: u8) -> bool {
    bits & (1 << tech) != 0
}

pub fn starting_unit(tribe: Tribe) -> UnitKind {
    match tribe {
        Tribe::Hoodrick => UnitKind::Archer,
        Tribe::Vengir => UnitKind::Swordsman,
        Tribe::Oumaji => UnitKind::Rider,
        Tribe::Quetzali => UnitKind::Defender,
        Tribe::AiMo => UnitKind::MindBender,
        _ => UnitKind::Warrior,
    }
}

/// Biome rates in thousandths (mountain, forest, field), ported from
/// `get_tribe_biome_rates` using the same multipliers.
pub fn biome_rates(tribe: Tribe) -> (i32, i32, i32) {
    let mut m = 140i32;
    let mut f = 380i32;
    let mut field = 480i32;
    let m_mult = match tribe {
        Tribe::XinXi | Tribe::AiMo => 1500,
        Tribe::Oumaji | Tribe::Kickoo | Tribe::Zebasi | Tribe::Hoodrick | Tribe::Yadakk => 500,
        _ => 1000,
    };
    if m_mult != 1000 {
        let old = m;
        m = m * m_mult / 1000;
        let diff = m - old;
        let non = f + field;
        if non > 0 {
            f -= diff * f / non;
            field -= diff * field / non;
        }
    }
    let f_mult = match tribe {
        Tribe::Hoodrick => 1500,
        Tribe::Bardur => 800,
        Tribe::Oumaji => 200,
        Tribe::Zebasi | Tribe::Yadakk => 500,
        _ => 1000,
    };
    if f_mult != 1000 {
        let old = f;
        f = f * f_mult / 1000;
        let diff = f - old;
        field -= diff;
    }
    m = m.clamp(0, 1000);
    f = f.clamp(0, 1000);
    field = field.clamp(0, 1000);
    (m, f, field)
}

pub const fn idx(x: i32, y: i32, size: i32) -> usize {
    (y * size + x) as usize
}

pub const fn xy(i: usize, size: i32) -> (i32, i32) {
    ((i as i32) % size, (i as i32) / size)
}

pub fn manhattan(a: usize, b: usize, size: i32) -> i32 {
    let (ax, ay) = xy(a, size);
    let (bx, by) = xy(b, size);
    (ax - bx).abs() + (ay - by).abs()
}

pub fn chebyshev(a: usize, b: usize, size: i32) -> i32 {
    let (ax, ay) = xy(a, size);
    let (bx, by) = xy(b, size);
    (ax - bx).abs().max((ay - by).abs())
}
