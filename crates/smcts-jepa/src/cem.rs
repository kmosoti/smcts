use crate::embed::{LATENT_DIM, LatentVec, l2_distance};
use crate::energy::{EnergyConfig, ExclusionBox, evaluate_energy_with_goal};
use crate::world_model::{EpsilonLevel, predict_step};
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CemConfig {
    pub samples: usize,
    pub horizon: usize,
    pub iterations: usize,
    pub elite_frac: f32,
    pub init_std: f32,
    pub r_ood: f32,
    pub goal_weight: f32,
    pub goal_bandwidth: f32,
    pub reward_weight: f32,
    pub action_count: usize,
}

impl Default for CemConfig {
    fn default() -> Self {
        Self {
            samples: 32,
            horizon: 3,
            iterations: 4,
            elite_frac: 0.25,
            init_std: 0.5,
            r_ood: 3.0,
            goal_weight: 0.8,
            goal_bandwidth: 0.6,
            reward_weight: 0.1,
            action_count: 17,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CemCandidate {
    pub actions: Vec<usize>,
    pub terminal_z: LatentVec,
    pub max_prior_dist: f32,
    pub energy: f32,
    pub total_reward: f32,
    pub cost: f32,
    pub is_ood: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CemOutcome {
    pub candidates: Vec<CemCandidate>,
    pub predictor_step_evals: usize,
    pub ood_events: usize,
    pub false_affordances_seen: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CemPlanner {
    pub cem: CemConfig,
    pub energy: EnergyConfig,
}

impl CemPlanner {
    pub fn new(cem: CemConfig, energy: EnergyConfig) -> Self {
        Self { cem, energy }
    }

    pub fn optimize(
        &self,
        z_start: &LatentVec,
        mu_prior: &LatentVec,
        goal_anchor: Option<&LatentVec>,
        exclusions: &[ExclusionBox],
        epsilon: EpsilonLevel,
        seed: u64,
    ) -> CemOutcome {
        let expected_evals = self
            .cem
            .samples
            .saturating_mul(self.cem.horizon)
            .saturating_mul(self.cem.iterations);
        if self.cem.samples == 0 || self.cem.horizon == 0 || self.cem.iterations == 0 {
            return CemOutcome {
                candidates: Vec::new(),
                predictor_step_evals: expected_evals,
                ood_events: 0,
                false_affordances_seen: 0,
            };
        }

        let horizon = self.cem.horizon;
        let samples = self.cem.samples;
        let action_count = self.cem.action_count.max(1);
        let elite_count =
            ((samples as f32 * self.cem.elite_frac).ceil() as usize).clamp(1, samples);

        let mut mean = vec![[0.0f32; LATENT_DIM]; horizon];
        let mut std = vec![[self.cem.init_std.max(1e-2); LATENT_DIM]; horizon];
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut evals = 0usize;
        let mut false_affordances_seen = 0usize;
        let mut final_candidates = Vec::with_capacity(samples);

        for iter in 0..self.cem.iterations {
            let mut batch_controls: Vec<Vec<LatentVec>> = Vec::with_capacity(samples);
            let mut batch_candidates: Vec<CemCandidate> = Vec::with_capacity(samples);

            for s in 0..samples {
                let mut z_curr = *z_start;
                let mut controls = Vec::with_capacity(horizon);
                let mut actions = Vec::with_capacity(horizon);
                let mut total_energy = 0.0f32;
                let mut total_reward = 0.0f32;
                let mut max_prior_dist = 0.0f32;
                let mut z_last = z_curr;

                for h in 0..horizon {
                    let mut u = [0.0f32; LATENT_DIM];
                    for ((u_d, &m_d), &s_d) in u.iter_mut().zip(mean[h].iter()).zip(std[h].iter()) {
                        *u_d = m_d + s_d * sample_std_normal(&mut rng);
                    }
                    let action = action_from_control(&u, action_count);
                    let step_seed = seed
                        ^ ((iter as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15))
                        ^ ((s as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9))
                        ^ (h as u64);
                    let pred = predict_step(&z_curr, action, epsilon, step_seed);
                    evals += 1;
                    if pred.false_affordance_triggered {
                        false_affordances_seen += 1;
                    }

                    let mut z_step = [0.0f32; LATENT_DIM];
                    for ((dst, &p), &du) in z_step.iter_mut().zip(pred.z_next.iter()).zip(u.iter())
                    {
                        *dst = p + du;
                    }
                    let step_e = evaluate_energy_with_goal(
                        &z_step,
                        mu_prior,
                        goal_anchor,
                        self.cem.goal_weight,
                        self.cem.goal_bandwidth,
                        exclusions,
                        &self.energy,
                    );
                    max_prior_dist = max_prior_dist.max(l2_distance(&z_step, mu_prior));
                    total_energy += step_e;
                    total_reward += pred.reward;
                    z_curr = pred.z_next;
                    z_last = z_step;
                    controls.push(u);
                    actions.push(action);
                }

                let cost = total_energy - self.cem.reward_weight * total_reward;
                batch_controls.push(controls);
                batch_candidates.push(CemCandidate {
                    actions,
                    terminal_z: z_last,
                    max_prior_dist,
                    energy: total_energy,
                    total_reward,
                    cost,
                    is_ood: max_prior_dist > self.cem.r_ood,
                });
            }

            let mut order: Vec<usize> = (0..samples).collect();
            order.sort_by(|&a, &b| {
                batch_candidates[a]
                    .cost
                    .total_cmp(&batch_candidates[b].cost)
                    .then_with(|| a.cmp(&b))
            });

            update_distribution(&mut mean, &mut std, &batch_controls, &order[..elite_count]);

            if iter + 1 == self.cem.iterations {
                final_candidates = order
                    .into_iter()
                    .map(|idx| batch_candidates[idx].clone())
                    .collect();
            }
        }

        let ood_events = final_candidates
            .iter()
            .take(elite_count)
            .filter(|c| c.is_ood)
            .count();

        CemOutcome {
            candidates: final_candidates,
            predictor_step_evals: evals,
            ood_events,
            false_affordances_seen,
        }
    }
}

fn update_distribution(
    mean: &mut [LatentVec],
    std: &mut [LatentVec],
    controls: &[Vec<LatentVec>],
    elites: &[usize],
) {
    let k = elites.len().max(1) as f32;
    let alpha = 0.7f32;
    for (h, (m_h, s_h)) in mean.iter_mut().zip(std.iter_mut()).enumerate() {
        let mut new_m = [0.0f32; LATENT_DIM];
        for &idx in elites {
            for (acc, &val) in new_m.iter_mut().zip(controls[idx][h].iter()) {
                *acc += val;
            }
        }
        for acc in &mut new_m {
            *acc /= k;
        }
        let mut new_var = [0.0f32; LATENT_DIM];
        for &idx in elites {
            for ((v, &val), &nm) in new_var
                .iter_mut()
                .zip(controls[idx][h].iter())
                .zip(new_m.iter())
            {
                let d = val - nm;
                *v += d * d;
            }
        }
        for ((m_d, &nm), (s_d, &nv)) in m_h
            .iter_mut()
            .zip(new_m.iter())
            .zip(s_h.iter_mut().zip(new_var.iter()))
        {
            *m_d = alpha * nm + (1.0 - alpha) * *m_d;
            let next_s = (nv / k).sqrt().max(0.05);
            *s_d = alpha * next_s + (1.0 - alpha) * *s_d;
        }
    }
}

fn sample_std_normal(rng: &mut ChaCha8Rng) -> f32 {
    let u1 = (((rng.next_u64() >> 11) as f64) + 0.5) / ((1u64 << 53) as f64);
    let u2 = (((rng.next_u64() >> 11) as f64) + 0.5) / ((1u64 << 53) as f64);
    let r = (-2.0 * u1.ln()).sqrt();
    let theta = core::f64::consts::TAU * u2;
    (r * theta.cos()) as f32
}

fn action_from_control(u: &LatentVec, action_count: usize) -> usize {
    let mut best_idx = 0usize;
    let mut best_score = f32::NEG_INFINITY;
    for a in 0..action_count {
        let mut score = 0.0f32;
        for (d, &ud) in u.iter().enumerate() {
            let phase = ((a * 7 + d * 3) as f32) * 0.41;
            score += ud * phase.sin();
        }
        if score > best_score {
            best_score = score;
            best_idx = a;
        }
    }
    best_idx
}
