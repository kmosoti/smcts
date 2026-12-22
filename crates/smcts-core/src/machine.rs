use alloc::collections::BTreeMap;
use alloc::vec::Vec;

pub use crate::machine_types::{
    BacktrackMode, CoreConfig, CoreStats, Directive, HaltReason, Mode, Observation, RMinusMode,
};
use crate::provenance::{AtomKind, PredicateArena, ProvenanceDag};
use crate::registers::{NegativeCache, NegativeCore, PhaseKey, PhaseSaving, PositiveTrail};
use crate::types::{
    ActionId, CellId, Clause, ClauseId, CoreError, DecisionLevel, Exactness, Lit, Stage, VarId,
};

/// Unforgeable write capability for `NegativeCore`.
/// Private inner unit field guarantees only `machine` can construct it.
pub(crate) struct CoreWriteCap(());

impl CoreWriteCap {
    pub(crate) fn mint_for_proved(clause: &Clause) -> Option<Self> {
        if clause.exactness == Exactness::Proved && clause.lbd <= 2 {
            Some(Self(()))
        } else {
            None
        }
    }
}

#[derive(Debug, Clone)]
pub struct SmctsCore {
    pub(crate) config: CoreConfig,
    pub(crate) mode: Mode,
    pub(crate) stage: Stage,
    pub(crate) current_budget: u32,
    pub(crate) committed_level: DecisionLevel,
    pub(crate) arena: PredicateArena,
    pub(crate) provenance: ProvenanceDag,
    pub(crate) trail: PositiveTrail,
    pub(crate) neg_core: NegativeCore,
    pub(crate) neg_cache: NegativeCache,
    pub(crate) phase_saving: PhaseSaving,
    pub(crate) last_phase_key: PhaseKey,
    pub(crate) problem_clauses: Vec<Clause>,
    pub(crate) goal_lits: Vec<Lit>,
    pub(crate) pending_actions: Vec<ActionId>,
    pub(crate) pending_cells: Vec<CellId>,
    pub(crate) pending_refine: Option<(CellId, Vec<Lit>)>,
    pub(crate) cell_depths: BTreeMap<CellId, u8>,
    pub(crate) stats: CoreStats,
}

impl SmctsCore {
    #[must_use]
    pub fn new(config: CoreConfig) -> Self {
        let neg_cache = NegativeCache::new(config.cache_capacity, config.initial_forget_interval);
        Self {
            config,
            mode: Mode::Propose,
            stage: Stage(0),
            current_budget: config.initial_budget,
            committed_level: DecisionLevel::ZERO,
            arena: PredicateArena::new(),
            provenance: ProvenanceDag::new(),
            trail: PositiveTrail::new(),
            neg_core: NegativeCore::new(),
            neg_cache,
            phase_saving: PhaseSaving::new(),
            last_phase_key: PhaseKey::new(0, 0, 0),
            problem_clauses: Vec::new(),
            goal_lits: Vec::new(),
            pending_actions: Vec::new(),
            pending_cells: Vec::new(),
            pending_refine: None,
            cell_depths: BTreeMap::new(),
            stats: CoreStats::default(),
        }
    }

    pub fn register_atom(&mut self, kind: AtomKind) -> VarId {
        let var = self.arena.register(kind);
        self.provenance.sync_with_arena(&self.arena);
        var
    }

    pub fn add_problem_clause(&mut self, clause: Clause) -> Result<ClauseId, CoreError> {
        if clause.lits.is_empty() {
            return Err(CoreError::EmptyClause);
        }
        for &lit in &clause.lits {
            self.provenance.verify_registered_lit(&self.arena, lit)?;
        }
        let id = ClauseId::problem(self.problem_clauses.len() as u32);
        self.problem_clauses.push(clause);
        Ok(id)
    }

    pub fn set_goal(&mut self, goal_lits: Vec<Lit>) -> Result<(), CoreError> {
        for &lit in &goal_lits {
            self.provenance.verify_registered_lit(&self.arena, lit)?;
        }
        self.goal_lits = goal_lits;
        Ok(())
    }

    pub fn escalate_budget(&mut self, new_budget: u32) {
        self.current_budget = new_budget;
        if self.config.r_minus_mode == RMinusMode::TwoTiered {
            let locked = self.trail.locked_reasons();
            self.neg_cache
                .flush_budget_below_preserving(new_budget, &locked);
        }
    }

    #[must_use]
    pub fn poll_directive(&self) -> Directive {
        match self.mode {
            Mode::Propose | Mode::Analyze => self.build_rollout_directive(),
            Mode::Verify => Directive::RequestVerify {
                stage: self.stage,
                candidate_actions: self.pending_actions.clone(),
                candidate_cells: self.pending_cells.clone(),
            },
            Mode::Refine => {
                if let Some((cell_id, ref conflict_lits)) = self.pending_refine {
                    Directive::RequestRefine {
                        cell_id,
                        conflict_lits: conflict_lits.clone(),
                    }
                } else {
                    self.build_rollout_directive()
                }
            }
            Mode::Halt(reason) => Directive::Done(reason),
        }
    }

    #[must_use]
    pub fn mode(&self) -> Mode {
        self.mode
    }

    #[must_use]
    pub fn stage(&self) -> Stage {
        self.stage
    }

    #[must_use]
    pub fn budget(&self) -> u32 {
        self.current_budget
    }

    #[must_use]
    pub fn config(&self) -> CoreConfig {
        self.config
    }

    #[must_use]
    pub fn stats(&self) -> CoreStats {
        self.stats
    }

    #[must_use]
    pub fn arena(&self) -> &PredicateArena {
        &self.arena
    }

    #[must_use]
    pub fn provenance(&self) -> &ProvenanceDag {
        &self.provenance
    }

    #[must_use]
    pub fn trail(&self) -> &PositiveTrail {
        &self.trail
    }

    #[must_use]
    pub fn neg_core(&self) -> &NegativeCore {
        &self.neg_core
    }

    #[must_use]
    pub fn neg_cache(&self) -> &NegativeCache {
        &self.neg_cache
    }

    #[must_use]
    pub fn phase_saving(&self) -> &PhaseSaving {
        &self.phase_saving
    }

    #[must_use]
    pub fn problem_clauses(&self) -> &[Clause] {
        &self.problem_clauses
    }

    #[must_use]
    pub fn goal_lits(&self) -> &[Lit] {
        &self.goal_lits
    }

    #[must_use]
    pub fn cell_depth(&self, id: CellId) -> u8 {
        self.cell_depths.get(&id).copied().unwrap_or(0)
    }
}
