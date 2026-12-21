use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use crate::provenance::{AtomKind, PredicateArena, ProvenanceDag};
use crate::types::{ActionId, Clause, FluentId, Lit, Stage, VarId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionSchema {
    pub id: ActionId,
    pub pre: Vec<(FluentId, bool)>,
    pub add: Vec<FluentId>,
    pub del: Vec<FluentId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FluentSpec {
    pub id: FluentId,
    pub persistent: bool,
}

pub struct FrameEncoder;

impl FrameEncoder {
    pub fn encode_segment(
        arena: &mut PredicateArena,
        provenance: &mut ProvenanceDag,
        start_stage: Stage,
        horizon: u16,
        fluents: &[FluentSpec],
        actions: &[ActionSchema],
    ) -> Vec<Clause> {
        if horizon == 0 {
            for f in fluents {
                arena.register(AtomKind::Fluent(start_stage, f.id));
            }
            provenance.sync_with_arena(arena);
            return Vec::new();
        }

        // Eager registration of all stage fluents, actions, and sequential-counter mutexes (I3).
        let mut all_fluent_ids = BTreeSet::new();
        for f in fluents {
            all_fluent_ids.insert(f.id);
        }
        for a in actions {
            for &(fid, _) in &a.pre {
                all_fluent_ids.insert(fid);
            }
            for &fid in &a.add {
                all_fluent_ids.insert(fid);
            }
            for &fid in &a.del {
                all_fluent_ids.insert(fid);
            }
        }

        for t in 0..=horizon {
            let st = Stage(start_stage.0.saturating_add(t));
            for &fid in &all_fluent_ids {
                arena.register(AtomKind::Fluent(st, fid));
            }
        }
        for t in 0..horizon {
            let st = Stage(start_stage.0.saturating_add(t));
            for a in actions {
                arena.register(AtomKind::Action(st, a.id));
            }
            if actions.len() > 4 {
                for k in 0..(actions.len() - 1) {
                    arena.register(AtomKind::AuxMutex(st, k as u16));
                }
            }
        }
        provenance.sync_with_arena(arena);

        let mut clauses = Vec::new();
        for t in 0..horizon {
            let st = Stage(start_stage.0.saturating_add(t));
            let next_st = Stage(start_stage.0.saturating_add(t + 1));

            let mut action_vars: Vec<(usize, VarId)> = Vec::with_capacity(actions.len());
            for (idx, a) in actions.iter().enumerate() {
                if let Some(av) = arena.get(AtomKind::Action(st, a.id)) {
                    action_vars.push((idx, av));
                    Self::emit_action_axioms(arena, st, next_st, av, a, &mut clauses);
                }
            }

            Self::emit_action_mutex(arena, st, &action_vars, &mut clauses);

            // Haas/Schubert explanatory frame clauses: exactly 2 per persistent (stage, fluent).
            for f in fluents.iter().filter(|f| f.persistent) {
                let Some(f_cur) = arena.get(AtomKind::Fluent(st, f.id)) else {
                    continue;
                };
                let Some(f_next) = arena.get(AtomKind::Fluent(next_st, f.id)) else {
                    continue;
                };

                let mut pos_lits = vec![Lit::neg(f_cur), Lit::pos(f_next)];
                let mut del_seen = BTreeSet::new();
                for &(idx, av) in &action_vars {
                    if actions[idx].del.contains(&f.id) && del_seen.insert(av) {
                        pos_lits.push(Lit::pos(av));
                    }
                }
                let pos_lbd = pos_lits.len().min(u16::MAX as usize) as u16;
                clauses.push(Clause::proved(pos_lits, pos_lbd));

                let mut neg_lits = vec![Lit::pos(f_cur), Lit::neg(f_next)];
                let mut add_seen = BTreeSet::new();
                for &(idx, av) in &action_vars {
                    if actions[idx].add.contains(&f.id) && add_seen.insert(av) {
                        neg_lits.push(Lit::pos(av));
                    }
                }
                let neg_lbd = neg_lits.len().min(u16::MAX as usize) as u16;
                clauses.push(Clause::proved(neg_lits, neg_lbd));
            }
        }

        clauses
    }

    fn emit_action_axioms(
        arena: &PredicateArena,
        st: Stage,
        next_st: Stage,
        action_var: VarId,
        schema: &ActionSchema,
        out: &mut Vec<Clause>,
    ) {
        let not_a = Lit::neg(action_var);
        for &(fid, pol) in &schema.pre {
            if let Some(fv) = arena.get(AtomKind::Fluent(st, fid)) {
                out.push(Clause::proved(vec![not_a, Lit::new(fv, pol)], 2));
            }
        }
        for &fid in &schema.add {
            if let Some(fv) = arena.get(AtomKind::Fluent(next_st, fid)) {
                out.push(Clause::proved(vec![not_a, Lit::pos(fv)], 2));
            }
        }
        for &fid in &schema.del {
            if let Some(fv) = arena.get(AtomKind::Fluent(next_st, fid)) {
                out.push(Clause::proved(vec![not_a, Lit::neg(fv)], 2));
            }
        }
    }

    fn emit_action_mutex(
        arena: &PredicateArena,
        st: Stage,
        action_vars: &[(usize, VarId)],
        out: &mut Vec<Clause>,
    ) {
        let mut unique_vars: Vec<VarId> = Vec::new();
        let mut seen = BTreeSet::new();
        for &(_, v) in action_vars {
            if seen.insert(v) {
                unique_vars.push(v);
            }
        }
        let n = unique_vars.len();
        if n <= 1 {
            return;
        }
        if n <= 4 {
            for i in 0..n {
                for j in (i + 1)..n {
                    out.push(Clause::proved(
                        vec![Lit::neg(unique_vars[i]), Lit::neg(unique_vars[j])],
                        2,
                    ));
                }
            }
            return;
        }

        // Sinz sequential-counter at-most-one encoding using eagerly registered AuxMutex vars.
        let mut aux: Vec<VarId> = Vec::with_capacity(n - 1);
        for k in 0..(n - 1) {
            if let Some(sv) = arena.get(AtomKind::AuxMutex(st, k as u16)) {
                aux.push(sv);
            }
        }
        if aux.len() != n - 1 {
            return;
        }

        out.push(Clause::proved(
            vec![Lit::neg(unique_vars[0]), Lit::pos(aux[0])],
            2,
        ));
        for i in 1..(n - 1) {
            out.push(Clause::proved(
                vec![Lit::neg(unique_vars[i]), Lit::pos(aux[i])],
                2,
            ));
            out.push(Clause::proved(
                vec![Lit::neg(aux[i - 1]), Lit::pos(aux[i])],
                2,
            ));
            out.push(Clause::proved(
                vec![Lit::neg(unique_vars[i]), Lit::neg(aux[i - 1])],
                2,
            ));
        }
        out.push(Clause::proved(
            vec![Lit::neg(unique_vars[n - 1]), Lit::neg(aux[n - 2])],
            2,
        ));
    }
}
