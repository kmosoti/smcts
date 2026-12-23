use crate::checkpoint::NEURAL_LATENT_DIM;
use crate::world_model::splitmix64;
use burn::prelude::*;
use burn::tensor::TensorData;
use burn::tensor::activation::log_softmax;

#[must_use]
pub fn random_unit_directions(num_dirs: usize, seed: u64, device: &Device) -> Tensor<2> {
    let mut vals = vec![0.0f32; NEURAL_LATENT_DIM * num_dirs];
    let mut h = splitmix64(seed ^ 0xA11C_E516_2E60_0001);
    for col in 0..num_dirs {
        let mut col_vec = [0.0f32; NEURAL_LATENT_DIM];
        let mut norm2 = 0.0f32;
        for slot in &mut col_vec {
            h = splitmix64(h);
            let u1 = (((h >> 40) as f32) + 1.0) / 16_777_217.0;
            h = splitmix64(h);
            let u2 = ((h >> 40) as f32) / 16_777_216.0;
            let g = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos();
            *slot = g;
            norm2 += g * g;
        }
        let inv = 1.0 / norm2.sqrt().max(1e-6);
        for (row, &cv) in col_vec.iter().enumerate() {
            vals[row * num_dirs + col] = cv * inv;
        }
    }
    Tensor::<2>::from_data(TensorData::new(vals, [NEURAL_LATENT_DIM, num_dirs]), device)
}

/// Batch-size-scaled Epps-Pulley 1D random-projection SIGReg statistic (`T_n = B * EP`).
#[must_use]
pub fn sigreg_epps_pulley_loss(z: Tensor<2>, dirs: &Tensor<2>) -> Tensor<1> {
    let [batch_sz, _] = z.dims();
    let proj = z.matmul(dirs.clone());
    let t_grid = [0.25f32, 0.5, 1.0, 1.5, 2.0, 2.5];
    let mut acc: Option<Tensor<1>> = None;
    for &t in &t_grid {
        let ang = proj.clone() * t;
        let mean_cos = ang.clone().cos().mean_dim(0);
        let mean_sin = ang.sin().mean_dim(0);
        let target_cf = (-0.5 * t * t).exp();
        let term = ((mean_cos - target_cf).powf_scalar(2.0) + mean_sin.powf_scalar(2.0)).mean()
            * target_cf;
        acc = Some(match acc {
            Some(prev) => prev + term,
            None => term,
        });
    }
    acc.expect("non-empty t_grid") * ((batch_sz.max(1) as f32) / (t_grid.len() as f32))
}

/// Two-sided radial chi-squared anchor preventing both heavy-tail explosions (`EM-005`)
/// and minority-domain latent shrinkage (`EM-007`).
#[must_use]
pub fn radial_chi_sq_tail_loss(z: Tensor<2>, latent_dim: usize) -> Tensor<1> {
    let norm_sq = z.powf_scalar(2.0).sum_dim(1);
    let target = latent_dim as f32;
    ((norm_sq - target) / target).powf_scalar(2.0).mean()
}

/// Explicit per-domain mean-zero and unit-variance moment match preventing hidden centroid
/// drift (`||E[z]|| > 0` bias that shifted Zendo `proj(E[z])` away from `mu_prior = proj(0)`).
#[must_use]
pub fn moment_match_loss(z: Tensor<2>) -> Tensor<1> {
    let mean = z.clone().mean_dim(0);
    let centered = z - mean.clone();
    let var = centered.powf_scalar(2.0).mean_dim(0);
    mean.powf_scalar(2.0).mean() + (var - 1.0).powf_scalar(2.0).mean() * 0.25
}

/// Numerically stable weighted binary cross-entropy with logits:
/// `max(x, 0) - x * y + ln(1 + exp(-|x|))`.
#[must_use]
pub fn weighted_bce_with_logits(
    logits: Tensor<2>,
    targets: Tensor<2>,
    weights: Tensor<2>,
) -> Tensor<1> {
    let pos_part = logits.clone().clamp_min(0.0);
    let abs_neg = logits.clone().abs().neg().exp().add_scalar(1.0).log();
    let bce = pos_part - logits * targets + abs_neg;
    (bce * weights).mean()
}

/// Masked multi-class cross-entropy over `logits [B, A]` with integer target actions
/// and binary validity mask `valid [B, 1]`.
#[must_use]
pub fn masked_policy_ce_loss(
    logits: Tensor<2>,
    target_onehot: Tensor<2>,
    valid_mask: Tensor<2>,
) -> Tensor<1> {
    let log_p = log_softmax(logits, 1);
    let nll = (log_p * target_onehot).sum_dim(1).neg();
    let denom = valid_mask.clone().sum().clamp_min(1.0);
    (nll * valid_mask).sum() / denom
}

/// Evaluates SIGReg Epps-Pulley, two-sided radial lock, and per-domain mean-0/var-1
/// centering separately per domain slice present in the batch.
#[must_use]
pub fn per_domain_manifold_loss(
    z: Tensor<2>,
    domains: &[u8],
    dirs: &Tensor<2>,
    latent_dim: usize,
    lambda_sigreg: f32,
    lambda_radial_tail: f32,
    device: &Device,
) -> Tensor<1> {
    per_domain_manifold_loss_ext(
        z,
        domains,
        dirs,
        latent_dim,
        lambda_sigreg,
        lambda_radial_tail,
        0.05,
        device,
    )
}

#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn per_domain_manifold_loss_ext(
    z: Tensor<2>,
    domains: &[u8],
    dirs: &Tensor<2>,
    latent_dim: usize,
    lambda_sigreg: f32,
    lambda_radial_tail: f32,
    lambda_moment: f32,
    device: &Device,
) -> Tensor<1> {
    let [b, _] = z.dims();
    let single = |zd: Tensor<2>| -> Tensor<1> {
        let mut l = sigreg_epps_pulley_loss(zd.clone(), dirs) * lambda_sigreg
            + radial_chi_sq_tail_loss(zd.clone(), latent_dim) * lambda_radial_tail;
        if lambda_moment > 0.0 {
            l = l + moment_match_loss(zd) * lambda_moment;
        }
        l
    };
    if b == 0 || domains.len() != b {
        return single(z);
    }
    let mut crafter_idx = Vec::new();
    let mut zendo_idx = Vec::new();
    for (i, &d) in domains.iter().enumerate() {
        if d == crate::core_mode::DOMAIN_ZENDO {
            zendo_idx.push(i as i64);
        } else {
            crafter_idx.push(i as i64);
        }
    }
    let slice_loss = |idxs: &[i64]| -> Tensor<1> {
        let idx_t =
            Tensor::<1, Int>::from_data(TensorData::new(idxs.to_vec(), [idxs.len()]), device);
        single(z.clone().select(0, idx_t))
    };
    match (crafter_idx.len() >= 2, zendo_idx.len() >= 2) {
        (true, true) => (slice_loss(&crafter_idx) + slice_loss(&zendo_idx)) * 0.5,
        (true, false) => slice_loss(&crafter_idx),
        (false, true) => slice_loss(&zendo_idx),
        (false, false) => single(z),
    }
}
