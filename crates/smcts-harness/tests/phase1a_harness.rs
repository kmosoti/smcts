use smcts_core::types::ActionId;
use smcts_harness::TaskKind;
use smcts_harness::config::{AblationConfig, ControlMode, TargetAnchorMode};
use smcts_harness::core_loop::{RolloutContext, cem_config_for_rollout};
use smcts_harness::harvest::{HarvestOptions, TrajectoryRecord, run_harvest_with_rebalance};
use smcts_harness::neural_eval::{
    NeuralBackend, NeuralCemPlanInput, NeuralPerfCounters, NeuralRunOptions,
    build_neural_latent_model, neural_cem_plan, run_neural_episode,
};
use smcts_harness::report::generate_report;
use smcts_harness::stats::{aggregate_seed_clusters, apply_holm_bonferroni};
use smcts_harness::telemetry::PilotRecord;
use smcts_jepa::{
    JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, OBS_INPUT_DIM, embed::l2_distance_sq,
};
use smcts_verifier::{CrafterTask, ZendoRuleFamily};
use std::fs;

fn mk_rec(cfg: &str, task: &str, budget: u32, seed: u64, solved: bool, ood: usize) -> PilotRecord {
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
        ood_events: ood,
        cegar_splits: 0,
        core_clauses: 0,
        cache_evictions: 0,
    }
}

#[test]
fn cluster_bootstrap_and_holm_bonferroni_prevent_pseudoreplication() {
    let a = mk_rec("A3", "StonePickaxe", 64, 0, true, 0);
    let b = mk_rec("B0", "StonePickaxe", 64, 0, false, 1);
    let a2 = mk_rec("A3", "StonePickaxe", 128, 0, true, 0);
    let b2 = mk_rec("B0", "StonePickaxe", 128, 0, false, 1);
    let a3 = mk_rec("A3", "StonePickaxe", 256, 0, true, 0);
    let b3 = mk_rec("B0", "StonePickaxe", 256, 0, false, 1);
    let pairs = vec![(&a, &b), (&a2, &b2), (&a3, &b3)];
    let clusters = aggregate_seed_clusters(&pairs, |t, bl| {
        f64::from(u8::from(t.solved)) - f64::from(u8::from(bl.solved))
    });
    assert_eq!(
        clusters.len(),
        1,
        "3 budget rungs of 1 seed must collapse to 1 cluster"
    );

    let adj = apply_holm_bonferroni(&[0.01, 0.04, 0.2]);
    assert!((adj[0] - 0.03).abs() < 1e-9);
    assert!((adj[1] - 0.08).abs() < 1e-9);
    assert!((adj[2] - 0.20).abs() < 1e-9);
}

#[test]
fn generate_report_includes_d2_annealed_and_phase1a_controls() {
    let mut recs = Vec::new();
    for seed in 0..4u64 {
        for budget in [64u32, 128, 256] {
            recs.push(mk_rec("A3", "StonePickaxe", budget, seed, true, 1));
            recs.push(mk_rec("C2", "StonePickaxe", budget, seed, true, 1));
            recs.push(mk_rec("D1", "StonePickaxe", budget, seed, false, 5));
            recs.push(mk_rec("D2", "StonePickaxe", budget, seed, false, 1));
            recs.push(mk_rec("D2_ANNEALED", "StonePickaxe", budget, seed, true, 1));
            recs.push(mk_rec("RANDOM", "StonePickaxe", budget, seed, false, 2));
        }
    }
    let rep = generate_report(&recs, 500, 123);
    let d2a = rep
        .evaluations
        .iter()
        .find(|e| e.comparison == "D2_ANNEALED vs D1")
        .expect("D2_ANNEALED must not be stripped from report");
    assert_eq!(d2a.n_clusters, 4, "4 seeds => 4 clusters at top budget");
    assert_eq!(d2a.primary_ci.n_pairs, 4);
    assert!(d2a.p_holm >= d2a.p_raw && d2a.p_holm <= 1.0);
    assert!(
        rep.evaluations
            .iter()
            .any(|e| e.comparison == "A3 vs RANDOM")
    );
}

#[test]
fn cem_config_is_invariant_and_neural_eval_uses_unified_norm_and_24d_eprior() {
    let ctx_cold = RolloutContext {
        exclusions: vec![],
        stale_budget_clauses: 0,
        warm_start_hit: false,
        hint_action: Some(ActionId(3)),
    };
    let ctx_warm = RolloutContext {
        exclusions: vec![],
        stale_budget_clauses: 5,
        warm_start_hit: true,
        hint_action: Some(ActionId(3)),
    };
    assert_eq!(
        cem_config_for_rollout(&ctx_cold, None, 3, 17),
        cem_config_for_rollout(&ctx_warm, None, 3, 17)
    );

    let mut ckpt = JepaCheckpoint::untrained_seeded(
        NeuralArchConfig {
            input_dim: OBS_INPUT_DIM,
            hidden_dim: 16,
            latent_dim: NEURAL_LATENT_DIM,
            action_dim: 17,
        },
        17,
    );
    // Construct a state whose norm sits strictly between p95_norm and p99_norm:
    // under the old config-conditioned threshold bug, D1 flagged OOD while D2 did not.
    ckpt.sigreg_stats.p95_norm = 1.0;
    ckpt.sigreg_stats.p99_norm = 40.0;
    let backend = NeuralBackend::Cpu(&ckpt);
    let z = [0.2f32; NEURAL_LATENT_DIM];
    let mu = [0.5f32; 24];
    let mut perf = NeuralPerfCounters::default();
    let res_d1 = neural_cem_plan(
        &NeuralCemPlanInput {
            backend: &backend,
            ensemble: &[],
            domain_id: 0,
            z_curr: &z,
            mu_prior: &mu,
            goal_anchor: Some(&mu),
            exclusions: &[],
            cfg: AblationConfig::D1,
            conformal_r: 0.0,
            annealed: false,
            control_mode: ControlMode::Neural,
            hint_action: Some(2),
            allowed_actions: None,
            denoiser_weight: 0.0,
            disagreement_threshold: 0.0,
            potential_shaping: false,
            budget: 64,
            horizon: 3,
            seed: 5,
        },
        &mut perf,
    )
    .expect("d1");
    let res_d2 = neural_cem_plan(
        &NeuralCemPlanInput {
            backend: &backend,
            ensemble: &[],
            domain_id: 0,
            z_curr: &z,
            mu_prior: &mu,
            goal_anchor: Some(&mu),
            exclusions: &[],
            cfg: AblationConfig::D2,
            conformal_r: 0.0,
            annealed: false,
            control_mode: ControlMode::Neural,
            hint_action: Some(2),
            allowed_actions: None,
            denoiser_weight: 0.0,
            disagreement_threshold: 0.0,
            potential_shaping: false,
            budget: 64,
            horizon: 3,
            seed: 5,
        },
        &mut perf,
    )
    .expect("d2");
    assert_eq!(
        res_d1.ood_hits, 0,
        "D1 must use unified p99_norm cap, not p95_norm"
    );
    assert_eq!(res_d2.ood_hits, 0);

    let z_cell = [0.2f32; 24];
    let cl = build_neural_latent_model(&z, &z_cell, &mu, &res_d2, &[], AblationConfig::D2, 0.05, 0);
    let expected_ep =
        0.5 * AblationConfig::D2.energy_config(0.05).manifold_weight * l2_distance_sq(&z_cell, &mu);
    assert!(
        (cl.e_prior - expected_ep).abs() < 1e-5,
        "e_prior must be computed in 24D cell space"
    );
}

#[test]
fn neural_runners_work_without_oracle_and_harvest_preserves_domain_and_rules() {
    let ckpt = JepaCheckpoint::untrained_seeded(
        NeuralArchConfig {
            input_dim: OBS_INPUT_DIM,
            hidden_dim: 16,
            latent_dim: NEURAL_LATENT_DIM,
            action_dim: 17,
        },
        33,
    );
    let backend = NeuralBackend::Cpu(&ckpt);
    let mut perf = NeuralPerfCounters::default();
    let opts = NeuralRunOptions {
        control_mode: ControlMode::Neural,
        target_anchor: TargetAnchorMode::Subgoal,
        ..NeuralRunOptions::default()
    };
    let cr = run_neural_episode(
        &backend,
        &[],
        TaskKind::Crafter(CrafterTask::WoodTable),
        AblationConfig::A3,
        opts,
        64,
        1,
        &mut perf,
        None,
    )
    .expect("neural crafter");
    let zr = run_neural_episode(
        &backend,
        &[],
        TaskKind::Zendo(ZendoRuleFamily::SingleFeature),
        AblationConfig::A3,
        opts,
        64,
        1,
        &mut perf,
        None,
    )
    .expect("neural zendo");
    assert_eq!(cr.len(), 1);
    assert_eq!(zr.len(), 1);

    let dir = std::env::temp_dir().join(format!("smcts_p1a_harvest_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let _ = run_harvest_with_rebalance(
        &HarvestOptions {
            out_dir: dir.clone(),
            train_seeds: 1,
            val_seeds: 1,
            cal_seeds: 1,
            max_steps: 24,
            base_seed: 700,
        },
        true,
    )
    .expect("harvest");
    let raw = fs::read_to_string(dir.join("train.jsonl")).expect("read");
    let recs: Vec<TrajectoryRecord> = raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("rec"))
        .collect();
    assert!(recs.iter().any(|r| r.domain_id == 0));
    assert!(recs.iter().any(|r| r.domain_id == 1));
    assert!(
        recs.iter()
            .filter(|r| r.domain_id == 1)
            .any(|r| r.rule_index.is_some())
    );
    // Rebalanced records must never collide on (episode_id, step).
    let mut seen_ep_step = std::collections::BTreeSet::new();
    for r in &recs {
        assert!(
            seen_ep_step.insert((r.episode_id, r.step)),
            "duplicate (episode_id, step) = ({}, {}) after rebalance",
            r.episode_id,
            r.step
        );
    }
    let _ = fs::remove_dir_all(&dir);
}
