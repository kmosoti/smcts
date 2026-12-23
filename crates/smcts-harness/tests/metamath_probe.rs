//! Oracles for the Metamath baselines and probe.

use smcts_harness::metamath::export::{export, extract};
use smcts_harness::metamath::probe::{Split, World, split_of};
use smcts_harness::metamath::search::{Arm, Ending};
use smcts_harness::metamath::summary::{mcnemar_exact, summarize};
use smcts_verifier::metamath::kernel::verify;
use smcts_verifier::metamath::{Database, StmtKind};

const FIXTURE: &str = include_str!("../../../verification/metamath/propositional.mm");

fn world() -> World {
    World::new(FIXTURE).expect("fixture loads")
}

/// Uses train tasks only, so running the tests never spends dev or sealed tasks.
#[test]
fn probe_is_deterministic_and_every_claimed_proof_verifies() {
    let w = world();
    let tasks: Vec<_> = w.tasks(Split::Train).into_iter().step_by(80).collect();
    let one = w.probe(Split::Train, &tasks, &Arm::ALL, 64, 1);
    let four = w.probe(Split::Train, &tasks, &Arm::ALL, 64, 4);
    assert_eq!(one, four);
    assert_eq!(one.len(), tasks.len() * Arm::ALL.len());
    for r in &one {
        assert_eq!(r.ending == Ending::Solved, r.kernel_accepted, "{}", r.label);
        assert!(r.counters.calls <= 64);
        assert_eq!(r.counters.calls, r.counters.from_live + r.counters.wasted);
        if matches!(r.arm, Arm::SizeRefute | Arm::FreqRefute) {
            assert_eq!(r.counters.wasted, 0, "pruning arm explored a refuted state");
        }
    }
    let s = summarize(&one, 64);
    assert_eq!(s.rejected_by_kernel, 0);
    assert!(s.arms["FREQ_REFUTE"].solved > 0);

    // Found proofs survive a round trip through ordinary Metamath text.
    let text = export(&w.db, FIXTURE, &one).expect("exports");
    let db = Database::parse(&text).expect("export parses");
    let added = db.statements.len() - w.db.statements.len();
    assert!(added >= s.arms.values().map(|a| a.solved).sum::<usize>());
    for i in w.db.statements.len()..db.statements.len() {
        if db.statements[i].kind == StmtKind::Theorem {
            assert_eq!(verify(&db, i), Ok(()), "{}", db.statements[i].label);
        }
    }
}

#[test]
fn splits_are_disjoint_and_sized_as_specified() {
    let w = world();
    let sizes = [Split::Train, Split::Dev, Split::Sealed].map(|s| w.tasks(s).len());
    let total: usize = sizes.iter().sum();
    assert!(sizes[1] > total / 7 && sizes[1] < total / 4, "{sizes:?}");
    assert!(sizes[2] > total / 15 && sizes[2] < total / 7, "{sizes:?}");
    for t in w.tasks(Split::Dev) {
        let label = &w.db.statements[t.stmt].label;
        assert_eq!(split_of(label), Split::Dev);
        assert!(!label.contains("ALT") && !label.ends_with("OLD"), "{label}");
    }
}

#[test]
fn mcnemar_matches_known_values() {
    assert!((mcnemar_exact(0, 0) - 1.0).abs() < 1e-12);
    assert!((mcnemar_exact(5, 5) - 1.0).abs() < 1e-12);
    assert!((mcnemar_exact(5, 0) - 0.0625).abs() < 1e-12);
    assert!((mcnemar_exact(7, 26) - 1.319e-3).abs() < 1e-6);
    assert!((mcnemar_exact(26, 7) - mcnemar_exact(7, 26)).abs() < 1e-15);
}

#[test]
fn extract_stops_before_the_label_and_drops_its_scope() {
    let src =
        "$c a $. $( note $) x $a a $. ${ ${ h $e a $. y $a a $. $} $} ${ k $e a $. z $a a $. $}";
    let out = extract(src, "z", "abc").expect("label present");
    let db = Database::parse(&out).expect("extract parses");
    assert!(db.find("y").is_some() && db.find("k").is_none() && db.find("z").is_none());
    assert!(extract(src, "missing", "abc").is_err());
}

/// The dial removes theorems but never axioms, and proofs found under it still verify.
#[test]
fn lemma_cap_keeps_axioms_and_only_early_theorems() {
    let full = world();
    let capped = World::with_lemma_cap(FIXTURE, Some(20)).expect("fixture loads");
    let count = |w: &World, kind| {
        let of_kind = |l: &&_| w.db.statements[lemma_stmt(l)].kind == kind;
        w.lib.lemmas.iter().filter(of_kind).count()
    };
    assert_eq!(count(&capped, StmtKind::Theorem), 20);
    assert_eq!(
        count(&capped, StmtKind::Axiom),
        count(&full, StmtKind::Axiom)
    );
    let tasks: Vec<_> = capped.tasks(Split::Train).into_iter().step_by(90).collect();
    let recs = capped.probe(Split::Train, &tasks, &[Arm::SizeRefute], 32, 2);
    assert!(
        recs.iter()
            .all(|r| (r.ending == Ending::Solved) == r.kernel_accepted)
    );
}

fn lemma_stmt(l: &smcts_verifier::metamath::goal::Lemma) -> usize {
    l.stmt
}
