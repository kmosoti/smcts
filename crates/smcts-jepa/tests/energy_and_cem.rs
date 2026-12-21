use proptest::prelude::*;
use smcts_jepa::cem::{CemConfig, CemPlanner};
use smcts_jepa::embed::{LATENT_DIM, LatentVec};
use smcts_jepa::energy::{EnergyConfig, ExclusionBox, dist_box_padded, evaluate_energy};
use smcts_jepa::world_model::EpsilonLevel;

fn unit_center() -> LatentVec {
    [0.5; LATENT_DIM]
}

fn exclusion_at_center() -> ExclusionBox {
    ExclusionBox::new([0.35; LATENT_DIM], [0.65; LATENT_DIM], 0.08)
}

#[test]
fn grounded_i5_energy_grows_quadratically_while_ungrounded_d1_decays_to_zero() {
    let mu = unit_center();
    let boxes = [exclusion_at_center()];
    let grounded = EnergyConfig::grounded_default();
    let ungrounded = EnergyConfig {
        manifold_weight: 2.0,
        conformal_radius: 0.1,
        grounded: false,
        ..EnergyConfig::ungrounded_default()
    };

    let at_radius = |r: f32| -> LatentVec {
        let mut z = mu;
        z[0] = mu[0] + r;
        z
    };

    let e_g_1 = evaluate_energy(&at_radius(1.0), &mu, None, &boxes, &grounded);
    let e_g_4 = evaluate_energy(&at_radius(4.0), &mu, None, &boxes, &grounded);
    let e_g_10 = evaluate_energy(&at_radius(10.0), &mu, None, &boxes, &grounded);
    assert!(e_g_1 < e_g_4 && e_g_4 < e_g_10);
    assert!(e_g_10 > 50.0);

    let e_u_1 = evaluate_energy(&at_radius(1.0), &mu, None, &boxes, &ungrounded);
    let e_u_4 = evaluate_energy(&at_radius(4.0), &mu, None, &boxes, &ungrounded);
    let e_u_10 = evaluate_energy(&at_radius(10.0), &mu, None, &boxes, &ungrounded);
    assert!(e_u_1 > e_u_4 && e_u_4 > e_u_10);
    assert!(e_u_10 > 0.0 && e_u_10 < 0.5);
}

#[test]
fn conformal_margin_and_radius_widen_exclusion_shell() {
    let mu = unit_center();
    let box_no_pad = ExclusionBox::new([0.4; LATENT_DIM], [0.6; LATENT_DIM], 0.0);
    let box_with_margin = ExclusionBox::new([0.4; LATENT_DIM], [0.6; LATENT_DIM], 0.1);
    let mut z_shell = [0.5; LATENT_DIM];
    z_shell[0] = 0.68;

    assert!(dist_box_padded(&z_shell, &box_no_pad, 0.0) > 0.05);
    assert_eq!(dist_box_padded(&z_shell, &box_with_margin, 0.0), 0.0);
    assert_eq!(dist_box_padded(&z_shell, &box_no_pad, 0.1), 0.0);

    let cfg = EnergyConfig::grounded_default();
    let e_unpadded = evaluate_energy(&z_shell, &mu, None, &[box_no_pad], &cfg);
    let e_padded = evaluate_energy(&z_shell, &mu, None, &[box_with_margin], &cfg);
    assert!(e_padded > e_unpadded);
}

#[test]
fn cem_grounded_stays_in_manifold_while_ungrounded_d1_drifts_ood() {
    let mu = unit_center();
    let mut anchor = [0.55; LATENT_DIM];
    anchor[0] = 0.72;
    let boxes = [exclusion_at_center()];
    let cem_cfg = CemConfig {
        samples: 32,
        horizon: 3,
        iterations: 5,
        elite_frac: 0.25,
        init_std: 0.6,
        r_ood: 3.0,
        goal_weight: 0.8,
        goal_bandwidth: 0.6,
        reward_weight: 0.1,
        action_count: 17,
    };

    let grounded_planner = CemPlanner::new(cem_cfg, EnergyConfig::grounded_default());
    let grounded_out =
        grounded_planner.optimize(&mu, &mu, Some(&anchor), &boxes, EpsilonLevel::E001, 1337);
    assert_eq!(grounded_out.predictor_step_evals, 32 * 3 * 5);
    assert_eq!(grounded_out.ood_events, 0);
    assert!(!grounded_out.candidates.is_empty());
    assert!(grounded_out.candidates[0].max_prior_dist <= cem_cfg.r_ood);

    let ungrounded_planner = CemPlanner::new(cem_cfg, EnergyConfig::ungrounded_default());
    let ungrounded_out =
        ungrounded_planner.optimize(&mu, &mu, Some(&anchor), &boxes, EpsilonLevel::E001, 1337);
    assert_eq!(ungrounded_out.predictor_step_evals, 32 * 3 * 5);
    assert!(
        ungrounded_out.ood_events > 0,
        "D1 ungrounded repulsion should push selected candidates OOD"
    );
    assert!(ungrounded_out.candidates[0].max_prior_dist > cem_cfg.r_ood);

    // Determinism check
    let grounded_repeat =
        grounded_planner.optimize(&mu, &mu, Some(&anchor), &boxes, EpsilonLevel::E001, 1337);
    assert_eq!(grounded_out, grounded_repeat);
}

proptest! {
    #[test]
    fn prop_cem_counts_exact_predictor_step_evals_and_sorted_costs(
        samples in 1usize..16,
        horizon in 1usize..5,
        iterations in 1usize..4,
        seed in 0u64..10_000,
    ) {
        let mu = unit_center();
        let cem_cfg = CemConfig {
            samples,
            horizon,
            iterations,
            ..CemConfig::default()
        };
        let planner = CemPlanner::new(cem_cfg, EnergyConfig::grounded_default());
        let out = planner.optimize(
            &mu,
            &mu,
            Some(&mu),
            &[exclusion_at_center()],
            EpsilonLevel::E003,
            seed,
        );
        prop_assert_eq!(out.predictor_step_evals, samples * horizon * iterations);
        prop_assert_eq!(out.candidates.len(), samples);
        for w in out.candidates.windows(2) {
            prop_assert!(w[0].cost <= w[1].cost);
        }
    }
}
