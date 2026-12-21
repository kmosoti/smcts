use smcts_core::frame::{ActionSchema, FluentSpec};
use smcts_core::machine::{CoreConfig, Directive, HaltReason, Observation, SmctsCore};
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{ActionId, CellId, Clause, Exactness, FluentId, Lit, Stage};
use varisat::{CnfFormula, ExtendFormula, Lit as VLit, Solver, Var as VVar};

fn to_vlit(lit: Lit) -> VLit {
    VLit::from_var(VVar::from_index(lit.var().index()), lit.is_pos())
}

fn add_clause_to_cnf(cnf: &mut CnfFormula, lits: &[Lit]) {
    let vlits: Vec<VLit> = lits.iter().copied().map(to_vlit).collect();
    cnf.add_clause(&vlits);
}

fn is_sat(clauses: &[Clause], extra_units: &[Lit]) -> bool {
    let mut cnf = CnfFormula::new();
    for c in clauses {
        add_clause_to_cnf(&mut cnf, &c.lits);
    }
    for &u in extra_units {
        add_clause_to_cnf(&mut cnf, &[u]);
    }
    let mut solver = Solver::new();
    solver.add_formula(&cnf);
    solver.solve().expect("varisat solve")
}

fn entails_clause(premises: &[Clause], target: &[Lit]) -> bool {
    let mut cnf = CnfFormula::new();
    for c in premises {
        add_clause_to_cnf(&mut cnf, &c.lits);
    }
    for &lit in target {
        add_clause_to_cnf(&mut cnf, &[lit.negate()]);
    }
    let mut solver = Solver::new();
    solver.add_formula(&cnf);
    !solver.solve().expect("varisat solve")
}

#[test]
fn varisat_verifies_zero_unsound_core_clauses_and_terminal_entailment() {
    let mut core = SmctsCore::new(CoreConfig::a3());
    let fluents = vec![
        FluentSpec {
            id: FluentId(0),
            persistent: true,
        },
        FluentSpec {
            id: FluentId(1),
            persistent: true,
        },
    ];
    let actions = vec![
        ActionSchema {
            id: ActionId(0),
            pre: vec![(FluentId(0), true)],
            add: vec![FluentId(1)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(1),
            pre: vec![(FluentId(0), false)],
            add: vec![FluentId(1)],
            del: vec![],
        },
    ];
    let f0_s0 = core.register_atom(AtomKind::Fluent(Stage(0), FluentId(0)));
    let f1_s1 = core.register_atom(AtomKind::Fluent(Stage(1), FluentId(1)));
    let cell0 = core.register_atom(AtomKind::Cell(CellId(10)));

    core.add_problem_clause(Clause::proved(vec![Lit::pos(f0_s0)], 1))
        .expect("add init");
    core.set_goal(vec![Lit::pos(f1_s1)]).expect("set goal");

    let d1 = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(1)],
            cells: vec![CellId(10)],
            segment_fluents: fluents,
            segment_actions: actions,
            goal_lits: vec![Lit::pos(f1_s1)],
            phase_key: PhaseKey::new(1, 2, 3),
        })
        .expect("step 1");
    assert!(matches!(d1, Directive::RequestRollout { .. }));

    let d2 = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![CellId(10)],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(1, 2, 3),
        })
        .expect("step 2");
    assert!(matches!(d2, Directive::RequestVerify { .. }));

    let d3 = core
        .step(Observation::Refuted {
            conflict_lits: vec![Lit::neg(cell0)],
            cell_id: Some(CellId(10)),
            exactness: Exactness::Proved,
            spurious_candidate: true,
        })
        .expect("step 3");
    assert!(matches!(d3, Directive::RequestRefine { .. }));

    let d4 = core
        .step(Observation::RefinedCells {
            parent_cell: CellId(10),
            child_cells: vec![CellId(11), CellId(12)],
            resolved: true,
            refutation_lits: Some(vec![Lit::neg(cell0)]),
            exactness: Exactness::Proved,
        })
        .expect("step 4");
    assert!(matches!(d4, Directive::RequestRollout { .. }));

    let d5 = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![CellId(11)],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(1, 2, 3),
        })
        .expect("step 5");
    assert!(matches!(d5, Directive::RequestVerify { .. }));

    let d6 = core
        .step(Observation::BudgetTimeout {
            budget: 64,
            blocking_lits: vec![],
            cell_id: Some(CellId(11)),
        })
        .expect("step 6");
    assert!(matches!(d6, Directive::RequestRollout { .. }));

    core.escalate_budget(128);

    let d7 = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![CellId(12)],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(1, 2, 3),
        })
        .expect("step 7");
    assert!(matches!(d7, Directive::RequestVerify { .. }));

    let d8 = core
        .step(Observation::Verified {
            goal_reached: true,
            committed_lits: vec![Lit::pos(f1_s1)],
            next_stage: Stage(1),
        })
        .expect("step 8");
    assert_eq!(d8, Directive::Done(HaltReason::Solved));
    assert!(core.check_terminal_entailment());

    let mut ground = core.problem_clauses().to_vec();
    ground.push(Clause::proved(vec![Lit::neg(cell0)], 1));
    for c in core.neg_core().clauses() {
        assert_eq!(c.exactness, Exactness::Proved);
        assert!(c.lbd <= 2);
        assert!(entails_clause(&ground, &c.lits));
    }
    let trail_lits: Vec<Lit> = core.trail().entries().iter().map(|e| e.lit).collect();
    assert!(is_sat(&ground, &trail_lits));
}

#[test]
fn budget_root_conflict_does_not_claim_unsat_proved() {
    let mut core = SmctsCore::new(CoreConfig::a3());
    let a0 = core.register_atom(AtomKind::Action(Stage(0), ActionId(0)));
    let _ = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(9, 9, 9),
        })
        .expect("propose");
    let _ = core
        .step(Observation::Refuted {
            conflict_lits: vec![Lit::neg(a0)],
            cell_id: None,
            exactness: Exactness::Budget(64),
            spurious_candidate: false,
        })
        .expect("refute 1");
    assert!(core.neg_core().is_empty());

    core.add_problem_clause(Clause::proved(vec![Lit::pos(a0)], 1))
        .expect("add unit");
    let dir = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(9, 9, 9),
        })
        .expect("propose 2");
    assert_eq!(dir, Directive::Done(HaltReason::BudgetExhausted));
    assert!(core.neg_core().is_empty());
}

#[test]
fn proved_root_conflict_halts_unsat_proved_and_matches_varisat() {
    let mut core = SmctsCore::new(CoreConfig::a3());
    let a0 = core.register_atom(AtomKind::Action(Stage(0), ActionId(0)));
    let _ = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(4, 5, 6),
        })
        .expect("propose");
    let _ = core
        .step(Observation::Refuted {
            conflict_lits: vec![Lit::neg(a0)],
            cell_id: None,
            exactness: Exactness::Proved,
            spurious_candidate: false,
        })
        .expect("refute");
    assert_eq!(core.neg_core().len(), 1);
    core.add_problem_clause(Clause::proved(vec![Lit::pos(a0)], 1))
        .expect("add unit");
    let dir = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(4, 5, 6),
        })
        .expect("propose 2");
    assert_eq!(dir, Directive::Done(HaltReason::UnsatProved));
    let mut combined = core.problem_clauses().to_vec();
    combined.extend(core.neg_core().clauses().iter().cloned());
    assert!(!is_sat(&combined, &[]));
}
