use crate::action_codec::encode_action_vec;
use crate::checkpoint::{ACTION_DIM, OBS_INPUT_DIM};
use crate::core_mode::{DomainFilter, compute_step_sample_weight};
use crate::neural_burn::NeuralJepaModel;
use crate::neural_train::TrainSample;
pub use crate::train_calib::{
    CalibContext, CalibMetrics, calibrate_d_cal, encode_all_latents, eval_validation_full,
};
use crate::world_model::splitmix64;
use burn::prelude::*;
use burn::tensor::TensorData;
use std::collections::{BTreeMap, BTreeSet};

pub struct TrainBatch {
    pub obs: Tensor<2>,
    pub act: Tensor<2>,
    pub next_obs: Tensor<2>,
    pub rew: Tensor<2>,
    pub prog: Tensor<2>,
    pub feas: Tensor<2>,
    pub weights: Tensor<2>,
}

pub fn filter_samples_by_domain(
    samples: &[TrainSample],
    domains: &[u8],
    filter: DomainFilter,
) -> (Vec<TrainSample>, Vec<u8>, Vec<usize>) {
    let mut out_s = Vec::with_capacity(samples.len());
    let mut out_d = Vec::with_capacity(samples.len());
    let mut kept_idx = Vec::with_capacity(samples.len());
    for (i, &s) in samples.iter().enumerate() {
        let d = domains.get(i).copied().unwrap_or(s.domain_id);
        if filter.matches(d) {
            out_s.push(s);
            out_d.push(d);
            kept_idx.push(i);
        }
    }
    (out_s, out_d, kept_idx)
}

pub fn fisher_yates_shuffle(slice: &mut [usize], rng: &mut u64) {
    for i in (1..slice.len()).rev() {
        *rng = splitmix64(*rng);
        let j = (*rng as usize) % (i + 1);
        slice.swap(i, j);
    }
}

pub fn build_batch(
    samples: &[TrainSample],
    domains: &[u8],
    indices: &[usize],
    device: &Device,
    noise_std: f32,
    progress_boost: f32,
    rng: &mut u64,
) -> TrainBatch {
    let b = indices.len();
    let mut next_obs = Vec::with_capacity(b * OBS_INPUT_DIM);
    let mut rew = Vec::with_capacity(b);
    let mut prog = Vec::with_capacity(b);
    let mut feas = Vec::with_capacity(b);
    let mut weights = Vec::with_capacity(b);
    for &idx in indices {
        let s = &samples[idx];
        let d = domains.get(idx).copied().unwrap_or(s.domain_id);
        next_obs.extend_from_slice(&s.next_obs);
        rew.push(s.reward);
        prog.push(s.progress.clamp(0.0, 1.0));
        feas.push(if s.feasible { 1.0 } else { 0.0 });
        weights.push(compute_step_sample_weight(
            d,
            s.action,
            s.feasible,
            s.delta_progress,
            progress_boost,
            progress_boost,
        ));
    }
    TrainBatch {
        obs: build_obs_tensor(samples, indices, device, noise_std, rng),
        act: build_act_tensor(samples, indices, domains, device),
        next_obs: Tensor::<2>::from_data(TensorData::new(next_obs, [b, OBS_INPUT_DIM]), device),
        rew: Tensor::<2>::from_data(TensorData::new(rew, [b, 1]), device),
        prog: Tensor::<2>::from_data(TensorData::new(prog, [b, 1]), device),
        feas: Tensor::<2>::from_data(TensorData::new(feas, [b, 1]), device),
        weights: Tensor::<2>::from_data(TensorData::new(weights, [b, 1]), device),
    }
}

pub fn add_input_noise(
    obs: &[f32; OBS_INPUT_DIM],
    std: f32,
    rng: &mut u64,
) -> [f32; OBS_INPUT_DIM] {
    if std <= 0.0 {
        return *obs;
    }
    let mut out = *obs;
    for slot in &mut out {
        *rng = splitmix64(*rng);
        let u1 = (((*rng >> 40) as f32) + 1.0) / 16_777_217.0;
        *rng = splitmix64(*rng);
        let u2 = ((*rng >> 40) as f32) / 16_777_216.0;
        let g = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos();
        *slot += g * std;
    }
    out
}

/// Groups contiguous episode step indices of length `horizon` for multi-step rollout loss.
#[must_use]
pub fn build_rollout_sequences(meta: &[(u64, u16, u8)], horizon: usize) -> Vec<Vec<usize>> {
    if horizon <= 1 || meta.is_empty() {
        return Vec::new();
    }
    let mut by_ep: BTreeMap<u64, Vec<(u16, usize)>> = BTreeMap::new();
    for (idx, &(ep_id, step, _)) in meta.iter().enumerate() {
        by_ep.entry(ep_id).or_default().push((step, idx));
    }
    let mut seqs = Vec::new();
    for mut steps in by_ep.into_values() {
        steps.sort_by_key(|&(s, _)| s);
        steps.dedup_by_key(|entry| entry.0);
        if steps.len() < horizon {
            continue;
        }
        for win in steps.windows(horizon) {
            let contiguous = win.windows(2).all(|p| p[1].0 == p[0].0.saturating_add(1));
            if contiguous {
                seqs.push(win.iter().map(|&(_, idx)| idx).collect());
            }
        }
    }
    seqs
}

pub fn build_obs_tensor(
    samples: &[TrainSample],
    indices: &[usize],
    device: &Device,
    noise_std: f32,
    rng: &mut u64,
) -> Tensor<2> {
    let b = indices.len();
    let mut obs = Vec::with_capacity(b * OBS_INPUT_DIM);
    for &idx in indices {
        let noisy = add_input_noise(&samples[idx].obs, noise_std, rng);
        obs.extend_from_slice(&noisy);
    }
    Tensor::<2>::from_data(TensorData::new(obs, [b, OBS_INPUT_DIM]), device)
}

pub fn build_act_tensor(
    samples: &[TrainSample],
    indices: &[usize],
    domains: &[u8],
    device: &Device,
) -> Tensor<2> {
    let b = indices.len();
    let mut act = vec![0.0f32; b * ACTION_DIM];
    for (row, &idx) in indices.iter().enumerate() {
        let d = domains.get(idx).copied().unwrap_or(samples[idx].domain_id);
        let av = encode_action_vec(d, samples[idx].action);
        act[row * ACTION_DIM..(row + 1) * ACTION_DIM].copy_from_slice(&av);
    }
    Tensor::<2>::from_data(TensorData::new(act, [b, ACTION_DIM]), device)
}

/// Tracks uniform, Fisher-Yates shuffled rollout-window draws and exact coverage metrics.
pub struct RolloutWindowSampler {
    order: Vec<usize>,
    cursor: usize,
    visited: Vec<bool>,
    visited_count: usize,
    episodes_seen: BTreeSet<u64>,
    maps_seen: BTreeSet<u64>,
}

impl RolloutWindowSampler {
    #[must_use]
    pub fn new(num_windows: usize, rng: &mut u64) -> Self {
        let mut order: Vec<usize> = (0..num_windows).collect();
        fisher_yates_shuffle(&mut order, rng);
        Self {
            order,
            cursor: 0,
            visited: vec![false; num_windows],
            visited_count: 0,
            episodes_seen: BTreeSet::new(),
            maps_seen: BTreeSet::new(),
        }
    }

    pub fn draw(
        &mut self,
        take: usize,
        seqs: &[Vec<usize>],
        meta: &[(u64, u16, u8)],
        seeds: &[u64],
        rng: &mut u64,
    ) -> Vec<usize> {
        let n = self.order.len();
        if n == 0 || take == 0 {
            return Vec::new();
        }
        let k = take.min(n);
        let mut picked = Vec::with_capacity(k);
        for _ in 0..k {
            if self.cursor >= n {
                fisher_yates_shuffle(&mut self.order, rng);
                self.cursor = 0;
            }
            let wi = self.order[self.cursor];
            self.cursor += 1;
            if !self.visited[wi] {
                self.visited[wi] = true;
                self.visited_count += 1;
            }
            if let Some(&first_idx) = seqs.get(wi).and_then(|s| s.first()) {
                if let Some(&(ep_id, _, _)) = meta.get(first_idx) {
                    self.episodes_seen.insert(ep_id);
                }
                if let Some(&sd) = seeds.get(first_idx) {
                    self.maps_seen.insert(sd);
                }
            }
            picked.push(wi);
        }
        picked
    }

    #[must_use]
    pub fn coverage_stats(&self) -> (usize, usize, f32, usize, usize) {
        let total = self.order.len();
        let cov = if total == 0 {
            0.0
        } else {
            self.visited_count as f32 / total as f32
        };
        (
            total,
            self.visited_count,
            cov,
            self.episodes_seen.len(),
            self.maps_seen.len(),
        )
    }
}

#[allow(clippy::too_many_arguments)]
pub fn compute_rollout_loss(
    model: &NeuralJepaModel,
    train: &[TrainSample],
    train_domains: &[u8],
    seqs: &[Vec<usize>],
    picked_ids: &[usize],
    horizon: usize,
    use_film: bool,
    noise_std: f32,
    device: &Device,
    rng_state: &mut u64,
) -> Option<Tensor<1>> {
    if picked_ids.is_empty() || horizon <= 1 {
        return None;
    }
    let picked: Vec<&Vec<usize>> = picked_ids.iter().map(|&wi| &seqs[wi]).collect();
    let init_idx: Vec<usize> = picked.iter().map(|s| s[0]).collect();
    let r_doh = use_film.then(|| {
        let ds: Vec<u8> = init_idx.iter().map(|&i| train_domains[i]).collect();
        crate::neural_burn::domain_onehot_tensor(&ds, device)
    });
    let mut z_roll = model.encode_mod(
        build_obs_tensor(train, &init_idx, device, noise_std, rng_state),
        r_doh.as_ref(),
    );
    let mut roll_acc: Option<Tensor<1>> = None;
    for h_step in 0..horizon {
        let st_idx: Vec<usize> = picked.iter().map(|s| s[h_step]).collect();
        let a_t = build_act_tensor(train, &st_idx, train_domains, device);
        let (z_nxt, _) = model.predict_mod(z_roll, a_t, r_doh.as_ref());
        let mut tn = Vec::with_capacity(st_idx.len() * OBS_INPUT_DIM);
        for &si in &st_idx {
            tn.extend_from_slice(&train[si].next_obs);
        }
        let tgt = model
            .encode_mod(
                Tensor::<2>::from_data(TensorData::new(tn, [st_idx.len(), OBS_INPUT_DIM]), device),
                r_doh.as_ref(),
            )
            .detach();
        let step_mse = (z_nxt.clone() - tgt).powf_scalar(2.0).mean();
        roll_acc = Some(match roll_acc {
            Some(acc) => acc + step_mse,
            None => step_mse,
        });
        z_roll = z_nxt;
    }
    roll_acc.map(|ra| ra * (0.25 / horizon as f32))
}
