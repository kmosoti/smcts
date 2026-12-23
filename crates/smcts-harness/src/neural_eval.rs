use crate::config::{AblationConfig, ControlMode, TaskKind};
use crate::live_emitter::LiveEmitter;
pub use crate::neural_backend::{
    NeuralBackend, NeuralPerfCounters, NeuralRunOptions, compute_ensemble_disagreement,
};
use crate::neural_crafter::run_neural_crafter;
use crate::neural_eval_rollout::rollout_sequences;
pub use crate::neural_eval_score::{
    CemScoreTerms, blend_policy_prior_probs, build_neural_latent_model, latent_progress_potential,
    point_in_exclusions, push_cell_witness, sample_cem_sequences, score_cem_candidate,
    score_cem_candidate_ext, update_cem_probs,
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

#[derive(Debug, Clone, Copy, Default)]
pub struct NeuralCemExtOpts {
    pub exact_enum: bool,
    pub value_weight: f32,
    pub policy_weight: f32,
    pub feas_log_weight: f32,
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
        if allowed.and_then(|m| m.get(a).copied()).unwrap_or(true) {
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
    neural_cem_plan_ext(inp, &NeuralCemExtOpts::default(), perf)
}

pub fn neural_cem_plan_ext(
    inp: &NeuralCemPlanInput<'_>,
    ext: &NeuralCemExtOpts,
    perf: &mut NeuralPerfCounters,
) -> Result<NeuralCemResult, String> {
    let ckpt = inp.backend.ckpt();
    let n_act = domain_action_count(inp.domain_id);
    let samples = ((inp.budget as usize) / 2).clamp(16, 64);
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
    let pol_logits = if ext.policy_weight > 0.0 {
        inp.backend
            .predict_policy_domain(inp.z_curr, inp.domain_id, perf)?
    } else {
        None
    };
    if let Some(ref logits) = pol_logits
        && !probs.is_empty()
    {
        blend_policy_prior_probs(
            &mut probs[0],
            logits,
            ext.policy_weight,
            inp.allowed_actions,
        );
    }
    if let Some(hint) = inp.hint_action {
        let h_idx = hint % n_act;
        if inp
            .allowed_actions
            .and_then(|m| m.get(h_idx).copied())
            .unwrap_or(true)
            && !probs.is_empty()
        {
            let boost = if ext.policy_weight > 0.0 { 0.15 } else { 0.5 };
            probs[0][h_idx] += boost;
            let sum: f32 = probs[0].iter().sum();
            for p in &mut probs[0] {
                *p /= sum;
            }
        }
    }

    let exact_1step = ext.exact_enum && inp.horizon == 1;
    let iters = if exact_1step { 1usize } else { 2usize };
    let mut best_actions = vec![0usize; inp.horizon];
    let mut best_score = f32::INFINITY;
    let mut best_cell = ckpt.project_to_cell(inp.z_curr);
    let mut best_feas = 0.0f32;
    let mut best_dis = 0.0f32;
    let mut samples_2d = Vec::new();
    let (mut evals, mut ood_hits, mut max_disagreement) = (0usize, 0usize, 0.0f32);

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
        let seqs: Vec<Vec<usize>> = if exact_1step {
            let mut all: Vec<Vec<usize>> = (0..n_act)
                .filter(|&a| {
                    inp.allowed_actions
                        .and_then(|m| m.get(a).copied())
                        .unwrap_or(true)
                })
                .map(|a| vec![a])
                .collect();
            if all.is_empty() {
                all = (0..n_act).map(|a| vec![a]).collect();
            }
            all
        } else {
            sample_cem_sequences(&probs, samples, &mut rng)
        };
        let n_seq = seqs.len();
        let ro = rollout_sequences(inp, &seqs, phi_0, norm_cap, perf)?;
        evals += ro.evals;
        max_disagreement = max_disagreement.max(ro.max_disagreement);
        let mean_den = ro.den_sums.iter().copied().sum::<f32>() / (n_seq.max(1) as f32);
        let den_active = mean_den.is_finite() && mean_den > 1e-6;
        let mut scored: Vec<(f32, usize, LatentVec, bool)> = Vec::with_capacity(n_seq);
        for i in 0..n_seq {
            if ro.ood_flags[i] {
                ood_hits += 1;
            }
            let z_cell = ckpt.project_to_cell(&ro.z_end[i]);
            let den_term = if den_active {
                ro.den_sums[i] / mean_den
            } else {
                0.0
            };
            let dis_pen = if inp.ensemble.is_empty() {
                0.0
            } else {
                0.5 * ro.dis_sums[i]
            };
            let mut score = score_cem_candidate_ext(
                &CemScoreTerms {
                    z_cell: &z_cell,
                    eff_mu: &eff_mu,
                    goal_anchor: inp.goal_anchor,
                    exclusions: inp.exclusions,
                    energy_cfg: &energy_cfg,
                    control_mode: inp.control_mode,
                    potential_shaping: inp.potential_shaping,
                    rew_sum: ro.rew_sums[i],
                    step_rew_sum: ro.step_rew_sums[i],
                    phi_0,
                    phi_end: ro.phi_end[i],
                    steps_taken: inp.horizon,
                    den_w,
                    den_term,
                    min_feas: ro.min_feas[i],
                    dis_pen,
                },
                ro.value_end[i],
                ext.value_weight,
                ro.log_feas_sums[i],
                ext.feas_log_weight,
            );
            if exact_1step && pol_logits.is_some() {
                score -= 0.5 * ext.policy_weight * probs[0][seqs[i][0] % n_act];
            }
            if score < best_score {
                best_score = score;
                best_actions = seqs[i].clone();
                best_cell = z_cell;
                best_feas = ro.min_feas[i];
                best_dis = ro.dis_sums[i] / (inp.horizon.max(1) as f32);
            }
            scored.push((score, i, z_cell, ro.ood_flags[i]));
        }
        scored.sort_by(|a, b| a.0.total_cmp(&b.0));
        samples_2d = scored
            .iter()
            .take(12)
            .map(|&(_, _, zc, is_ood)| [zc[0], zc[1], if is_ood { 1.0 } else { 0.0 }])
            .collect();
        if !exact_1step {
            let elite = (n_seq / 4).max(2);
            update_cem_probs(&mut probs, &seqs, &scored, elite, inp.allowed_actions);
        }
    }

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
