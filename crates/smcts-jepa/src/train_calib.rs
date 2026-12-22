use crate::checkpoint::{ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, OBS_INPUT_DIM};
use crate::neural_burn::NeuralJepaModel;
use crate::neural_train::TrainSample;
use crate::sigreg::{fit_feasibility_temperature, split_conformal_quantile_slice};
use crate::train_rollout::{build_act_tensor, build_obs_tensor};
use burn::prelude::*;
use burn::tensor::TensorData;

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
