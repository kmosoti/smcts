use crate::checkpoint::{NEURAL_LATENT_DIM, SigRegNormStats};
use crate::embed::{LATENT_DIM, LatentVec};
use crate::world_model::splitmix64;

#[must_use]
pub fn sigreg_diagnostics_from_latents(
    latents: &[[f32; NEURAL_LATENT_DIM]],
    seed: u64,
) -> SigRegNormStats {
    if latents.is_empty() {
        return SigRegNormStats {
            mean_norm: 0.0,
            std_norm: 0.0,
            p95_norm: 0.0,
            p99_norm: 0.0,
            epps_pulley_stat: 0.0,
        };
    }
    let mut norms: Vec<f32> = latents
        .iter()
        .map(|z| z.iter().map(|&v| v * v).sum::<f32>().sqrt())
        .collect();
    norms.sort_by(f32::total_cmp);
    let n = norms.len() as f32;
    let mean_norm = norms.iter().copied().sum::<f32>() / n;
    let var_norm = norms
        .iter()
        .map(|&v| (v - mean_norm) * (v - mean_norm))
        .sum::<f32>()
        / n;
    let p95_norm = norms[((norms.len() - 1) * 95) / 100];
    let p99_norm = norms[((norms.len() - 1) * 99) / 100];

    let num_dirs = 32usize;
    let t_grid = [0.25f32, 0.5, 1.0, 1.5, 2.0, 2.5];
    let mut h = splitmix64(seed ^ 0x5162_E600_1234_5678);
    let mut ep_sum = 0.0f64;
    for _ in 0..num_dirs {
        let mut dir = [0.0f32; NEURAL_LATENT_DIM];
        let mut d_norm2 = 0.0f32;
        for slot in &mut dir {
            h = splitmix64(h);
            let u1 = (((h >> 40) as f32) + 1.0) / 16_777_217.0;
            h = splitmix64(h);
            let u2 = ((h >> 40) as f32) / 16_777_216.0;
            let g = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos();
            *slot = g;
            d_norm2 += g * g;
        }
        let inv = 1.0 / d_norm2.sqrt().max(1e-6);
        for slot in &mut dir {
            *slot *= inv;
        }
        let mut dir_ep = 0.0f64;
        for &t in &t_grid {
            let mut mean_cos = 0.0f64;
            let mut mean_sin = 0.0f64;
            for z in latents {
                let proj: f32 = z.iter().zip(dir.iter()).map(|(&a, &b)| a * b).sum();
                let ang = f64::from(t * proj);
                mean_cos += ang.cos();
                mean_sin += ang.sin();
            }
            mean_cos /= f64::from(n);
            mean_sin /= f64::from(n);
            let target_cf = (-0.5 * f64::from(t * t)).exp();
            let weight = target_cf;
            let dc = mean_cos - target_cf;
            dir_ep += weight * (dc * dc + mean_sin * mean_sin);
        }
        ep_sum += dir_ep / (t_grid.len() as f64);
    }

    SigRegNormStats {
        mean_norm,
        std_norm: var_norm.sqrt(),
        p95_norm,
        p99_norm,
        epps_pulley_stat: (ep_sum / (num_dirs as f64)) as f32,
    }
}

#[must_use]
pub fn fit_orthogonal_projector(
    latents: &[[f32; NEURAL_LATENT_DIM]],
    seed: u64,
) -> (Vec<f32>, LatentVec, LatentVec) {
    let mut rows = vec![[0.0f32; NEURAL_LATENT_DIM]; LATENT_DIM];
    let mut h = splitmix64(seed ^ 0x0270_6424_CAFE_BABE);
    for i in 0..LATENT_DIM {
        let mut v = [0.0f32; NEURAL_LATENT_DIM];
        for slot in &mut v {
            h = splitmix64(h);
            *slot = (((h >> 40) as f32) / 8_388_608.0) - 1.0;
        }
        for prev in &rows[..i] {
            let dot: f32 = v.iter().zip(prev.iter()).map(|(&a, &b)| a * b).sum();
            for (dst, &p) in v.iter_mut().zip(prev.iter()) {
                *dst -= dot * p;
            }
        }
        let norm = v.iter().map(|&x| x * x).sum::<f32>().sqrt().max(1e-6);
        for dst in &mut v {
            *dst /= norm;
        }
        rows[i] = v;
    }

    let mut flat = Vec::with_capacity(LATENT_DIM * NEURAL_LATENT_DIM);
    for r in &rows {
        flat.extend_from_slice(r);
    }

    let mut lo = [-2.5f32; LATENT_DIM];
    let mut hi = [2.5f32; LATENT_DIM];
    if !latents.is_empty() {
        for (i, r) in rows.iter().enumerate() {
            let mut vals: Vec<f32> = latents
                .iter()
                .map(|z| r.iter().zip(z.iter()).map(|(&a, &b)| a * b).sum())
                .collect();
            vals.sort_by(f32::total_cmp);
            let p01 = vals[(vals.len() - 1) / 100];
            let p99 = vals[((vals.len() - 1) * 99) / 100];
            if (p99 - p01).abs() > 1e-3 {
                lo[i] = p01;
                hi[i] = p99;
            }
        }
    }
    (flat, lo, hi)
}
