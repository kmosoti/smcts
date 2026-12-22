use smcts_harness::config::{AblationConfig, ControlMode, TargetAnchorMode};
use smcts_harness::features::{
    crafter_goal_anchor, crafter_snapshot_to_features, crafter_subgoal_anchor,
};
use smcts_harness::harvest::{HarvestOptions, TrajectoryRecord, run_harvest_with_rebalance};
use smcts_harness::neural_cli_args::parse_neural_pilot_args;
use smcts_harness::neural_eval::{CemScoreTerms, score_cem_candidate};
use smcts_harness::neural_train_cli::parse_train_jepa_args;
use smcts_harness::report::{HypothesisStatus, generate_report};
use smcts_harness::schemas::CrafterSubgoal;
use smcts_harness::telemetry::PilotRecord;
use smcts_harness::zendo_policy::{
    ZENDO_EXP_KOAN_ACTION_BASE, ZENDO_EXP_KOAN_SLOTS, select_zendo_step, synthesize_experiment_koan,
};
use smcts_jepa::{DomainFilter, ExclusionBox, compute_progress_weight, encode_crafter};
use smcts_verifier::{
    CrafterConfig, CrafterEnv, CrafterTask, ZendoConfig, ZendoEnv, ZendoRule, ZendoRuleFamily,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

fn mk_rec(cfg: &str, task: &str, budget: u32, seed: u64, solved: bool) -> PilotRecord {
    PilotRecord {
        env: "crafter".to_string(),
        task: task.to_string(),
        config: cfg.to_string(),
        epsilon: 0.0,
        budget,
        seed,
        solved,
        steps: 10,
        predictor_step_evals: 100,
        verifier_calls: 2,
        symbolic_cpu_ns: 1000,
        ood_events: 0,
        cegar_splits: 0,
        core_clauses: 0,
        cache_evictions: 0,
    }
}

#[test]
fn crafter_subgoal_anchor_clamps_only_active_subgoal_features() {
    assert_eq!(
        TargetAnchorMode::parse("subgoal"),
        Some(TargetAnchorMode::Subgoal)
    );
    assert_eq!(
        TargetAnchorMode::parse("terminal"),
        Some(TargetAnchorMode::Terminal)
    );
    assert_eq!(
        TargetAnchorMode::parse("current"),
        Some(TargetAnchorMode::Current)
    );
    assert_eq!(TargetAnchorMode::parse("bogus"), None);

    let env = CrafterEnv::new(CrafterConfig::new(CrafterTask::IronPickaxe, 7));
    let snap = env.snapshot();
    let base = encode_crafter(&crafter_snapshot_to_features(&snap));
    let term = crafter_goal_anchor(&snap);
    let wood = crafter_subgoal_anchor(&snap, CrafterSubgoal::GatherWood(2));
    let table = crafter_subgoal_anchor(&snap, CrafterSubgoal::PlaceTable);
    let stone = crafter_subgoal_anchor(&snap, CrafterSubgoal::GatherStone(1));
    let iron = crafter_subgoal_anchor(&snap, CrafterSubgoal::GatherIron(1));
    let sword = crafter_subgoal_anchor(&snap, CrafterSubgoal::CraftWoodSword);
    let zombie = crafter_subgoal_anchor(&snap, CrafterSubgoal::DefeatZombie);

    assert_ne!(
        wood, term,
        "subgoal anchor must differ from terminal anchor"
    );
    assert_ne!(wood, base);
    assert_ne!(wood, table);
    assert_ne!(stone, iron);
    assert_ne!(sword, zombie);
    assert!(wood[6] > base[6], "GatherWood must increase wood dim");
    assert!(table[9] > base[9], "PlaceTable must raise tech dim");
    assert_eq!(
        wood[9], base[9],
        "GatherWood must not clamp unrelated tech dim"
    );
}

#[test]
fn zendo_experiment_koans_are_oracle_free_deterministic_and_valid() {
    let mut counts = BTreeSet::new();
    let mut colors = BTreeSet::new();
    let mut shapes = BTreeSet::new();
    let mut sizes = BTreeSet::new();
    let mut orients = BTreeSet::new();
    let mut grounds = BTreeSet::new();
    for slot in 0..ZENDO_EXP_KOAN_SLOTS {
        let k1 = synthesize_experiment_koan(slot);
        let k2 = synthesize_experiment_koan(slot);
        assert_eq!(k1, k2);
        assert!(k1.is_valid());
        counts.insert(k1.pieces.len());
        for p in &k1.pieces {
            colors.insert(p.color);
            shapes.insert(p.shape);
            sizes.insert(p.size);
            orients.insert(p.orientation);
            grounds.insert(p.grounded);
        }
    }
    assert_eq!(counts.len(), 3);
    assert_eq!(colors.len(), 3);
    assert_eq!(shapes.len(), 3);
    assert_eq!(sizes.len(), 3);
    assert_eq!(orients.len(), 3);
    assert_eq!(grounds.len(), 2);

    let all_rules = ZendoRule::all_rules();
    let mut env_a = ZendoEnv::new(ZendoConfig {
        seed: 11,
        family: ZendoRuleFamily::SingleFeature,
        max_steps: 16,
    });
    let mut env_b = ZendoEnv::new(ZendoConfig {
        seed: 99,
        family: ZendoRuleFamily::ParityAndColor,
        max_steps: 16,
    });
    let (mut vc_a, mut vc_b) = (0usize, 0usize);
    // joint = 15 * 17 + 12 = 267 -> exp_slot = 3
    let (aids_a, ok_a, _, _) = select_zendo_step(
        &mut env_a,
        &all_rules,
        &all_rules[..2],
        &[15, 12],
        false,
        false,
        &mut vc_a,
    );
    let (aids_b, ok_b, _, _) = select_zendo_step(
        &mut env_b,
        &all_rules,
        &[],
        &[15, 12],
        false,
        false,
        &mut vc_b,
    );
    assert!(ok_a && ok_b);
    assert_eq!(vc_a, 1);
    assert_eq!(vc_b, 1);
    assert_eq!(
        aids_a,
        vec![smcts_core::types::ActionId(ZENDO_EXP_KOAN_ACTION_BASE + 3)]
    );
    assert_eq!(aids_a, aids_b);
    assert_eq!(
        env_a.snapshot().history.last().expect("koan").koan,
        env_b.snapshot().history.last().expect("koan").koan,
        "non-oracle koan synthesis must ignore consistent rules and ground truth"
    );
}

#[test]
fn potential_shaping_blocks_loop_farming_and_gates_n3_report() {
    let args = parse_neural_pilot_args(&[
        "--cem-horizon".to_string(),
        "5".to_string(),
        "--potential-shaping".to_string(),
        "--target-anchor".to_string(),
        "terminal".to_string(),
    ])
    .expect("parse pilot args");
    assert_eq!(args.cem_horizon, 5);
    assert!(args.potential_shaping);
    assert_eq!(args.target_anchor, TargetAnchorMode::Terminal);

    let ecfg = AblationConfig::A3.energy_config(0.1);
    let z = [0.2f32; 24];
    let g = [0.8f32; 24];
    let excl = [ExclusionBox::new([0.15; 24], [0.25; 24], 0.05)];
    let base_t = CemScoreTerms {
        z_cell: &z,
        eff_mu: &[0.1f32; 24],
        goal_anchor: Some(&g),
        exclusions: &[],
        energy_cfg: &ecfg,
        control_mode: ControlMode::NoEnergy,
        potential_shaping: true,
        rew_sum: 0.0,
        step_rew_sum: 0.0,
        phi_0: 0.4,
        phi_end: 0.4,
        steps_taken: 1,
        den_w: 0.0,
        den_term: 0.0,
        min_feas: 1.0,
    };
    let s_loop1 = score_cem_candidate(&base_t);
    let s_loop5 = score_cem_candidate(&CemScoreTerms {
        steps_taken: 5,
        ..base_t
    });
    assert!(
        s_loop5 > s_loop1,
        "longer zero-progress loop must score strictly worse"
    );
    let s_mu_shift = score_cem_candidate(&CemScoreTerms {
        eff_mu: &[0.9f32; 24],
        ..base_t
    });
    assert!(
        (s_loop1 - s_mu_shift).abs() < 1e-6,
        "POTENTIAL_DENOISER must zero manifold_weight prior trap"
    );
    let s_repulse = score_cem_candidate(&CemScoreTerms {
        exclusions: &excl,
        ..base_t
    });
    assert!(
        s_repulse > s_loop1,
        "POTENTIAL_DENOISER must retain R- conflict repulsion"
    );
    let s_at_goal = score_cem_candidate(&CemScoreTerms {
        z_cell: &g,
        ..base_t
    });
    assert!(
        s_at_goal < s_loop1,
        "POTENTIAL_DENOISER must pull toward R+ subgoal anchor"
    );

    let recs: Vec<PilotRecord> = (0..8u64)
        .flat_map(|s| {
            [
                mk_rec("POTENTIAL_DENOISER", "StonePickaxe", 256, s, true),
                mk_rec("NO_ENERGY", "StonePickaxe", 256, s, false),
            ]
        })
        .collect();
    let rep_ok = generate_report(&recs, 1000, 77);
    let n3 = rep_ok
        .evaluations
        .iter()
        .find(|e| e.hypothesis == "N3" && e.comparison == "POTENTIAL_DENOISER vs NO_ENERGY")
        .expect("N3 present");
    assert!(n3.p_holm < 0.05 && n3.status == HypothesisStatus::Supported);
    let rep_dg = generate_report(&recs, 200, 77);
    let n3_dg = rep_dg
        .evaluations
        .iter()
        .find(|e| e.hypothesis == "N3" && e.comparison == "POTENTIAL_DENOISER vs NO_ENERGY")
        .expect("N3 present");
    assert_eq!(n3_dg.status, HypothesisStatus::Inconclusive);
}

#[test]
fn harvest_rebalance_rare_replay_and_train_arg_parsing() {
    let def = parse_train_jepa_args(&[]).expect("default train args");
    assert_eq!(def.domain_filter, DomainFilter::All);
    assert_eq!(def.progress_boost, 0.0);
    let ov = parse_train_jepa_args(&[
        "--domain-filter".to_string(),
        "crafter".to_string(),
        "--progress-boost".to_string(),
        "3.0".to_string(),
    ])
    .expect("override train args");
    assert_eq!(ov.domain_filter, DomainFilter::Crafter);
    assert!((ov.progress_boost - 3.0).abs() < 1e-6);
    assert!(parse_train_jepa_args(&["--progress-boost".to_string(), "-1.0".to_string()]).is_err());
    assert!(parse_train_jepa_args(&["--domain-filter".to_string(), "mars".to_string()]).is_err());
    assert!(DomainFilter::Crafter.matches(0) && !DomainFilter::Crafter.matches(1));
    assert!(DomainFilter::Zendo.matches(1) && !DomainFilter::Zendo.matches(0));
    assert!((compute_progress_weight(0.0, 0.5, 4.0) - 3.0).abs() < 1e-6);
    assert!((compute_progress_weight(f32::NAN, 0.0, 4.0) - 1.0).abs() < 1e-6);

    let root = std::env::temp_dir().join(format!("smcts_wave1_reb_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let base_dir = root.join("base");
    let reb_dir = root.join("reb");
    let _ = run_harvest_with_rebalance(
        &HarvestOptions {
            out_dir: base_dir.clone(),
            train_seeds: 2,
            val_seeds: 1,
            cal_seeds: 1,
            max_steps: 48,
            base_seed: 900,
        },
        false,
    )
    .expect("base harvest");
    let _ = run_harvest_with_rebalance(
        &HarvestOptions {
            out_dir: reb_dir.clone(),
            train_seeds: 2,
            val_seeds: 1,
            cal_seeds: 1,
            max_steps: 48,
            base_seed: 900,
        },
        true,
    )
    .expect("reb harvest");
    let read_recs = |dir: &std::path::Path| -> Vec<TrajectoryRecord> {
        fs::read_to_string(dir.join("train.jsonl"))
            .expect("read")
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).expect("rec"))
            .collect()
    };
    let base_recs = read_recs(&base_dir);
    let reb_recs = read_recs(&reb_dir);
    assert!(reb_recs.len() > base_recs.len());
    let mut seen_ep_step = BTreeSet::new();
    let mut copies: BTreeMap<(String, u64, u16), usize> = BTreeMap::new();
    for r in &reb_recs {
        assert!(seen_ep_step.insert((r.episode_id, r.step)));
        *copies.entry((r.task.clone(), r.seed, r.step)).or_insert(0) += 1;
    }
    assert!(
        copies.values().all(|&c| c <= 3),
        "each transition must be cloned at most twice (<= 3 copies)"
    );
    let _ = fs::remove_dir_all(&root);
}
