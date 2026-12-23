use crate::a2ui::ContinuousLatentModel;
use crate::config::{AblationConfig, ControlMode};
use crate::neural_eval::NeuralCemResult;
use smcts_core::types::CellId;
use smcts_jepa::checkpoint::PROGRESS_SLICE_START;
use smcts_jepa::embed::l2_distance_sq;
use smcts_jepa::energy::evaluate_energy_with_goal;
use smcts_jepa::{
    EnergyConfig, ExclusionBox, LatentVec, NEURAL_LATENT_DIM, evaluate_energy,
    point_in_exclusion_padded,
};
use std::collections::BTreeMap;

#[must_use]
pub fn point_in_exclusions(exclusions: &[ExclusionBox], z: &LatentVec) -> bool {
    exclusions
        .iter()
        .any(|b| point_in_exclusion_padded(z, b, 0.0))
}

/// Computes the same progress potential `Φ(z)` as `JepaCheckpoint`'s `progress_readout`.
#[must_use]
pub fn latent_progress_potential(z: &[f32; NEURAL_LATENT_DIM]) -> f32 {
    let sum: f32 = z[PROGRESS_SLICE_START..NEURAL_LATENT_DIM].iter().sum();
    let mean = sum / (NEURAL_LATENT_DIM - PROGRESS_SLICE_START) as f32;
    1.0 / (1.0 + (-mean.clamp(-30.0, 30.0)).exp())
}

pub struct CemScoreTerms<'a> {
    pub z_cell: &'a LatentVec,
    pub eff_mu: &'a LatentVec,
    pub goal_anchor: Option<&'a LatentVec>,
    pub exclusions: &'a [ExclusionBox],
    pub energy_cfg: &'a EnergyConfig,
    pub control_mode: ControlMode,
    pub potential_shaping: bool,
    pub rew_sum: f32,
    pub step_rew_sum: f32,
    pub phi_0: f32,
    pub phi_end: f32,
    pub steps_taken: usize,
    pub den_w: f32,
    pub den_term: f32,
    pub min_feas: f32,
    pub dis_pen: f32,
}

#[must_use]
pub fn score_cem_candidate(t: &CemScoreTerms<'_>) -> f32 {
    let feas_pen = if t.min_feas < 0.25 { 1.5 } else { 0.0 };
    if t.potential_shaping {
        let delta_phi = t.phi_end - t.phi_0;
        let step_cost = 0.02 * (t.steps_taken as f32);
        let energy_term = if t.control_mode == ControlMode::NoEnergy {
            let rep_cfg = EnergyConfig {
                manifold_weight: 0.0,
                grounded: true,
                ..*t.energy_cfg
            };
            let e_rep = evaluate_energy(t.z_cell, t.eff_mu, None, t.exclusions, &rep_cfg);
            let goal_dist = t
                .goal_anchor
                .map_or(0.0, |g| l2_distance_sq(t.z_cell, g).sqrt());
            e_rep + 0.5 * goal_dist
        } else {
            evaluate_energy_with_goal(
                t.z_cell,
                t.eff_mu,
                t.goal_anchor,
                0.25,
                0.6,
                t.exclusions,
                t.energy_cfg,
            )
        };
        energy_term - 0.5 * t.step_rew_sum - 2.0 * delta_phi
            + step_cost
            + t.den_w * t.den_term
            + t.dis_pen
            + feas_pen
    } else {
        let e = if t.control_mode == ControlMode::NoEnergy {
            0.0f32
        } else {
            evaluate_energy_with_goal(
                t.z_cell,
                t.eff_mu,
                t.goal_anchor,
                0.25,
                0.6,
                t.exclusions,
                t.energy_cfg,
            )
        };
        e - 0.5 * t.rew_sum + t.den_w * t.den_term + t.dis_pen + feas_pen
    }
}

pub fn push_cell_witness(
    map: &mut BTreeMap<CellId, Vec<([f32; 24], bool)>>,
    cell_id: CellId,
    pt: [f32; 24],
    ok: bool,
) {
    let entry = map.entry(cell_id).or_default();
    if entry.len() >= 16 {
        entry.remove(0);
    }
    entry.push((pt, ok));
}

#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn build_neural_latent_model(
    z_neural: &[f32; NEURAL_LATENT_DIM],
    z_cell: &LatentVec,
    mu_prior: &LatentVec,
    cem_res: &NeuralCemResult,
    exclusions: &[ExclusionBox],
    config: AblationConfig,
    margin: f32,
    ood_events: usize,
) -> ContinuousLatentModel {
    let ecfg = config.energy_config(margin);
    let e_tot = evaluate_energy(
        z_cell,
        mu_prior,
        Some(&cem_res.best_cell),
        exclusions,
        &ecfg,
    );
    let e_prior_cell = 0.5 * ecfg.manifold_weight.max(0.0) * l2_distance_sq(z_cell, mu_prior);
    let z_norm = z_neural.iter().map(|&v| v * v).sum::<f32>().sqrt();
    ContinuousLatentModel {
        z_current_2d: [z_cell[0], z_cell[1]],
        mu_prior_2d: [mu_prior[0], mu_prior[1]],
        goal_anchor_2d: [cem_res.best_cell[0], cem_res.best_cell[1]],
        cem_samples_2d: cem_res.samples_2d.clone(),
        exclusions_2d: exclusions
            .iter()
            .map(|b| [b.lo[0], b.lo[1], b.hi[0], b.hi[1]])
            .collect(),
        e_prior: e_prior_cell,
        e_repulse: (e_tot - e_prior_cell).max(0.0),
        energy_norm: e_tot,
        z_norm,
        conformal_radius: margin,
        ood_events,
    }
}

pub fn sample_cem_sequences(
    probs: &[Vec<f32>],
    samples: usize,
    rng: &mut rand_chacha::ChaCha8Rng,
) -> Vec<Vec<usize>> {
    use rand::RngCore;
    let mut seqs: Vec<Vec<usize>> = Vec::with_capacity(samples);
    for _ in 0..samples {
        let mut seq = Vec::with_capacity(probs.len());
        for step_p in probs {
            let u = ((rng.next_u64() >> 40) as f32) / 16_777_216.0;
            let mut acc = 0.0f32;
            let mut chosen = step_p.iter().rposition(|&p| p > 0.0).unwrap_or(0);
            for (a, &p) in step_p.iter().enumerate() {
                acc += p;
                if p > 0.0 && u <= acc {
                    chosen = a;
                    break;
                }
            }
            seq.push(chosen);
        }
        seqs.push(seq);
    }
    seqs
}

pub fn update_cem_probs(
    probs: &mut [Vec<f32>],
    seqs: &[Vec<usize>],
    scored: &[(f32, usize, LatentVec, bool)],
    elite: usize,
    allowed_actions: Option<&[bool]>,
) {
    for (t, prob_row) in probs.iter_mut().enumerate() {
        let n_act = prob_row.len();
        let mut counts = vec![0.0f32; n_act];
        for (a, slot) in counts.iter_mut().enumerate() {
            let ok = allowed_actions
                .and_then(|m| m.get(a).copied())
                .unwrap_or(true);
            if ok {
                *slot = 0.25;
            }
        }
        for &(_, idx, _, _) in scored.iter().take(elite) {
            let a = seqs[idx][t] % n_act;
            let ok = allowed_actions
                .and_then(|m| m.get(a).copied())
                .unwrap_or(true);
            if ok {
                counts[a] += 1.0;
            }
        }
        let sum: f32 = counts.iter().sum();
        if sum > 0.0 {
            for (slot, &c) in prob_row.iter_mut().zip(counts.iter()) {
                *slot = c / sum;
            }
        }
    }
}
