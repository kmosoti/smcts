//! Oracles for the truth-table refuter and the goal transition system.

use proptest::prelude::*;
use smcts_verifier::metamath::semantics::{confirms, judge};
use smcts_verifier::metamath::{Action, Database, Library, State, StmtKind, Task, Term, Verdict};
use std::sync::OnceLock;

const FIXTURE: &str = include_str!("../../../verification/metamath/propositional.mm");

struct World {
    db: Database,
    lib: Library,
    tasks: Vec<Task>,
}

fn world() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| {
        let db = Database::parse(FIXTURE).expect("fixture parses");
        let lib = Library::from_db(&db).expect("propositional fragment");
        let tasks = (0..db.statements.len())
            .filter(|&i| db.statements[i].kind == StmtKind::Theorem)
            .filter_map(|i| lib.task(&db, i))
            .collect();
        World { db, lib, tasks }
    })
}

fn wff(src: &str) -> Term {
    let w = world();
    let expr: Vec<_> = std::iter::once("|-")
        .chain(src.split_whitespace())
        .map(|t| w.db.symbol(t).expect("known symbol"))
        .collect();
    w.lib.grammar.parse_assertion(&expr).expect("wff parses")
}

/// Every library assertion, definitions included, must hold under the hard-coded truth tables.
#[test]
fn truth_tables_agree_with_the_library() {
    let w = world();
    assert!(w.tasks.len() > 1500);
    for t in &w.tasks {
        let v = judge(&w.lib.grammar, &t.hyps, std::slice::from_ref(&t.goal));
        assert_eq!(v, Verdict::Live, "{}", w.db.statements[t.stmt].label);
    }
    let axioms = w
        .lib
        .lemmas
        .iter()
        .filter(|l| w.db.statements[l.stmt].kind == StmtKind::Axiom);
    for l in axioms {
        let as_vars = |t: &Term| match t {
            Term::Meta(m) => Some(Term::Var(l.vars[*m as usize])),
            _ => None,
        };
        let hyps: Vec<Term> = l.hyps.iter().map(|h| h.map(&as_vars)).collect();
        let v = judge(&w.lib.grammar, &hyps, &[l.goal.map(&as_vars)]);
        assert_eq!(v, Verdict::Live, "{}", w.db.statements[l.stmt].label);
    }
}

#[test]
fn known_formulas_get_the_right_verdict() {
    let g = &world().lib.grammar;
    let refuted = |hyps: &[&str], goal: &str| {
        let hyps: Vec<Term> = hyps.iter().map(|h| wff(h)).collect();
        match judge(g, &hyps, &[wff(goal)]) {
            Verdict::Refuted(cm) => {
                assert!(confirms(g, &hyps, &[wff(goal)], &cm), "{goal}");
                true
            }
            Verdict::Live => false,
            Verdict::Unknown => panic!("small formula must be decided"),
        }
    };
    assert!(refuted(&[], "( ph -> ps )"));
    assert!(refuted(&[], "F."));
    assert!(refuted(&["( ph -> ps )"], "( ps -> ph )"));
    assert!(refuted(&[], "( ( ph \\/ ps ) -> ( ph /\\ ps ) )"));
    assert!(!refuted(&[], "( ( ( ph -> ps ) -> ph ) -> ph )"));
    assert!(!refuted(&["ph", "( ph -> ps )"], "ps"));
    assert!(!refuted(&["F."], "ph"));
    assert!(!refuted(&[], "( ph \\/ -. ph )"));
}

/// Goals share metavariables, so they must be judged together, not one at a time.
#[test]
fn metavariables_are_judged_jointly() {
    let g = &world().lib.grammar;
    let not = |t: Term| {
        let Term::App(op, _) = wff("-. ph") else {
            unreachable!()
        };
        Term::App(op, vec![t])
    };
    let m = Term::Meta(0);
    assert_eq!(judge(g, &[], std::slice::from_ref(&m)), Verdict::Live);
    assert_eq!(judge(g, &[], &[not(m.clone())]), Verdict::Live);
    let both = [m.clone(), not(m)];
    let Verdict::Refuted(cm) = judge(g, &[], &both) else {
        panic!("contradictory goals must be refuted");
    };
    assert!(confirms(g, &[], &both, &cm));
}

fn var_or_deeper() -> impl Strategy<Value = Term> {
    let vars = world().lib.grammar.wff_vars();
    let leaf = prop_oneof![
        (0..3usize).prop_map(move |i| Term::Var(vars[i].0)),
        (0..2u32).prop_map(Term::Meta),
    ];
    let ops: Vec<(u16, usize)> = ["-. ph", "( ph -> ps )", "( ph <-> ps )", "( ph /\\ ps )"]
        .into_iter()
        .map(|s| match wff(s) {
            Term::App(op, args) => (op, args.len()),
            _ => unreachable!(),
        })
        .collect();
    leaf.prop_recursive(4, 24, 2, move |inner| {
        (
            prop::sample::select(ops.clone()),
            prop::collection::vec(inner, 2),
        )
            .prop_map(|((op, n), mut args)| {
                args.truncate(n);
                Term::App(op, args)
            })
    })
}

proptest! {
    /// Block evaluation and one-row-at-a-time evaluation must agree in both directions.
    #[test]
    fn verdict_matches_row_by_row_check(goals in prop::collection::vec(var_or_deeper(), 1..3)) {
        let g = &world().lib.grammar;
        match judge(g, &[], &goals) {
            Verdict::Refuted(cm) => prop_assert!(confirms(g, &[], &goals, &cm)),
            Verdict::Live => {
                for row in 0..8u32 {
                    let vars = g.wff_vars().iter().take(3).enumerate();
                    let assignment = vars.map(|(i, v)| (v.0, (row >> i) & 1 == 1)).collect();
                    let cm = smcts_verifier::metamath::Countermodel { assignment };
                    prop_assert!(!confirms(g, &[], &goals, &cm));
                }
            }
            Verdict::Unknown => prop_assert!(false, "small state must be decided"),
        }
    }

    /// Pruning is only safe if nothing below a refuted state can be completed.
    #[test]
    fn refuted_states_never_recover(task in 0usize..1600, picks in prop::collection::vec(any::<u32>(), 1..8)) {
        let w = world();
        let task = &w.tasks[task % w.tasks.len()];
        let mut state = State::initial(task);
        let mut dead = false;
        for pick in picks {
            let options = state.legal(&w.lib, task);
            if options.is_empty() {
                break;
            }
            state = options[pick as usize % options.len()].1.state.clone();
            match judge(&w.lib.grammar, &task.hyps, &state.goals) {
                Verdict::Refuted(cm) => {
                    prop_assert!(confirms(&w.lib.grammar, &task.hyps, &state.goals, &cm));
                    dead = true;
                }
                Verdict::Live => prop_assert!(!dead, "a refuted state became live again"),
                Verdict::Unknown => {}
            }
            if state.is_solved() {
                break;
            }
        }
    }
}

#[test]
fn later_theorems_are_not_usable() {
    let w = world();
    for task in &w.tasks {
        assert!(
            w.lib.lemmas[..task.usable]
                .iter()
                .all(|l| l.stmt < task.stmt)
        );
        let next = Action::Lemma(task.usable as u32);
        assert!(State::initial(task).apply(&w.lib, task, next).is_none());
    }
}
