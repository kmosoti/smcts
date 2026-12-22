use crate::cdcl::{ClauseView, PropagateStatus};
use crate::machine::SmctsCore;
use crate::provenance::Reason;
use crate::registers::TrailEntry;
use crate::types::{CoreError, DecisionLevel, Exactness, Lit};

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

    pub(crate) fn complete_terminal_entailment(&mut self) -> Result<bool, CoreError> {
        if !self.config.r_plus_clamping {
            return Ok(self.check_i1_consistency());
        }
        let goals = self.goal_lits.clone();
        for g in goals {
            match self.provenance.eval_lit(g) {
                Some(true) => {}
                Some(false) => return Ok(false),
                None => {
                    let next_lvl = DecisionLevel(self.trail.current_level().0.saturating_add(1));
                    self.trail.set_current_level(next_lvl);
                    let pos = self.trail.len();
                    self.trail.push(TrailEntry {
                        lit: g,
                        level: next_lvl,
                        implied_level: next_lvl,
                        reason: Reason::Assumption,
                    });
                    self.provenance.assign(
                        g,
                        next_lvl,
                        pos,
                        Reason::Assumption,
                        Exactness::Proved,
                    )?;
                }
            }
        }
        if let PropagateStatus::Conflict(cid) = self.run_bcp()? {
            let _ = self.resolve_conflict_id(cid)?;
            return Ok(false);
        }
        while let Some(lit) = self.find_unsatisfied_r_minus_lit() {
            let lvl = DecisionLevel(self.trail.current_level().0.saturating_add(1));
            self.trail.set_current_level(lvl);
            let pos = self.trail.len();
            self.trail.push(TrailEntry {
                lit,
                level: lvl,
                implied_level: lvl,
                reason: Reason::Decision,
            });
            self.provenance
                .assign(lit, lvl, pos, Reason::Decision, Exactness::Proved)?;
            if let PropagateStatus::Conflict(cid) = self.run_bcp()? {
                let _ = self.resolve_conflict_id(cid)?;
                return Ok(false);
            }
        }
        Ok(self.check_terminal_entailment())
    }

    fn find_unsatisfied_r_minus_lit(&self) -> Option<Lit> {
        for c in self.neg_core.clauses() {
            if !c
                .lits
                .iter()
                .any(|&l| self.provenance.eval_lit(l) == Some(true))
                && let Some(&u) = c
                    .lits
                    .iter()
                    .find(|&&l| self.provenance.eval_lit(l).is_none())
            {
                return Some(u);
            }
        }
        for (_, c) in self.neg_cache.iter() {
            if !c
                .lits
                .iter()
                .any(|&l| self.provenance.eval_lit(l) == Some(true))
                && let Some(&u) = c
                    .lits
                    .iter()
                    .find(|&&l| self.provenance.eval_lit(l).is_none())
            {
                return Some(u);
            }
        }
        None
    }
}
