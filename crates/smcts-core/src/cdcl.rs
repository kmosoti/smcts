use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

pub use crate::bcp::{ClauseView, PropagateStatus, propagate_bcp};
use crate::provenance::{PredicateArena, ProvenanceDag, Reason};
use crate::registers::{PhaseKey, PhaseSaving, PositiveTrail, TrailEntry};
use crate::types::{Clause, ClauseId, CoreError, DecisionLevel, Exactness, Lit, VarId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LearnedCut {
    pub learned: Clause,
    pub asserting_lit: Lit,
    pub conflict_level: DecisionLevel,
    pub jump_level: DecisionLevel,
    pub lbd: u16,
    pub exactness: Exactness,
}

/// 1-UIP conflict analysis (I3: takes `&PredicateArena` and `&ProvenanceDag` immutably).
pub fn analyze_1uip(
    arena: &PredicateArena,
    provenance: &ProvenanceDag,
    trail: &PositiveTrail,
    clauses: &ClauseView<'_>,
    conflict_id: ClauseId,
) -> Result<LearnedCut, CoreError> {
    let conflict = clauses
        .get(conflict_id)
        .ok_or(CoreError::MissingAntecedent(conflict_id))?;
    analyze_1uip_clause(arena, provenance, trail, clauses, conflict)
}

/// 1-UIP conflict analysis over an explicit falsified conflict clause (I3 immutable signature).
pub fn analyze_1uip_clause(
    arena: &PredicateArena,
    provenance: &ProvenanceDag,
    _trail: &PositiveTrail,
    clauses: &ClauseView<'_>,
    conflict: &Clause,
) -> Result<LearnedCut, CoreError> {
    if conflict.lits.is_empty() {
        return Err(CoreError::EmptyClause);
    }

    let mut conflict_level = DecisionLevel::ZERO;
    for &lit in &conflict.lits {
        provenance.verify_registered_lit(arena, lit)?;
        if provenance.eval_lit(lit) != Some(false) {
            return Err(CoreError::NoConflictLiteralAtLevel);
        }
        let prov = provenance
            .get(lit.var())
            .ok_or(CoreError::UnregisteredVar(lit.var()))?;
        if prov.level > conflict_level {
            conflict_level = prov.level;
        }
    }

    if conflict_level == DecisionLevel::ZERO {
        return Err(CoreError::ConflictAtRoot);
    }

    let mut exactness = conflict.exactness;
    let mut birth_budget = conflict.birth_budget;
    let mut seen: BTreeSet<VarId> = BTreeSet::new();
    let mut at_conflict_level: BTreeSet<(usize, Lit)> = BTreeSet::new();
    let mut learned_other: Vec<Lit> = Vec::new();

    for &lit in &conflict.lits {
        let prov = provenance
            .get(lit.var())
            .ok_or(CoreError::UnregisteredVar(lit.var()))?;
        exactness = exactness.meet(prov.exactness);
        if let Exactness::Budget(b) = prov.exactness {
            birth_budget = birth_budget.max(b);
        }
        if !seen.insert(lit.var()) {
            continue;
        }
        if prov.level == conflict_level {
            at_conflict_level.insert((prov.trail_pos, lit));
        } else if prov.level.0 > 0 || !matches!(prov.reason, Reason::Propagated(_)) {
            learned_other.push(lit);
        }
    }

    while at_conflict_level.len() > 1 {
        let Some((_pos, p_lit)) = at_conflict_level.pop_last() else {
            return Err(CoreError::NoConflictLiteralAtLevel);
        };
        let prov = provenance
            .get(p_lit.var())
            .ok_or(CoreError::UnregisteredVar(p_lit.var()))?;
        let Reason::Propagated(ante_id) = prov.reason else {
            return Err(CoreError::NoConflictLiteralAtLevel);
        };
        let ante = clauses
            .get(ante_id)
            .ok_or(CoreError::MissingAntecedent(ante_id))?;
        exactness = exactness.meet(ante.exactness);
        if let Exactness::Budget(b) = ante.exactness {
            birth_budget = birth_budget.max(b);
        }

        for &q in &ante.lits {
            if q.var() == p_lit.var() {
                continue;
            }
            provenance.verify_registered_lit(arena, q)?;
            let q_prov = provenance
                .get(q.var())
                .ok_or(CoreError::UnregisteredVar(q.var()))?;
            exactness = exactness.meet(q_prov.exactness);
            if let Exactness::Budget(b) = q_prov.exactness {
                birth_budget = birth_budget.max(b);
            }
            if !seen.insert(q.var()) {
                continue;
            }
            if q_prov.level == conflict_level {
                at_conflict_level.insert((q_prov.trail_pos, q));
            } else if q_prov.level.0 > 0 || !matches!(q_prov.reason, Reason::Propagated(_)) {
                learned_other.push(q);
            }
        }
    }

    let Some((_pos, asserting_lit)) = at_conflict_level.pop_last() else {
        return Err(CoreError::NoConflictLiteralAtLevel);
    };

    let mut jump_level = DecisionLevel::ZERO;
    let mut distinct_levels = BTreeSet::new();
    distinct_levels.insert(conflict_level);
    for &lit in &learned_other {
        if let Some(prov) = provenance.get(lit.var()) {
            distinct_levels.insert(prov.level);
            if prov.level > jump_level {
                jump_level = prov.level;
            }
        }
    }
    let lbd = distinct_levels.len().max(1).min(u16::MAX as usize) as u16;

    let mut lits = vec![asserting_lit];
    lits.extend(learned_other);
    let learned = Clause::with_exactness(lits, lbd, exactness, birth_budget);

    Ok(LearnedCut {
        learned,
        asserting_lit,
        conflict_level,
        jump_level,
        lbd,
        exactness,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn backtrack_chrono(
    arena: &PredicateArena,
    provenance: &mut ProvenanceDag,
    trail: &mut PositiveTrail,
    phase_saving: &mut PhaseSaving,
    phase_key: PhaseKey,
    save_phases: bool,
    cut: &LearnedCut,
    learned_clause_id: ClauseId,
    chrono_delta: u32,
    clauses: &ClauseView<'_>,
) -> Result<PropagateStatus, CoreError> {
    let diff = cut.conflict_level.0.saturating_sub(cut.jump_level.0);
    let target = if diff > chrono_delta {
        DecisionLevel(cut.conflict_level.0.saturating_sub(1))
    } else {
        cut.jump_level
    };

    trail.compact_to_level(target, |retracted| {
        if save_phases {
            phase_saving.save(phase_key, retracted.lit.var(), retracted.lit.is_pos());
        }
        provenance.unassign(retracted.lit.var());
    });

    for (idx, entry) in trail.entries().iter().enumerate() {
        provenance.set_trail_pos(entry.lit.var(), idx)?;
    }

    provenance.verify_registered_lit(arena, cut.asserting_lit)?;
    let pos = trail.len();
    let reason = Reason::Propagated(learned_clause_id);
    trail.push(TrailEntry {
        lit: cut.asserting_lit,
        level: cut.jump_level,
        implied_level: cut.jump_level,
        reason,
    });
    provenance.assign(
        cut.asserting_lit,
        cut.jump_level,
        pos,
        reason,
        cut.exactness,
    )?;

    propagate_bcp(arena, provenance, trail, clauses)
}
