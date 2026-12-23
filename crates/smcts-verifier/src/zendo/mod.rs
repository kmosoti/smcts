pub mod env;
pub mod rules;
pub mod synth;

pub use env::ZendoEnv;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ZColor {
    Red,
    Blue,
    Yellow,
}

impl ZColor {
    pub const ALL: [Self; 3] = [Self::Red, Self::Blue, Self::Yellow];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ZSize {
    Small,
    Medium,
    Large,
}

impl ZSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ZShape {
    Pyramid,
    Block,
    Wedge,
}

impl ZShape {
    pub const ALL: [Self; 3] = [Self::Pyramid, Self::Block, Self::Wedge];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ZOrientation {
    Upright,
    Flat,
    Tilted,
}

impl ZOrientation {
    pub const ALL: [Self; 3] = [Self::Upright, Self::Flat, Self::Tilted];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Piece {
    pub color: ZColor,
    pub size: ZSize,
    pub shape: ZShape,
    pub orientation: ZOrientation,
    pub grounded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Koan {
    pub pieces: Vec<Piece>,
}

impl Koan {
    #[must_use]
    pub fn is_valid(&self) -> bool {
        (1..=4).contains(&self.pieces.len())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FeatureAtom {
    Color(ZColor),
    Size(ZSize),
    Shape(ZShape),
    Orientation(ZOrientation),
    Grounded(bool),
}

impl FeatureAtom {
    #[must_use]
    pub const fn axis(self) -> u8 {
        match self {
            Self::Color(_) => 0,
            Self::Size(_) => 1,
            Self::Shape(_) => 2,
            Self::Orientation(_) => 3,
            Self::Grounded(_) => 4,
        }
    }

    #[must_use]
    pub fn matches_piece(self, piece: &Piece) -> bool {
        match self {
            Self::Color(c) => piece.color == c,
            Self::Size(s) => piece.size == s,
            Self::Shape(sh) => piece.shape == sh,
            Self::Orientation(o) => piece.orientation == o,
            Self::Grounded(g) => piece.grounded == g,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ZendoRuleFamily {
    SingleFeature,
    Conjunctive,
    RelationalCount,
    ParityAndColor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ZendoRule {
    SingleFeature(FeatureAtom),
    Conjunctive {
        first: FeatureAtom,
        second: FeatureAtom,
        same_piece: bool,
    },
    RelationalCount {
        primary: FeatureAtom,
        secondary: Option<FeatureAtom>,
        min_count: u8,
    },
    ParityAndColor {
        color: ZColor,
        even_count: bool,
        require_grounded: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZendoConfig {
    pub seed: u64,
    pub family: ZendoRuleFamily,
    pub max_steps: u16,
    #[serde(default)]
    pub hide_counterexamples: bool,
}

impl Default for ZendoConfig {
    fn default() -> Self {
        Self {
            seed: 0,
            family: ZendoRuleFamily::SingleFeature,
            max_steps: 64,
            hide_counterexamples: false,
        }
    }
}

impl ZendoConfig {
    #[must_use]
    pub const fn hidden_ce(seed: u64, family: ZendoRuleFamily, max_steps: u16) -> Self {
        Self {
            seed,
            family,
            max_steps,
            hide_counterexamples: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabeledKoan {
    pub koan: Koan,
    pub follows_rule: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ZendoViolation {
    InvalidKoanLength {
        len: usize,
    },
    ContradictsHistory {
        koan_indices: Vec<usize>,
    },
    CounterexampleWitness {
        counterexample: Koan,
        expected: bool,
        predicted: bool,
    },
    HiddenCounterexample,
    StepLimitReached,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HypothesisVerdict {
    Accepted,
    Refuted {
        counterexample: Koan,
        expected: bool,
        predicted: bool,
        violations: Vec<ZendoViolation>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZendoSegmentCheck {
    pub ok: bool,
    pub violations: Vec<ZendoViolation>,
    pub snapshot: ZendoSnapshot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ZendoSnapshot {
    pub seed: u64,
    pub family: ZendoRuleFamily,
    pub step: u16,
    pub max_steps: u16,
    pub solved: bool,
    pub history: Vec<LabeledKoan>,
    pub active_hypothesis: Option<ZendoRule>,
    pub consistent_rule_count: usize,
    pub positive_count: usize,
    pub negative_count: usize,
}
