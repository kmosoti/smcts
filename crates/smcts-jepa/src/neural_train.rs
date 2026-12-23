use crate::checkpoint::{
    ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, fit_pca_projector,
    sigreg_diagnostics_from_latents,
};
use crate::core_mode::CoreMode;
use crate::neural_burn::{NeuralJepaModel, random_unit_directions, select_device};
use crate::neural_burn_ext::{ExtExportFlags, ema_update_encoder};
pub use crate::neural_train_types::{
    NeuralTrainConfig, NeuralTrainReport, Phase1aTrainOpts, Phase1bTrainOpts, RichTrainSample,
    TrainSample,
};
use crate::train_rollout::{
    CalibContext, RolloutWindowSampler, build_rollout_sequences, calibrate_d_cal,
    encode_all_latents, eval_validation_full, filter_samples_by_domain_rich,
};
use crate::train_step::{BalancedBatchSampler, compute_step_loss, cosine_lr_at};
use crate::world_model::splitmix64;
use burn::grad_clipping::GradientClippingConfig;
use burn::optim::{AdamWConfig, GradientsParams};
use burn::prelude::*;
use std::time::Instant;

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
    let empty_seeds = vec![0u64; train.len()];
    train_and_calibrate_seeded(
        train,
        train_meta,
        &empty_seeds,
        val,
        val_domains,
        d_cal,
        cal_domains,
        cfg,
        opts,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn train_and_calibrate_seeded(
    train: &[TrainSample],
    train_meta: &[(u64, u16, u8)],
    train_seeds: &[u64],
    val: &[TrainSample],
    val_domains: &[u8],
    d_cal: &[TrainSample],
    cal_domains: &[u8],
    cfg: &NeuralTrainConfig,
    opts: &Phase1aTrainOpts,
) -> Result<(JepaCheckpoint, NeuralTrainReport), String> {
    let train_r: Vec<RichTrainSample> = train.iter().map(RichTrainSample::from).collect();
    let val_r: Vec<RichTrainSample> = val.iter().map(RichTrainSample::from).collect();
    let cal_r: Vec<RichTrainSample> = d_cal.iter().map(RichTrainSample::from).collect();
    let ext = Phase1bTrainOpts {
        lambda_moment: 0.0,
        ..Phase1bTrainOpts::default()
    };
    train_and_calibrate_rich(
        &train_r,
        train_meta,
        train_seeds,
        &val_r,
        val_domains,
        &cal_r,
        cal_domains,
        cfg,
        opts,
        &ext,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn train_and_calibrate_rich(
    train: &[RichTrainSample],
    train_meta: &[(u64, u16, u8)],
    train_seeds: &[u64],
    val: &[RichTrainSample],
    val_domains: &[u8],
    d_cal: &[RichTrainSample],
    cal_domains: &[u8],
    cfg: &NeuralTrainConfig,
    opts: &Phase1aTrainOpts,
    ext: &Phase1bTrainOpts,
) -> Result<(JepaCheckpoint, NeuralTrainReport), String> {
    let raw_train_doms: Vec<u8> = if train_meta.len() == train.len() {
        train_meta.iter().map(|&(_, _, d)| d).collect()
    } else {
        train.iter().map(|s| s.domain_id).collect()
    };
    let (train_f, train_domains, train_kept) =
        filter_samples_by_domain_rich(train, &raw_train_doms, opts.domain_filter);
    let train_meta_f: Vec<(u64, u16, u8)> = if train_meta.len() == train.len() {
        train_kept.iter().map(|&i| train_meta[i]).collect()
    } else {
        Vec::new()
    };
    let train_seeds_f: Vec<u64> = if train_seeds.len() == train.len() {
        train_kept.iter().map(|&i| train_seeds[i]).collect()
    } else {
        vec![0u64; train_f.len()]
    };
    let (val_f, val_domains_f, _) =
        filter_samples_by_domain_rich(val, val_domains, opts.domain_filter);
    let (d_cal_f, cal_domains_f, _) =
        filter_samples_by_domain_rich(d_cal, cal_domains, opts.domain_filter);
    if train_f.is_empty() || val_f.is_empty() || d_cal_f.is_empty() {
        return Err(format!(
            "train, val, and d_cal must all be non-empty after domain_filter={}",
            opts.domain_filter.as_str()
        ));
    }
    let t0 = Instant::now();
    let arch = NeuralArchConfig {
        input_dim: ext.input_dim,
        hidden_dim: cfg.hidden_dim.max(16),
        latent_dim: NEURAL_LATENT_DIM,
        action_dim: ACTION_DIM,
    };
    let device = select_device(cfg.use_cuda, true);
    let mut model = NeuralJepaModel::init_seeded(arch, &device, cfg.seed).set_require_grad(true);
    let use_ema = ext.ema_decay > 0.0 && ext.ema_decay < 1.0;
    let mut ema_model = use_ema.then(|| model.clone().no_grad());
    let mut optim_cfg = AdamWConfig::new().with_weight_decay(cfg.weight_decay);
    if ext.grad_clip_norm > 0.0 {
        optim_cfg =
            optim_cfg.with_grad_clipping(Some(GradientClippingConfig::Norm(ext.grad_clip_norm)));
    }
    let mut optim = optim_cfg.init();

    let use_film = opts.core_mode == CoreMode::Modulated;
    let seqs = build_rollout_sequences(&train_meta_f, opts.rollout_horizon);
    let mut rng_state = splitmix64(cfg.seed);
    let mut roll_sampler = RolloutWindowSampler::new(seqs.len(), &mut rng_state);

    let mut sampler = BalancedBatchSampler::new(&train_domains, &mut rng_state);
    let bs = cfg.batch_size.max(8).min(train_f.len());
    let epochs = cfg.epochs.max(1);
    let steps_per_epoch = (train_f.len().div_ceil(bs)).max(1);
    let total_steps = epochs * steps_per_epoch;
    let (mut initial_loss, mut final_loss, mut global_step) = (f32::NAN, f32::NAN, 0usize);

    for epoch in 0..epochs {
        sampler.begin_epoch(&mut rng_state);
        let dirs = random_unit_directions(32, cfg.seed.wrapping_add(epoch as u64), &device);
        let (mut epoch_loss_sum, mut steps) = (0.0f64, 0usize);
        while steps < steps_per_epoch
            && let Some(sl) = sampler.next_batch(bs, &mut rng_state)
        {
            let batch_doms: Vec<u8> = sl.iter().map(|&i| train_domains[i]).collect();
            let target_ref = ema_model.as_ref().unwrap_or(&model);
            let total = compute_step_loss(
                &model,
                target_ref,
                &train_f,
                &train_domains,
                &train_meta_f,
                &train_seeds_f,
                &seqs,
                &mut roll_sampler,
                &sl,
                &batch_doms,
                &dirs,
                cfg,
                opts,
                ext,
                use_film,
                &device,
                &mut rng_state,
            );
            let lv: f32 = total.clone().into_scalar();
            if !lv.is_finite() {
                return Err(format!("non-finite training loss at epoch {epoch}: {lv}"));
            }
            if initial_loss.is_nan() {
                initial_loss = lv;
            }
            epoch_loss_sum += f64::from(lv);
            steps += 1;
            let cur_lr = cosine_lr_at(cfg.lr, global_step, total_steps, ext.cosine_lr);
            global_step += 1;
            let grads = GradientsParams::from_grads(total.backward(), &model);
            model = optim.step(cur_lr, model, grads);
            if let Some(ref mut ema) = ema_model {
                ema_update_encoder(ema, &model, ext.ema_decay);
            }
        }
        final_loss = (epoch_loss_sum / steps.max(1) as f64) as f32;
    }

    let (rw_tot, rw_used, rw_cov, rw_eps, rw_maps) = roll_sampler.coverage_stats();
    let (val_pred_mse, val_sigreg) = eval_validation_full(
        &model,
        &val_f,
        &val_domains_f,
        ext.input_dim,
        use_film,
        ext.use_film_norm,
        bs,
        cfg.seed,
        &device,
    );
    let pca_cap = train_f.len().min(65_536);
    let stride = (train_f.len() / pca_cap.max(1)).max(1);
    let pca_samples: Vec<RichTrainSample> = train_f.iter().step_by(stride).cloned().collect();
    let pca_doms: Vec<u8> = train_domains.iter().step_by(stride).copied().collect();
    let train_latents = encode_all_latents(
        &model,
        &pca_samples,
        &pca_doms,
        ext.input_dim,
        use_film,
        ext.use_film_norm,
        bs,
        &device,
    )?;
    let (proj_w, proj_lo, proj_hi) = fit_pca_projector(&train_latents, cfg.seed);
    let d_cal_latents = encode_all_latents(
        &model,
        &d_cal_f,
        &cal_domains_f,
        ext.input_dim,
        use_film,
        ext.use_film_norm,
        bs,
        &device,
    )?;
    let sigreg_stats = sigreg_diagnostics_from_latents(&d_cal_latents, cfg.seed);
    let mut flags = ExtExportFlags {
        export_film: use_film,
        film_norm: ext.use_film_norm,
        export_rf_action: ext.use_action_rf,
        export_value: ext.lambda_value > 0.0,
        export_policy: ext.lambda_policy > 0.0,
        mu_prior_crafter: [0.0; NEURAL_LATENT_DIM],
        mu_prior_zendo: [0.0; NEURAL_LATENT_DIM],
        has_domain_mu_prior: false,
    };
    let prelim = model.to_checkpoint_ext(
        arch,
        proj_w.clone(),
        proj_lo,
        proj_hi,
        0.05,
        0.05,
        d_cal_f.len(),
        sigreg_stats,
        opts.lambda_denoiser > 0.0,
        &flags,
    )?;
    let cal = calibrate_d_cal(
        &model,
        &CalibContext {
            prelim: &prelim,
            d_cal: &d_cal_f,
            cal_domains: &cal_domains_f,
            input_dim: ext.input_dim,
            use_film,
            film_norm: ext.use_film_norm,
            use_rf_action: ext.use_action_rf,
            batch_size: bs,
            device: &device,
            horizon: 1,
        },
    )?;
    flags.mu_prior_crafter = cal.mu_prior_crafter;
    flags.mu_prior_zendo = cal.mu_prior_zendo;
    flags.has_domain_mu_prior = ext.input_dim == crate::rich_obs::RICH_OBS_INPUT_DIM
        || ext.use_action_rf
        || ext.use_film_norm
        || ext.lambda_moment > 0.0;
    let mut ckpt = model.to_checkpoint_ext(
        arch,
        proj_w,
        proj_lo,
        proj_hi,
        cal.l2_quantile,
        cal.linf_quantile,
        cal.residuals_count,
        sigreg_stats,
        opts.lambda_denoiser > 0.0,
        &flags,
    )?;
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
        epochs_run: epochs,
        rollout_horizon: opts.rollout_horizon.max(1),
        core_mode: opts.core_mode.as_str().to_string(),
        progress_boost: opts.progress_boost,
        domain_filter: opts.domain_filter.as_str().to_string(),
        rollout_windows_total: rw_tot,
        rollout_windows_used: rw_used,
        rollout_window_coverage: rw_cov,
        rollout_episodes_used: rw_eps,
        rollout_maps_used: rw_maps,
        crafter_cal_norm_mse: cal.crafter_norm_mse,
        crafter_cal_within_action_auroc: cal.crafter_within_action_auroc,
        zendo_cal_norm_mse: cal.zendo_norm_mse,
        crafter_blocked_move_auroc: cal.crafter_blocked_move_auroc,
        zendo_submit_auroc: cal.zendo_submit_auroc,
        crafter_mu_norm: cal.crafter_mu_norm,
        zendo_mu_norm: cal.zendo_mu_norm,
        wall_ms: t0.elapsed().as_millis() as u64,
    };
    Ok((ckpt, report))
}
