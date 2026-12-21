use smcts_core::frame::{ActionSchema, FluentSpec, FrameEncoder};
use smcts_core::provenance::{AtomKind, PredicateArena, ProvenanceDag};
use smcts_core::types::{ActionId, Clause, FluentId, Lit, Stage};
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

fn naive_strips_encode(
    arena: &PredicateArena,
    start_stage: Stage,
    horizon: u16,
    fluents: &[FluentSpec],
    actions: &[ActionSchema],
) -> Vec<Clause> {
    let mut out = Vec::new();
    for t in 0..horizon {
        let st = Stage(start_stage.0 + t);
        let next_st = Stage(start_stage.0 + t + 1);
        let a_vars: Vec<_> = actions
            .iter()
            .map(|a| arena.get(AtomKind::Action(st, a.id)).expect("action reg"))
            .collect();

        for (i, a) in actions.iter().enumerate() {
            let av = a_vars[i];
            for &(fid, pol) in &a.pre {
                let fv = arena.get(AtomKind::Fluent(st, fid)).expect("fluent reg");
                out.push(Clause::proved(vec![Lit::neg(av), Lit::new(fv, pol)], 2));
            }
            for &fid in &a.add {
                let fv = arena
                    .get(AtomKind::Fluent(next_st, fid))
                    .expect("fluent reg");
                out.push(Clause::proved(vec![Lit::neg(av), Lit::pos(fv)], 2));
            }
            for &fid in &a.del {
                let fv = arena
                    .get(AtomKind::Fluent(next_st, fid))
                    .expect("fluent reg");
                out.push(Clause::proved(vec![Lit::neg(av), Lit::neg(fv)], 2));
            }
        }
        for i in 0..a_vars.len() {
            for j in (i + 1)..a_vars.len() {
                out.push(Clause::proved(
                    vec![Lit::neg(a_vars[i]), Lit::neg(a_vars[j])],
                    2,
                ));
            }
        }
        for f in fluents.iter().filter(|f| f.persistent) {
            let fc = arena.get(AtomKind::Fluent(st, f.id)).expect("f cur");
            let fnx = arena.get(AtomKind::Fluent(next_st, f.id)).expect("f next");
            for (i, a) in actions.iter().enumerate() {
                let av = a_vars[i];
                if !a.del.contains(&f.id) {
                    out.push(Clause::proved(
                        vec![Lit::neg(av), Lit::neg(fc), Lit::pos(fnx)],
                        3,
                    ));
                }
                if !a.add.contains(&f.id) {
                    out.push(Clause::proved(
                        vec![Lit::neg(av), Lit::pos(fc), Lit::neg(fnx)],
                        3,
                    ));
                }
            }
            let mut idle_pos = vec![Lit::neg(fc), Lit::pos(fnx)];
            let mut idle_neg = vec![Lit::pos(fc), Lit::neg(fnx)];
            for &av in &a_vars {
                idle_pos.push(Lit::pos(av));
                idle_neg.push(Lit::pos(av));
            }
            out.push(Clause::proved(idle_pos, 3));
            out.push(Clause::proved(idle_neg, 3));
        }
    }
    out
}

#[test]
fn haas_schubert_frame_equivalence_with_naive_oracle() {
    let fluents: Vec<FluentSpec> = (0..5)
        .map(|i| FluentSpec {
            id: FluentId(i),
            persistent: true,
        })
        .collect();
    let actions = vec![
        ActionSchema {
            id: ActionId(0),
            pre: vec![(FluentId(0), true)],
            add: vec![FluentId(1)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(1),
            pre: vec![(FluentId(1), true)],
            add: vec![FluentId(2)],
            del: vec![FluentId(0)],
        },
        ActionSchema {
            id: ActionId(2),
            pre: vec![(FluentId(2), true)],
            add: vec![FluentId(3)],
            del: vec![],
        },
        ActionSchema {
            id: ActionId(3),
            pre: vec![(FluentId(3), true)],
            add: vec![FluentId(4)],
            del: vec![FluentId(2)],
        },
        ActionSchema {
            id: ActionId(4),
            pre: vec![],
            add: vec![],
            del: vec![FluentId(4)],
        },
    ];

    let mut arena = PredicateArena::new();
    let mut prov = ProvenanceDag::new();
    let horizon = 3;
    let hs =
        FrameEncoder::encode_segment(&mut arena, &mut prov, Stage(0), horizon, &fluents, &actions);
    let naive = naive_strips_encode(&arena, Stage(0), horizon, &fluents, &actions);

    assert!(hs.len() < naive.len());
    for nc in &naive {
        assert!(entails_clause(&hs, &nc.lits));
    }

    for init_mask in 0..8u8 {
        let mut init_units = Vec::new();
        for f in 0..5u16 {
            let fv = arena
                .get(AtomKind::Fluent(Stage(0), FluentId(f)))
                .expect("f0");
            init_units.push(Lit::new(fv, ((init_mask >> (f % 3)) & 1) == 1));
        }
        for a0 in 0..5u16 {
            for a1 in 0..5u16 {
                let mut trace = init_units.clone();
                for (st_idx, aid) in [(0u16, a0), (1u16, a1)] {
                    for k in 0..5u16 {
                        let av = arena
                            .get(AtomKind::Action(Stage(st_idx), ActionId(k)))
                            .expect("act");
                        trace.push(Lit::new(av, k == aid));
                    }
                }
                assert_eq!(is_sat(&hs, &trace), is_sat(&naive, &trace));
            }
        }
    }
}
