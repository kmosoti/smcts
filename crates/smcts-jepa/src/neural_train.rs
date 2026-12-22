use crate::checkpoint::{
    ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, OBS_INPUT_DIM,
    SigRegNormStats, fit_pca_projector, sigreg_diagnostics_from_latents,
};
use crate::core_mode::CoreMode;
use crate::neural_burn::{
    NeuralJepaModel, domain_onehot_tensor, radial_chi_sq_tail_loss, random_unit_directions,
    select_device, sigreg_epps_pulley_loss,
};
use crate::train_rollout::{
    CalibContext, build_act_tensor, build_obs_tensor, build_rollout_sequences, calibrate_d_cal,
    compute_rollout_loss, encode_all_latents, eval_validation_full,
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
            lambda_sigreg: 0.01,
            lambda_prog: 0.25,
            lambda_rf: 0.20,
            hidden_dim: 512,
            seed: 2026,
            use_cuda: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Phase1aTrainOpts {
    pub rollout_horizon: usize,
    pub input_noise_std: f32,
    pub lambda_denoiser: f32,
    pub lambda_radial_tail: f32,
    pub core_mode: CoreMode,
}

impl Default for Phase1aTrainOpts {
    fn default() -> Self {
        Self {
            rollout_horizon: 1,
            input_noise_std: 0.0,
            lambda_denoiser: 0.10,
            lambda_radial_tail: 0.05,
            core_mode: CoreMode::Isolated,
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
    pub d_cal_linf_quantile: f32,
    pub d_cal_residuals_count: usize,
    pub feas_temperature: f32,
    pub sigreg_stats: SigRegNormStats,
    pub param_count: usize,
    pub epochs_run: usize,
    pub rollout_horizon: usize,
    pub core_mode: String,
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

fn build_batch(
    samples: &[TrainSample],
    indices: &[usize],
    device: &Device,
    noise_std: f32,
    rng: &mut u64,
) -> TrainBatch {
    let b = indices.len();
    let mut next_obs = Vec::with_capacity(b * OBS_INPUT_DIM);
    let mut rew = Vec::with_capacity(b);
    let mut prog = Vec::with_capacity(b);
    let mut feas = Vec::with_capacity(b);
    for &idx in indices {
        let s = &samples[idx];
        next_obs.extend_from_slice(&s.next_obs);
        rew.push(s.reward);
        prog.push(s.progress.clamp(0.0, 1.0));
        feas.push(if s.feasible { 1.0 } else { 0.0 });
    }
    TrainBatch {
        obs: build_obs_tensor(samples, indices, device, noise_std, rng),
        act: build_act_tensor(samples, indices, device),
        next_obs: Tensor::<2>::from_data(TensorData::new(next_obs, [b, OBS_INPUT_DIM]), device),
        rew: Tensor::<2>::from_data(TensorData::new(rew, [b, 1]), device),
        prog: Tensor::<2>::from_data(TensorData::new(prog, [b, 1]), device),
        feas: Tensor::<2>::from_data(TensorData::new(feas, [b, 1]), device),
    }
}

pub fn train_and_calibrate(
    train: &[TrainSample],
    val: &[TrainSample],
    d_cal: &[TrainSample],
    cfg: &NeuralTrainConfig,
) -> Result<(JepaCheckpoint, NeuralTrainReport), String> {
    train_and_calibrate_phase1a(
        train,
        &[],
        val,
        &[],
        d_cal,
        &[],
        cfg,
        &Phase1aTrainOpts::default(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn train_and_calibrate_phase1a(
    train: &[TrainSample],
    train_meta: &[(u64, u16, u8)],
    val: &[TrainSample],
    val_domains: &[u8],
    d_cal: &[TrainSample],
    cal_domains: &[u8],
    cfg: &NeuralTrainConfig,
    opts: &Phase1aTrainOpts,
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
    let mut model = NeuralJepaModel::init_seeded(arch, &device, cfg.seed).set_require_grad(true);
    let mut optim = AdamWConfig::new()
        .with_weight_decay(cfg.weight_decay)
        .init();

    let use_film = opts.core_mode == CoreMode::Modulated;
    let train_domains: Vec<u8> = if train_meta.len() == train.len() {
        train_meta.iter().map(|&(_, _, d)| d).collect()
    } else {
        vec![0u8; train.len()]
    };
    let seqs = build_rollout_sequences(train_meta, opts.rollout_horizon);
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
            let sl = &order[pos..end];
            let batch = build_batch(train, sl, &device, opts.input_noise_std, &mut rng_state);
            let doh = use_film.then(|| {
                let ds: Vec<u8> = sl.iter().map(|&i| train_domains[i]).collect();
                domain_onehot_tensor(&ds, &device)
            });
            let z_curr = model.encode_mod(batch.obs, doh.as_ref());
            let z_target = model.encode_mod(batch.next_obs, doh.as_ref()).detach();
            let (z_pred, rf) = model.predict_mod(z_curr.clone(), batch.act, doh.as_ref());
            let diff = z_pred.clone() - z_target;
            let [nb, _] = rf.dims();
            let rf_loss = (rf.clone().slice([0..nb, 0..1]) - batch.rew)
                .powf_scalar(2.0)
                .mean()
                + (sigmoid(rf.slice([0..nb, 1..2])) - batch.feas)
                    .powf_scalar(2.0)
                    .mean();
            let den_target = diff.clone().powf_scalar(2.0).sum_dim(1).sqrt().detach();
            let mut total = diff.powf_scalar(2.0).mean()
                + sigreg_epps_pulley_loss(z_curr.clone(), &dirs) * cfg.lambda_sigreg
                + radial_chi_sq_tail_loss(z_curr, NEURAL_LATENT_DIM) * opts.lambda_radial_tail
                + (NeuralJepaModel::progression_readout(&z_pred) - batch.prog)
                    .powf_scalar(2.0)
                    .mean()
                    * cfg.lambda_prog
                + rf_loss * cfg.lambda_rf
                + (model.predict_noise(z_pred) - den_target)
                    .powf_scalar(2.0)
                    .mean()
                    * opts.lambda_denoiser;
            if let Some(rl) = compute_rollout_loss(
                &model,
                train,
                &train_domains,
                &seqs,
                opts.rollout_horizon,
                use_film,
                opts.input_noise_std,
                epoch * 7 + steps,
                &device,
                &mut rng_state,
            ) {
                total = total + rl;
            }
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

    let (val_pred_mse, val_sigreg) =
        eval_validation_full(&model, val, val_domains, use_film, bs, cfg.seed, &device);
    let train_latents = encode_all_latents(&model, train, &train_domains, use_film, bs, &device)?;
    let (proj_w, proj_lo, proj_hi) = fit_pca_projector(&train_latents, cfg.seed);
    let d_cal_latents = encode_all_latents(&model, d_cal, cal_domains, use_film, bs, &device)?;
    let sigreg_stats = sigreg_diagnostics_from_latents(&d_cal_latents, cfg.seed);
    let prelim = model.to_checkpoint(
        arch,
        proj_w,
        proj_lo,
        proj_hi,
        0.05,
        0.05,
        d_cal.len(),
        sigreg_stats,
        opts.lambda_denoiser > 0.0,
        use_film,
    )?;
    let cal = calibrate_d_cal(
        &model,
        &CalibContext {
            prelim: &prelim,
            d_cal,
            cal_domains,
            use_film,
            batch_size: bs,
            device: &device,
            horizon: opts.rollout_horizon.max(5),
        },
    )?;
    let mut ckpt = prelim;
    ckpt.d_cal_quantile = cal.l2_quantile;
    ckpt.d_cal_linf_quantile = cal.linf_quantile;
    ckpt.d_cal_residuals_count = cal.residuals_count;
    ckpt.feas_temperature = cal.feas_temperature;
    ckpt.rollout_horizon = opts.rollout_horizon.max(1);
    ckpt.input_noise_std = opts.input_noise_std;
    ckpt.denoiser_weight = opts.lambda_denoiser;
    ckpt.seed = cfg.seed;
    ckpt.validate()?;
    let report = NeuralTrainReport {
        initial_loss,
        final_loss,
        val_pred_mse,
        val_sigreg,
        d_cal_quantile: cal.l2_quantile,
        d_cal_linf_quantile: cal.linf_quantile,
        d_cal_residuals_count: cal.residuals_count,
        feas_temperature: cal.feas_temperature,
        sigreg_stats,
        param_count: ckpt.param_count(),
        epochs_run: cfg.epochs.max(1),
        rollout_horizon: opts.rollout_horizon.max(1),
        core_mode: opts.core_mode.as_str().to_string(),
        wall_ms: t0.elapsed().as_millis() as u64,
    };
    Ok((ckpt, report))
}
