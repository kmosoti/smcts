use alloc::vec::Vec;

use crate::cdcl::PropagateStatus;
use crate::frame::FrameEncoder;
use crate::machine::{Directive, HaltReason, Mode, Observation, SmctsCore};
use crate::provenance::{AtomKind, Reason};
use crate::registers::TrailEntry;
use crate::types::{Clause, CoreError, DecisionLevel, Exactness, Lit};

impl SmctsCore {
    pub fn step(&mut self, obs: Observation) -> Result<Directive, CoreError> {
        if matches!(self.mode, Mode::Halt(_)) {
            return Err(CoreError::InvalidMode);
        }
        self.stats.steps = self.stats.steps.saturating_add(1);

        let dir = match obs {
            Observation::CandidateProposed {
                actions,
                cells,
                segment_fluents,
                segment_actions,
                goal_lits,
                phase_key,
            } => self.on_candidate_proposed(
                actions,
                cells,
                segment_fluents,
                segment_actions,
                goal_lits,
                phase_key,
            )?,
            Observation::Verified {
                goal_reached,
                committed_lits,
                next_stage,
            } => self.on_verified(goal_reached, committed_lits, next_stage)?,
            Observation::Refuted {
                conflict_lits,
                cell_id,
                exactness,
                spurious_candidate,
            } => self.on_refuted(conflict_lits, cell_id, exactness, spurious_candidate)?,
            Observation::BudgetTimeout {
                budget,
                blocking_lits,
                cell_id,
            } => self.on_budget_timeout(budget, blocking_lits, cell_id)?,
            Observation::RefinedCells {
                parent_cell,
                child_cells,
                resolved,
                refutation_lits,
                exactness,
            } => self.on_refined_cells(
                parent_cell,
                child_cells,
                resolved,
                refutation_lits,
                exactness,
            )?,
        };

        if !matches!(self.mode, Mode::Halt(_)) && self.stats.steps >= self.config.max_steps {
            self.mode = Mode::Halt(HaltReason::StepLimit);
            return Ok(Directive::Done(HaltReason::StepLimit));
        }

        Ok(dir)
    }

    pub(crate) fn build_rollout_directive(&self) -> Directive {
        let clamped_lits = if self.config.r_plus_clamping {
            self.trail.entries().iter().map(|e| e.lit).collect()
        } else {
            Vec::new()
        };
        let mut excluded_clauses: Vec<Clause> = self.neg_core.clauses().to_vec();
        excluded_clauses.extend(self.neg_cache.iter().map(|(_, c)| c.clone()));
        let phase_hints = if self.config.phase_saving_enabled {
            self.phase_saving.hints_for_key(self.last_phase_key)
        } else {
            Vec::new()
        };
        Directive::RequestRollout {
            stage: self.stage,
            budget: self.current_budget,
            clamped_lits,
            excluded_clauses,
            phase_hints,
        }
    }

    fn on_candidate_proposed(
        &mut self,
        actions: Vec<crate::types::ActionId>,
        cells: Vec<crate::types::CellId>,
        segment_fluents: Vec<crate::frame::FluentSpec>,
        segment_actions: Vec<crate::frame::ActionSchema>,
        goal_lits: Vec<Lit>,
        phase_key: crate::registers::PhaseKey,
    ) -> Result<Directive, CoreError> {
        if self.mode != Mode::Propose {
            return Err(CoreError::InvalidObservation);
        }
        self.last_phase_key = phase_key;
        self.pending_actions = actions.clone();
        self.pending_cells = cells.clone();

        let horizon = actions.len().max(1) as u16;
        if !segment_fluents.is_empty() || !segment_actions.is_empty() {
            let encoded = FrameEncoder::encode_segment(
                &mut self.arena,
                &mut self.provenance,
                self.stage,
                horizon,
                &segment_fluents,
                &segment_actions,
            );
            self.problem_clauses.extend(encoded);
        }

        let mut decision_lits = Vec::new();
        for (idx, &aid) in actions.iter().enumerate() {
            let st = crate::types::Stage(self.stage.0.saturating_add(idx as u16));
            let v = self.arena.register(AtomKind::Action(st, aid));
            decision_lits.push(Lit::pos(v));
        }
        for &cid in &cells {
            let v = self.arena.register(AtomKind::Cell(cid));
            decision_lits.push(Lit::pos(v));
        }
        self.provenance.sync_with_arena(&self.arena);

        for &lit in &goal_lits {
            self.provenance.verify_registered_lit(&self.arena, lit)?;
        }
        if !goal_lits.is_empty() {
            self.goal_lits = goal_lits;
        }

        if let PropagateStatus::Conflict(cid) = self.run_bcp()? {
            return self.resolve_conflict_id(cid);
        }

        for lit in decision_lits {
            match self.provenance.eval_lit(lit) {
                Some(true) => {}
                Some(false) => {
                    return self.reject_falsified_candidate(lit);
                }
                None => {
                    let next_lvl = DecisionLevel(self.trail.current_level().0.saturating_add(1));
                    self.trail.set_current_level(next_lvl);
                    let pos = self.trail.len();
                    self.trail.push(TrailEntry {
                        lit,
                        level: next_lvl,
                        implied_level: next_lvl,
                        reason: Reason::Decision,
                    });
                    self.provenance.assign(
                        lit,
                        next_lvl,
                        pos,
                        Reason::Decision,
                        Exactness::Proved,
                    )?;
                    if let PropagateStatus::Conflict(cid) = self.run_bcp()? {
                        return self.resolve_conflict_id(cid);
                    }
                }
            }
        }

        self.mode = Mode::Verify;
        Ok(self.poll_directive())
    }

    fn reject_falsified_candidate(&mut self, lit: Lit) -> Result<Directive, CoreError> {
        self.provenance.verify_registered_lit(&self.arena, lit)?;
        self.retract_to_level(self.committed_level);
        self.mode = Mode::Propose;
        Ok(self.build_rollout_directive())
    }

    fn on_verified(
        &mut self,
        goal_reached: bool,
        committed_lits: Vec<Lit>,
        next_stage: crate::types::Stage,
    ) -> Result<Directive, CoreError> {
        if self.mode != Mode::Verify {
            return Err(CoreError::InvalidObservation);
        }
        for lit in committed_lits {
            self.provenance.verify_registered_lit(&self.arena, lit)?;
            match self.provenance.eval_lit(lit) {
                Some(true) => {}
                Some(false) => {
                    return self.reject_falsified_candidate(lit);
                }
                None => {
                    let next_lvl = DecisionLevel(self.trail.current_level().0.saturating_add(1));
                    self.trail.set_current_level(next_lvl);
                    let pos = self.trail.len();
                    self.trail.push(TrailEntry {
                        lit,
                        level: next_lvl,
                        implied_level: next_lvl,
                        reason: Reason::Assumption,
                    });
                    self.provenance.assign(
                        lit,
                        next_lvl,
                        pos,
                        Reason::Assumption,
                        Exactness::Proved,
                    )?;
                }
            }
        }
        if let PropagateStatus::Conflict(cid) = self.run_bcp()? {
            return self.resolve_conflict_id(cid);
        }

        self.stage = next_stage;
        if !self.config.r_plus_clamping {
            self.retract_to_level(DecisionLevel::ZERO);
            self.committed_level = DecisionLevel::ZERO;
        } else {
            self.committed_level = self.trail.current_level();
        }

        if goal_reached {
            if self.complete_terminal_entailment()? {
                self.mode = Mode::Halt(HaltReason::Solved);
                return Ok(Directive::Done(HaltReason::Solved));
            }
            if matches!(self.mode, Mode::Halt(_)) {
                return Ok(self.poll_directive());
            }
            self.mode = Mode::Propose;
            return Ok(self.build_rollout_directive());
        }

        self.mode = Mode::Propose;
        Ok(self.build_rollout_directive())
    }
}
