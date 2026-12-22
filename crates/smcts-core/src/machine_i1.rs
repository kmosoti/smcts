use alloc::vec::Vec;

use crate::cdcl::{ClauseView, PropagateStatus, propagate_bcp};
use crate::machine::{HaltReason, Mode, SmctsCore};
use crate::provenance::{ProvenanceDag, Reason};
use crate::registers::{PositiveTrail, TrailEntry};
use crate::types::{CoreError, DecisionLevel, Exactness, Lit};

const MAX_COMPLETION_NODES: usize = 64;

impl SmctsCore {
    #[must_use]
    pub fn check_i1_consistency(&self) -> bool {
        let mut falsified = false;
        self.clause_view().for_each(|_, clause| {
            if falsified {
                return;
            }
            let all_false = clause
                .lits
                .iter()
                .all(|&lit| self.provenance.eval_lit(lit) == Some(false));
            if all_false {
                falsified = true;
            }
        });
        !falsified
    }

    #[must_use]
    pub fn check_terminal_entailment(&self) -> bool {
        if !self.check_i1_consistency() {
            return false;
        }
        for &g in &self.goal_lits {
            if self.provenance.eval_lit(g) != Some(true) {
                return false;
            }
        }
        let core_ok = self.neg_core.clauses().iter().all(|c| {
            c.lits
                .iter()
                .any(|&lit| self.provenance.eval_lit(lit) == Some(true))
        });
        let cache_ok = self.neg_cache.iter().all(|(_, c)| {
            c.lits
                .iter()
                .any(|&lit| self.provenance.eval_lit(lit) == Some(true))
        });
        core_ok && cache_ok
    }

    pub(crate) fn clause_view(&self) -> ClauseView<'_> {
        ClauseView::Combined {
            problem: &self.problem_clauses,
            core: &self.neg_core,
            cache: &self.neg_cache,
        }
    }

    /// Attempts to complete goal and `R-` literals via bounded backtracking search on a
    /// scratch `(provenance, trail)` snapshot so satisfiable episodes are never poisoned
    /// with dangling greedy `Exactness::Proved` decisions. Only halts `UnsatProved` when
    /// genuine root-UNSAT resolution proves it under `Exactness::Proved`.
    pub(crate) fn complete_terminal_entailment(&mut self) -> Result<bool, CoreError> {
        if !self.config.r_plus_clamping {
            return Ok(self.check_i1_consistency());
        }
        for &g in &self.goal_lits {
            if self.provenance.eval_lit(g) == Some(false) {
                return Ok(false);
            }
        }

        let mut scratch_prov = self.provenance.clone();
        let mut scratch_trail = self.trail.clone();
        for &g in &self.goal_lits {
            if scratch_prov.eval_lit(g).is_none() {
                assign_lit(&mut scratch_prov, &mut scratch_trail, g, Reason::Assumption)?;
            }
        }
        let clauses = self.clause_view();
        if let PropagateStatus::Conflict(_) =
            propagate_bcp(&self.arena, &mut scratch_prov, &mut scratch_trail, &clauses)?
        {
            return self.try_prove_terminal_unsat();
        }

        let mut nodes = 0usize;
        let mut truncated = false;
        if let Some((done_prov, done_trail)) =
            self.search_r_minus_completion(scratch_prov, scratch_trail, &mut nodes, &mut truncated)?
        {
            self.provenance = done_prov;
            self.trail = done_trail;
            return Ok(self.check_terminal_entailment());
        }
        if truncated {
            return Ok(false);
        }
        self.try_prove_terminal_unsat()
    }

    fn search_r_minus_completion(
        &self,
        prov: ProvenanceDag,
        trail: PositiveTrail,
        nodes: &mut usize,
        truncated: &mut bool,
    ) -> Result<Option<(ProvenanceDag, PositiveTrail)>, CoreError> {
        if *nodes >= MAX_COMPLETION_NODES {
            *truncated = true;
            return Ok(None);
        }
        *nodes += 1;

        let Some(candidates) = self.find_unsatisfied_r_minus_lits(&prov) else {
            return Ok(Some((prov, trail)));
        };
        let clauses = self.clause_view();
        for lit in candidates {
            let mut next_prov = prov.clone();
            let mut next_trail = trail.clone();
            assign_lit(&mut next_prov, &mut next_trail, lit, Reason::Decision)?;
            if matches!(
                propagate_bcp(&self.arena, &mut next_prov, &mut next_trail, &clauses)?,
                PropagateStatus::Consistent
            ) && let Some(sol) =
                self.search_r_minus_completion(next_prov, next_trail, nodes, truncated)?
            {
                return Ok(Some(sol));
            }
            if *truncated {
                return Ok(None);
            }
        }
        Ok(None)
    }

    fn try_prove_terminal_unsat(&mut self) -> Result<bool, CoreError> {
        let saved_prov = self.provenance.clone();
        let saved_trail = self.trail.clone();
        let saved_core = self.neg_core.clone();
        let saved_cache = self.neg_cache.clone();
        let saved_committed = self.committed_level;
        let saved_mode = self.mode;
        let saved_stats = self.stats;
        let saved_phase = self.phase_saving.clone();

        let goals = self.goal_lits.clone();
        for g in goals {
            if self.provenance.eval_lit(g).is_none() {
                assign_lit(&mut self.provenance, &mut self.trail, g, Reason::Assumption)?;
            }
        }
        if let PropagateStatus::Conflict(cid) = self.run_bcp()? {
            let _ = self.resolve_conflict_id(cid)?;
        } else if let Some(cands) = self.find_unsatisfied_r_minus_lits(&self.provenance)
            && let Some(&lit) = cands.first()
        {
            assign_lit(&mut self.provenance, &mut self.trail, lit, Reason::Decision)?;
            if let PropagateStatus::Conflict(cid) = self.run_bcp()? {
                let _ = self.resolve_conflict_id(cid)?;
            }
        }

        if matches!(self.mode, Mode::Halt(HaltReason::UnsatProved)) {
            return Ok(false);
        }
        // Not root-UNSAT under Exactness::Proved: restore state completely so no
        // dangling greedy assumptions pollute the trail or negative store.
        self.provenance = saved_prov;
        self.trail = saved_trail;
        self.neg_core = saved_core;
        self.neg_cache = saved_cache;
        self.committed_level = saved_committed;
        self.mode = saved_mode;
        self.stats = saved_stats;
        self.phase_saving = saved_phase;
        Ok(false)
    }

    fn find_unsatisfied_r_minus_lits(&self, prov: &ProvenanceDag) -> Option<Vec<Lit>> {
        for c in self.neg_core.clauses() {
            if !c.lits.iter().any(|&l| prov.eval_lit(l) == Some(true)) {
                let unassigned: Vec<Lit> = c
                    .lits
                    .iter()
                    .copied()
                    .filter(|&l| prov.eval_lit(l).is_none())
                    .collect();
                if !unassigned.is_empty() {
                    return Some(unassigned);
                }
            }
        }
        for (_, c) in self.neg_cache.iter() {
            if !c.lits.iter().any(|&l| prov.eval_lit(l) == Some(true)) {
                let unassigned: Vec<Lit> = c
                    .lits
                    .iter()
                    .copied()
                    .filter(|&l| prov.eval_lit(l).is_none())
                    .collect();
                if !unassigned.is_empty() {
                    return Some(unassigned);
                }
            }
        }
        None
    }
}

fn assign_lit(
    prov: &mut ProvenanceDag,
    trail: &mut PositiveTrail,
    lit: Lit,
    reason: Reason,
) -> Result<(), CoreError> {
    let lvl = DecisionLevel(trail.current_level().0.saturating_add(1));
    trail.set_current_level(lvl);
    let pos = trail.len();
    trail.push(TrailEntry {
        lit,
        level: lvl,
        implied_level: lvl,
        reason,
    });
    prov.assign(lit, lvl, pos, reason, Exactness::Proved)
}
