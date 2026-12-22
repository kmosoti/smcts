use crate::a2ui::ContinuousLatentModel;
use crate::config::{AblationConfig, TaskKind};
use crate::live_emitter::LiveEmitter;
use crate::neural_crafter::run_neural_crafter;
use crate::neural_zendo::run_neural_zendo;
use crate::telemetry::PilotRecord;
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use smcts_core::types::CellId;
use smcts_jepa::{
    ACTION_DIM, ExclusionBox, JepaCheckpoint, LatentVec, NEURAL_LATENT_DIM, NeuralStepOutput,
    OBS_INPUT_DIM, blend_prior_anchor, evaluate_energy,
};
use std::collections::BTreeMap;
use std::time::Instant;

#[derive(Debug, Default, Clone, Copy)]
pub struct NeuralPerfCounters {
    pub encode_calls: usize,
    pub batch_calls: usize,
    pub infer_ns: u64,
}

pub enum NeuralBackend<'a> {
    Cpu(&'a JepaCheckpoint),
    #[cfg(feature = "neural-burn")]
    Burn {
        ckpt: &'a JepaCheckpoint,
        rt: &'a smcts_jepa::neural_burn::NeuralBurnRuntime,
    },
}

impl<'a> NeuralBackend<'a> {
    #[must_use]
    pub const fn ckpt(&self) -> &'a JepaCheckpoint {
        match self {
            Self::Cpu(c) => c,
            #[cfg(feature = "neural-burn")]
            Self::Burn { ckpt, .. } => ckpt,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Cpu(_) => "cpu",
            #[cfg(feature = "neural-burn")]
            Self::Burn { rt, .. } => {
                if rt.is_cuda() {
                    "burn-cuda"
                } else {
                    "burn-flex"
                }
            }
        }
    }

    pub fn encode(
        &self,
        obs: &[f32; OBS_INPUT_DIM],
        perf: &mut NeuralPerfCounters,
    ) -> Result<[f32; NEURAL_LATENT_DIM], String> {
        let t0 = Instant::now();
        let out: [f32; NEURAL_LATENT_DIM] = match self {
            Self::Cpu(c) => c.encode_cpu(obs),
            #[cfg(feature = "neural-burn")]
            Self::Burn { rt, .. } => rt.encode_single(obs)?,
        };
        perf.encode_calls += 1;
        perf.infer_ns += t0.elapsed().as_nanos() as u64;
        Ok(out)
    }

    pub fn predict_batch(
        &self,
        z_batch: &[[f32; NEURAL_LATENT_DIM]],
        actions: &[usize],
        perf: &mut NeuralPerfCounters,
    ) -> Result<Vec<NeuralStepOutput>, String> {
        let t0 = Instant::now();
        let out: Vec<NeuralStepOutput> = match self {
            Self::Cpu(c) => z_batch
                .iter()
                .zip(actions.iter())
                .map(|(z, &a)| c.predict_step_cpu(z, a))
                .collect(),
            #[cfg(feature = "neural-burn")]
            Self::Burn { rt, .. } => rt.predict_batch(z_batch, actions)?,
        };
        perf.batch_calls += 1;
        perf.infer_ns += t0.elapsed().as_nanos() as u64;
        Ok(out)
    }
}

pub struct NeuralCemPlanInput<'a> {
    pub backend: &'a NeuralBackend<'a>,
    pub z_curr: &'a [f32; NEURAL_LATENT_DIM],
    pub mu_prior: &'a LatentVec,
    pub goal_anchor: Option<&'a LatentVec>,
    pub exclusions: &'a [ExclusionBox],
    pub cfg: AblationConfig,
    pub conformal_r: f32,
    pub annealed: bool,
    pub warm_start: bool,
    pub stale_budget_clauses: usize,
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
    pub samples_2d: Vec<[f32; 3]>,
}

#[must_use]
pub fn point_in_exclusions(exclusions: &[ExclusionBox], z: &LatentVec) -> bool {
    exclusions.iter().any(|b| {
        b.lo.iter()
            .zip(b.hi.iter())
            .zip(z.iter())
            .all(|((&l, &h), &zv)| zv >= l && zv <= h)
    })
}

pub fn neural_cem_plan(
    inp: &NeuralCemPlanInput<'_>,
    perf: &mut NeuralPerfCounters,
) -> Result<NeuralCemResult, String> {
    let ckpt = inp.backend.ckpt();
    let mut samples = ((inp.budget as usize) / 2).clamp(16, 64);
    let mut iters = 2usize;
    if inp.warm_start {
        samples = (samples / 2).max(12);
        iters = 1;
    }
    if inp.stale_budget_clauses > 0 {
        samples = (samples + 16).min(96);
    }
    let mut rng = ChaCha8Rng::seed_from_u64(inp.seed);
    let mut probs = vec![[1.0f32 / ACTION_DIM as f32; ACTION_DIM]; inp.horizon];
    let mut best_actions = vec![0usize; inp.horizon];
    let mut best_score = f32::INFINITY;
    let mut best_cell = ckpt.project_to_cell(inp.z_curr);
    let mut best_feas = 0.0f32;
    let mut samples_2d = Vec::new();
    let mut evals = 0usize;
    let mut ood_hits = 0usize;

    let mut energy_cfg = inp.cfg.energy_config(inp.conformal_r);
    if inp.annealed {
        energy_cfg.grounded = true;
    }
    let eff_mu = if inp.annealed {
        blend_prior_anchor(inp.mu_prior, inp.goal_anchor, 0.35)
    } else {
        *inp.mu_prior
    };
    let norm_cap = ckpt.sigreg_stats.p99_norm.max(12.0);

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
        let mut min_feas = vec![1.0f32; samples];
        let mut ood_flags = vec![false; samples];

        for t in 0..inp.horizon {
            let step_acts: Vec<usize> = seqs.iter().map(|s| s[t]).collect();
            let preds = inp.backend.predict_batch(&z_batch, &step_acts, perf)?;
            evals += preds.len();
            for (i, pred) in preds.into_iter().enumerate() {
                z_batch[i] = pred.z_next;
                rew_sums[i] += pred.reward + 0.2 * pred.progress_readout;
                min_feas[i] = min_feas[i].min(pred.feasibility_prob);
                let z_norm = z_batch[i].iter().map(|&v| v * v).sum::<f32>().sqrt();
                if z_norm > norm_cap
                    || (!energy_cfg.grounded && z_norm > ckpt.sigreg_stats.p95_norm)
                {
                    ood_flags[i] = true;
                }
            }
        }

        let mut scored: Vec<(f32, usize, LatentVec, bool)> = Vec::with_capacity(samples);
        for i in 0..samples {
            if ood_flags[i] {
                ood_hits += 1;
            }
            let z_cell = ckpt.project_to_cell(&z_batch[i]);
            let e = evaluate_energy(
                &z_cell,
                &eff_mu,
                inp.goal_anchor,
                inp.exclusions,
                &energy_cfg,
            );
            let score = e - 0.5 * rew_sums[i] + if min_feas[i] < 0.25 { 1.5 } else { 0.0 };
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
    let e_tot = evaluate_energy(z_cell, mu_prior, Some(z_cell), exclusions, &ecfg);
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
        e_prior: 0.5 * ecfg.manifold_weight * z_norm * z_norm,
        e_repulse: e_tot.max(0.0),
        energy_norm: e_tot,
        z_norm,
        conformal_radius: margin,
        ood_events,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn run_neural_episode(
    backend: &NeuralBackend<'_>,
    task: TaskKind,
    config: AblationConfig,
    annealed: bool,
    max_budget: u32,
    seed: u64,
    perf: &mut NeuralPerfCounters,
    emitter: Option<&mut LiveEmitter>,
) -> Result<Vec<PilotRecord>, String> {
    match task {
        TaskKind::Crafter(ct) => run_neural_crafter(
            backend, ct, config, annealed, max_budget, seed, perf, emitter,
        ),
        TaskKind::Zendo(zf) => run_neural_zendo(
            backend, zf, config, annealed, max_budget, seed, perf, emitter,
        ),
    }
}
