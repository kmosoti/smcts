use alloc::vec::Vec;

use crate::cdcl::{
    ClauseView, LearnedCut, PropagateStatus, analyze_1uip, analyze_1uip_clause, backtrack_chrono,
    propagate_bcp,
};
use crate::machine::{
    BacktrackMode, CoreWriteCap, Directive, HaltReason, Mode, RMinusMode, SmctsCore,
};
use crate::provenance::AtomKind;
use crate::types::{CellId, Clause, ClauseId, CoreError, DecisionLevel, Exactness, Lit};

impl SmctsCore {
    pub(crate) fn on_refuted(
        &mut self,
        conflict_lits: Vec<Lit>,
        cell_id: Option<CellId>,
        exactness: Exactness,
        spurious_candidate: bool,
    ) -> Result<Directive, CoreError> {
        if self.mode != Mode::Verify {
            return Err(CoreError::InvalidObservation);
        }
        if spurious_candidate
            && self.cell_depth(cell_id.unwrap_or(CellId(u32::MAX))) < self.config.cegar_d_max
            && self.stats.cegar_splits < self.config.max_steps
            && let Some(cid) = cell_id
        {
            self.pending_refine = Some((cid, conflict_lits));
            self.mode = Mode::Refine;
            return Ok(self.poll_directive());
        }
        self.resolve_conflict_lits(conflict_lits, exactness)
    }

    pub(crate) fn on_budget_timeout(
        &mut self,
        budget: u32,
        mut blocking_lits: Vec<Lit>,
        cell_id: Option<CellId>,
    ) -> Result<Directive, CoreError> {
        if !matches!(self.mode, Mode::Verify | Mode::Propose) {
            return Err(CoreError::InvalidObservation);
        }
        if let Some(cid) = cell_id {
            let v = self.arena.register(AtomKind::Cell(cid));
            self.provenance.sync_with_arena(&self.arena);
            if blocking_lits.is_empty() {
                blocking_lits.push(Lit::neg(v));
            }
        }
        for &lit in &blocking_lits {
            self.provenance.verify_registered_lit(&self.arena, lit)?;
        }
        if !blocking_lits.is_empty() && self.config.r_minus_mode != RMinusMode::None {
            return self.resolve_conflict_lits(blocking_lits, Exactness::Budget(budget));
        }
        self.retract_to_level(self.committed_level);
        self.mode = Mode::Propose;
        Ok(self.build_rollout_directive())
    }

    pub(crate) fn on_refined_cells(
        &mut self,
        parent_cell: CellId,
        child_cells: Vec<CellId>,
        _resolved: bool,
        refutation_lits: Option<Vec<Lit>>,
        exactness: Exactness,
    ) -> Result<Directive, CoreError> {
        if self.mode != Mode::Refine {
            return Err(CoreError::InvalidObservation);
        }
        self.pending_refine = None;
        if !child_cells.is_empty() {
            let next_depth = self.cell_depth(parent_cell).saturating_add(1);
            for cid in child_cells {
                self.arena.register(AtomKind::Cell(cid));
                self.cell_depths.insert(cid, next_depth);
            }
            self.stats.cegar_splits = self.stats.cegar_splits.saturating_add(1);
        }
        self.provenance.sync_with_arena(&self.arena);

        if let Some(lits) = refutation_lits {
            return self.resolve_conflict_lits(lits, exactness);
        }

        self.retract_to_level(self.committed_level);
        self.mode = Mode::Propose;
        Ok(self.build_rollout_directive())
    }

    pub(crate) fn run_bcp(&mut self) -> Result<PropagateStatus, CoreError> {
        let clauses = ClauseView::Combined {
            problem: &self.problem_clauses,
            core: &self.neg_core,
            cache: &self.neg_cache,
        };
        propagate_bcp(&self.arena, &mut self.provenance, &mut self.trail, &clauses)
    }

    pub(crate) fn resolve_conflict_id(&mut self, cid: ClauseId) -> Result<Directive, CoreError> {
        let Some(clause) = self.clause_view().get(cid).cloned() else {
            return Err(CoreError::MissingAntecedent(cid));
        };
        self.resolve_conflict_lits(clause.lits, clause.exactness)
    }

    pub(crate) fn resolve_conflict_lits(
        &mut self,
        conflict_lits: Vec<Lit>,
        exactness: Exactness,
    ) -> Result<Directive, CoreError> {
        self.stats.conflicts = self.stats.conflicts.saturating_add(1);
        for &lit in &conflict_lits {
            self.provenance.verify_registered_lit(&self.arena, lit)?;
        }

        if self.config.backtrack_mode == BacktrackMode::None
            || self.config.r_minus_mode == RMinusMode::None
        {
            let target = if self.config.r_plus_clamping {
                self.committed_level
            } else {
                DecisionLevel::ZERO
            };
            self.retract_to_level(target);
            self.mode = Mode::Propose;
            return Ok(self.build_rollout_directive());
        }

        let all_falsified = !conflict_lits.is_empty()
            && conflict_lits
                .iter()
                .all(|&l| self.provenance.eval_lit(l) == Some(false));

        if !all_falsified {
            if !conflict_lits.is_empty() {
                let lbd = conflict_lits.len().max(1).min(u16::MAX as usize) as u16;
                let clause =
                    Clause::with_exactness(conflict_lits, lbd, exactness, self.current_budget);
                let _ = self.admit_learned_clause(clause)?;
            }
            self.retract_to_level(self.committed_level);
            if let PropagateStatus::Conflict(cid) = self.run_bcp()? {
                return self.resolve_conflict_id(cid);
            }
            self.mode = Mode::Propose;
            return Ok(self.build_rollout_directive());
        }

        let lbd = conflict_lits.len().max(1).min(u16::MAX as usize) as u16;
        let mut cascade_exactness = exactness;
        for &l in &conflict_lits {
            if let Some(p) = self.provenance.get(l.var()) {
                cascade_exactness = cascade_exactness.meet(p.exactness);
            }
        }
        let initial_clause =
            Clause::with_exactness(conflict_lits, lbd, exactness, self.current_budget);
        let mut next_cut = self.analyze_clause_view(&initial_clause);

        let max_cascades = self.arena.len().saturating_add(4);
        for _ in 0..max_cascades {
            let cut = match next_cut {
                Ok(c) => c,
                Err(CoreError::ConflictAtRoot) => {
                    let reason = if cascade_exactness == Exactness::Proved {
                        HaltReason::UnsatProved
                    } else {
                        HaltReason::BudgetExhausted
                    };
                    self.mode = Mode::Halt(reason);
                    return Ok(Directive::Done(reason));
                }
                Err(e) => return Err(e),
            };
            cascade_exactness = cascade_exactness.meet(cut.exactness);

            let learned_id = self.admit_learned_clause(cut.learned.clone())?;
            if self.config.r_minus_mode == RMinusMode::TwoTiered {
                let mut locked = self.trail.locked_reasons();
                locked.insert(learned_id);
                self.neg_cache
                    .evict_scheduled_preserving(self.stats.conflicts, &locked);
            }

            let chrono_delta = match self.config.backtrack_mode {
                BacktrackMode::ChronoBt => self.config.chrono_delta,
                BacktrackMode::NonChrono | BacktrackMode::None => u32::MAX,
            };

            let status = {
                let clauses = ClauseView::Combined {
                    problem: &self.problem_clauses,
                    core: &self.neg_core,
                    cache: &self.neg_cache,
                };
                backtrack_chrono(
                    &self.arena,
                    &mut self.provenance,
                    &mut self.trail,
                    &mut self.phase_saving,
                    self.last_phase_key,
                    self.config.phase_saving_enabled,
                    &cut,
                    learned_id,
                    chrono_delta,
                    &clauses,
                )?
            };

            self.stats.backtracks = self.stats.backtracks.saturating_add(1);
            self.committed_level = self.committed_level.min(self.trail.current_level());

            match status {
                PropagateStatus::Consistent => {
                    self.mode = Mode::Propose;
                    return Ok(self.build_rollout_directive());
                }
                PropagateStatus::Conflict(cid) => {
                    if let Some(c) = self.clause_view().get(cid).cloned() {
                        cascade_exactness = cascade_exactness.meet(c.exactness);
                        for &l in &c.lits {
                            if let Some(p) = self.provenance.get(l.var()) {
                                cascade_exactness = cascade_exactness.meet(p.exactness);
                            }
                        }
                    }
                    next_cut = self.analyze_id_view(cid);
                }
            }
        }

        self.mode = Mode::Halt(HaltReason::StepLimit);
        Ok(Directive::Done(HaltReason::StepLimit))
    }

    fn analyze_clause_view(&self, conflict: &Clause) -> Result<LearnedCut, CoreError> {
        let clauses = self.clause_view();
        analyze_1uip_clause(
            &self.arena,
            &self.provenance,
            &self.trail,
            &clauses,
            conflict,
        )
    }

    fn analyze_id_view(&self, cid: ClauseId) -> Result<LearnedCut, CoreError> {
        let clauses = self.clause_view();
        analyze_1uip(&self.arena, &self.provenance, &self.trail, &clauses, cid)
    }

    fn admit_learned_clause(&mut self, clause: Clause) -> Result<ClauseId, CoreError> {
        if let Some(cap) = CoreWriteCap::mint_for_proved(&clause) {
            self.neg_core.push_proved(&cap, clause)
        } else {
            let locked = self.trail.locked_reasons();
            self.neg_cache.push_with_locked(clause, &locked)
        }
    }

    pub(crate) fn retract_to_level(&mut self, target: DecisionLevel) {
        let save = self.config.phase_saving_enabled;
        let key = self.last_phase_key;
        self.trail.compact_to_level(target, |retracted| {
            if save {
                self.phase_saving
                    .save(key, retracted.lit.var(), retracted.lit.is_pos());
            }
            self.provenance.unassign(retracted.lit.var());
        });
        for (idx, entry) in self.trail.entries().iter().enumerate() {
            let _ = self.provenance.set_trail_pos(entry.lit.var(), idx);
        }
    }
}
