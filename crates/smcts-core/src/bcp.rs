use alloc::collections::BTreeMap;

use crate::provenance::{PredicateArena, ProvenanceDag, Reason};
use crate::registers::{NegativeCache, NegativeCore, PositiveTrail, TrailEntry};
use crate::types::{Clause, ClauseId, CoreError, DecisionLevel, Lit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropagateStatus {
    Consistent,
    Conflict(ClauseId),
}

pub enum ClauseView<'a> {
    Combined {
        problem: &'a [Clause],
        core: &'a NegativeCore,
        cache: &'a NegativeCache,
    },
    Map(&'a BTreeMap<ClauseId, Clause>),
    Slice(&'a [Clause]),
}

impl<'a> ClauseView<'a> {
    #[must_use]
    pub fn get(&self, id: ClauseId) -> Option<&'a Clause> {
        match self {
            Self::Combined {
                problem,
                core,
                cache,
            } => match id.tier_tag() {
                ClauseId::PROBLEM_TAG => problem.get(id.raw_index()),
                ClauseId::CORE_TAG => core.get(id),
                ClauseId::CACHE_TAG => cache.get(id),
                _ => None,
            },
            Self::Map(map) => map.get(&id),
            Self::Slice(slice) => slice.get(id.raw_index()),
        }
    }

    pub fn for_each<F>(&self, mut f: F)
    where
        F: FnMut(ClauseId, &'a Clause),
    {
        match self {
            Self::Combined {
                problem,
                core,
                cache,
            } => {
                for (i, c) in problem.iter().enumerate() {
                    f(ClauseId::problem(i as u32), c);
                }
                for (i, c) in core.clauses().iter().enumerate() {
                    f(ClauseId::core(i as u32), c);
                }
                for (id, c) in cache.iter() {
                    f(id, c);
                }
            }
            Self::Map(map) => {
                for (&id, c) in map.iter() {
                    f(id, c);
                }
            }
            Self::Slice(slice) => {
                for (i, c) in slice.iter().enumerate() {
                    f(ClauseId::problem(i as u32), c);
                }
            }
        }
    }
}

pub fn propagate_bcp(
    arena: &PredicateArena,
    provenance: &mut ProvenanceDag,
    trail: &mut PositiveTrail,
    clauses: &ClauseView<'_>,
) -> Result<PropagateStatus, CoreError> {
    loop {
        let mut pushed_any = false;
        let mut conflict_id: Option<ClauseId> = None;
        let mut err: Option<CoreError> = None;

        clauses.for_each(|cid, clause| {
            if conflict_id.is_some() || err.is_some() {
                return;
            }
            let mut any_true = false;
            let mut unassigned: Option<Lit> = None;
            let mut unassigned_count = 0usize;
            let mut max_lvl = DecisionLevel::ZERO;
            let mut exact = clause.exactness;

            for &lit in &clause.lits {
                match provenance.eval_lit(lit) {
                    Some(true) => {
                        any_true = true;
                        break;
                    }
                    Some(false) => {
                        if let Some(p) = provenance.get(lit.var()) {
                            if p.level > max_lvl {
                                max_lvl = p.level;
                            }
                            exact = exact.meet(p.exactness);
                        }
                    }
                    None => {
                        unassigned_count += 1;
                        if unassigned_count == 1 {
                            unassigned = Some(lit);
                        } else {
                            // Two+ unassigned literals: neither conflict nor unit.
                            break;
                        }
                    }
                }
            }

            if any_true {
                return;
            }
            if unassigned_count == 0 {
                conflict_id = Some(cid);
            } else if unassigned_count == 1
                && let Some(u) = unassigned
            {
                if let Err(e) = provenance.verify_registered_lit(arena, u) {
                    err = Some(e);
                    return;
                }
                let pos = trail.len();
                let reason = Reason::Propagated(cid);
                trail.push(TrailEntry {
                    lit: u,
                    level: max_lvl,
                    implied_level: max_lvl,
                    reason,
                });
                if let Err(e) = provenance.assign(u, max_lvl, pos, reason, exact) {
                    err = Some(e);
                    return;
                }
                pushed_any = true;
            }
        });

        if let Some(e) = err {
            return Err(e);
        }
        if let Some(cid) = conflict_id {
            return Ok(PropagateStatus::Conflict(cid));
        }
        if !pushed_any {
            return Ok(PropagateStatus::Consistent);
        }
    }
}
