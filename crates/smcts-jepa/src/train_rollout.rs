use crate::checkpoint::{ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, OBS_INPUT_DIM};
use crate::neural_burn::NeuralJepaModel;
use crate::neural_train::TrainSample;
use crate::sigreg::{fit_feasibility_temperature, split_conformal_quantile_slice};
use crate::world_model::splitmix64;
use burn::prelude::*;
use burn::tensor::TensorData;
use std::collections::BTreeMap;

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

pub struct CalibMetrics {
    pub l2_quantile: f32,
    pub linf_quantile: f32,
    pub feas_temperature: f32,
    pub residuals_count: usize,
}

pub struct CalibContext<'a> {
    pub prelim: &'a JepaCheckpoint,
    pub d_cal: &'a [TrainSample],
    pub cal_domains: &'a [u8],
    pub use_film: bool,
    pub batch_size: usize,
    pub device: &'a Device,
    pub horizon: usize,
}

/// Evaluates full `d_cal` split for both L2 and L_inf conformal quantiles plus feasibility temp.
pub fn calibrate_d_cal(
    model: &NeuralJepaModel,
    ctx: &CalibContext<'_>,
) -> Result<CalibMetrics, String> {
    let mut l2_res = Vec::with_capacity(ctx.d_cal.len());
    let mut linf_res = Vec::with_capacity(ctx.d_cal.len());
    let mut logits = Vec::with_capacity(ctx.d_cal.len());
    let mut labels = Vec::with_capacity(ctx.d_cal.len());

    let mut pos = 0usize;
    let bs = ctx.batch_size.max(8);
    while pos < ctx.d_cal.len() {
        let end = (pos + bs).min(ctx.d_cal.len());
        let idxs: Vec<usize> = (pos..end).collect();
        let mut obs_f = Vec::with_capacity(idxs.len() * OBS_INPUT_DIM);
        let mut nxt_f = Vec::with_capacity(idxs.len() * OBS_INPUT_DIM);
        let mut act_f = vec![0.0f32; idxs.len() * ACTION_DIM];
        let mut dom_f = Vec::with_capacity(idxs.len());
        for (row, &i) in idxs.iter().enumerate() {
            obs_f.extend_from_slice(&ctx.d_cal[i].obs);
            nxt_f.extend_from_slice(&ctx.d_cal[i].next_obs);
            act_f[row * ACTION_DIM + (ctx.d_cal[i].action % ACTION_DIM)] = 1.0;
            dom_f.push(ctx.cal_domains.get(i).copied().unwrap_or(0));
            labels.push(ctx.d_cal[i].feasible);
        }
        let x = Tensor::<2>::from_data(
            TensorData::new(obs_f, [idxs.len(), OBS_INPUT_DIM]),
            ctx.device,
        );
        let xn = Tensor::<2>::from_data(
            TensorData::new(nxt_f, [idxs.len(), OBS_INPUT_DIM]),
            ctx.device,
        );
        let a =
            Tensor::<2>::from_data(TensorData::new(act_f, [idxs.len(), ACTION_DIM]), ctx.device);
        let doh = ctx
            .use_film
            .then(|| crate::neural_burn::domain_onehot_tensor(&dom_f, ctx.device));
        let cz = model.encode_mod(x, doh.as_ref()).detach();
        let cnext = model.encode_mod(xn, doh.as_ref()).detach();
        let (cpred, rf) = model.predict_mod(cz, a, doh.as_ref());
        let p_data = cpred.detach().to_data();
        let t_data = cnext.detach().to_data();
        let rf_data = rf.detach().to_data();
        let p_sl = p_data
            .as_slice::<f32>()
            .map_err(|e| format!("d_cal p: {e:?}"))?;
        let t_sl = t_data
            .as_slice::<f32>()
            .map_err(|e| format!("d_cal t: {e:?}"))?;
        let rf_sl = rf_data
            .as_slice::<f32>()
            .map_err(|e| format!("d_cal rf: {e:?}"))?;

        for (row, (pa, ta)) in p_sl
            .as_chunks::<NEURAL_LATENT_DIM>()
            .0
            .iter()
            .zip(t_sl.as_chunks::<NEURAL_LATENT_DIM>().0.iter())
            .enumerate()
        {
            let pc = ctx.prelim.project_to_cell(pa);
            let tc = ctx.prelim.project_to_cell(ta);
            let mut sq = 0.0f32;
            let mut linf = 0.0f32;
            for (&pv, &tv) in pc.iter().zip(tc.iter()) {
                let d = (pv - tv).abs();
                sq += d * d;
                if d > linf {
                    linf = d;
                }
            }
            l2_res.push(sq.sqrt());
            linf_res.push(linf);
            logits.push(rf_sl[row * 2 + 1]);
        }
        pos = end;
    }

    let h = ctx.horizon.max(1);
    Ok(CalibMetrics {
        l2_quantile: split_conformal_quantile_slice(&l2_res, 0.10, h),
        linf_quantile: split_conformal_quantile_slice(&linf_res, 0.10, h),
        feas_temperature: fit_feasibility_temperature(&logits, &labels),
        residuals_count: l2_res.len(),
    })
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

pub fn eval_validation_full(
    model: &NeuralJepaModel,
    val: &[TrainSample],
    val_domains: &[u8],
    use_film: bool,
    bs: usize,
    seed: u64,
    device: &Device,
) -> (f32, f32) {
    let mut val_mse_sum = 0.0f64;
    let mut val_sig_sum = 0.0f64;
    let mut val_count = 0usize;
    let v_dirs = crate::neural_burn::random_unit_directions(32, seed ^ 0xBEEF, device);
    let mut vpos = 0usize;
    let mut dummy_rng = seed;
    while vpos < val.len() {
        let vend = (vpos + bs).min(val.len());
        let idxs: Vec<usize> = (vpos..vend).collect();
        let obs = build_obs_tensor(val, &idxs, device, 0.0, &mut dummy_rng);
        let act = build_act_tensor(val, &idxs, device);
        let mut next_flat = Vec::with_capacity(idxs.len() * OBS_INPUT_DIM);
        for &i in &idxs {
            next_flat.extend_from_slice(&val[i].next_obs);
        }
        let nxt = Tensor::<2>::from_data(
            TensorData::new(next_flat, [idxs.len(), OBS_INPUT_DIM]),
            device,
        );
        let vdoh = use_film.then(|| {
            let ds: Vec<u8> = idxs
                .iter()
                .map(|&i| val_domains.get(i).copied().unwrap_or(0))
                .collect();
            crate::neural_burn::domain_onehot_tensor(&ds, device)
        });
        let vz = model.encode_mod(obs, vdoh.as_ref()).detach();
        let vt = model.encode_mod(nxt, vdoh.as_ref()).detach();
        let (vp, _) = model.predict_mod(vz.clone(), act, vdoh.as_ref());
        let w = (vend - vpos) as f64;
        let mse_step: f32 = (vp - vt).powf_scalar(2.0).mean().into_scalar();
        let sig_step: f32 = crate::neural_burn::sigreg_epps_pulley_loss(vz, &v_dirs).into_scalar();
        val_mse_sum += f64::from(mse_step) * w;
        val_sig_sum += f64::from(sig_step) * w;
        val_count += vend - vpos;
        vpos = vend;
    }
    let denom = val_count.max(1) as f64;
    ((val_mse_sum / denom) as f32, (val_sig_sum / denom) as f32)
}

pub fn encode_all_latents(
    model: &NeuralJepaModel,
    samples: &[TrainSample],
    domains: &[u8],
    use_film: bool,
    batch_size: usize,
    device: &Device,
) -> Result<Vec<[f32; NEURAL_LATENT_DIM]>, String> {
    let mut out = Vec::with_capacity(samples.len());
    let mut start = 0usize;
    while start < samples.len() {
        let end = (start + batch_size).min(samples.len());
        let mut flat = Vec::with_capacity((end - start) * OBS_INPUT_DIM);
        let mut doms = Vec::with_capacity(end - start);
        for (i, s) in samples[start..end].iter().enumerate() {
            flat.extend_from_slice(&s.obs);
            doms.push(domains.get(start + i).copied().unwrap_or(0));
        }
        let x = Tensor::<2>::from_data(TensorData::new(flat, [end - start, OBS_INPUT_DIM]), device);
        let doh = use_film.then(|| crate::neural_burn::domain_onehot_tensor(&doms, device));
        let z_data = model.encode_mod(x, doh.as_ref()).detach().to_data();
        let slice = z_data
            .as_slice::<f32>()
            .map_err(|e| format!("extract latents: {e:?}"))?;
        for &arr in slice.as_chunks::<NEURAL_LATENT_DIM>().0 {
            out.push(arr);
        }
        start = end;
    }
    Ok(out)
}
