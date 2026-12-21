use alloc::vec::Vec;

use crate::frame::{ActionSchema, FluentSpec};
use crate::registers::PhaseKey;
use crate::types::{ActionId, CellId, Clause, Exactness, Lit, Stage, VarId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RMinusMode {
    None,
    AppendOnly,
    TwoTiered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BacktrackMode {
    None,
    NonChrono,
    ChronoBt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoreConfig {
    pub r_plus_clamping: bool,
    pub r_minus_mode: RMinusMode,
    pub backtrack_mode: BacktrackMode,
    pub phase_saving_enabled: bool,
    pub cegar_d_max: u8,
    pub chrono_delta: u32,
    pub cache_capacity: usize,
    pub initial_forget_interval: u64,
    pub initial_budget: u32,
    pub max_steps: u32,
}

impl Default for CoreConfig {
    fn default() -> Self {
        Self::a3()
    }
}

impl CoreConfig {
    #[must_use]
    pub const fn b0() -> Self {
        Self {
            r_plus_clamping: false,
            r_minus_mode: RMinusMode::None,
            backtrack_mode: BacktrackMode::None,
            phase_saving_enabled: false,
            cegar_d_max: 0,
            chrono_delta: u32::MAX,
            cache_capacity: 0,
            initial_forget_interval: u64::MAX,
            initial_budget: 64,
            max_steps: 512,
        }
    }

    #[must_use]
    pub const fn b1() -> Self {
        Self {
            r_plus_clamping: true,
            ..Self::b0()
        }
    }

    #[must_use]
    pub const fn a1() -> Self {
        Self {
            r_plus_clamping: true,
            r_minus_mode: RMinusMode::AppendOnly,
            backtrack_mode: BacktrackMode::ChronoBt,
            phase_saving_enabled: true,
            cegar_d_max: 4,
            chrono_delta: 1,
            cache_capacity: usize::MAX,
            initial_forget_interval: u64::MAX,
            initial_budget: 64,
            max_steps: 512,
        }
    }

    #[must_use]
    pub const fn a2() -> Self {
        Self {
            r_plus_clamping: true,
            r_minus_mode: RMinusMode::TwoTiered,
            backtrack_mode: BacktrackMode::NonChrono,
            phase_saving_enabled: true,
            cegar_d_max: 4,
            chrono_delta: u32::MAX,
            cache_capacity: 256,
            initial_forget_interval: 16,
            initial_budget: 64,
            max_steps: 512,
        }
    }

    #[must_use]
    pub const fn a3() -> Self {
        Self {
            r_plus_clamping: true,
            r_minus_mode: RMinusMode::TwoTiered,
            backtrack_mode: BacktrackMode::ChronoBt,
            phase_saving_enabled: true,
            cegar_d_max: 4,
            chrono_delta: 1,
            cache_capacity: 256,
            initial_forget_interval: 16,
            initial_budget: 64,
            max_steps: 512,
        }
    }

    #[must_use]
    pub const fn c1() -> Self {
        Self {
            cegar_d_max: 0,
            ..Self::a3()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HaltReason {
    Solved,
    UnsatProved,
    BudgetExhausted,
    StepLimit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Propose,
    Verify,
    Analyze,
    Refine,
    Halt(HaltReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    RequestRollout {
        stage: Stage,
        budget: u32,
        clamped_lits: Vec<Lit>,
        excluded_clauses: Vec<Clause>,
        phase_hints: Vec<(VarId, bool)>,
    },
    RequestVerify {
        stage: Stage,
        candidate_actions: Vec<ActionId>,
        candidate_cells: Vec<CellId>,
    },
    RequestRefine {
        cell_id: CellId,
        conflict_lits: Vec<Lit>,
    },
    Done(HaltReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Observation {
    CandidateProposed {
        actions: Vec<ActionId>,
        cells: Vec<CellId>,
        segment_fluents: Vec<FluentSpec>,
        segment_actions: Vec<ActionSchema>,
        goal_lits: Vec<Lit>,
        phase_key: PhaseKey,
    },
    Verified {
        goal_reached: bool,
        committed_lits: Vec<Lit>,
        next_stage: Stage,
    },
    Refuted {
        conflict_lits: Vec<Lit>,
        cell_id: Option<CellId>,
        exactness: Exactness,
        spurious_candidate: bool,
    },
    BudgetTimeout {
        budget: u32,
        blocking_lits: Vec<Lit>,
        cell_id: Option<CellId>,
    },
    RefinedCells {
        parent_cell: CellId,
        child_cells: Vec<CellId>,
        resolved: bool,
        refutation_lits: Option<Vec<Lit>>,
        exactness: Exactness,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoreStats {
    pub steps: u32,
    pub conflicts: u64,
    pub backtracks: u64,
    pub cegar_splits: u32,
}
