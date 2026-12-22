use smcts_core::machine::{CoreConfig, Directive, HaltReason, Mode, Observation, SmctsCore};
use smcts_core::provenance::AtomKind;
use smcts_core::registers::PhaseKey;
use smcts_core::types::{ActionId, CellId, Clause, Exactness, FluentId, Lit, Stage};
use varisat::{CnfFormula, ExtendFormula, Lit as VLit, Solver, Var as VVar};

#[test]
fn cegar_tracks_per_cell_depth_and_ignores_empty_refinements() {
    let mut cfg = CoreConfig::a3();
    cfg.cegar_d_max = 2;
    let mut core = SmctsCore::new(cfg);

    let c_a = CellId(1);
    let c_b = CellId(2);
    let c_a1 = CellId(10);
    let c_a2 = CellId(11);
    let c_b1 = CellId(20);
    let c_b2 = CellId(21);
    let c_a11 = CellId(100);
    let c_a12 = CellId(101);
    let va = core.register_atom(AtomKind::Cell(c_a));
    let vb = core.register_atom(AtomKind::Cell(c_b));

    // Empty RefinedCells (ConcreteRefutation) must NOT increment cegar_splits.
    let _ = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![c_a],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(1, 0, 0),
        })
        .expect("propose a0");
    let d_ref = core
        .step(Observation::Refuted {
            conflict_lits: vec![Lit::neg(va)],
            cell_id: Some(c_a),
            exactness: Exactness::Proved,
            spurious_candidate: true,
        })
        .expect("request refine");
    assert!(matches!(d_ref, Directive::RequestRefine { .. }));
    let _ = core
        .step(Observation::RefinedCells {
            parent_cell: c_a,
            child_cells: vec![],
            resolved: true,
            refutation_lits: None,
            exactness: Exactness::Proved,
        })
        .expect("empty refine");
    assert_eq!(core.stats().cegar_splits, 0);
    assert_eq!(core.cell_depth(c_a), 0);

    // Split c_a -> (c_a1, c_a2), then c_a1 -> (c_a11, c_a12): depth 0 -> 1 -> 2.
    for (parent, children, lit_v) in [
        (c_a, vec![c_a1, c_a2], va),
        (c_b, vec![c_b1, c_b2], vb),
        (
            c_a1,
            vec![c_a11, c_a12],
            core.register_atom(AtomKind::Cell(c_a1)),
        ),
    ] {
        let _ = core
            .step(Observation::CandidateProposed {
                actions: vec![],
                cells: vec![parent],
                segment_fluents: vec![],
                segment_actions: vec![],
                goal_lits: vec![],
                phase_key: PhaseKey::new(parent.0 as u64, 0, 0),
            })
            .expect("propose parent");
        let dr = core
            .step(Observation::Refuted {
                conflict_lits: vec![Lit::neg(lit_v)],
                cell_id: Some(parent),
                exactness: Exactness::Proved,
                spurious_candidate: true,
            })
            .expect("refute parent");
        assert!(
            matches!(dr, Directive::RequestRefine { .. }),
            "expected RequestRefine for cell {parent:?} at depth {}",
            core.cell_depth(parent)
        );
        let _ = core
            .step(Observation::RefinedCells {
                parent_cell: parent,
                child_cells: children,
                resolved: true,
                refutation_lits: None,
                exactness: Exactness::Proved,
            })
            .expect("apply split");
    }
    assert_eq!(core.stats().cegar_splits, 3);
    assert_eq!(core.cell_depth(c_a1), 1);
    assert_eq!(core.cell_depth(c_b1), 1);
    assert_eq!(core.cell_depth(c_a11), 2);

    // c_a11 is at depth == cegar_d_max (2) so further refinement is blocked.
    let va11 = core.register_atom(AtomKind::Cell(c_a11));
    let _ = core
        .step(Observation::CandidateProposed {
            actions: vec![],
            cells: vec![c_a11],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![],
            phase_key: PhaseKey::new(9, 0, 0),
        })
        .expect("propose a11");
    let dr_cap = core
        .step(Observation::Refuted {
            conflict_lits: vec![Lit::neg(va11)],
            cell_id: Some(c_a11),
            exactness: Exactness::Proved,
            spurious_candidate: true,
        })
        .expect("cap refute");
    assert!(!matches!(dr_cap, Directive::RequestRefine { .. }));
}

#[test]
fn complete_terminal_entailment_backtracks_without_false_unsat() {
    let mut core = SmctsCore::new(CoreConfig::a3());
    let a0 = core.register_atom(AtomKind::Action(Stage(0), ActionId(0)));
    let g = core.register_atom(AtomKind::Fluent(Stage(1), FluentId(0)));
    let x = core.register_atom(AtomKind::Cell(CellId(10)));
    let y = core.register_atom(AtomKind::Cell(CellId(11)));
    let z = core.register_atom(AtomKind::Cell(CellId(12)));

    // Only x is contradictory (x -> !z & z); y is completely satisfiable.
    core.add_problem_clause(Clause::proved(vec![Lit::neg(x), Lit::neg(z)], 2))
        .expect("c1");
    core.add_problem_clause(Clause::proved(vec![Lit::neg(x), Lit::pos(z)], 2))
        .expect("c2");
    core.set_goal(vec![Lit::pos(g)]).expect("goal");

    let _ = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![Lit::pos(g)],
            phase_key: PhaseKey::new(1, 2, 3),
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
    let _ = a0;

    let _ = core
        .step(Observation::CandidateProposed {
            actions: vec![ActionId(0)],
            cells: vec![],
            segment_fluents: vec![],
            segment_actions: vec![],
            goal_lits: vec![Lit::pos(g)],
            phase_key: PhaseKey::new(1, 2, 3),
        })
        .expect("propose 2");
    let d_done = core
        .step(Observation::Verified {
            goal_reached: true,
            committed_lits: vec![Lit::pos(g)],
            next_stage: Stage(1),
        })
        .expect("must backtrack to y and solve");
    assert_eq!(d_done, Directive::Done(HaltReason::Solved));
    assert_eq!(core.mode(), Mode::Halt(HaltReason::Solved));
    assert_eq!(core.provenance().eval_lit(Lit::pos(y)), Some(true));
}

#[test]
fn cdcl_core_matches_varisat_across_80_distinct_seeded_formulas() {
    let mut rng = 0x51A0_2026_1222_0001u64;
    let mut next_u = || -> u64 {
        rng = rng.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    };
    let mut total_core_clauses = 0usize;
    let mut unsat_halted = 0usize;
    for fid in 0..80u64 {
        let mut core = SmctsCore::new(CoreConfig::a3());
        let acts: Vec<_> = (0..6u16)
            .map(|i| core.register_atom(AtomKind::Action(Stage(0), ActionId(i))))
            .collect();
        let mut cnf = CnfFormula::new();
        let n_clauses = 8 + (next_u() % 10) as usize;
        for _ in 0..n_clauses {
            let mut lits = Vec::new();
            for _ in 0..3 {
                let v = acts[(next_u() as usize) % acts.len()];
                lits.push(Lit::new(v, next_u() & 1 == 0));
            }
            let vl: Vec<VLit> = lits
                .iter()
                .map(|l| VLit::from_var(VVar::from_index(l.var().index()), l.is_pos()))
                .collect();
            cnf.add_clause(&vl);
            let _ = core.add_problem_clause(Clause::proved(lits, 2));
        }
        // Drive the CDCL core with decisions & proved conflict cuts so neg_core is exercised.
        let mut step_a = 0usize;
        for _ in 0..16 {
            if matches!(core.mode(), Mode::Halt(_)) {
                break;
            }
            match core.poll_directive() {
                Directive::RequestRollout { .. } => {
                    let aid = ActionId((step_a % acts.len()) as u16);
                    step_a += 1;
                    let _ = core.step(Observation::CandidateProposed {
                        actions: vec![aid],
                        cells: vec![],
                        segment_fluents: vec![],
                        segment_actions: vec![],
                        goal_lits: vec![],
                        phase_key: PhaseKey::new(fid, step_a as u64, 0),
                    });
                }
                Directive::RequestVerify { .. } => {
                    let pick = (next_u() as usize) % acts.len();
                    let lits = vec![Lit::neg(acts[pick])];
                    let vl: Vec<VLit> = lits
                        .iter()
                        .map(|l| VLit::from_var(VVar::from_index(l.var().index()), l.is_pos()))
                        .collect();
                    cnf.add_clause(&vl);
                    let _ = core.step(Observation::Refuted {
                        conflict_lits: lits,
                        cell_id: None,
                        exactness: Exactness::Proved,
                        spurious_candidate: false,
                    });
                }
                Directive::RequestRefine { cell_id, .. } => {
                    let _ = core.step(Observation::RefinedCells {
                        parent_cell: cell_id,
                        child_cells: vec![],
                        resolved: true,
                        refutation_lits: None,
                        exactness: Exactness::Proved,
                    });
                }
                Directive::Done(_) => break,
            }
        }
        total_core_clauses += core.neg_core().clauses().len();
        let mut solver = Solver::new();
        solver.add_formula(&cnf);
        let sat = solver.solve().expect("varisat");
        if matches!(core.mode(), Mode::Halt(HaltReason::UnsatProved)) {
            unsat_halted += 1;
            assert!(!sat, "core claimed UnsatProved on SAT formula {fid}");
        }
        // Every proved core clause must be entailed by `cnf`, whether SAT or UNSAT.
        for c in core.neg_core().clauses() {
            let mut chk = Solver::new();
            chk.add_formula(&cnf);
            for &l in &c.lits {
                let nl = l.negate();
                chk.add_clause(&[VLit::from_var(
                    VVar::from_index(nl.var().index()),
                    nl.is_pos(),
                )]);
            }
            assert!(
                !chk.solve().expect("entailment"),
                "unsound core clause on formula {fid}: {c:?}"
            );
        }
    }
    assert!(
        total_core_clauses > 0 && unsat_halted > 0,
        "test must exercise learned core clauses ({total_core_clauses}) and UNSAT proofs ({unsat_halted})"
    );
}
