use smcts_harness::features_zendo::encode_zendo_history;
use smcts_harness::harvest::TrajectoryRecord;
use smcts_harness::harvest_env::harvest_zendo_episode;
use smcts_harness::zendo_policy::ZendoMove;
use smcts_verifier::{ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily};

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
