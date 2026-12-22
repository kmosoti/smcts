use smcts_core::machine::{CoreConfig, Directive, HaltReason, Mode, Observation, SmctsCore};
use smcts_core::provenance::AtomKind;
use smcts_core::registers::{NegativeCache, PhaseKey};
use smcts_core::types::{ActionId, CellId, Clause, Exactness, FluentId, Lit, Stage, VarId};

#[test]
fn regression_neg_cache_does_not_evict_learned_antecedent_before_trail_use() {
    let mut cfg = CoreConfig::a3();
    cfg.initial_forget_interval = 1;
    let mut core = SmctsCore::new(cfg);

    let a0 = core.register_atom(AtomKind::Action(Stage(0), ActionId(0)));
    let c0 = core.register_atom(AtomKind::Cell(CellId(0)));

    let d1 = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![CellId(0)],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(1, 1, 1),
        })
        .expect("propose 1");
    assert!(matches!(d1, Directive::RequestVerify { .. }));

    // Budget(64) refutation routes learned clause (!c0 | !a0) into NegativeCache while
    // stats.conflicts == 1 >= next_forget_at == 1. learned_id must remain locked for trail use.
    let d2 = core
        .step(Observation::Refuted {
            conflict_lits: vec![Lit::neg(a0), Lit::neg(c0)],
            cell_id: None,
            exactness: Exactness::Budget(64),
            spurious_candidate: false,
        })
        .expect("refute 1");
    assert!(matches!(d2, Directive::RequestRollout { .. }));
    assert_eq!(core.provenance().eval_lit(Lit::neg(c0)), Some(true));

    // Re-propose ActionId(0) (already clamped true at level 1) and trigger conflict on [c0, !a0]
    // so 1-UIP must resolve through !c0's antecedent in NegativeCache.
    let d3 = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(1, 1, 1),
        })
        .expect("propose 2");
    assert!(matches!(d3, Directive::RequestVerify { .. }));

    let d4 = core
        .step(Observation::Refuted {
            conflict_lits: vec![Lit::pos(c0), Lit::neg(a0)],
            cell_id: None,
            exactness: Exactness::Proved,
            spurious_candidate: false,
        })
        .expect("refute 2 must not fail with MissingAntecedent");
    assert!(matches!(d4, Directive::RequestRollout { .. }));
    assert_eq!(core.provenance().eval_lit(Lit::neg(a0)), Some(true));
}

#[test]
fn regression_on_verified_preserves_halt_from_complete_terminal_entailment() {
    let mut core = SmctsCore::new(CoreConfig::a3());
    let a0 = core.register_atom(AtomKind::Action(Stage(0), ActionId(0)));
    let g = core.register_atom(AtomKind::Fluent(Stage(1), FluentId(0)));
    let x = core.register_atom(AtomKind::Cell(CellId(10)));
    let y = core.register_atom(AtomKind::Cell(CellId(11)));
    let z = core.register_atom(AtomKind::Cell(CellId(12)));
    let w = core.register_atom(AtomKind::Cell(CellId(13)));

    // x -> (!z & z) and y -> (!w & w), while neg_core will contain (x | y).
    core.add_problem_clause(Clause::proved(vec![Lit::neg(x), Lit::neg(z)], 2))
        .expect("c1");
    core.add_problem_clause(Clause::proved(vec![Lit::neg(x), Lit::pos(z)], 2))
        .expect("c2");
    core.add_problem_clause(Clause::proved(vec![Lit::neg(y), Lit::neg(w)], 2))
        .expect("c3");
    core.add_problem_clause(Clause::proved(vec![Lit::neg(y), Lit::pos(w)], 2))
        .expect("c4");
    core.set_goal(vec![Lit::pos(g)]).expect("goal");

    // Admit (x | y) into NegativeCore with x and y unassigned.
    let _ = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![Lit::pos(g)],
            phase_key: PhaseKey::new(2, 2, 2),
        })
        .expect("propose 1");
    let _ = core
        .step(Observation::Refuted {
            conflict_lits: vec![Lit::pos(x), Lit::pos(y)],
            cell_id: None,
            exactness: Exactness::Proved,
            spurious_candidate: false,
        })
        .expect("refute external");
    assert_eq!(core.neg_core().len(), 1);

    // Propose a0 again and claim goal_reached: complete_terminal_entailment tries x -> root UNSAT.
    let d_ver = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![Lit::pos(g)],
            phase_key: PhaseKey::new(2, 2, 2),
        })
        .expect("propose 2");
    assert!(matches!(d_ver, Directive::RequestVerify { .. }));
    let _ = a0;

    let d_halt = core
        .step(Observation::Verified {
            goal_reached: true,
            committed_lits: vec![Lit::pos(g)],
            next_stage: Stage(1),
        })
        .expect("verified triggers root unsat in terminal completion");
    assert_eq!(core.mode(), Mode::Halt(HaltReason::UnsatProved));
    assert_eq!(d_halt, Directive::Done(HaltReason::UnsatProved));
}

#[test]
fn regression_assumption_and_decision_conflict_never_fails_1uip() {
    let mut core = SmctsCore::new(CoreConfig::a3());
    let a0 = core.register_atom(AtomKind::Action(Stage(0), ActionId(0)));
    let a1 = core.register_atom(AtomKind::Action(Stage(1), ActionId(1)));
    let f0 = core.register_atom(AtomKind::Fluent(Stage(1), FluentId(0)));
    let f1 = core.register_atom(AtomKind::Fluent(Stage(1), FluentId(1)));

    let _ = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(3, 3, 3),
        })
        .expect("propose 1");

    // Commit two Assumption literals after Decision a0.
    let _ = core
        .step(Observation::Verified {
            goal_reached: false,
            committed_lits: vec![Lit::pos(f0), Lit::pos(f1)],
            next_stage: Stage(1),
        })
        .expect("verify 1");

    let _ = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(1)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(3, 3, 3),
        })
        .expect("propose 2");

    // Conflict involving Decision a0 and Assumptions f0, f1 must resolve cleanly via 1-UIP.
    let d_res = core
        .step(Observation::Refuted {
            conflict_lits: vec![Lit::neg(a0), Lit::neg(f0), Lit::neg(f1)],
            cell_id: None,
            exactness: Exactness::Proved,
            spurious_candidate: false,
        })
        .expect("1-UIP must not fail with NoConflictLiteralAtLevel");
    assert!(matches!(d_res, Directive::RequestRollout { .. }));
    let _ = a1;
}

#[test]
fn regression_neg_cache_zero_capacity_refuses_unbounded_growth() {
    let mut cache = NegativeCache::new(0, 16);
    let clause = Clause::with_exactness(vec![Lit::pos(VarId(0))], 1, Exactness::Budget(64), 64);
    assert!(cache.push(clause).is_err());
    assert!(cache.is_empty());
}
