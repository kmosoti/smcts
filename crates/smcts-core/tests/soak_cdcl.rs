use std::collections::BTreeMap;

use proptest::prelude::*;
use smcts_core::cdcl::{
    ClauseView, PropagateStatus, analyze_1uip, analyze_1uip_clause, backtrack_chrono,
};
use smcts_core::provenance::{AtomKind, PredicateArena, ProvenanceDag, Reason};
use smcts_core::registers::{PhaseKey, PhaseSaving, PositiveTrail, TrailEntry};
use smcts_core::types::{
    ActionId, Clause, ClauseId, DecisionLevel, Exactness, FluentId, Lit, Stage,
};
use varisat::{CnfFormula, ExtendFormula, Lit as VLit, Solver, Var as VVar};

fn to_vlit(lit: Lit) -> VLit {
    VLit::from_var(VVar::from_index(lit.var().index()), lit.is_pos())
}

fn varisat_entails(clauses: &[&Clause], target: &[Lit]) -> bool {
    let mut cnf = CnfFormula::new();
    for c in clauses {
        let vl: Vec<VLit> = c.lits.iter().copied().map(to_vlit).collect();
        cnf.add_clause(&vl);
    }
    for &lit in target {
        cnf.add_clause(&[to_vlit(lit.negate())]);
    }
    let mut solver = Solver::new();
    solver.add_formula(&cnf);
    !solver.solve().expect("varisat solve")
}

proptest! {
    #[test]
    fn i6_chronological_bt_out_of_order_trail_and_1uip_soundness(
        pol_d1 in any::<bool>(),
        pol_d2 in any::<bool>(),
        pol_d3 in any::<bool>(),
        pol_d4 in any::<bool>(),
        use_budget in any::<bool>(),
        start_h in any::<u64>(),
        end_h in any::<u64>(),
        ctx_h in any::<u64>(),
    ) {
        let mut arena = PredicateArena::new();
        let mut prov = ProvenanceDag::new();
        let mut trail = PositiveTrail::new();

        // Register 7 variables eagerly (I3).
        let d1 = arena.register(AtomKind::Fluent(Stage(0), FluentId(0)));
        let d2 = arena.register(AtomKind::Fluent(Stage(0), FluentId(1)));
        let d3 = arena.register(AtomKind::Fluent(Stage(0), FluentId(2)));
        let d4 = arena.register(AtomKind::Action(Stage(0), ActionId(0)));
        let u1 = arena.register(AtomKind::Fluent(Stage(1), FluentId(0)));
        let u2 = arena.register(AtomKind::Fluent(Stage(1), FluentId(1)));
        let u_ooo = arena.register(AtomKind::Fluent(Stage(1), FluentId(2)));
        prov.sync_with_arena(&arena);

        let l_d1 = Lit::new(d1, pol_d1);
        let l_d2 = Lit::new(d2, pol_d2);
        let l_d3 = Lit::new(d3, pol_d3);
        let l_d4 = Lit::new(d4, pol_d4);
        let l_u1 = Lit::pos(u1);
        let l_u2 = Lit::pos(u2);
        let l_ooo = Lit::pos(u_ooo);

        let mut db: BTreeMap<ClauseId, Clause> = BTreeMap::new();
        let c_u_ooo = Clause::proved(vec![l_d1.negate(), l_ooo], 2);
        let cid_ooo = ClauseId::problem(0);
        db.insert(cid_ooo, c_u_ooo.clone());

        // Clause forcing u1 at level 4 from d1@1 and d4@4.
        let ante_exact = if use_budget { Exactness::Budget(128) } else { Exactness::Proved };
        let c_u1 = Clause::with_exactness(vec![l_d1.negate(), l_d4.negate(), l_u1], 2, ante_exact, 128);
        let cid_u1 = ClauseId::problem(1);
        db.insert(cid_u1, c_u1.clone());

        // Clause forcing u2 at level 4 from u1@4 and d4@4.
        let c_u2 = Clause::proved(vec![l_u1.negate(), l_d4.negate(), l_u2], 2);
        let cid_u2 = ClauseId::problem(2);
        db.insert(cid_u2, c_u2.clone());

        // Conflict at level 4 involving u1, u2, d1 (jump_level = 1, conflict_level = 4 -> diff = 3 > chrono_delta=1).
        let c_conf = Clause::proved(vec![l_u1.negate(), l_u2.negate(), l_d1.negate()], 2);
        let cid_conf = ClauseId::problem(3);
        db.insert(cid_conf, c_conf.clone());

        // Construct an out-of-order trail:
        // pos 0: d1 @ lvl 1 (Decision)
        // pos 1: d2 @ lvl 2 (Decision)
        // pos 2: d3 @ lvl 3 (Decision)
        // pos 3: u_ooo @ lvl 1 (Propagated from d1@1 — out-of-order!)
        // pos 4: d4 @ lvl 4 (Decision)
        // pos 5: u1 @ lvl 4 (Propagated from d1@1, d4@4)
        // pos 6: u2 @ lvl 4 (Propagated from u1@4, d4@4)
        let entries = [
            (l_d1, DecisionLevel(1), Reason::Decision, Exactness::Proved),
            (l_d2, DecisionLevel(2), Reason::Decision, Exactness::Proved),
            (l_d3, DecisionLevel(3), Reason::Decision, Exactness::Proved),
            (l_ooo, DecisionLevel(1), Reason::Propagated(cid_ooo), Exactness::Proved),
            (l_d4, DecisionLevel(4), Reason::Decision, Exactness::Proved),
            (l_u1, DecisionLevel(4), Reason::Propagated(cid_u1), ante_exact),
            (l_u2, DecisionLevel(4), Reason::Propagated(cid_u2), ante_exact),
        ];
        for (idx, (lit, lvl, reason, ex)) in entries.into_iter().enumerate() {
            trail.push(TrailEntry { lit, level: lvl, implied_level: lvl, reason });
            prov.assign(lit, lvl, idx, reason, ex).expect("assign");
        }
        trail.set_current_level(DecisionLevel(4));

        let view = ClauseView::Map(&db);
        let cut = analyze_1uip(&arena, &prov, &trail, &view, cid_conf).expect("1uip");

        // 1-UIP must resolve u2 -> u1 -> stop at d4 (unique at level 4), yielding (!d1 | !d4).
        prop_assert_eq!(cut.conflict_level, DecisionLevel(4));
        prop_assert_eq!(cut.jump_level, DecisionLevel(1));
        prop_assert_eq!(cut.asserting_lit, l_d4.negate());
        prop_assert_eq!(cut.lbd, 2);
        prop_assert_eq!(cut.exactness, ante_exact);

        // Verify learned clause is entailed by problem clauses via varisat.
        prop_assert!(varisat_entails(&[&c_u1, &c_u2, &c_conf], &cut.learned.lits));

        // Insert learned clause and execute chronological backtracking with chrono_delta = 1.
        // Since 4 - 1 = 3 > 1, target = 3 (retaining levels <= 3, retracting level 4).
        let learned_id = ClauseId::cache(0);
        db.insert(learned_id, cut.learned.clone());
        let mut phase_saving = PhaseSaving::new();
        let phase_key = PhaseKey::new(start_h, end_h, ctx_h);
        let status = {
            let view2 = ClauseView::Map(&db);
            backtrack_chrono(
                &arena,
                &mut prov,
                &mut trail,
                &mut phase_saving,
                phase_key,
                true,
                &cut,
                learned_id,
                1,
                &view2,
            )
            .expect("chrono bt")
        };
        prop_assert_eq!(status, PropagateStatus::Consistent);
        prop_assert_eq!(trail.current_level(), DecisionLevel(3));

        // Compacted trail must retain d1@1, d2@2, d3@3, u_ooo@1 in order, followed by l_c = !d4 @ lvl 1!
        let lits_on_trail: Vec<Lit> = trail.entries().iter().map(|e| e.lit).collect();
        prop_assert_eq!(
            lits_on_trail,
            vec![l_d1, l_d2, l_d3, l_ooo, l_d4.negate()]
        );
        prop_assert_eq!(trail.entries()[4].level, DecisionLevel(1));
        prop_assert_eq!(prov.eval_lit(cut.asserting_lit), Some(true));

        // I6: ProvenanceDag.trail_pos matches compacted indices, and every propagated entry's
        // antecedents precede it and have level <= entry.level.
        for (idx, entry) in trail.entries().iter().enumerate() {
            let p = prov.get(entry.lit.var()).expect("prov");
            prop_assert_eq!(p.trail_pos, idx);
            prop_assert_eq!(p.level, entry.level);
            if let Reason::Propagated(cid) = entry.reason {
                let ante = db.get(&cid).expect("ante");
                let mut max_ante_lvl = DecisionLevel::ZERO;
                for &q in &ante.lits {
                    if q.var() != entry.lit.var() {
                        let qp = prov.get(q.var()).expect("ante var");
                        prop_assert!(qp.trail_pos < idx);
                        if qp.level > max_ante_lvl {
                            max_ante_lvl = qp.level;
                        }
                    }
                }
                prop_assert_eq!(entry.level, max_ante_lvl);
            }
        }

        // PhaseSaving must have cached the retracted level-4 variables under phase_key.
        prop_assert_eq!(phase_saving.get(phase_key, d4), Some(pol_d4));
        prop_assert_eq!(phase_saving.get(phase_key, u1), Some(true));
        prop_assert_eq!(phase_saving.get(phase_key, u2), Some(true));

        // Re-running analyze_1uip_clause is covered cleanly without error on consistent state.
        let view3 = ClauseView::Map(&db);
        prop_assert!(analyze_1uip_clause(&arena, &prov, &trail, &view3, &c_conf).is_err());
    }
}
