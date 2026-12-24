//! Planner options, and the guided planner's contract on an untrained model.

use serde_json::json;
use smcts_harness::config::{AblationConfig, ControlMode};
use smcts_harness::neural_backend::{NeuralBackend, NeuralPerfCounters};
use smcts_harness::neural_eval::{NeuralCemExtOpts, NeuralCemPlanInput};
use smcts_harness::neural_guided::{PlannerMode, PlannerOptions, plan_action};
use smcts_jepa::ext_weights::POLICY_ACTION_DIM;
use smcts_jepa::{
    DOMAIN_CRAFTER, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, RICH_OBS_INPUT_DIM,
};
use std::collections::BTreeSet;

#[test]
fn planner_options_parse_strictly() {
    let guided = PlannerOptions::parse("guided:0.2:4.5").expect("valid");
    assert_eq!(guided.mode, PlannerMode::Guided);
    assert!((guided.prior_weight - 0.2).abs() < 1e-6 && (guided.noise_limit - 4.5).abs() < 1e-6);
    assert_eq!(
        PlannerOptions::parse("cem"),
        Some(PlannerOptions::default())
    );
    for bad in [
        "",
        "cem:1",
        "policy:1",
        "guided:-1",
        "guided:x",
        "guided:1:2:3",
        "guided:NaN",
    ] {
        assert_eq!(PlannerOptions::parse(bad), None, "{bad:?}");
    }
}

#[test]
fn guided_plans_tilt_the_policy_respect_the_mask_and_stop_at_the_noise_limit() {
    let arch = NeuralArchConfig {
        input_dim: RICH_OBS_INPUT_DIM,
        hidden_dim: 32,
        latent_dim: NEURAL_LATENT_DIM,
        action_dim: 17,
    };
    let mut ckpt = JepaCheckpoint::untrained_seeded(arch, 7);
    // A small fixed policy head: the untrained model has none.
    let dense = |rows: usize, cols: usize| {
        let weight: Vec<f32> = (0..rows * cols)
            .map(|i| ((i * 37 % 19) as f32 - 9.0) / 60.0)
            .collect();
        json!({"rows": rows, "cols": cols, "weight": weight, "bias": vec![0.0f32; cols]})
    };
    let head = json!({"w1": dense(NEURAL_LATENT_DIM, 8), "w2": dense(8, POLICY_ACTION_DIM)});
    // A gauge that always reads 1.
    let gauge = json!({"rows": NEURAL_LATENT_DIM, "cols": 1, "weight": vec![0.0f32; NEURAL_LATENT_DIM], "bias": [1.0]});
    ckpt.denoiser_head = Some(serde_json::from_value(gauge).expect("gauge"));
    ckpt.ext = Some(serde_json::from_value(json!({"head_policy": head})).expect("head"));
    let backend = NeuralBackend::Cpu(&ckpt);
    let z = backend
        .ckpt()
        .encode_cpu_slice(&[0.3; RICH_OBS_INPUT_DIM], DOMAIN_CRAFTER);
    let mu = backend.ckpt().domain_mu_prior_cell(DOMAIN_CRAFTER);
    let mut open = [false; 17];
    (open[2], open[5], open[8]) = (true, true, true);
    let run_seed = |plan: &str, seed: u64| {
        let inp = NeuralCemPlanInput {
            backend: &backend,
            ensemble: &[],
            domain_id: DOMAIN_CRAFTER,
            z_curr: &z,
            mu_prior: &mu,
            goal_anchor: None,
            exclusions: &[],
            cfg: AblationConfig::A3,
            conformal_r: 0.0,
            annealed: false,
            control_mode: ControlMode::Neural,
            hint_action: None,
            allowed_actions: Some(&open),
            denoiser_weight: 0.0,
            disagreement_threshold: 0.0,
            potential_shaping: false,
            budget: 64,
            horizon: 6,
            seed,
        };
        let ext = NeuralCemExtOpts {
            policy_weight: 1.0,
            ..NeuralCemExtOpts::default()
        };
        let plan = PlannerOptions::parse(plan).expect("valid");
        plan_action(&inp, &ext, plan, &mut NeuralPerfCounters::default()).expect("plans")
    };
    let run = |plan: &str| run_seed(plan, 11);
    // Tilting keeps the policy's variety: over many draws it uses every open move, as the policy
    // does. Taking the top score every time is what made it pace.
    for plan in ["policy", "guided:5"] {
        let used: BTreeSet<usize> = (0..60).map(|s| run_seed(plan, s).actions[0]).collect();
        assert_eq!(
            used,
            BTreeSet::from([2, 5, 8]),
            "{plan} lost the policy's variety"
        );
    }
    for plan in ["policy", "guided", "guided:0.5"] {
        let (a, b) = (run(plan), run(plan));
        assert_eq!(a.actions, b.actions, "{plan} must replay exactly");
        assert!(
            a.actions.len() == 1 && open[a.actions[0]],
            "{plan} chose a masked move"
        );
    }
    // Below the reading every path stops after its first step; above it none does.
    let (free, stopped) = (run("guided:0:1.1"), run("guided:0:0.9"));
    assert_eq!(free.evals, 6 * stopped.evals);
}
