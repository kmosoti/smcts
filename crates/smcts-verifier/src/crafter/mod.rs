pub mod actions;
pub mod env;
pub mod oracle;
pub mod snapshot;
pub mod world;

pub use env::CrafterEnv;

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const MAX_GRID_DIM: u8 = 32;
pub const MAX_GRID_CELLS: usize = 32 * 32;
pub const MAX_ZOMBIES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CrafterTask {
    GatherWood,
    WoodTable,
    WoodPickaxe,
    StonePickaxe,
    IronPickaxe,
    SurvivalHazard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrafterConfig {
    pub width: u8,
    pub height: u8,
    pub max_steps: u16,
    pub seed: u64,
    pub task: CrafterTask,
}

impl Default for CrafterConfig {
    fn default() -> Self {
        Self {
            width: 16,
            height: 16,
            max_steps: 256,
            seed: 0,
            task: CrafterTask::WoodTable,
        }
    }
}

impl CrafterConfig {
    #[must_use]
    pub fn new(task: CrafterTask, seed: u64) -> Self {
        Self {
            task,
            seed,
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn with_max_steps(mut self, max_steps: u16) -> Self {
        self.max_steps = max_steps;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum CrafterAction {
    Noop = 0,
    MoveLeft = 1,
    MoveRight = 2,
    MoveUp = 3,
    MoveDown = 4,
    Do = 5,
    Sleep = 6,
    PlaceStone = 7,
    PlaceTable = 8,
    PlaceFurnace = 9,
    PlacePlant = 10,
    MakeWoodPickaxe = 11,
    MakeStonePickaxe = 12,
    MakeIronPickaxe = 13,
    MakeWoodSword = 14,
    MakeStoneSword = 15,
    MakeIronSword = 16,
}

impl CrafterAction {
    pub const ALL: [Self; 17] = [
        Self::Noop,
        Self::MoveLeft,
        Self::MoveRight,
        Self::MoveUp,
        Self::MoveDown,
        Self::Do,
        Self::Sleep,
        Self::PlaceStone,
        Self::PlaceTable,
        Self::PlaceFurnace,
        Self::PlacePlant,
        Self::MakeWoodPickaxe,
        Self::MakeStonePickaxe,
        Self::MakeIronPickaxe,
        Self::MakeWoodSword,
        Self::MakeStoneSword,
        Self::MakeIronSword,
    ];

    #[must_use]
    pub const fn as_index(self) -> usize {
        self as usize
    }

    #[must_use]
    pub const fn from_index(idx: u8) -> Option<Self> {
        match idx {
            0 => Some(Self::Noop),
            1 => Some(Self::MoveLeft),
            2 => Some(Self::MoveRight),
            3 => Some(Self::MoveUp),
            4 => Some(Self::MoveDown),
            5 => Some(Self::Do),
            6 => Some(Self::Sleep),
            7 => Some(Self::PlaceStone),
            8 => Some(Self::PlaceTable),
            9 => Some(Self::PlaceFurnace),
            10 => Some(Self::PlacePlant),
            11 => Some(Self::MakeWoodPickaxe),
            12 => Some(Self::MakeStonePickaxe),
            13 => Some(Self::MakeIronPickaxe),
            14 => Some(Self::MakeWoodSword),
            15 => Some(Self::MakeStoneSword),
            16 => Some(Self::MakeIronSword),
            _ => None,
        }
    }

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Noop => "noop",
            Self::MoveLeft => "move_left",
            Self::MoveRight => "move_right",
            Self::MoveUp => "move_up",
            Self::MoveDown => "move_down",
            Self::Do => "do",
            Self::Sleep => "sleep",
            Self::PlaceStone => "place_stone",
            Self::PlaceTable => "place_table",
            Self::PlaceFurnace => "place_furnace",
            Self::PlacePlant => "place_plant",
            Self::MakeWoodPickaxe => "make_wood_pickaxe",
            Self::MakeStonePickaxe => "make_stone_pickaxe",
            Self::MakeIronPickaxe => "make_iron_pickaxe",
            Self::MakeWoodSword => "make_wood_sword",
            Self::MakeStoneSword => "make_stone_sword",
            Self::MakeIronSword => "make_iron_sword",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Direction {
    Left = 0,
    Right = 1,
    Up = 2,
    Down = 3,
}

impl Direction {
    #[must_use]
    pub const fn delta(self) -> (i8, i8) {
        match self {
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
            Self::Up => (0, -1),
            Self::Down => (0, 1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Tile {
    Boundary = 0,
    Grass = 1,
    Sand = 2,
    Path = 3,
    Water = 4,
    Lava = 5,
    Tree = 6,
    Stone = 7,
    Coal = 8,
    Iron = 9,
    Table = 10,
    Furnace = 11,
    Plant = 12,
    Zombie = 13,
}

impl Tile {
    #[must_use]
    pub const fn is_walkable(self) -> bool {
        matches!(self, Self::Grass | Self::Sand | Self::Path | Self::Plant)
    }

    #[must_use]
    pub const fn is_placeable(self) -> bool {
        matches!(self, Self::Grass | Self::Sand | Self::Path)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Inventory {
    pub wood: u8,
    pub stone: u8,
    pub coal: u8,
    pub iron: u8,
    pub sapling: u8,
    pub wood_pickaxe: u8,
    pub stone_pickaxe: u8,
    pub iron_pickaxe: u8,
    pub wood_sword: u8,
    pub stone_sword: u8,
    pub iron_sword: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vitals {
    pub health: u8,
    pub food: u8,
    pub drink: u8,
    pub energy: u8,
}

impl Default for Vitals {
    fn default() -> Self {
        Self {
            health: 9,
            food: 9,
            drink: 9,
            energy: 9,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CrafterViolation {
    MissingTable,
    MissingFurnace,
    MissingWoodPickaxe,
    MissingStonePickaxe,
    HazardCollision,
    LowResource,
    BlockedTerrain,
    VitalsDepleted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SegmentViolation {
    pub step_index: usize,
    pub action: CrafterAction,
    pub violation: CrafterViolation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SegmentCheck {
    pub ok: bool,
    pub violations: Vec<SegmentViolation>,
    pub violation_atoms: BTreeSet<CrafterViolation>,
    pub final_snapshot: CrafterSnapshot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepOutcome {
    pub moved: bool,
    pub action_succeeded: bool,
    pub solved: bool,
    pub alive: bool,
    pub primary_violation: Option<CrafterViolation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrafterSnapshot {
    pub width: u8,
    pub height: u8,
    pub player_x: u8,
    pub player_y: u8,
    pub facing: Direction,
    pub step: u16,
    pub max_steps: u16,
    pub task: CrafterTask,
    pub solved: bool,
    pub alive: bool,
    pub task_progress_pct: u8,
    pub local_patch: [Tile; 25],
    pub nearest_tree: Option<(i8, i8)>,
    pub nearest_stone: Option<(i8, i8)>,
    pub nearest_coal: Option<(i8, i8)>,
    pub nearest_iron: Option<(i8, i8)>,
    pub nearest_water: Option<(i8, i8)>,
    pub nearest_table: Option<(i8, i8)>,
    pub nearest_furnace: Option<(i8, i8)>,
    pub nearest_hazard: Option<(i8, i8)>,
    pub inventory: Inventory,
    pub vitals: Vitals,
    pub tables_placed: u16,
    pub furnaces_placed: u16,
    pub zombies_defeated: u16,
}
