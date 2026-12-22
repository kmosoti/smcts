use alloc::vec::Vec;
use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VarId(pub u32);

impl VarId {
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Bit-packed propositional literal: `(var << 1) | sign`, where `sign == 0` is positive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lit(pub u32);

impl Lit {
    #[must_use]
    pub const fn new(var: VarId, is_pos: bool) -> Self {
        Self((var.0 << 1) | if is_pos { 0 } else { 1 })
    }

    #[must_use]
    pub const fn pos(var: VarId) -> Self {
        Self(var.0 << 1)
    }

    #[must_use]
    pub const fn neg(var: VarId) -> Self {
        Self((var.0 << 1) | 1)
    }

    #[must_use]
    pub const fn var(self) -> VarId {
        VarId(self.0 >> 1)
    }

    #[must_use]
    pub const fn is_pos(self) -> bool {
        (self.0 & 1) == 0
    }

    #[must_use]
    pub const fn is_neg(self) -> bool {
        (self.0 & 1) == 1
    }

    #[must_use]
    pub const fn negate(self) -> Self {
        Self(self.0 ^ 1)
    }

    #[must_use]
    pub const fn satisfied_by(self, value: bool) -> bool {
        value == self.is_pos()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stage(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FluentId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActionId(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellId(pub u32);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DecisionLevel(pub u32);

impl DecisionLevel {
    pub const ZERO: Self = Self(0);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Exactness {
    Budget(u32),
    Proved,
}

impl Exactness {
    #[must_use]
    pub const fn meet(self, other: Self) -> Self {
        match (self, other) {
            (Self::Proved, Self::Proved) => Self::Proved,
            (Self::Proved, Self::Budget(b)) | (Self::Budget(b), Self::Proved) => Self::Budget(b),
            (Self::Budget(a), Self::Budget(b)) => {
                if a < b {
                    Self::Budget(a)
                } else {
                    Self::Budget(b)
                }
            }
        }
    }

    #[must_use]
    pub const fn is_proved(self) -> bool {
        matches!(self, Self::Proved)
    }

    #[must_use]
    pub const fn budget(self) -> Option<u32> {
        match self {
            Self::Proved => None,
            Self::Budget(b) => Some(b),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClauseId(pub u32);

impl ClauseId {
    pub const TIER_MASK: u32 = 0xC000_0000;
    pub const INDEX_MASK: u32 = 0x3FFF_FFFF;
    pub const PROBLEM_TAG: u32 = 0x0000_0000;
    pub const CORE_TAG: u32 = 0x4000_0000;
    pub const CACHE_TAG: u32 = 0x8000_0000;

    #[must_use]
    pub const fn problem(index: u32) -> Self {
        Self(Self::PROBLEM_TAG | (index & Self::INDEX_MASK))
    }

    #[must_use]
    pub const fn core(index: u32) -> Self {
        Self(Self::CORE_TAG | (index & Self::INDEX_MASK))
    }

    #[must_use]
    pub const fn cache(index: u32) -> Self {
        Self(Self::CACHE_TAG | (index & Self::INDEX_MASK))
    }

    #[must_use]
    pub const fn tier_tag(self) -> u32 {
        self.0 & Self::TIER_MASK
    }

    #[must_use]
    pub const fn raw_index(self) -> usize {
        (self.0 & Self::INDEX_MASK) as usize
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clause {
    pub lits: Vec<Lit>,
    pub lbd: u16,
    pub exactness: Exactness,
    pub birth_budget: u32,
}

impl Clause {
    #[must_use]
    pub fn proved(lits: Vec<Lit>, lbd: u16) -> Self {
        Self {
            lits,
            lbd,
            exactness: Exactness::Proved,
            birth_budget: 0,
        }
    }

    #[must_use]
    pub fn with_exactness(
        lits: Vec<Lit>,
        lbd: u16,
        exactness: Exactness,
        birth_budget: u32,
    ) -> Self {
        Self {
            lits,
            lbd,
            exactness,
            birth_budget,
        }
    }

    #[must_use]
    pub fn canonical_lits(&self) -> Vec<Lit> {
        let mut out = self.lits.clone();
        out.sort_unstable();
        out.dedup();
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreError {
    UnregisteredVar(VarId),
    EmptyClause,
    NotProvedForCore,
    LbdExceedsCoreLimit { lbd: u16, max: u16 },
    ConflictAtRoot,
    NoConflictLiteralAtLevel,
    DuplicateAssignment(VarId),
    FalsifiedTrail(ClauseId),
    MissingAntecedent(ClauseId),
    CacheCapacityZero,
    InvalidObservation,
    InvalidMode,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnregisteredVar(v) => write!(f, "unregistered variable {}", v.0),
            Self::EmptyClause => write!(f, "empty clause"),
            Self::NotProvedForCore => write!(f, "non-proved clause rejected by NegativeCore"),
            Self::LbdExceedsCoreLimit { lbd, max } => {
                write!(f, "clause LBD {lbd} exceeds NegativeCore limit {max}")
            }
            Self::ConflictAtRoot => write!(f, "conflict at root decision level"),
            Self::NoConflictLiteralAtLevel => {
                write!(f, "no resolvable conflict literal at conflict level")
            }
            Self::DuplicateAssignment(v) => write!(f, "variable {} already assigned", v.0),
            Self::FalsifiedTrail(cid) => write!(f, "trail falsifies clause {}", cid.0),
            Self::MissingAntecedent(cid) => write!(f, "missing antecedent clause {}", cid.0),
            Self::CacheCapacityZero => write!(f, "NegativeCache capacity is zero"),
            Self::InvalidObservation => write!(f, "observation invalid for current mode"),
            Self::InvalidMode => write!(f, "machine is halted or in invalid mode"),
        }
    }
}
