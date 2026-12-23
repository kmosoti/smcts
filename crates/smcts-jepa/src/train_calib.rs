use crate::action_codec::{ZENDO_EXP_COUNT, encode_action_vec};
use crate::checkpoint::{ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM};
use crate::core_mode::{DOMAIN_CRAFTER, DOMAIN_ZENDO};
use crate::input_noise::InputNoise;
use crate::neural_burn::NeuralJepaModel;
use crate::neural_train_types::RichTrainSample;
use crate::sigreg::{fit_feasibility_temperature, split_conformal_quantile_slice};
use crate::train_rollout::{build_act_tensor_rich, build_obs_tensor_rich};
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
    pub crafter_blocked_move_auroc: f32,
    pub zendo_norm_mse: f32,
    pub zendo_submit_auroc: f32,
    pub mu_prior_crafter: [f32; NEURAL_LATENT_DIM],
    pub mu_prior_zendo: [f32; NEURAL_LATENT_DIM],
    pub crafter_mu_norm: f32,
    pub zendo_mu_norm: f32,
}

pub struct CalibContext<'a> {
    pub prelim: &'a JepaCheckpoint,
    pub d_cal: &'a [RichTrainSample],
    pub cal_domains: &'a [u8],
    pub input_dim: usize,
    pub use_film: bool,
    pub film_norm: bool,
    pub use_rf_action: bool,
    pub batch_size: usize,
    pub device: &'a Device,
    pub horizon: usize,
}

pub use crate::train_metrics::{compute_domain_means, roc_auc_fast};

/// Evaluates full `d_cal` split for fixed-level (`alpha=0.02`, `horizon=1`) L2 and L_inf
/// conformal quantiles, feasibility temperature, domain centroids, and scale-invariant diagnostics.
pub fn calibrate_d_cal(
    model: &NeuralJepaModel,
    ctx: &CalibContext<'_>,
) -> Result<CalibMetrics, String> {
    let in_dim = ctx.input_dim;
    let mut l2_res = Vec::with_capacity(ctx.d_cal.len());
    let mut linf_res = Vec::with_capacity(ctx.d_cal.len());
    let mut logits = Vec::with_capacity(ctx.d_cal.len());
    let mut labels = Vec::with_capacity(ctx.d_cal.len());
    let (mut c_pmse, mut c_imse, mut c_n) = (0.0f64, 0.0f64, 0usize);
    let (mut z_pmse, mut z_imse, mut z_n) = (0.0f64, 0.0f64, 0usize);
    let mut c_by_act: BTreeMap<usize, Vec<(f32, bool)>> = BTreeMap::new();
    let mut c_moves: Vec<(f32, bool)> = Vec::new();
    let mut z_submits: Vec<(f32, bool)> = Vec::new();
    let mut all_cz = Vec::with_capacity(ctx.d_cal.len());
    let mut all_doms = Vec::with_capacity(ctx.d_cal.len());

    let mut pos = 0usize;
    let bs = ctx.batch_size.max(8);
    while pos < ctx.d_cal.len() {
        let end = (pos + bs).min(ctx.d_cal.len());
        let idxs: Vec<usize> = (pos..end).collect();
        let mut obs_f = Vec::with_capacity(idxs.len() * in_dim);
        let mut nxt_f = Vec::with_capacity(idxs.len() * in_dim);
        let mut act_f = vec![0.0f32; idxs.len() * ACTION_DIM];
        let mut dom_f = Vec::with_capacity(idxs.len());
        for (row, &i) in idxs.iter().enumerate() {
            let s = &ctx.d_cal[i];
            let d = ctx.cal_domains.get(i).copied().unwrap_or(s.domain_id);
            obs_f.extend_from_slice(&s.obs[..in_dim]);
            nxt_f.extend_from_slice(&s.next_obs[..in_dim]);
            let av = encode_action_vec(d, s.action);
            act_f[row * ACTION_DIM..(row + 1) * ACTION_DIM].copy_from_slice(&av);
            dom_f.push(d);
            labels.push(s.feasible);
        }
        let x = Tensor::<2>::from_data(TensorData::new(obs_f, [idxs.len(), in_dim]), ctx.device);
        let xn = Tensor::<2>::from_data(TensorData::new(nxt_f, [idxs.len(), in_dim]), ctx.device);
        let a =
            Tensor::<2>::from_data(TensorData::new(act_f, [idxs.len(), ACTION_DIM]), ctx.device);
        let doh = ctx
            .use_film
            .then(|| crate::neural_burn::domain_onehot_tensor(&dom_f, ctx.device));
        let cz = model
            .encode_mod_ext(x, doh.as_ref(), ctx.film_norm)
            .detach();
        let cnext = model
            .encode_mod_ext(xn, doh.as_ref(), ctx.film_norm)
            .detach();
        let (cpred, rf, rf_act) = model.predict_mod_ext(
            cz.clone(),
            a,
            doh.as_ref(),
            ctx.film_norm,
            ctx.use_rf_action,
        );
        let cz_data = cz.detach().to_data();
        let p_data = cpred.detach().to_data();
        let t_data = cnext.detach().to_data();
        let rf_data = rf.detach().to_data();
        let ra_data = rf_act.map(|t| t.detach().to_data());
        let cz_sl = cz_data
            .as_slice::<f32>()
            .map_err(|e| format!("cz: {e:?}"))?;
        let p_sl = p_data.as_slice::<f32>().map_err(|e| format!("p: {e:?}"))?;
        let t_sl = t_data.as_slice::<f32>().map_err(|e| format!("t: {e:?}"))?;
        let rf_sl = rf_data
            .as_slice::<f32>()
            .map_err(|e| format!("rf: {e:?}"))?;
        let ra_sl = match ra_data.as_ref() {
            Some(d) => Some(d.as_slice::<f32>().map_err(|e| format!("ra: {e:?}"))?),
            None => None,
        };

        for (row, ((za, pa), ta)) in cz_sl
            .as_chunks::<NEURAL_LATENT_DIM>()
            .0
            .iter()
            .zip(p_sl.as_chunks::<NEURAL_LATENT_DIM>().0.iter())
            .zip(t_sl.as_chunks::<NEURAL_LATENT_DIM>().0.iter())
            .enumerate()
        {
            all_cz.push(*za);
            all_doms.push(dom_f[row]);
            let pc = ctx.prelim.project_to_cell(pa);
            let tc = ctx.prelim.project_to_cell(ta);
            let (mut sq, mut linf) = (0.0f32, 0.0f32);
            for (&pv, &tv) in pc.iter().zip(tc.iter()) {
                let d = (pv - tv).abs();
                sq += d * d;
                if d > linf {
                    linf = d;
                }
            }
            l2_res.push(sq.sqrt());
            linf_res.push(linf);
            let logit = ra_sl.map_or(rf_sl[row * 2 + 1], |s| s[row * 3 + 1]);
            logits.push(logit);

            let (mut psq, mut isq) = (0.0f64, 0.0f64);
            for ((&zv, &pv), &tv) in za.iter().zip(pa.iter()).zip(ta.iter()) {
                psq += f64::from((pv - tv) * (pv - tv));
                isq += f64::from((zv - tv) * (zv - tv));
            }
            let pm = psq / (NEURAL_LATENT_DIM as f64);
            let im = isq / (NEURAL_LATENT_DIM as f64);
            let s = &ctx.d_cal[idxs[row]];
            if dom_f[row] == DOMAIN_ZENDO {
                z_pmse += pm;
                z_imse += im;
                z_n += 1;
                if s.action >= ZENDO_EXP_COUNT {
                    z_submits.push((logit, s.feasible));
                }
            } else {
                c_pmse += pm;
                c_imse += im;
                c_n += 1;
                c_by_act
                    .entry(s.action)
                    .or_default()
                    .push((logit, s.feasible));
                if (1..=4).contains(&s.action) {
                    c_moves.push((logit, s.feasible));
                }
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
    let (mut wau_sum, mut wau_cnt) = (0.0f32, 0usize);
    for sc in c_by_act.values() {
        if let Some(a) = roc_auc_fast(sc) {
            wau_sum += a;
            wau_cnt += 1;
        }
    }
    let crafter_wau = if wau_cnt > 0 {
        wau_sum / (wau_cnt as f32)
    } else {
        0.5
    };
    let (mu_c, mu_z, c_mu_norm, z_mu_norm) = compute_domain_means(&all_cz, &all_doms);
    Ok(CalibMetrics {
        l2_quantile: split_conformal_quantile_slice(&l2_res, 0.02, 1),
        linf_quantile: split_conformal_quantile_slice(&linf_res, 0.02, 1),
        feas_temperature: fit_feasibility_temperature(&logits, &labels),
        residuals_count: l2_res.len(),
        crafter_norm_mse: c_norm,
        crafter_within_action_auroc: crafter_wau,
        crafter_blocked_move_auroc: roc_auc_fast(&c_moves).unwrap_or(0.5),
        zendo_norm_mse: z_norm,
        zendo_submit_auroc: roc_auc_fast(&z_submits).unwrap_or(0.5),
        mu_prior_crafter: mu_c,
        mu_prior_zendo: mu_z,
        crafter_mu_norm: c_mu_norm,
        zendo_mu_norm: z_mu_norm,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn eval_validation_full(
    model: &NeuralJepaModel,
    val: &[RichTrainSample],
    val_domains: &[u8],
    input_dim: usize,
    use_film: bool,
    film_norm: bool,
    bs: usize,
    seed: u64,
    device: &Device,
) -> (f32, f32) {
    let (mut val_mse_sum, mut val_sig_sum, mut val_count) = (0.0f64, 0.0f64, 0usize);
    let v_dirs = crate::neural_burn::random_unit_directions(32, seed ^ 0xBEEF, device);
    let mut vpos = 0usize;
    let mut dummy_rng = seed;
    while vpos < val.len() {
        let vend = (vpos + bs).min(val.len());
        let idxs: Vec<usize> = (vpos..vend).collect();
        let obs = build_obs_tensor_rich(
            val,
            &idxs,
            input_dim,
            device,
            InputNoise::NONE,
            &mut dummy_rng,
        );
        let act = build_act_tensor_rich(val, &idxs, val_domains, device);
        let mut next_flat = Vec::with_capacity(idxs.len() * input_dim);
        for &i in &idxs {
            next_flat.extend_from_slice(&val[i].next_obs[..input_dim]);
        }
        let nxt =
            Tensor::<2>::from_data(TensorData::new(next_flat, [idxs.len(), input_dim]), device);
        let vdoh = use_film.then(|| {
            let ds: Vec<u8> = idxs
                .iter()
                .map(|&i| val_domains.get(i).copied().unwrap_or(DOMAIN_CRAFTER))
                .collect();
            crate::neural_burn::domain_onehot_tensor(&ds, device)
        });
        let vz = model.encode_mod_ext(obs, vdoh.as_ref(), film_norm).detach();
        let vt = model.encode_mod_ext(nxt, vdoh.as_ref(), film_norm).detach();
        let (vp, _, _) = model.predict_mod_ext(vz.clone(), act, vdoh.as_ref(), film_norm, false);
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

#[allow(clippy::too_many_arguments)]
pub fn encode_all_latents(
    model: &NeuralJepaModel,
    samples: &[RichTrainSample],
    domains: &[u8],
    input_dim: usize,
    use_film: bool,
    film_norm: bool,
    batch_size: usize,
    device: &Device,
) -> Result<Vec<[f32; NEURAL_LATENT_DIM]>, String> {
    let mut out = Vec::with_capacity(samples.len());
    let mut start = 0usize;
    while start < samples.len() {
        let end = (start + batch_size).min(samples.len());
        let mut flat = Vec::with_capacity((end - start) * input_dim);
        let mut doms = Vec::with_capacity(end - start);
        for (i, s) in samples[start..end].iter().enumerate() {
            flat.extend_from_slice(&s.obs[..input_dim]);
            doms.push(domains.get(start + i).copied().unwrap_or(s.domain_id));
        }
        let x = Tensor::<2>::from_data(TensorData::new(flat, [end - start, input_dim]), device);
        let doh = use_film.then(|| crate::neural_burn::domain_onehot_tensor(&doms, device));
        let z_data = model
            .encode_mod_ext(x, doh.as_ref(), film_norm)
            .detach()
            .to_data();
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
