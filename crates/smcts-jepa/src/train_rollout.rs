use crate::checkpoint::{ACTION_DIM, OBS_INPUT_DIM};
use crate::core_mode::{DomainFilter, compute_progress_weight};
use crate::neural_burn::NeuralJepaModel;
use crate::neural_train::TrainSample;
pub use crate::train_calib::{
    CalibContext, CalibMetrics, calibrate_d_cal, encode_all_latents, eval_validation_full,
};
use crate::world_model::splitmix64;
use burn::prelude::*;
use burn::tensor::TensorData;
use std::collections::BTreeMap;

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
        let d = domains.get(i).copied().unwrap_or(0);
        if filter.matches(d) {
            out_s.push(s);
            out_d.push(d);
            kept_idx.push(i);
        }
    }
    (out_s, out_d, kept_idx)
}

pub fn build_batch(
    samples: &[TrainSample],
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
        next_obs.extend_from_slice(&s.next_obs);
        rew.push(s.reward);
        prog.push(s.progress.clamp(0.0, 1.0));
        feas.push(if s.feasible { 1.0 } else { 0.0 });
        weights.push(compute_progress_weight(
            s.reward,
            s.progress,
            progress_boost,
        ));
    }
    TrainBatch {
        obs: build_obs_tensor(samples, indices, device, noise_std, rng),
        act: build_act_tensor(samples, indices, device),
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

pub fn build_act_tensor(samples: &[TrainSample], indices: &[usize], device: &Device) -> Tensor<2> {
    let b = indices.len();
    let mut act = vec![0.0f32; b * ACTION_DIM];
    for (row, &idx) in indices.iter().enumerate() {
        act[row * ACTION_DIM + (samples[idx].action % ACTION_DIM)] = 1.0;
    }
    Tensor::<2>::from_data(TensorData::new(act, [b, ACTION_DIM]), device)
}

#[allow(clippy::too_many_arguments)]
pub fn compute_rollout_loss(
    model: &NeuralJepaModel,
    train: &[TrainSample],
    train_domains: &[u8],
    seqs: &[Vec<usize>],
    horizon: usize,
    use_film: bool,
    noise_std: f32,
    s_start: usize,
    device: &Device,
    rng_state: &mut u64,
) -> Option<Tensor<1>> {
    if seqs.is_empty() || horizon <= 1 {
        return None;
    }
    let s_take = seqs.len().min(32);
    let picked: Vec<&Vec<usize>> = (0..s_take)
        .map(|k| &seqs[(s_start + k) % seqs.len()])
        .collect();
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
        let a_t = build_act_tensor(train, &st_idx, device);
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
