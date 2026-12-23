use smcts_core::RMinusMode;
use smcts_harness::config::{TaskKind, ZendoMaskMode};
use smcts_harness::features_zendo::encode_zendo_history;
use smcts_harness::harvest::TrajectoryRecord;
use smcts_harness::harvest_env::harvest_zendo_episode;
use smcts_harness::neural_backend::NeuralRunOptions;
use smcts_harness::neural_eval::{NeuralBackend, NeuralPerfCounters, run_neural_episode};
use smcts_harness::neural_schedule::resolve_arm;
use smcts_harness::zendo_policy::{ZendoMove, build_zendo_mask};
use smcts_jepa::{ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, OBS_INPUT_DIM};
use smcts_verifier::{ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily};
use std::collections::BTreeSet;

#[test]
fn zendo_harvest_replays_identically_through_eval_policy_and_has_no_oracle_leak() {
    let all_rules = ZendoRule::all_rules();
    let families = [
        ZendoRuleFamily::SingleFeature,
        ZendoRuleFamily::Conjunctive,
        ZendoRuleFamily::RelationalCount,
        ZendoRuleFamily::ParityAndColor,
    ];
    let mut recs: Vec<TrajectoryRecord> = Vec::new();
    let mut ep_id = 0u64;
    for (fi, &family) in families.iter().enumerate() {
        for seed in 0..8u64 {
            let s = 42_000 + (fi as u64) * 100 + seed;
            let start_idx = recs.len();
            harvest_zendo_episode(family, s, ep_id, 24, &mut recs);
            ep_id += 1;

            let mut env = ZendoEnv::new(ZendoConfig::hidden_ce(s, family, 24));
            for r in &recs[start_idx..] {
                assert_eq!(r.obs_features, encode_zendo_history(&env.snapshot()));
                let mv = ZendoMove::from_move_id(r.action);
                let mut vc = 0usize;
                let (_aids, ok, _solved, _) = smcts_harness::zendo_policy::select_zendo_step(
                    &mut env,
                    &all_rules,
                    &[],
                    &[r.action],
                    false,
                    false,
                    &mut vc,
                );
                assert_eq!(vc, 1);
                assert_eq!(ok, r.feasible, "move replay mismatch for {mv:?} seed={s}");
                assert_eq!(r.next_obs_features, encode_zendo_history(&env.snapshot()));
            }
        }
    }
    assert!(recs.len() >= 32);
}

#[test]
fn oracle_free_history_features_ignore_unobserved_rule_identity() {
    let env_a = ZendoEnv::new(ZendoConfig::hidden_ce(
        1,
        ZendoRuleFamily::SingleFeature,
        16,
    ));
    let mut env_b = ZendoEnv::new(ZendoConfig::hidden_ce(
        2,
        ZendoRuleFamily::ParityAndColor,
        16,
    ));
    if env_a.snapshot().history == env_b.snapshot().history {
        assert_eq!(
            encode_zendo_history(&env_a.snapshot()),
            encode_zendo_history(&env_b.snapshot())
        );
    }
    // Verify history features only change when history grows.
    let f0 = encode_zendo_history(&env_b.snapshot());
    let truth = env_b.ground_truth();
    let wrong = ZendoRule::all_rules()
        .into_iter()
        .find(|&r| r != truth)
        .expect("wrong");
    let _ = env_b.submit_hypothesis(wrong);
    let f1 = encode_zendo_history(&env_b.snapshot());
    // Step progress increases, while history-derived color/shape distributions remain identical.
    assert!((f0[0] - f1[0]).abs() < 1e-6);
    assert!(f1[23] > f0[23]);
}

#[test]
fn s2_excl_wires_two_tiered_r_minus_without_anchor_or_hints() {
    let (cfg, opts) =
        resolve_arm("S2_EXCL", NeuralRunOptions::default(), 0.0).expect("S2_EXCL must resolve");
    assert_ne!(cfg.r_minus_mode(), RMinusMode::None);
    assert!(!opts.eff_use_anchor(cfg));
    assert!(opts.eff_use_exclusions(cfg));
    assert!(!opts.eff_use_hints(cfg));
}

#[test]
fn refuted_only_zendo_mask_blocks_tried_koans_and_refuted_rules() {
    let mut tried = BTreeSet::new();
    tried.insert(24); // TestKoan(24)
    tried.insert(28); // SubmitRule(3)
    let mask = build_zendo_mask(
        ZendoMaskMode::RefutedOnly,
        &tried,
        &ZendoRule::all_rules(),
        &[],
    )
    .expect("RefutedOnly mask");
    assert!(!mask[24]);
    assert!(!mask[28]);
    assert!(mask[0]);
    assert!(mask[25]);
}

#[test]
fn masked_zendo_never_double_charges_refuted_submissions() {
    let ckpt = JepaCheckpoint::untrained_seeded(
        NeuralArchConfig {
            input_dim: OBS_INPUT_DIM,
            hidden_dim: 32,
            latent_dim: NEURAL_LATENT_DIM,
            action_dim: ACTION_DIM,
        },
        7,
    );
    let backend = NeuralBackend::Cpu(&ckpt);
    let (cfg, opts) = resolve_arm("RANDOM_MASKED", NeuralRunOptions::default(), 0.0)
        .expect("RANDOM_MASKED must resolve");
    let mut perf = NeuralPerfCounters::default();
    let mut unsolved_count = 0usize;
    for seed in 0..8u64 {
        let recs = run_neural_episode(
            &backend,
            &[],
            TaskKind::Zendo(ZendoRuleFamily::Conjunctive),
            cfg,
            opts,
            256,
            seed,
            &mut perf,
            None,
        )
        .expect("run_neural_episode");
        for r in recs.into_iter().filter(|r| r.budget == 256 && !r.solved) {
            unsolved_count += 1;
            assert_eq!(
                r.steps, 64,
                "unsolved masked zendo seed={seed} stopped early at {} steps (double-charged?)",
                r.steps
            );
        }
    }
    assert!(
        unsolved_count >= 1,
        "expected at least one unsolved episode"
    );
}
