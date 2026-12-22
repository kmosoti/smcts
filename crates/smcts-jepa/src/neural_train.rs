use crate::checkpoint::{
    ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, OBS_INPUT_DIM,
    SigRegNormStats, fit_orthogonal_projector, sigreg_diagnostics_from_latents,
};
use crate::neural_burn::{
    NeuralJepaModel, random_unit_directions, select_device, sigreg_epps_pulley_loss,
};
use crate::world_model::splitmix64;
use burn::optim::{AdamWConfig, GradientsParams};
use burn::prelude::*;
use burn::tensor::TensorData;
use burn::tensor::activation::sigmoid;
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrainSample {
    pub obs: [f32; OBS_INPUT_DIM],
    pub action: usize,
    pub next_obs: [f32; OBS_INPUT_DIM],
    pub reward: f32,
    pub progress: f32,
    pub feasible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NeuralTrainConfig {
    pub epochs: usize,
    pub batch_size: usize,
    pub lr: f64,
    pub weight_decay: f32,
    pub lambda_sigreg: f32,
    pub lambda_prog: f32,
    pub lambda_rf: f32,
    pub hidden_dim: usize,
    pub seed: u64,
    pub use_cuda: bool,
}

impl Default for NeuralTrainConfig {
    fn default() -> Self {
        Self {
            epochs: 25,
            batch_size: 256,
            lr: 1.5e-3,
            weight_decay: 1e-4,
            lambda_sigreg: 0.25,
            lambda_prog: 0.25,
            lambda_rf: 0.20,
            hidden_dim: 512,
            seed: 2026,
            use_cuda: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeuralTrainReport {
    pub initial_loss: f32,
    pub final_loss: f32,
    pub val_pred_mse: f32,
    pub val_sigreg: f32,
    pub d_cal_quantile: f32,
    pub d_cal_residuals_count: usize,
    pub sigreg_stats: SigRegNormStats,
    pub param_count: usize,
    pub epochs_run: usize,
    pub wall_ms: u64,
}

struct TrainBatch {
    obs: Tensor<2>,
    act: Tensor<2>,
    next_obs: Tensor<2>,
    rew: Tensor<2>,
    prog: Tensor<2>,
    feas: Tensor<2>,
}

fn build_batch(samples: &[TrainSample], indices: &[usize], device: &Device) -> TrainBatch {
    let b = indices.len();
    let mut obs = Vec::with_capacity(b * OBS_INPUT_DIM);
    let mut next_obs = Vec::with_capacity(b * OBS_INPUT_DIM);
    let mut act = vec![0.0f32; b * ACTION_DIM];
    let mut rew = Vec::with_capacity(b);
    let mut prog = Vec::with_capacity(b);
    let mut feas = Vec::with_capacity(b);

    for (row, &idx) in indices.iter().enumerate() {
        let s = &samples[idx];
        obs.extend_from_slice(&s.obs);
        next_obs.extend_from_slice(&s.next_obs);
        act[row * ACTION_DIM + (s.action % ACTION_DIM)] = 1.0;
        rew.push(s.reward);
        prog.push(s.progress.clamp(0.0, 1.0));
        feas.push(if s.feasible { 1.0 } else { 0.0 });
    }
    TrainBatch {
        obs: Tensor::<2>::from_data(TensorData::new(obs, [b, OBS_INPUT_DIM]), device),
        act: Tensor::<2>::from_data(TensorData::new(act, [b, ACTION_DIM]), device),
        next_obs: Tensor::<2>::from_data(TensorData::new(next_obs, [b, OBS_INPUT_DIM]), device),
        rew: Tensor::<2>::from_data(TensorData::new(rew, [b, 1]), device),
        prog: Tensor::<2>::from_data(TensorData::new(prog, [b, 1]), device),
        feas: Tensor::<2>::from_data(TensorData::new(feas, [b, 1]), device),
    }
}

fn split_conformal_quantile(residuals: &[f32], delta: f32, horizon: usize) -> f32 {
    if residuals.is_empty() {
        return 0.05;
    }
    let mut sorted: Vec<f32> = residuals
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .collect();
    if sorted.is_empty() {
        return 0.05;
    }
    sorted.sort_by(f32::total_cmp);
    let delta_bar = (delta / horizon.max(1) as f32).clamp(1e-4, 0.99);
    let n = sorted.len();
    let rank = ((n + 1) as f32 * (1.0 - delta_bar)).ceil() as usize;
    sorted[rank.saturating_sub(1).min(n - 1)]
}

fn encode_all_latents(
    model: &NeuralJepaModel,
    samples: &[TrainSample],
    batch_size: usize,
    device: &Device,
) -> Result<Vec<[f32; NEURAL_LATENT_DIM]>, String> {
    let mut out = Vec::with_capacity(samples.len());
    let mut start = 0usize;
    while start < samples.len() {
        let end = (start + batch_size).min(samples.len());
        let b = end - start;
        let mut flat = Vec::with_capacity(b * OBS_INPUT_DIM);
        for s in &samples[start..end] {
            flat.extend_from_slice(&s.obs);
        }
        let x = Tensor::<2>::from_data(TensorData::new(flat, [b, OBS_INPUT_DIM]), device);
        let z_data = model.encode(x).detach().to_data();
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

pub fn train_and_calibrate(
    train: &[TrainSample],
    val: &[TrainSample],
    d_cal: &[TrainSample],
    cfg: &NeuralTrainConfig,
) -> Result<(JepaCheckpoint, NeuralTrainReport), String> {
    if train.is_empty() || val.is_empty() || d_cal.is_empty() {
        return Err("train, val, and d_cal must all be non-empty".to_string());
    }
    let t0 = Instant::now();
    let arch = NeuralArchConfig {
        input_dim: OBS_INPUT_DIM,
        hidden_dim: cfg.hidden_dim.max(16),
        latent_dim: NEURAL_LATENT_DIM,
        action_dim: ACTION_DIM,
    };
    let device = select_device(cfg.use_cuda, true);
    let mut model = NeuralJepaModel::init(arch, &device).set_require_grad(true);
    let mut optim = AdamWConfig::new()
        .with_weight_decay(cfg.weight_decay)
        .init();

    let mut order: Vec<usize> = (0..train.len()).collect();
    let mut rng_state = splitmix64(cfg.seed);
    let bs = cfg.batch_size.max(8).min(train.len());
    let mut initial_loss = f32::NAN;
    let mut final_loss = f32::NAN;

    for epoch in 0..cfg.epochs.max(1) {
        for i in (1..order.len()).rev() {
            rng_state = splitmix64(rng_state);
            let j = (rng_state as usize) % (i + 1);
            order.swap(i, j);
        }
        let dirs = random_unit_directions(32, cfg.seed.wrapping_add(epoch as u64), &device);
        let mut epoch_loss_sum = 0.0f64;
        let mut steps = 0usize;
        let mut pos = 0usize;
        while pos < order.len() {
            let end = (pos + bs).min(order.len());
            let batch = build_batch(train, &order[pos..end], &device);
            let z_curr = model.encode(batch.obs);
            let z_target = model.encode(batch.next_obs).detach();
            let (z_pred, rf) = model.predict(z_curr.clone(), batch.act);

            let pred_loss = (z_pred.clone() - z_target).powf_scalar(2.0).mean();
            let sig_loss = sigreg_epps_pulley_loss(z_curr, &dirs);
            let prog_pred = NeuralJepaModel::progression_readout(&z_pred);
            let prog_loss = (prog_pred - batch.prog).powf_scalar(2.0).mean();
            let [nb, _] = rf.dims();
            let rew_pred = rf.clone().slice([0..nb, 0..1]);
            let feas_pred = sigmoid(rf.slice([0..nb, 1..2]));
            let rf_loss = (rew_pred - batch.rew).powf_scalar(2.0).mean()
                + (feas_pred - batch.feas).powf_scalar(2.0).mean();

            let total = pred_loss
                + sig_loss * cfg.lambda_sigreg
                + prog_loss * cfg.lambda_prog
                + rf_loss * cfg.lambda_rf;
            let lv: f32 = total.clone().into_scalar();
            if !lv.is_finite() {
                return Err(format!("non-finite training loss at epoch {epoch}: {lv}"));
            }
            if initial_loss.is_nan() {
                initial_loss = lv;
            }
            epoch_loss_sum += f64::from(lv);
            steps += 1;

            let grads = GradientsParams::from_grads(total.backward(), &model);
            model = optim.step(cfg.lr, model, grads);
            pos = end;
        }
        final_loss = (epoch_loss_sum / steps.max(1) as f64) as f32;
    }

    // Evaluate validation split & fit orthogonal R^64 -> R^24 cell projector on train latents.
    let val_idx: Vec<usize> = (0..val.len().min(bs * 4)).collect();
    let vb = build_batch(val, &val_idx, &device);
    let v_z = model.encode(vb.obs).detach();
    let v_target = model.encode(vb.next_obs).detach();
    let (v_pred, _) = model.predict(v_z.clone(), vb.act);
    let val_pred_mse: f32 = (v_pred - v_target).powf_scalar(2.0).mean().into_scalar();
    let v_dirs = random_unit_directions(32, cfg.seed ^ 0xBEEF, &device);
    let val_sigreg: f32 = sigreg_epps_pulley_loss(v_z, &v_dirs).into_scalar();

    let train_latents = encode_all_latents(&model, &train[..train.len().min(4096)], bs, &device)?;
    let (proj_w, proj_lo, proj_hi) = fit_orthogonal_projector(&train_latents, cfg.seed);

    // Export preliminary checkpoint & run sealed D_cal residual calibration in cell space (R^24).
    let d_cal_latents = encode_all_latents(&model, d_cal, bs, &device)?;
    let sigreg_stats = sigreg_diagnostics_from_latents(&d_cal_latents, cfg.seed);
    let prelim = model.to_checkpoint(
        arch,
        proj_w.clone(),
        proj_lo,
        proj_hi,
        0.05,
        d_cal.len(),
        sigreg_stats,
    )?;

    // Calibrate split-conformal residuals strictly on sealed d_cal (L2 error in projected R^24 cell space).
    let mut cal_residuals = Vec::with_capacity(d_cal.len());
    let mut cpos = 0usize;
    while cpos < d_cal.len() {
        let cend = (cpos + bs).min(d_cal.len());
        let idxs: Vec<usize> = (cpos..cend).collect();
        let cb = build_batch(d_cal, &idxs, &device);
        let cz = model.encode(cb.obs).detach();
        let cnext = model.encode(cb.next_obs).detach();
        let (cpred, _) = model.predict(cz, cb.act);
        let p_data = cpred.detach().to_data();
        let t_data = cnext.detach().to_data();
        let p_sl = p_data
            .as_slice::<f32>()
            .map_err(|e| format!("d_cal pred: {e:?}"))?;
        let t_sl = t_data
            .as_slice::<f32>()
            .map_err(|e| format!("d_cal target: {e:?}"))?;
        for (pa, ta) in p_sl
            .as_chunks::<NEURAL_LATENT_DIM>()
            .0
            .iter()
            .zip(t_sl.as_chunks::<NEURAL_LATENT_DIM>().0.iter())
        {
            let pc = prelim.project_to_cell(pa);
            let tc = prelim.project_to_cell(ta);
            let dist = pc
                .iter()
                .zip(tc.iter())
                .map(|(&a, &b)| (a - b) * (a - b))
                .sum::<f32>()
                .sqrt();
            cal_residuals.push(dist);
        }
        cpos = cend;
    }

    let d_cal_quantile = split_conformal_quantile(&cal_residuals, 0.10, 5);
    let mut ckpt = prelim;
    ckpt.d_cal_quantile = d_cal_quantile;
    ckpt.d_cal_residuals_count = cal_residuals.len();
    ckpt.validate()?;

    let report = NeuralTrainReport {
        initial_loss,
        final_loss,
        val_pred_mse,
        val_sigreg,
        d_cal_quantile,
        d_cal_residuals_count: cal_residuals.len(),
        sigreg_stats,
        param_count: ckpt.param_count(),
        epochs_run: cfg.epochs.max(1),
        wall_ms: t0.elapsed().as_millis() as u64,
    };
    Ok((ckpt, report))
}
