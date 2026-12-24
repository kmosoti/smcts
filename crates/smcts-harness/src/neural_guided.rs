//! Planning by imagining the model's own habits.
//!
//! The CEM planner asks the policy only about the first move; later moves are close to random, so
//! a longer horizon imagines a longer random walk. Here every imagined move comes from the policy,
//! an imagined path stops where the model's noise gauge says it no longer knows what happens, and
//! the policy keeps a say in the final choice.

use crate::config::ControlMode;
use crate::neural_backend::NeuralPerfCounters;
use crate::neural_eval::{
    NeuralCemExtOpts, NeuralCemPlanInput, NeuralCemResult, neural_cem_plan_ext,
};
use crate::neural_eval_score::blend_policy_prior_probs;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::{RngCore, SeedableRng};
use smcts_jepa::{NEURAL_LATENT_DIM, domain_action_count};

/// Discount the value head was trained with (`harvest_rich_zendo::MC_GAMMA`).
const GAMMA: f32 = crate::harvest_rich_zendo::MC_GAMMA;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlannerMode {
    /// Cross-entropy search with random later moves (Phase 1 behaviour).
    #[default]
    Cem,
    /// No planning: one draw from the policy. The baseline a planner has to beat.
    Policy,
    /// Imagine the policy's own future for each first move it considers.
    Guided,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlannerOptions {
    pub mode: PlannerMode,
    /// How far the policy's own odds outweigh what was imagined; 0 ignores the policy.
    pub prior_weight: f32,
    /// Stop an imagined path once the noise gauge passes this reading; 0 never stops.
    pub noise_limit: f32,
}

impl PlannerOptions {
    /// Parses `cem`, `policy`, or `guided[:prior_weight[:noise_limit]]`.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        let mut parts = s.trim().split(':');
        let mode = match parts.next()? {
            "cem" => PlannerMode::Cem,
            "policy" => PlannerMode::Policy,
            "guided" => PlannerMode::Guided,
            _ => return None,
        };
        let mut number = || match parts.next() {
            None => Some(0.0),
            Some(v) if mode == PlannerMode::Guided => {
                v.parse().ok().filter(|x: &f32| x.is_finite() && *x >= 0.0)
            }
            Some(_) => None,
        };
        let (prior_weight, noise_limit) = (number()?, number()?);
        parts.next().is_none().then_some(Self {
            mode,
            prior_weight,
            noise_limit,
        })
    }
}

fn draw(probs: &[f32], rng: &mut ChaCha8Rng) -> usize {
    let mut left = (rng.next_u64() >> 40) as f32 / 16_777_216.0 * probs.iter().sum::<f32>();
    let mut last = 0;
    for (a, &p) in probs.iter().enumerate() {
        if p > 0.0 {
            last = a;
            left -= p;
            if left < 0.0 {
                break;
            }
        }
    }
    last
}

/// Chooses an action with the configured planner. Falls back to CEM without a policy head.
pub fn plan_action(
    inp: &NeuralCemPlanInput<'_>,
    ext: &NeuralCemExtOpts,
    plan: PlannerOptions,
    perf: &mut NeuralPerfCounters,
) -> Result<NeuralCemResult, String> {
    if plan.mode == PlannerMode::Cem || inp.control_mode != ControlMode::Neural {
        return neural_cem_plan_ext(inp, ext, perf);
    }
    let policy = |z: &[f32; NEURAL_LATENT_DIM],
                  mask: Option<&[bool]>,
                  perf: &mut NeuralPerfCounters|
     -> Result<Option<Vec<f32>>, String> {
        let logits = inp.backend.predict_policy_domain(z, inp.domain_id, perf)?;
        Ok(logits.map(|l| {
            let mut row = vec![0.0; domain_action_count(inp.domain_id)];
            blend_policy_prior_probs(&mut row, &l, 1.0, mask);
            row
        }))
    };
    let Some(first) = policy(inp.z_curr, inp.allowed_actions, perf)? else {
        return neural_cem_plan_ext(inp, ext, perf);
    };
    let mut rng = ChaCha8Rng::seed_from_u64(inp.seed);
    let done = |action: usize, evals: usize, feas: f32| NeuralCemResult {
        actions: vec![action],
        evals,
        ood_hits: 0,
        best_cell: inp.backend.ckpt().project_to_cell(inp.z_curr),
        best_feas: feas,
        max_disagreement: 0.0,
        disagreement_stop: false,
        samples_2d: Vec::new(),
    };
    // First moves worth a thought: whatever the policy gives at least one chance in a hundred.
    let options: Vec<usize> = (0..first.len()).filter(|&a| first[a] >= 0.01).collect();
    if plan.mode == PlannerMode::Policy || options.len() < 2 {
        return Ok(done(draw(&first, &mut rng), 0, 0.5));
    }

    let paths = ((inp.budget as usize) / 2).clamp(16, 64).max(options.len());
    let start: Vec<usize> = (0..paths).map(|i| options[i % options.len()]).collect();
    let mut z = vec![*inp.z_curr; paths];
    let mut acts = start.clone();
    // Reward so far, value where the path ends, and first-step feasibility.
    let (mut gain, mut tail) = (vec![0.0f32; paths], vec![0.0f32; paths]);
    let mut feas = vec![0.0f32; paths];
    let mut live: Vec<usize> = (0..paths).collect();
    let (mut scale, mut evals) = (1.0f32, 0usize);
    for t in 0..inp.horizon.max(1) {
        let from: Vec<_> = live.iter().map(|&i| z[i]).collect();
        let moves: Vec<_> = live.iter().map(|&i| acts[i]).collect();
        let preds = inp
            .backend
            .predict_batch_domain(&from, &moves, inp.domain_id, perf)?;
        evals += preds.len();
        let mut still = Vec::with_capacity(live.len());
        for (&i, p) in live.iter().zip(&preds) {
            if t == 0 {
                feas[i] = p.feasibility_prob;
            }
            // Past the edge of what it knows, a prediction is worth less than no prediction.
            let lost = plan.noise_limit > 0.0 && p.denoiser_penalty > plan.noise_limit;
            if lost && t > 0 {
                continue;
            }
            gain[i] += scale * p.reward;
            tail[i] = scale * GAMMA * p.value.clamp(-4.0, 4.0);
            z[i] = p.z_next;
            if !lost && t + 1 < inp.horizon {
                acts[i] = draw(&policy(&z[i], None, perf)?.unwrap_or_default(), &mut rng);
                still.push(i);
            }
        }
        live = still;
        scale *= GAMMA;
        if live.is_empty() {
            break;
        }
    }
    // Tilt the policy's odds by what was imagined instead of always taking the top score, which
    // repeats itself and paces. Weight 0 is the plain top score; a large weight is the policy.
    let score = |a: usize| {
        let mine: Vec<usize> = (0..paths).filter(|&i| start[i] == a).collect();
        let sum: f32 = mine.iter().map(|&i| gain[i] + tail[i]).sum();
        sum / mine.len() as f32
    };
    let scores: Vec<f32> = options.iter().map(|&a| score(a)).collect();
    let top = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let best = if plan.prior_weight > 0.0 {
        let mut odds = vec![0.0f32; first.len()];
        for (&a, &s) in options.iter().zip(&scores) {
            odds[a] = first[a] * ((s - top) / plan.prior_weight).max(-30.0).exp();
        }
        draw(&odds, &mut rng)
    } else {
        options[scores.iter().position(|&s| s >= top).unwrap_or(0)]
    };
    let ease = start
        .iter()
        .position(|&a| a == best)
        .map_or(0.5, |i| feas[i]);
    Ok(done(best, evals, ease))
}
