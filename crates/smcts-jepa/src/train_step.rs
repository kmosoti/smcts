use crate::action_codec::CRAFTER_ACTION_COUNT;
use crate::checkpoint::NEURAL_LATENT_DIM;
use crate::core_mode::DOMAIN_ZENDO;
use crate::ext_weights::POLICY_ACTION_DIM;
use crate::neural_burn::{NeuralJepaModel, domain_onehot_tensor};
use crate::neural_loss::{
    masked_policy_ce_loss, per_domain_manifold_loss_ext, weighted_bce_with_logits,
};
use crate::neural_train_types::{
    NeuralTrainConfig, Phase1aTrainOpts, Phase1bTrainOpts, RichTrainSample,
};
use crate::train_rollout::{RolloutWindowSampler, build_batch_rich, compute_rollout_loss_ext};
use burn::prelude::*;
use burn::tensor::TensorData;
use burn::tensor::activation::sigmoid;

/// Balanced domain minibatch cursor drawing 50/50 Crafter/Zendo batches when both domains exist.
pub struct BalancedBatchSampler {
    c_order: Vec<usize>,
    z_order: Vec<usize>,
    all_order: Vec<usize>,
    c_cur: usize,
    z_cur: usize,
    pos: usize,
    balanced: bool,
}

impl BalancedBatchSampler {
    pub fn new(domains: &[u8], rng: &mut u64) -> Self {
        let mut c_order: Vec<usize> = domains
            .iter()
            .enumerate()
            .filter(|&(_, &d)| d != DOMAIN_ZENDO)
            .map(|(i, _)| i)
            .collect();
        let mut z_order: Vec<usize> = domains
            .iter()
            .enumerate()
            .filter(|&(_, &d)| d == DOMAIN_ZENDO)
            .map(|(i, _)| i)
            .collect();
        let balanced = !c_order.is_empty() && !z_order.is_empty();
        crate::train_rollout::fisher_yates_shuffle(&mut c_order, rng);
        crate::train_rollout::fisher_yates_shuffle(&mut z_order, rng);
        Self {
            c_order,
            z_order,
            all_order: (0..domains.len()).collect(),
            c_cur: 0,
            z_cur: 0,
            pos: 0,
            balanced,
        }
    }

    pub fn begin_epoch(&mut self, rng: &mut u64) {
        self.pos = 0;
        if !self.balanced {
            crate::train_rollout::fisher_yates_shuffle(&mut self.all_order, rng);
        }
    }

    pub fn next_batch(&mut self, bs: usize, rng: &mut u64) -> Option<Vec<usize>> {
        if self.balanced {
            let half_c = bs / 2;
            let half_z = bs - half_c;
            let mut v = Vec::with_capacity(bs);
            for _ in 0..half_c {
                if self.c_cur >= self.c_order.len() {
                    crate::train_rollout::fisher_yates_shuffle(&mut self.c_order, rng);
                    self.c_cur = 0;
                }
                v.push(self.c_order[self.c_cur]);
                self.c_cur += 1;
            }
            for _ in 0..half_z {
                if self.z_cur >= self.z_order.len() {
                    crate::train_rollout::fisher_yates_shuffle(&mut self.z_order, rng);
                    self.z_cur = 0;
                }
                v.push(self.z_order[self.z_cur]);
                self.z_cur += 1;
            }
            Some(v)
        } else if self.pos < self.all_order.len() {
            let end = (self.pos + bs).min(self.all_order.len());
            let sl = self.all_order[self.pos..end].to_vec();
            self.pos = end;
            Some(sl)
        } else {
            None
        }
    }
}

/// Cosine annealing LR schedule with 5% linear warmup and 5% minimum floor.
#[must_use]
pub fn cosine_lr_at(base_lr: f64, step: usize, total_steps: usize, enabled: bool) -> f64 {
    if !enabled || total_steps <= 1 {
        return base_lr;
    }
    let warmup = (total_steps / 20).max(1);
    if step < warmup {
        return base_lr * ((step + 1) as f64 / warmup as f64);
    }
    let prog = ((step - warmup) as f64 / (total_steps - warmup).max(1) as f64).clamp(0.0, 1.0);
    let cos = 0.5 * (1.0 + (std::f64::consts::PI * prog).cos());
    base_lr * (0.05 + 0.95 * cos)
}

fn domain_action_mask_tensor(domains: &[u8], device: &Device) -> Tensor<2> {
    let b = domains.len();
    let mut mask = vec![0.0f32; b * POLICY_ACTION_DIM];
    for (row, &d) in domains.iter().enumerate() {
        if d != DOMAIN_ZENDO {
            for col in CRAFTER_ACTION_COUNT..POLICY_ACTION_DIM {
                mask[row * POLICY_ACTION_DIM + col] = -1.0e9;
            }
        }
    }
    Tensor::<2>::from_data(TensorData::new(mask, [b, POLICY_ACTION_DIM]), device)
}

#[allow(clippy::too_many_arguments)]
pub fn compute_step_loss(
    model: &NeuralJepaModel,
    target_enc: &NeuralJepaModel,
    train: &[RichTrainSample],
    train_domains: &[u8],
    train_meta: &[(u64, u16, u8)],
    train_seeds: &[u64],
    seqs: &[Vec<usize>],
    roll_sampler: &mut RolloutWindowSampler,
    sl: &[usize],
    batch_doms: &[u8],
    dirs: &Tensor<2>,
    cfg: &NeuralTrainConfig,
    opts: &Phase1aTrainOpts,
    ext: &Phase1bTrainOpts,
    use_film: bool,
    device: &Device,
    rng_state: &mut u64,
) -> Tensor<1> {
    let batch = build_batch_rich(
        train,
        train_domains,
        sl,
        ext.input_dim,
        device,
        opts.input_noise_std,
        opts.progress_boost,
        ext.neg_feas_weight,
        rng_state,
    );
    let doh = use_film.then(|| domain_onehot_tensor(batch_doms, device));
    let z_curr = model.encode_mod_ext(batch.obs, doh.as_ref(), ext.use_film_norm);
    let z_target = target_enc
        .encode_mod_ext(batch.next_obs, doh.as_ref(), ext.use_film_norm)
        .detach();
    let (z_pred, rf, rf_act) = model.predict_mod_ext(
        z_curr.clone(),
        batch.act,
        doh.as_ref(),
        ext.use_film_norm,
        ext.use_action_rf,
    );
    let diff = z_pred.clone() - z_target.clone();
    let [nb, _] = rf.dims();

    let (rew_pred, feas_logit, prog_pred) = if let Some(ra) = rf_act {
        (
            ra.clone().slice([0..nb, 0..1]),
            ra.clone().slice([0..nb, 1..2]),
            sigmoid(ra.slice([0..nb, 2..3]).clamp(-30.0, 30.0)),
        )
    } else {
        (
            rf.clone().slice([0..nb, 0..1]),
            rf.slice([0..nb, 1..2]),
            NeuralJepaModel::progression_readout(&z_pred),
        )
    };
    let rew_loss = ((rew_pred - batch.rew).powf_scalar(2.0) * batch.weights.clone()).mean();
    let feas_loss = if ext.use_bce_feas {
        weighted_bce_with_logits(feas_logit, batch.feas, batch.feas_weights)
    } else {
        ((sigmoid(feas_logit) - batch.feas).powf_scalar(2.0) * batch.weights.clone()).mean()
    };
    let rf_loss = rew_loss + feas_loss;
    let den_target = diff.clone().powf_scalar(2.0).sum_dim(1).sqrt().detach();
    let trans_mse = (diff.powf_scalar(2.0).mean_dim(1) * batch.weights).mean();
    let manifold = per_domain_manifold_loss_ext(
        z_curr.clone(),
        batch_doms,
        dirs,
        NEURAL_LATENT_DIM,
        cfg.lambda_sigreg,
        opts.lambda_radial_tail,
        ext.lambda_moment,
        device,
    );
    let mut total = trans_mse
        + manifold
        + (prog_pred - batch.prog).powf_scalar(2.0).mean() * cfg.lambda_prog
        + rf_loss * cfg.lambda_rf;

    if opts.lambda_denoiser > 0.0 {
        total = total
            + (model.predict_noise(z_pred.clone()) - den_target)
                .powf_scalar(2.0)
                .mean()
                * opts.lambda_denoiser;
    }
    if ext.lambda_value > 0.0 {
        let v_curr = model.predict_value(z_curr.clone());
        let v_next = model.predict_value(z_target);
        let denom = batch.val_mask.clone().sum().clamp_min(1.0);
        let v_loss = ((v_curr - batch.mc_ret).powf_scalar(2.0) * batch.val_mask.clone()).sum()
            / denom.clone()
            + ((v_next - batch.next_mc_ret).powf_scalar(2.0) * batch.val_mask).sum() / denom * 0.5;
        total = total + v_loss * ext.lambda_value;
    }
    if ext.lambda_policy > 0.0 {
        let raw_logits = model.predict_policy(z_curr);
        let masked_logits = raw_logits + domain_action_mask_tensor(batch_doms, device);
        let pol_loss = masked_policy_ce_loss(masked_logits, batch.pol_onehot, batch.pol_mask);
        total = total + pol_loss * ext.lambda_policy;
    }

    let picked_wins = roll_sampler.draw(
        ext.rollout_batch.max(1),
        seqs,
        train_meta,
        train_seeds,
        rng_state,
    );
    if let Some(rl) = compute_rollout_loss_ext(
        model,
        target_enc,
        train,
        train_domains,
        seqs,
        &picked_wins,
        ext.input_dim,
        opts.rollout_horizon,
        use_film,
        ext.use_film_norm,
        opts.input_noise_std,
        opts.lambda_radial_tail,
        device,
        rng_state,
    ) {
        total = total + rl;
    }
    total
}

pub fn train_and_calibrate(
    train: &[crate::neural_train_types::TrainSample],
    val: &[crate::neural_train_types::TrainSample],
    d_cal: &[crate::neural_train_types::TrainSample],
    cfg: &NeuralTrainConfig,
) -> Result<
    (
        crate::checkpoint::JepaCheckpoint,
        crate::neural_train_types::NeuralTrainReport,
    ),
    String,
> {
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
    train: &[crate::neural_train_types::TrainSample],
    train_meta: &[(u64, u16, u8)],
    val: &[crate::neural_train_types::TrainSample],
    val_domains: &[u8],
    d_cal: &[crate::neural_train_types::TrainSample],
    cal_domains: &[u8],
    cfg: &NeuralTrainConfig,
    opts: &Phase1aTrainOpts,
) -> Result<
    (
        crate::checkpoint::JepaCheckpoint,
        crate::neural_train_types::NeuralTrainReport,
    ),
    String,
> {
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
    train: &[crate::neural_train_types::TrainSample],
    train_meta: &[(u64, u16, u8)],
    train_seeds: &[u64],
    val: &[crate::neural_train_types::TrainSample],
    val_domains: &[u8],
    d_cal: &[crate::neural_train_types::TrainSample],
    cal_domains: &[u8],
    cfg: &NeuralTrainConfig,
    opts: &Phase1aTrainOpts,
) -> Result<
    (
        crate::checkpoint::JepaCheckpoint,
        crate::neural_train_types::NeuralTrainReport,
    ),
    String,
> {
    let train_r: Vec<RichTrainSample> = train.iter().map(RichTrainSample::from).collect();
    let val_r: Vec<RichTrainSample> = val.iter().map(RichTrainSample::from).collect();
    let cal_r: Vec<RichTrainSample> = d_cal.iter().map(RichTrainSample::from).collect();
    let ext = Phase1bTrainOpts {
        lambda_moment: 0.0,
        ..Phase1bTrainOpts::default()
    };
    crate::neural_train::train_and_calibrate_rich(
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
