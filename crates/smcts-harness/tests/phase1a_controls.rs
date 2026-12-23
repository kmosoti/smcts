use smcts_harness::TaskKind;
use smcts_harness::config::{AblationConfig, ControlMode, TargetAnchorMode, ZendoMaskMode};
use smcts_harness::neural_eval::{
    NeuralBackend, NeuralCemPlanInput, NeuralCemResult, NeuralPerfCounters, NeuralRunOptions,
    neural_cem_plan, run_neural_episode,
};
use smcts_jepa::checkpoint::DenseWeights;
use smcts_jepa::{
    ACTION_DIM, ExclusionBox, JepaCheckpoint, LatentVec, NEURAL_LATENT_DIM, NeuralArchConfig,
    OBS_INPUT_DIM,
};
use smcts_verifier::{CrafterTask, ZendoRuleFamily};

fn zero_rf_ckpt(seed: u64, hidden_dim: usize) -> JepaCheckpoint {
    let mut ckpt = JepaCheckpoint::untrained_seeded(
        NeuralArchConfig {
            input_dim: OBS_INPUT_DIM,
            hidden_dim,
            latent_dim: NEURAL_LATENT_DIM,
            action_dim: ACTION_DIM,
        },
        seed,
    );
    ckpt.head_rf.weight.fill(0.0);
    ckpt.head_rf.bias.fill(0.0);
    ckpt.denoiser_head = None;
    ckpt.denoiser_weight = 0.0;
    ckpt
}

fn plan(
    backend: &NeuralBackend<'_>,
    z: &[f32; NEURAL_LATENT_DIM],
    mu: &LatentVec,
    goal: Option<&LatentVec>,
    exclusions: &[ExclusionBox],
    mode_den: (ControlMode, f32),
    seed: u64,
) -> NeuralCemResult {
    let (mode, den_w) = mode_den;
    let mut perf = NeuralPerfCounters::default();
    neural_cem_plan(
        &NeuralCemPlanInput {
            backend,
            ensemble: &[],
            domain_id: 0,
            z_curr: z,
            mu_prior: mu,
            goal_anchor: goal,
            exclusions,
            cfg: AblationConfig::A3,
            conformal_r: 0.1,
            annealed: false,
            control_mode: mode,
            hint_action: None,
            allowed_actions: None,
            denoiser_weight: den_w,
            disagreement_threshold: 0.0,
            potential_shaping: false,
            budget: 64,
            horizon: 2,
            seed,
        },
        &mut perf,
    )
    .expect("cem plan")
}

#[test]
fn no_energy_zeros_total_energy_including_goal_and_exclusions() {
    let ckpt = zero_rf_ckpt(19, 12);
    let backend = NeuralBackend::Cpu(&ckpt);
    let z = [0.15f32; NEURAL_LATENT_DIM];
    let (mu_a, mu_b) = ([0.1f32; 24], [0.9f32; 24]);
    let anchor = ckpt.project_to_cell(&ckpt.predict_step_cpu_domain(&z, 5, 0).z_next);
    let big_box = [ExclusionBox::new([0.0; 24], [1.0; 24], 0.2)];

    let bare = plan(
        &backend,
        &z,
        &mu_a,
        None,
        &[],
        (ControlMode::NoEnergy, 0.0),
        11,
    );
    let full = plan(
        &backend,
        &z,
        &mu_b,
        Some(&anchor),
        &big_box,
        (ControlMode::NoEnergy, 0.0),
        11,
    );
    let mut perf = NeuralPerfCounters::default();
    let full_annealed = neural_cem_plan(
        &NeuralCemPlanInput {
            backend: &backend,
            ensemble: &[],
            domain_id: 0,
            z_curr: &z,
            mu_prior: &mu_b,
            goal_anchor: Some(&anchor),
            exclusions: &big_box,
            cfg: AblationConfig::A3,
            conformal_r: 0.1,
            annealed: true,
            control_mode: ControlMode::NoEnergy,
            hint_action: None,
            allowed_actions: None,
            denoiser_weight: 0.0,
            disagreement_threshold: 0.0,
            potential_shaping: false,
            budget: 64,
            horizon: 2,
            seed: 11,
        },
        &mut perf,
    )
    .expect("annealed no-energy plan");
    assert_eq!(bare.actions, full.actions);
    assert_eq!(bare.best_cell, full.best_cell);
    assert_eq!(bare.samples_2d, full.samples_2d);
    assert_eq!(bare.actions, full_annealed.actions);
    assert_eq!(bare.best_cell, full_annealed.best_cell);

    let diverged = (0..32u64).any(|seed| {
        let n_none = plan(
            &backend,
            &z,
            &mu_a,
            None,
            &[],
            (ControlMode::Neural, 0.0),
            seed,
        );
        let n_goal = plan(
            &backend,
            &z,
            &mu_a,
            Some(&anchor),
            &[],
            (ControlMode::Neural, 0.0),
            seed,
        );
        (n_none.actions, n_none.best_cell) != (n_goal.actions, n_goal.best_cell)
    });
    assert!(
        diverged,
        "ControlMode::Neural must respond to goal_anchor energy"
    );
}

#[test]
fn denoiser_penalty_is_mean_normalized_and_floored() {
    let mut ckpt = zero_rf_ckpt(29, 12);
    let make_head = |scale: f32| DenseWeights {
        rows: NEURAL_LATENT_DIM,
        cols: 1,
        weight: (0..NEURAL_LATENT_DIM)
            .map(|i| scale * ((i % 7) as f32 - 3.0) * 0.25)
            .collect(),
        bias: vec![scale * 0.5],
    };
    let z = [0.2f32; NEURAL_LATENT_DIM];
    let mu = [0.5f32; 24];

    ckpt.denoiser_head = Some(make_head(1.0));
    let b1 = NeuralBackend::Cpu(&ckpt);
    let r_1x = plan(&b1, &z, &mu, None, &[], (ControlMode::NoEnergy, 1.0), 23);

    ckpt.denoiser_head = Some(make_head(100.0));
    let b100 = NeuralBackend::Cpu(&ckpt);
    let r_100x = plan(&b100, &z, &mu, None, &[], (ControlMode::NoEnergy, 1.0), 23);
    assert_eq!(r_1x.actions, r_100x.actions);
    assert_eq!(r_1x.best_cell, r_100x.best_cell);

    let r_zero_w = plan(&b100, &z, &mu, None, &[], (ControlMode::NoEnergy, 0.0), 23);
    assert_ne!(
        (r_1x.actions, r_1x.best_cell),
        (r_zero_w.actions.clone(), r_zero_w.best_cell),
        "active denoiser head must change NoEnergy ranking"
    );

    ckpt.denoiser_head = Some(make_head(1e-8));
    let bt = NeuralBackend::Cpu(&ckpt);
    let r_tiny = plan(&bt, &z, &mu, None, &[], (ControlMode::NoEnergy, 100.0), 23);
    assert_eq!(
        (r_tiny.actions, r_tiny.best_cell),
        (r_zero_w.actions, r_zero_w.best_cell),
        "sub-threshold mean denoiser penalty (<= 1e-6) must floor to 0.0"
    );
}

#[test]
fn b0_ignores_goal_anchor_while_b1_uses_it() {
    let ckpt = zero_rf_ckpt(41, 12);
    let backend = NeuralBackend::Cpu(&ckpt);
    let mut perf = NeuralPerfCounters::default();
    let sub = NeuralRunOptions {
        target_anchor: TargetAnchorMode::Subgoal,
        zendo_mask: ZendoMaskMode::RefutedOnly,
        ..NeuralRunOptions::default()
    };
    let cur = NeuralRunOptions {
        target_anchor: TargetAnchorMode::Current,
        zendo_mask: ZendoMaskMode::RefutedOnly,
        ..NeuralRunOptions::default()
    };
    for task in [
        TaskKind::Crafter(CrafterTask::WoodTable),
        TaskKind::Zendo(ZendoRuleFamily::SingleFeature),
    ] {
        let b_max = if matches!(task, TaskKind::Zendo(_)) {
            256
        } else {
            64
        };
        let s = run_neural_episode(
            &backend,
            &[],
            task,
            AblationConfig::B0,
            sub,
            b_max,
            3,
            &mut perf,
            None,
        )
        .expect("b0 sub");
        let c = run_neural_episode(
            &backend,
            &[],
            task,
            AblationConfig::B0,
            cur,
            b_max,
            3,
            &mut perf,
            None,
        )
        .expect("b0 cur");
        let sl = s.last().expect("rec");
        let cl = c.last().expect("rec");
        assert_eq!(
            (
                sl.solved,
                sl.steps,
                sl.verifier_calls,
                sl.ood_events,
                sl.cegar_splits
            ),
            (
                cl.solved,
                cl.steps,
                cl.verifier_calls,
                cl.ood_events,
                cl.cegar_splits
            ),
        );
    }
    for task in [
        TaskKind::Crafter(CrafterTask::WoodTable),
        TaskKind::Zendo(ZendoRuleFamily::SingleFeature),
    ] {
        let b_max = if matches!(task, TaskKind::Zendo(_)) {
            256
        } else {
            64
        };
        let b1_diverged = (0..48u64).any(|seed| {
            let s = run_neural_episode(
                &backend,
                &[],
                task,
                AblationConfig::B1,
                sub,
                b_max,
                seed,
                &mut perf,
                None,
            )
            .expect("b1 sub");
            let c = run_neural_episode(
                &backend,
                &[],
                task,
                AblationConfig::B1,
                cur,
                b_max,
                seed,
                &mut perf,
                None,
            )
            .expect("b1 cur");
            let sl = s.last().expect("rec");
            let cl = c.last().expect("rec");
            (
                sl.solved,
                sl.steps,
                sl.verifier_calls,
                sl.ood_events,
                sl.cegar_splits,
            ) != (
                cl.solved,
                cl.steps,
                cl.verifier_calls,
                cl.ood_events,
                cl.cegar_splits,
            )
        });
        assert!(
            b1_diverged,
            "B1 on {task:?} must receive goal_anchor and diverge between Subgoal and Current"
        );
    }
}
