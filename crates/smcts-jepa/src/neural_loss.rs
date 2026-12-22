use crate::checkpoint::NEURAL_LATENT_DIM;
use crate::world_model::splitmix64;
use burn::prelude::*;
use burn::tensor::TensorData;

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

/// Radial chi-squared tail penalty against heavy latent norms (`EM-005`).
#[must_use]
pub fn radial_chi_sq_tail_loss(z: Tensor<2>, latent_dim: usize) -> Tensor<1> {
    let norm_sq = z.powf_scalar(2.0).sum_dim(1);
    let target = latent_dim as f32;
    let diff = norm_sq - target;
    let excess = (diff.clone() + diff.abs()) * 0.5;
    (excess / target).powf_scalar(2.0).mean()
}
