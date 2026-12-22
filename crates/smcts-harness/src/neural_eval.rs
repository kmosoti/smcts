use crate::a2ui::ContinuousLatentModel;
use crate::config::{AblationConfig, ControlMode, TaskKind};
use crate::live_emitter::LiveEmitter;
pub use crate::neural_backend::{
    NeuralBackend, NeuralPerfCounters, NeuralRunOptions, compute_ensemble_disagreement,
};
use crate::neural_crafter::run_neural_crafter;
use crate::neural_zendo::run_neural_zendo;
use crate::telemetry::PilotRecord;
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_core::types::CellId;
use smcts_jepa::embed::l2_distance_sq;
use smcts_jepa::{
    ACTION_DIM, ExclusionBox, LatentVec, NEURAL_LATENT_DIM, blend_prior_anchor, evaluate_energy,
    point_in_exclusion_padded,
};
use std::collections::BTreeMap;

pub struct NeuralCemPlanInput<'a> {
    pub backend: &'a NeuralBackend<'a>,
    pub ensemble: &'a [NeuralBackend<'a>],
    pub domain_id: u8,
    pub z_curr: &'a [f32; NEURAL_LATENT_DIM],
    pub mu_prior: &'a LatentVec,
    pub goal_anchor: Option<&'a LatentVec>,
    pub exclusions: &'a [ExclusionBox],
    pub cfg: AblationConfig,
    pub conformal_r: f32,
    pub annealed: bool,
    pub control_mode: ControlMode,
    pub hint_action: Option<usize>,
    pub denoiser_weight: f32,
    pub disagreement_threshold: f32,
    pub budget: u32,
    pub horizon: usize,
    pub seed: u64,
}

pub struct NeuralCemResult {
    pub actions: Vec<usize>,
    pub evals: usize,
    pub ood_hits: usize,
    pub best_cell: LatentVec,
    pub best_feas: f32,
    pub max_disagreement: f32,
    pub disagreement_stop: bool,
    pub samples_2d: Vec<[f32; 3]>,
}

#[must_use]
pub fn point_in_exclusions(exclusions: &[ExclusionBox], z: &LatentVec) -> bool {
    exclusions
        .iter()
        .any(|b| point_in_exclusion_padded(z, b, 0.0))
}

pub fn neural_cem_plan(
    inp: &NeuralCemPlanInput<'_>,
    perf: &mut NeuralPerfCounters,
) -> Result<NeuralCemResult, String> {
    let ckpt = inp.backend.ckpt();
    // Compute-matched rollout budget across all configs (zero warm_start/stale multipliers).
    let samples = ((inp.budget as usize) / 2).clamp(16, 64);
    let iters = 2usize;
    let mut rng = ChaCha8Rng::seed_from_u64(inp.seed);

    if inp.control_mode == ControlMode::Random {
        let actions: Vec<usize> = (0..inp.horizon)
            .map(|_| (rng.next_u64() as usize) % ACTION_DIM)
            .collect();
        return Ok(NeuralCemResult {
            actions,
            evals: 0,
            ood_hits: 0,
            best_cell: ckpt.project_to_cell(inp.z_curr),
            best_feas: 0.5,
            max_disagreement: 0.0,
            disagreement_stop: false,
            samples_2d: Vec::new(),
        });
    }

    let mut probs = vec![[1.0f32 / ACTION_DIM as f32; ACTION_DIM]; inp.horizon];
    if let Some(hint) = inp.hint_action {
        let h_idx = hint % ACTION_DIM;
        probs[0][h_idx] += 0.5;
        let sum: f32 = probs[0].iter().sum();
        for p in &mut probs[0] {
            *p /= sum;
        }
    }

    let mut best_actions = vec![0usize; inp.horizon];
    let mut best_score = f32::INFINITY;
    let mut best_cell = ckpt.project_to_cell(inp.z_curr);
    let mut best_feas = 0.0f32;
    let mut samples_2d = Vec::new();
    let mut evals = 0usize;
    let mut ood_hits = 0usize;
    let mut max_disagreement = 0.0f32;
    let mut disagreement_stop = false;

    let mut energy_cfg = inp.cfg.energy_config(inp.conformal_r);
    if inp.annealed {
        energy_cfg.grounded = true;
    }
    if inp.control_mode == ControlMode::NoEnergy {
        energy_cfg.manifold_weight = 0.0;
        energy_cfg.repulse_weight = 0.0;
        energy_cfg.conformal_radius = 0.0;
    }
    let eff_mu = if inp.annealed {
        blend_prior_anchor(inp.mu_prior, inp.goal_anchor, 0.35)
    } else {
        *inp.mu_prior
    };
    // Unified OOD threshold across ALL configs (no D1 p95 vs D2 p99 asymmetry).
    let norm_cap = ckpt.sigreg_stats.p99_norm.max(12.0);
    let den_w = inp.denoiser_weight.max(0.0);

    for _ in 0..iters {
        let mut seqs: Vec<Vec<usize>> = Vec::with_capacity(samples);
        for _ in 0..samples {
            let mut seq = Vec::with_capacity(inp.horizon);
            for step_p in &probs {
                let u = ((rng.next_u64() >> 40) as f32) / 16_777_216.0;
                let mut acc = 0.0f32;
                let mut chosen = 0usize;
                for (a, &p) in step_p.iter().enumerate() {
                    acc += p;
                    if u <= acc {
                        chosen = a;
                        break;
                    }
                }
                seq.push(chosen);
            }
            seqs.push(seq);
        }

        let mut z_batch = vec![*inp.z_curr; samples];
        let mut rew_sums = vec![0.0f32; samples];
        let mut den_sums = vec![0.0f32; samples];
        let mut min_feas = vec![1.0f32; samples];
        let mut ood_flags = vec![false; samples];

        for t in 0..inp.horizon {
            let step_acts: Vec<usize> = seqs.iter().map(|s| s[t]).collect();
            let preds =
                inp.backend
                    .predict_batch_domain(&z_batch, &step_acts, inp.domain_id, perf)?;
            evals += preds.len();

            if inp.disagreement_threshold > 0.0 && !inp.ensemble.is_empty() {
                let mut all_p = Vec::with_capacity(1 + inp.ensemble.len());
                all_p.push(preds.clone());
                for peer in inp.ensemble {
                    let pp =
                        peer.predict_batch_domain(&z_batch, &step_acts, inp.domain_id, perf)?;
                    evals += pp.len();
                    all_p.push(pp);
                }
                let dis = compute_ensemble_disagreement(&all_p);
                let step_max = dis.into_iter().fold(0.0f32, f32::max);
                if step_max > max_disagreement {
                    max_disagreement = step_max;
                }
                if step_max > inp.disagreement_threshold {
                    disagreement_stop = true;
                    perf.disagreement_stops += 1;
                }
            }

            for (i, pred) in preds.into_iter().enumerate() {
                z_batch[i] = pred.z_next;
                rew_sums[i] += pred.reward + 0.2 * pred.progress_readout;
                den_sums[i] += pred.denoiser_penalty;
                min_feas[i] = min_feas[i].min(pred.feasibility_prob);
                let z_norm = z_batch[i].iter().map(|&v| v * v).sum::<f32>().sqrt();
                if z_norm > norm_cap {
                    ood_flags[i] = true;
                }
            }
            if disagreement_stop {
                break;
            }
        }

        let mean_den = den_sums.iter().copied().sum::<f32>() / (samples.max(1) as f32);
        let den_active = mean_den.is_finite() && mean_den > 1e-6;
        let mut scored: Vec<(f32, usize, LatentVec, bool)> = Vec::with_capacity(samples);
        for i in 0..samples {
            if ood_flags[i] {
                ood_hits += 1;
            }
            let z_cell = ckpt.project_to_cell(&z_batch[i]);
            let e = if inp.control_mode == ControlMode::NoEnergy {
                0.0f32
            } else {
                evaluate_energy(
                    &z_cell,
                    &eff_mu,
                    inp.goal_anchor,
                    inp.exclusions,
                    &energy_cfg,
                )
            };
            let den_term = if den_active {
                den_sums[i] / mean_den
            } else {
                0.0
            };
            let score = e - 0.5 * rew_sums[i]
                + den_w * den_term
                + if min_feas[i] < 0.25 { 1.5 } else { 0.0 };
            if score < best_score {
                best_score = score;
                best_actions = seqs[i].clone();
                best_cell = z_cell;
                best_feas = min_feas[i];
            }
            scored.push((score, i, z_cell, ood_flags[i]));
        }

        scored.sort_by(|a, b| a.0.total_cmp(&b.0));
        samples_2d = scored
            .iter()
            .take(12)
            .map(|&(_, _, zc, is_ood)| [zc[0], zc[1], if is_ood { 1.0 } else { 0.0 }])
            .collect();
        if disagreement_stop {
            break;
        }
        let elite = (samples / 4).max(2);
        for (t, prob_row) in probs.iter_mut().enumerate() {
            let mut counts = [0.25f32; ACTION_DIM];
            for &(_, idx, _, _) in scored.iter().take(elite) {
                counts[seqs[idx][t] % ACTION_DIM] += 1.0;
            }
            let sum: f32 = counts.iter().sum();
            for (slot, &c) in prob_row.iter_mut().zip(counts.iter()) {
                *slot = c / sum;
            }
        }
    }

    Ok(NeuralCemResult {
        actions: best_actions,
        evals,
        ood_hits,
        best_cell,
        best_feas,
        max_disagreement,
        disagreement_stop,
        samples_2d,
    })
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

#[allow(clippy::too_many_arguments)]
pub fn run_neural_episode(
    backend: &NeuralBackend<'_>,
    ensemble: &[NeuralBackend<'_>],
    task: TaskKind,
    config: AblationConfig,
    opts: NeuralRunOptions,
    max_budget: u32,
    seed: u64,
    perf: &mut NeuralPerfCounters,
    emitter: Option<&mut LiveEmitter>,
) -> Result<Vec<PilotRecord>, String> {
    match task {
        TaskKind::Crafter(ct) => run_neural_crafter(
            backend, ensemble, ct, config, opts, max_budget, seed, perf, emitter,
        ),
        TaskKind::Zendo(zf) => run_neural_zendo(
            backend, ensemble, zf, config, opts, max_budget, seed, perf, emitter,
        ),
    }
}
