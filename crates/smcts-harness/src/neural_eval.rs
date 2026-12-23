use crate::config::{AblationConfig, ControlMode, TaskKind};
use crate::live_emitter::LiveEmitter;
pub use crate::neural_backend::{
    NeuralBackend, NeuralPerfCounters, NeuralRunOptions, compute_ensemble_disagreement,
};
use crate::neural_crafter::run_neural_crafter;
pub use crate::neural_eval_score::{
    CemScoreTerms, build_neural_latent_model, latent_progress_potential, point_in_exclusions,
    push_cell_witness, sample_cem_sequences, score_cem_candidate, update_cem_probs,
};
use crate::neural_zendo::run_neural_zendo;
use crate::telemetry::PilotRecord;
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_jepa::{
    ExclusionBox, LatentVec, NEURAL_LATENT_DIM, blend_prior_anchor, domain_action_count,
};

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
    pub allowed_actions: Option<&'a [bool]>,
    pub denoiser_weight: f32,
    pub disagreement_threshold: f32,
    pub potential_shaping: bool,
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

fn init_probs(n_act: usize, horizon: usize, allowed: Option<&[bool]>) -> Vec<Vec<f32>> {
    let mut row = vec![0.0f32; n_act];
    let mut open = 0usize;
    for (a, slot) in row.iter_mut().enumerate() {
        let ok = allowed.and_then(|m| m.get(a).copied()).unwrap_or(true);
        if ok {
            *slot = 1.0;
            open += 1;
        }
    }
    if open == 0 {
        row.fill(1.0 / (n_act.max(1) as f32));
    } else {
        for slot in &mut row {
            *slot /= open as f32;
        }
    }
    vec![row; horizon]
}

fn sample_allowed_action(n_act: usize, allowed: Option<&[bool]>, rng: &mut ChaCha8Rng) -> usize {
    if let Some(mask) = allowed {
        let open: Vec<usize> = (0..n_act)
            .filter(|&a| mask.get(a).copied().unwrap_or(false))
            .collect();
        if !open.is_empty() {
            return open[(rng.next_u64() as usize) % open.len()];
        }
    }
    (rng.next_u64() as usize) % n_act.max(1)
}

pub fn neural_cem_plan(
    inp: &NeuralCemPlanInput<'_>,
    perf: &mut NeuralPerfCounters,
) -> Result<NeuralCemResult, String> {
    let ckpt = inp.backend.ckpt();
    let n_act = domain_action_count(inp.domain_id);
    let samples = ((inp.budget as usize) / 2).clamp(16, 64);
    let iters = 2usize;
    let mut rng = ChaCha8Rng::seed_from_u64(inp.seed);

    if matches!(
        inp.control_mode,
        ControlMode::Random | ControlMode::RandomStep
    ) {
        let len = if inp.control_mode == ControlMode::RandomStep {
            1
        } else {
            inp.horizon
        };
        let actions: Vec<usize> = (0..len)
            .map(|_| sample_allowed_action(n_act, inp.allowed_actions, &mut rng))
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

    let mut probs = init_probs(n_act, inp.horizon, inp.allowed_actions);
    if let Some(hint) = inp.hint_action {
        let h_idx = hint % n_act;
        let ok = inp
            .allowed_actions
            .and_then(|m| m.get(h_idx).copied())
            .unwrap_or(true);
        if ok && !probs.is_empty() {
            probs[0][h_idx] += 0.5;
            let sum: f32 = probs[0].iter().sum();
            for p in &mut probs[0] {
                *p /= sum;
            }
        }
    }

    let mut best_actions = vec![0usize; inp.horizon];
    let mut best_score = f32::INFINITY;
    let mut best_cell = ckpt.project_to_cell(inp.z_curr);
    let mut best_feas = 0.0f32;
    let mut best_dis = 0.0f32;
    let mut samples_2d = Vec::new();
    let mut evals = 0usize;
    let mut ood_hits = 0usize;
    let mut max_disagreement = 0.0f32;

    let mut energy_cfg = inp.cfg.energy_config(inp.conformal_r);
    energy_cfg.bandwidth = 0.12;
    if inp.annealed {
        energy_cfg.grounded = true;
    }
    if inp.control_mode == ControlMode::NoEnergy {
        energy_cfg.manifold_weight = 0.0;
        if !inp.potential_shaping {
            energy_cfg.repulse_weight = 0.0;
            energy_cfg.conformal_radius = 0.0;
        }
    }
    let eff_mu = if inp.annealed {
        blend_prior_anchor(inp.mu_prior, inp.goal_anchor, 0.35)
    } else {
        *inp.mu_prior
    };
    let phi_0 = latent_progress_potential(inp.z_curr);
    let norm_cap = ckpt.sigreg_stats.p99_norm.max(12.0);
    let den_w = inp.denoiser_weight.max(0.0);

    for _ in 0..iters {
        let seqs = sample_cem_sequences(&probs, samples, &mut rng);

        let mut z_batch = vec![*inp.z_curr; samples];
        let mut rew_sums = vec![0.0f32; samples];
        let mut step_rew_sums = vec![0.0f32; samples];
        let mut phi_last = vec![phi_0; samples];
        let mut den_sums = vec![0.0f32; samples];
        let mut dis_sums = vec![0.0f32; samples];
        let mut min_feas = vec![1.0f32; samples];
        let mut ood_flags = vec![false; samples];
        let mut steps_taken = 0usize;

        for t in 0..inp.horizon {
            let step_acts: Vec<usize> = seqs.iter().map(|s| s[t]).collect();
            let preds =
                inp.backend
                    .predict_batch_domain(&z_batch, &step_acts, inp.domain_id, perf)?;
            evals += preds.len();
            steps_taken += 1;

            if !inp.ensemble.is_empty() {
                let mut all_p = Vec::with_capacity(1 + inp.ensemble.len());
                all_p.push(preds.clone());
                for peer in inp.ensemble {
                    let pp =
                        peer.predict_batch_domain(&z_batch, &step_acts, inp.domain_id, perf)?;
                    evals += pp.len();
                    all_p.push(pp);
                }
                let dis = compute_ensemble_disagreement(&all_p);
                for (i, &dv) in dis.iter().enumerate() {
                    dis_sums[i] += dv;
                    if dv > max_disagreement {
                        max_disagreement = dv;
                    }
                }
            }

            for (i, pred) in preds.into_iter().enumerate() {
                z_batch[i] = pred.z_next;
                rew_sums[i] += pred.reward + 0.2 * pred.progress_readout;
                step_rew_sums[i] += pred.reward;
                phi_last[i] = pred.progress_readout;
                den_sums[i] += pred.denoiser_penalty;
                min_feas[i] = min_feas[i].min(pred.feasibility_prob);
                let z_norm = z_batch[i].iter().map(|&v| v * v).sum::<f32>().sqrt();
                if z_norm > norm_cap {
                    ood_flags[i] = true;
                }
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
            let den_term = if den_active {
                den_sums[i] / mean_den
            } else {
                0.0
            };
            let dis_pen = if inp.ensemble.is_empty() {
                0.0
            } else {
                0.5 * dis_sums[i]
            };
            let score = score_cem_candidate(&CemScoreTerms {
                z_cell: &z_cell,
                eff_mu: &eff_mu,
                goal_anchor: inp.goal_anchor,
                exclusions: inp.exclusions,
                energy_cfg: &energy_cfg,
                control_mode: inp.control_mode,
                potential_shaping: inp.potential_shaping,
                rew_sum: rew_sums[i],
                step_rew_sum: step_rew_sums[i],
                phi_0,
                phi_end: phi_last[i],
                steps_taken,
                den_w,
                den_term,
                min_feas: min_feas[i],
                dis_pen,
            });
            if score < best_score {
                best_score = score;
                best_actions = seqs[i].clone();
                best_cell = z_cell;
                best_feas = min_feas[i];
                best_dis = dis_sums[i] / (steps_taken.max(1) as f32);
            }
            scored.push((score, i, z_cell, ood_flags[i]));
        }

        scored.sort_by(|a, b| a.0.total_cmp(&b.0));
        samples_2d = scored
            .iter()
            .take(12)
            .map(|&(_, _, zc, is_ood)| [zc[0], zc[1], if is_ood { 1.0 } else { 0.0 }])
            .collect();
        let elite = (samples / 4).max(2);
        update_cem_probs(&mut probs, &seqs, &scored, elite, inp.allowed_actions);
    }

    // Stop only if the *winning* candidate exceeds the disagreement threshold (not max over 64).
    let disagreement_stop = inp.disagreement_threshold > 0.0
        && !inp.ensemble.is_empty()
        && best_dis > inp.disagreement_threshold;
    if disagreement_stop {
        perf.disagreement_stops += 1;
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
