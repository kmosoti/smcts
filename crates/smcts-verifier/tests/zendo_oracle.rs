use proptest::prelude::*;
use smcts_verifier::{
    FeatureAtom, HypothesisVerdict, Koan, Piece, ZColor, ZOrientation, ZShape, ZSize, ZendoConfig,
    ZendoEnv, ZendoRule, ZendoRuleFamily, ZendoViolation,
};

fn sample_piece(color: ZColor, size: ZSize, shape: ZShape, grounded: bool) -> Piece {
    Piece {
        color,
        size,
        shape,
        orientation: ZOrientation::Upright,
        grounded,
    }
}

#[test]
fn all_four_rule_families_generate_deterministically() {
    let families = [
        ZendoRuleFamily::SingleFeature,
        ZendoRuleFamily::Conjunctive,
        ZendoRuleFamily::RelationalCount,
        ZendoRuleFamily::ParityAndColor,
    ];
    for family in families {
        for seed in 0..8_u64 {
            let cfg = ZendoConfig {
                seed,
                family,
                max_steps: 64,
                hide_counterexamples: false,
            };
            let env_a = ZendoEnv::new(cfg);
            let env_b = ZendoEnv::new(cfg);
            assert_eq!(env_a.ground_truth(), env_b.ground_truth());
            assert_eq!(env_a.snapshot(), env_b.snapshot());
            assert!(!env_a.snapshot().history.is_empty());
            assert!(env_a.snapshot().history[0].follows_rule);
        }
    }
}

#[test]
fn distinct_rules_yield_minimal_distinguishing_counterexample() {
    let rules = ZendoRule::all_rules();
    assert!(rules.len() >= 24);
    for (i, &r1) in rules.iter().enumerate() {
        for &r2 in rules.iter().skip(i + 1) {
            let ce = ZendoRule::minimal_counterexample(r1, r2)
                .expect("distinct Zendo rules must have a distinguishing koan");
            assert!(ce.is_valid());
            assert_ne!(r1.matches(&ce), r2.matches(&ce));
        }
    }
}

#[test]
fn hypothesis_submission_emits_counterexamples_and_history_witnesses() {
    let cfg = ZendoConfig {
        seed: 42,
        family: ZendoRuleFamily::Conjunctive,
        max_steps: 32,
        hide_counterexamples: false,
    };
    let mut env = ZendoEnv::new(cfg);
    let truth = env.ground_truth();

    // Pick a wrong hypothesis from a different rule.
    let wrong = ZendoRule::all_rules()
        .into_iter()
        .find(|&r| r != truth)
        .expect("at least one wrong rule exists");

    let verdict = env.submit_hypothesis(wrong);
    match verdict {
        HypothesisVerdict::Refuted {
            counterexample,
            expected,
            predicted,
            violations,
        } => {
            assert!(counterexample.is_valid());
            assert_ne!(expected, predicted);
            assert_eq!(truth.matches(&counterexample), expected);
            assert_eq!(wrong.matches(&counterexample), predicted);
            assert!(!violations.is_empty());
        }
        HypothesisVerdict::Accepted => panic!("wrong hypothesis must be refuted"),
    }

    // Re-submitting the same wrong hypothesis now contradicts recorded history.
    let check = env.verify_segment(Some(wrong), &[]);
    assert!(!check.ok);
    assert!(
        check
            .violations
            .iter()
            .any(|v| matches!(v, ZendoViolation::ContradictsHistory { .. })),
        "re-submitted hypothesis must cite violating history subset"
    );

    // Submitting truth succeeds.
    assert_eq!(env.submit_hypothesis(truth), HypothesisVerdict::Accepted);
    assert!(env.snapshot().solved);
}

#[test]
fn koan_validation_rejects_empty_or_oversized_koans() {
    let cfg = ZendoConfig {
        seed: 1,
        family: ZendoRuleFamily::SingleFeature,
        max_steps: 16,
        hide_counterexamples: false,
    };
    let mut env = ZendoEnv::new(cfg);
    let empty = Koan { pieces: Vec::new() };
    assert!(!empty.is_valid());
    assert_eq!(
        env.test_koan(empty),
        Err(ZendoViolation::InvalidKoanLength { len: 0 })
    );

    let p = sample_piece(ZColor::Red, ZSize::Small, ZShape::Pyramid, true);
    let five = Koan {
        pieces: vec![p, p, p, p, p],
    };
    assert_eq!(
        env.test_koan(five),
        Err(ZendoViolation::InvalidKoanLength { len: 5 })
    );
}

#[test]
fn verify_segment_checks_candidate_koans_and_hypothesis() {
    let cfg = ZendoConfig {
        seed: 5,
        family: ZendoRuleFamily::ParityAndColor,
        max_steps: 32,
        hide_counterexamples: false,
    };
    let env = ZendoEnv::new(cfg);
    let truth = env.ground_truth();
    let p_red = sample_piece(ZColor::Red, ZSize::Large, ZShape::Block, true);
    let koan = Koan {
        pieces: vec![p_red],
    };
    let ok_check = env.verify_segment(Some(truth), std::slice::from_ref(&koan));
    assert!(ok_check.ok);
    assert!(ok_check.violations.is_empty());

    let wrong = ZendoRule::SingleFeature(FeatureAtom::Color(ZColor::Yellow));
    let wrong_check = env.verify_segment(Some(wrong), &[koan]);
    if truth != wrong {
        assert!(!wrong_check.ok);
        assert!(!wrong_check.violations.is_empty());
    }
}

proptest! {
    #[test]
    fn zendo_initial_koan_always_consistent_with_truth(
        seed in any::<u64>(),
        fam_idx in 0..4usize,
    ) {
        let family = [
            ZendoRuleFamily::SingleFeature,
            ZendoRuleFamily::Conjunctive,
            ZendoRuleFamily::RelationalCount,
            ZendoRuleFamily::ParityAndColor,
        ][fam_idx];
        let env = ZendoEnv::new(ZendoConfig {
            seed,
            family,
            max_steps: 64,
            hide_counterexamples: false,
        });
        let snap = env.snapshot();
        prop_assert!(!snap.history.is_empty());
        prop_assert!(env.ground_truth().matches(&snap.history[0].koan));
        prop_assert!(snap.consistent_rule_count >= 1);
    }
}
