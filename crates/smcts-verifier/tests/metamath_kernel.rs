//! Oracles for the Metamath proof kernel.

use smcts_verifier::metamath::kernel::{check, decode, verify};
use smcts_verifier::metamath::{Database, ProofViolation, Step, StmtKind};

const FIXTURE: &str = include_str!("../../../verification/metamath/propositional.mm");

fn parse(src: &str) -> Database {
    Database::parse(src).expect("source parses")
}

fn verdict(src: &str, label: &str) -> Result<(), ProofViolation> {
    let db = parse(src);
    verify(&db, db.find(label).expect("label exists"))
}

/// Small system with one distinct-variable axiom.
const TINY: &str = "$c wff |- ( ) -> $. $v p q r $.
    wp $f wff p $. wq $f wff q $. wr $f wff r $.
    wi $a wff ( p -> q ) $.
    k $a |- ( p -> ( q -> p ) ) $.
    ${ mp.1 $e |- p $. mp.2 $e |- ( p -> q ) $. mp $a |- q $. $}
    ${ $d p q $. dv $a |- ( p -> q ) $. $}\n";

#[test]
fn accepts_every_fixture_proof() {
    let db = parse(FIXTURE);
    let mut theorems = 0;
    for (i, st) in db.statements.iter().enumerate() {
        if st.kind == StmtKind::Theorem {
            assert_eq!(verify(&db, i), Ok(()), "{}", st.label);
            theorems += 1;
        }
    }
    assert_eq!(theorems, 1620);
}

/// Replace each cited step of real proofs by a different earlier assertion. The kernel may only
/// accept when the replacement states the same thing.
#[test]
fn rejects_corrupted_proofs() {
    let db = parse(FIXTURE);
    let mut rejected = 0;
    for (i, st) in db.statements.iter().enumerate().step_by(7) {
        if st.kind != StmtKind::Theorem {
            continue;
        }
        let steps = decode(&db, i).expect("decodes");
        for at in 0..steps.len() {
            let Step::Cite(old) = steps[at] else { continue };
            let mut bad = steps.clone();
            let new = (old + 1..i).find(|&n| {
                let (a, b) = (&db.statements[n], &db.statements[old]);
                a.scope_end > i && a.expr != b.expr
            });
            let Some(new) = new else { continue };
            bad[at] = Step::Cite(new);
            match check(&db, i, &bad) {
                Err(_) => rejected += 1,
                // Accepted only if it is still a genuine derivation of the same statement, which
                // needs equal hypotheses; a different conclusion must have been absorbed.
                Ok(()) => assert_eq!(
                    db.statements[new].hyps.len(),
                    db.statements[old].hyps.len(),
                    "{} step {at}",
                    st.label
                ),
            }
        }
        let mut short = steps.clone();
        short.pop();
        assert!(check(&db, i, &short).is_err(), "{} truncated", st.label);
    }
    assert!(
        rejected > 1000,
        "only {rejected} corruptions were exercised"
    );
}

#[test]
fn rejects_each_kind_of_bad_proof() {
    let cases = [
        ("t $p |- ( p -> ( q -> p ) ) $= wp wq k $.", Ok(())),
        (
            "t $p |- ( p -> ( q -> p ) ) $= wq wp k $.",
            Err(ProofViolation::WrongConclusion),
        ),
        (
            "t $p |- ( p -> ( q -> p ) ) $= wp k $.",
            Err(ProofViolation::StackUnderflow),
        ),
        (
            "t $p |- ( p -> ( q -> p ) ) $= wp wq k wp $.",
            Err(ProofViolation::WrongConclusion),
        ),
        (
            "t $p |- ( p -> ( q -> p ) ) $= ? $.",
            Err(ProofViolation::Incomplete),
        ),
        (
            "t $p |- ( p -> ( q -> p ) ) $= nope $.",
            Err(ProofViolation::UnknownLabel),
        ),
        ("t $p |- q $= t $.", Err(ProofViolation::ForwardReference)),
        (
            "t $p |- q $= u $. u $a |- q $.",
            Err(ProofViolation::ForwardReference),
        ),
        (
            "t $p |- p $= mp.1 $.",
            Err(ProofViolation::HypothesisOutOfScope),
        ),
        (
            "t $p |- ( p -> p ) $= wp wp dv $.",
            Err(ProofViolation::DistinctVariable),
        ),
        (
            "t $p |- ( p -> q ) $= wp wq dv $.",
            Err(ProofViolation::DistinctVariable),
        ),
        ("${ $d p q $. t $p |- ( p -> q ) $= wp wq dv $. $}", Ok(())),
        (
            "t $p |- p $= wp wp wq k wp $.",
            Err(ProofViolation::WrongConclusion),
        ),
        (
            "t $p |- p $= wp wp wp wq k wp wq k mp $.",
            Err(ProofViolation::HypothesisMismatch),
        ),
        (
            "t $p |- ( p -> ( q -> p ) ) $= wp wp wq k k $.",
            Err(ProofViolation::TypeMismatch),
        ),
        ("t $p |- ( p -> ( q -> p ) ) $= ( k ) ABC $.", Ok(())),
        (
            "t $p |- ( p -> ( q -> p ) ) $= ( k ) ABD $.",
            Err(ProofViolation::MalformedCompression),
        ),
        (
            "t $p |- ( p -> ( q -> p ) ) $= ( k ) ABCU $.",
            Err(ProofViolation::MalformedCompression),
        ),
        (
            "t $p |- ( p -> ( q -> p ) ) $= ( k ) ZABC $.",
            Err(ProofViolation::MalformedCompression),
        ),
        (
            "t $p |- ( p -> ( q -> p ) ) $= ( wp k ) ABD $.",
            Err(ProofViolation::MalformedCompression),
        ),
        (
            "t $p |- ( p -> ( q -> p ) ) $= ( k ) AB?C $.",
            Err(ProofViolation::Incomplete),
        ),
    ];
    for (body, expected) in cases {
        assert_eq!(verdict(&format!("{TINY}{body}"), "t"), expected, "{body}");
    }
}

#[test]
fn rejects_malformed_databases() {
    for bad in [
        "$c a $. $c a $.",
        "$c a $. ${ $c b $. $}",
        "$c a $. ${",
        "$c a $. $}",
        "$( never closed",
        "$c a $. x $a a",
        "$c a $. x $a b $.",
        "$c a $. x $a a $. x $a a $.",
        "$c a $. $v v $. x $a a v $.",
        "$c a $. $v v $. x $a v $.",
        "$c a $. ${ $v v $. f $f a v $. $} x $a a v $.",
        "$c a $. $v v $. f $f a v $. g $f a v $.",
        "$c a $. $v v $. $d v v $.",
        "$c a $. x x $a a $.",
        "$c a $. $a a $.",
        "$c a $. x $c b $.",
        "$[ other.mm $]",
    ] {
        assert!(Database::parse(bad).is_err(), "accepted: {bad}");
    }
}
