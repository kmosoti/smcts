use crate::action_codec::encode_action_vec;
use crate::checkpoint::{ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, OBS_INPUT_DIM};
use crate::core_mode::{DOMAIN_CRAFTER, DOMAIN_ZENDO};
use crate::neural_burn::NeuralJepaModel;
use crate::neural_train::TrainSample;
use crate::sigreg::{fit_feasibility_temperature, split_conformal_quantile_slice};
use crate::train_rollout::{build_act_tensor, build_obs_tensor};
use burn::prelude::*;
use burn::tensor::TensorData;
use std::collections::BTreeMap;

pub struct CalibMetrics {
    pub l2_quantile: f32,
    pub linf_quantile: f32,
    pub feas_temperature: f32,
    pub residuals_count: usize,
    pub crafter_norm_mse: f32,
    pub crafter_within_action_auroc: f32,
    pub zendo_norm_mse: f32,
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

fn roc_auc(scores: &[(f32, bool)]) -> Option<f32> {
    let pos: Vec<f32> = scores.iter().filter(|x| x.1).map(|x| x.0).collect();
    let neg: Vec<f32> = scores.iter().filter(|x| !x.1).map(|x| x.0).collect();
    if pos.is_empty() || neg.is_empty() {
        return None;
    }
    let mut wins = 0.0f64;
    for &p in &pos {
        for &n in &neg {
            if p > n {
                wins += 1.0;
            } else if (p - n).abs() < 1e-12 {
                wins += 0.5;
            }
        }
    }
    Some((wins / ((pos.len() * neg.len()) as f64)) as f32)
}

/// Evaluates full `d_cal` split for fixed-level (`alpha=0.02`, `horizon=1`) L2 and L_inf
/// conformal quantiles, feasibility temperature, and scale-invariant per-domain diagnostics.
pub fn calibrate_d_cal(
    model: &NeuralJepaModel,
    ctx: &CalibContext<'_>,
) -> Result<CalibMetrics, String> {
    let mut l2_res = Vec::with_capacity(ctx.d_cal.len());
    let mut linf_res = Vec::with_capacity(ctx.d_cal.len());
    let mut logits = Vec::with_capacity(ctx.d_cal.len());
    let mut labels = Vec::with_capacity(ctx.d_cal.len());
    let (mut c_pmse, mut c_imse, mut c_n) = (0.0f64, 0.0f64, 0usize);
    let (mut z_pmse, mut z_imse, mut z_n) = (0.0f64, 0.0f64, 0usize);
    let mut c_by_act: BTreeMap<usize, Vec<(f32, bool)>> = BTreeMap::new();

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
            let s = &ctx.d_cal[i];
            let d = ctx.cal_domains.get(i).copied().unwrap_or(s.domain_id);
            obs_f.extend_from_slice(&s.obs);
            nxt_f.extend_from_slice(&s.next_obs);
            let av = encode_action_vec(d, s.action);
            act_f[row * ACTION_DIM..(row + 1) * ACTION_DIM].copy_from_slice(&av);
            dom_f.push(d);
            labels.push(s.feasible);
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
        let (cpred, rf) = model.predict_mod(cz.clone(), a, doh.as_ref());
        let cz_data = cz.detach().to_data();
        let p_data = cpred.detach().to_data();
        let t_data = cnext.detach().to_data();
        let rf_data = rf.detach().to_data();
        let cz_sl = cz_data
            .as_slice::<f32>()
            .map_err(|e| format!("d_cal cz: {e:?}"))?;
        let p_sl = p_data
            .as_slice::<f32>()
            .map_err(|e| format!("d_cal p: {e:?}"))?;
        let t_sl = t_data
            .as_slice::<f32>()
            .map_err(|e| format!("d_cal t: {e:?}"))?;
        let rf_sl = rf_data
            .as_slice::<f32>()
            .map_err(|e| format!("d_cal rf: {e:?}"))?;

        for (row, ((za, pa), ta)) in cz_sl
            .as_chunks::<NEURAL_LATENT_DIM>()
            .0
            .iter()
            .zip(p_sl.as_chunks::<NEURAL_LATENT_DIM>().0.iter())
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
            let logit = rf_sl[row * 2 + 1];
            logits.push(logit);

            let (mut psq, mut isq) = (0.0f64, 0.0f64);
            for ((&zv, &pv), &tv) in za.iter().zip(pa.iter()).zip(ta.iter()) {
                psq += f64::from((pv - tv) * (pv - tv));
                isq += f64::from((zv - tv) * (zv - tv));
            }
            let pm = psq / (NEURAL_LATENT_DIM as f64);
            let im = isq / (NEURAL_LATENT_DIM as f64);
            if dom_f[row] == DOMAIN_ZENDO {
                z_pmse += pm;
                z_imse += im;
                z_n += 1;
            } else {
                c_pmse += pm;
                c_imse += im;
                c_n += 1;
                let s = &ctx.d_cal[idxs[row]];
                c_by_act
                    .entry(s.action)
                    .or_default()
                    .push((logit, s.feasible));
            }
        }
        pos = end;
    }

    let c_norm = if c_n > 0 && c_imse > 1e-12 {
        (c_pmse / c_imse) as f32
    } else {
        1.0
    };
    let z_norm = if z_n > 0 && z_imse > 1e-12 {
        (z_pmse / z_imse) as f32
    } else {
        1.0
    };
    let mut wau_sum = 0.0f32;
    let mut wau_cnt = 0usize;
    for sc in c_by_act.values() {
        if let Some(a) = roc_auc(sc) {
            wau_sum += a;
            wau_cnt += 1;
        }
    }
    let crafter_wau = if wau_cnt > 0 {
        wau_sum / (wau_cnt as f32)
    } else {
        0.5
    };

    // Fixed per-step alpha = 0.02 (98% level, horizon = 1) for comparable margins across H.
    Ok(CalibMetrics {
        l2_quantile: split_conformal_quantile_slice(&l2_res, 0.02, 1),
        linf_quantile: split_conformal_quantile_slice(&linf_res, 0.02, 1),
        feas_temperature: fit_feasibility_temperature(&logits, &labels),
        residuals_count: l2_res.len(),
        crafter_norm_mse: c_norm,
        crafter_within_action_auroc: crafter_wau,
        zendo_norm_mse: z_norm,
    })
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
        let act = build_act_tensor(val, &idxs, val_domains, device);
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
                .map(|&i| val_domains.get(i).copied().unwrap_or(DOMAIN_CRAFTER))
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
            doms.push(domains.get(start + i).copied().unwrap_or(s.domain_id));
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
