use crate::checkpoint::{
    ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, OBS_INPUT_DIM,
    fit_pca_projector, sigreg_diagnostics_from_latents,
};
use crate::core_mode::{CoreMode, DOMAIN_ZENDO};
use crate::neural_burn::{
    NeuralJepaModel, domain_onehot_tensor, per_domain_manifold_loss, random_unit_directions,
    select_device,
};
pub use crate::neural_train_types::{
    NeuralTrainConfig, NeuralTrainReport, Phase1aTrainOpts, TrainSample,
};
use crate::train_rollout::{
    CalibContext, RolloutWindowSampler, build_batch, build_rollout_sequences, calibrate_d_cal,
    compute_rollout_loss, encode_all_latents, eval_validation_full, filter_samples_by_domain,
    fisher_yates_shuffle,
};
use crate::world_model::splitmix64;
use burn::optim::{AdamWConfig, GradientsParams};
use burn::prelude::*;
use burn::tensor::activation::sigmoid;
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
    let raw_train_doms: Vec<u8> = if train_meta.len() == train.len() {
        train_meta.iter().map(|&(_, _, d)| d).collect()
    } else {
        train.iter().map(|s| s.domain_id).collect()
    };
    let (train_f, train_domains, train_kept) =
        filter_samples_by_domain(train, &raw_train_doms, opts.domain_filter);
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
    let (val_f, val_domains_f, _) = filter_samples_by_domain(val, val_domains, opts.domain_filter);
    let (d_cal_f, cal_domains_f, _) =
        filter_samples_by_domain(d_cal, cal_domains, opts.domain_filter);
    let (train, train_meta, train_seeds, val, val_domains, d_cal, cal_domains) = (
        train_f.as_slice(),
        train_meta_f.as_slice(),
        train_seeds_f.as_slice(),
        val_f.as_slice(),
        val_domains_f.as_slice(),
        d_cal_f.as_slice(),
        cal_domains_f.as_slice(),
    );
    if train.is_empty() || val.is_empty() || d_cal.is_empty() {
        return Err(format!(
            "train, val, and d_cal must all be non-empty after domain_filter={}",
            opts.domain_filter.as_str()
        ));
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
    let seqs = build_rollout_sequences(train_meta, opts.rollout_horizon);
    let mut rng_state = splitmix64(cfg.seed);
    let mut roll_sampler = RolloutWindowSampler::new(seqs.len(), &mut rng_state);

    let mut c_order: Vec<usize> = train_domains
        .iter()
        .enumerate()
        .filter(|&(_, &d)| d != DOMAIN_ZENDO)
        .map(|(i, _)| i)
        .collect();
    let mut z_order: Vec<usize> = train_domains
        .iter()
        .enumerate()
        .filter(|&(_, &d)| d == DOMAIN_ZENDO)
        .map(|(i, _)| i)
        .collect();
    let balanced = !c_order.is_empty() && !z_order.is_empty();
    let mut all_order: Vec<usize> = (0..train.len()).collect();
    let mut c_cur = 0usize;
    let mut z_cur = 0usize;
    fisher_yates_shuffle(&mut c_order, &mut rng_state);
    fisher_yates_shuffle(&mut z_order, &mut rng_state);

    let bs = cfg.batch_size.max(8).min(train.len());
    let mut initial_loss = f32::NAN;
    let mut final_loss = f32::NAN;
    let steps_per_epoch = (train.len().div_ceil(bs)).max(1);

    for epoch in 0..cfg.epochs.max(1) {
        if !balanced {
            fisher_yates_shuffle(&mut all_order, &mut rng_state);
        }
        let dirs = random_unit_directions(32, cfg.seed.wrapping_add(epoch as u64), &device);
        let mut epoch_loss_sum = 0.0f64;
        let mut steps = 0usize;
        let mut pos = 0usize;
        while steps < steps_per_epoch && (balanced || pos < all_order.len()) {
            let sl: Vec<usize> = if balanced {
                let half_c = bs / 2;
                let half_z = bs - half_c;
                let mut v = Vec::with_capacity(bs);
                for _ in 0..half_c {
                    if c_cur >= c_order.len() {
                        fisher_yates_shuffle(&mut c_order, &mut rng_state);
                        c_cur = 0;
                    }
                    v.push(c_order[c_cur]);
                    c_cur += 1;
                }
                for _ in 0..half_z {
                    if z_cur >= z_order.len() {
                        fisher_yates_shuffle(&mut z_order, &mut rng_state);
                        z_cur = 0;
                    }
                    v.push(z_order[z_cur]);
                    z_cur += 1;
                }
                v
            } else {
                let end = (pos + bs).min(all_order.len());
                let slice = all_order[pos..end].to_vec();
                pos = end;
                slice
            };
            let batch_doms: Vec<u8> = sl.iter().map(|&i| train_domains[i]).collect();
            let batch = build_batch(
                train,
                &train_domains,
                &sl,
                &device,
                opts.input_noise_std,
                opts.progress_boost,
                &mut rng_state,
            );
            let doh = use_film.then(|| domain_onehot_tensor(&batch_doms, &device));
            let z_curr = model.encode_mod(batch.obs, doh.as_ref());
            let z_target = model.encode_mod(batch.next_obs, doh.as_ref()).detach();
            let (z_pred, rf) = model.predict_mod(z_curr.clone(), batch.act, doh.as_ref());
            let diff = z_pred.clone() - z_target;
            let [nb, _] = rf.dims();
            let rf_loss = (rf.clone().slice([0..nb, 0..1]) - batch.rew)
                .powf_scalar(2.0)
                .mean()
                + ((sigmoid(rf.slice([0..nb, 1..2])) - batch.feas).powf_scalar(2.0)
                    * batch.weights.clone())
                .mean();
            let den_target = diff.clone().powf_scalar(2.0).sum_dim(1).sqrt().detach();
            let trans_mse = (diff.powf_scalar(2.0).mean_dim(1) * batch.weights).mean();
            let manifold = per_domain_manifold_loss(
                z_curr,
                &batch_doms,
                &dirs,
                NEURAL_LATENT_DIM,
                cfg.lambda_sigreg,
                opts.lambda_radial_tail,
                &device,
            );
            let mut total = trans_mse
                + manifold
                + (NeuralJepaModel::progression_readout(&z_pred) - batch.prog)
                    .powf_scalar(2.0)
                    .mean()
                    * cfg.lambda_prog
                + rf_loss * cfg.lambda_rf
                + (model.predict_noise(z_pred) - den_target)
                    .powf_scalar(2.0)
                    .mean()
                    * opts.lambda_denoiser;
            let picked_wins = roll_sampler.draw(32, &seqs, train_meta, train_seeds, &mut rng_state);
            if let Some(rl) = compute_rollout_loss(
                &model,
                train,
                &train_domains,
                &seqs,
                &picked_wins,
                opts.rollout_horizon,
                use_film,
                opts.input_noise_std,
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
        }
        final_loss = (epoch_loss_sum / steps.max(1) as f64) as f32;
    }

    let (rw_tot, rw_used, rw_cov, rw_eps, rw_maps) = roll_sampler.coverage_stats();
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
            horizon: 1,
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
        wall_ms: t0.elapsed().as_millis() as u64,
    };
    Ok((ckpt, report))
}
