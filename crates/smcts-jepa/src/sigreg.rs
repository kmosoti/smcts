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
            let dc = mean_cos - target_cf;
            dir_ep += target_cf * (dc * dc + mean_sin * mean_sin);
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

fn bounds_from_rows(
    rows: &[[f32; NEURAL_LATENT_DIM]],
    latents: &[[f32; NEURAL_LATENT_DIM]],
) -> (Vec<f32>, LatentVec, LatentVec) {
    let mut flat = Vec::with_capacity(LATENT_DIM * NEURAL_LATENT_DIM);
    for r in rows {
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
    bounds_from_rows(&rows, latents)
}

/// Fits an orthonormal top-24 PCA projector via deflated power iteration on centered latents.
#[must_use]
pub fn fit_pca_projector(
    latents: &[[f32; NEURAL_LATENT_DIM]],
    seed: u64,
) -> (Vec<f32>, LatentVec, LatentVec) {
    if latents.len() < 2 {
        return fit_orthogonal_projector(latents, seed);
    }
    let n = latents.len() as f64;
    let mut mean = [0.0f64; NEURAL_LATENT_DIM];
    for z in latents {
        for (m, &v) in mean.iter_mut().zip(z.iter()) {
            *m += f64::from(v);
        }
    }
    for m in &mut mean {
        *m /= n;
    }

    // Build symmetric sample covariance matrix (64x64).
    let mut cov = vec![0.0f64; NEURAL_LATENT_DIM * NEURAL_LATENT_DIM];
    for z in latents {
        let mut c = [0.0f64; NEURAL_LATENT_DIM];
        for i in 0..NEURAL_LATENT_DIM {
            c[i] = f64::from(z[i]) - mean[i];
        }
        for i in 0..NEURAL_LATENT_DIM {
            let ci = c[i];
            let row = &mut cov[i * NEURAL_LATENT_DIM..(i + 1) * NEURAL_LATENT_DIM];
            for (dst, &cj) in row.iter_mut().zip(c.iter()) {
                *dst += ci * cj;
            }
        }
    }
    let inv_n = 1.0 / (n - 1.0).max(1.0);
    for slot in &mut cov {
        *slot *= inv_n;
    }

    let mut rows = vec![[0.0f32; NEURAL_LATENT_DIM]; LATENT_DIM];
    let mut h = splitmix64(seed ^ 0x9CA0_2424_5162_E601);
    for comp in 0..LATENT_DIM {
        let mut seed_v = [0.0f64; NEURAL_LATENT_DIM];
        for slot in &mut seed_v {
            h = splitmix64(h);
            *slot = (f64::from((h >> 40) as u32) / 8_388_608.0) - 1.0;
        }
        orthogonalize_and_norm(&mut seed_v, &rows[..comp]);
        let mut v = seed_v;
        for _ in 0..20 {
            let mut nxt = [0.0f64; NEURAL_LATENT_DIM];
            for i in 0..NEURAL_LATENT_DIM {
                let row = &cov[i * NEURAL_LATENT_DIM..(i + 1) * NEURAL_LATENT_DIM];
                nxt[i] = row.iter().zip(v.iter()).map(|(&a, &b)| a * b).sum();
            }
            // Two-pass Gram-Schmidt (DGKS) + nullspace fallback for rank-deficient inputs.
            orthogonalize_only(&mut nxt, &rows[..comp]);
            let norm = nxt.iter().map(|&x| x * x).sum::<f64>().sqrt();
            if norm < 1e-8 {
                v = seed_v;
                break;
            }
            for dst in &mut nxt {
                *dst /= norm;
            }
            orthogonalize_and_norm(&mut nxt, &rows[..comp]);
            v = nxt;
        }
        for (dst, &src) in rows[comp].iter_mut().zip(v.iter()) {
            *dst = src as f32;
        }
        // Deflate covariance along extracted eigenvector.
        let mut eig = 0.0f64;
        for i in 0..NEURAL_LATENT_DIM {
            let row = &cov[i * NEURAL_LATENT_DIM..(i + 1) * NEURAL_LATENT_DIM];
            let cv: f64 = row.iter().zip(v.iter()).map(|(&a, &b)| a * b).sum();
            eig += v[i] * cv;
        }
        let eig_pos = eig.max(0.0);
        for i in 0..NEURAL_LATENT_DIM {
            let vi = v[i] * eig_pos;
            let row = &mut cov[i * NEURAL_LATENT_DIM..(i + 1) * NEURAL_LATENT_DIM];
            for (dst, &vj) in row.iter_mut().zip(v.iter()) {
                *dst -= vi * vj;
            }
        }
    }
    bounds_from_rows(&rows, latents)
}

fn orthogonalize_only(v: &mut [f64; NEURAL_LATENT_DIM], prev_rows: &[[f32; NEURAL_LATENT_DIM]]) {
    for _pass in 0..2 {
        for prev in prev_rows {
            let dot: f64 = v
                .iter()
                .zip(prev.iter())
                .map(|(&a, &b)| a * f64::from(b))
                .sum();
            for (dst, &p) in v.iter_mut().zip(prev.iter()) {
                *dst -= dot * f64::from(p);
            }
        }
    }
}

fn orthogonalize_and_norm(
    v: &mut [f64; NEURAL_LATENT_DIM],
    prev_rows: &[[f32; NEURAL_LATENT_DIM]],
) {
    orthogonalize_only(v, prev_rows);
    let norm = v.iter().map(|&x| x * x).sum::<f64>().sqrt().max(1e-12);
    for dst in v.iter_mut() {
        *dst /= norm;
    }
}

/// Computes split-conformal quantile of a non-negative residual vector.
#[must_use]
pub fn split_conformal_quantile_slice(residuals: &[f32], delta: f32, horizon: usize) -> f32 {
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

/// Fits a scalar temperature `T > 0` minimizing binary NLL on `(logit, feasible)` pairs.
#[must_use]
pub fn fit_feasibility_temperature(logits: &[f32], labels: &[bool]) -> f32 {
    let n = logits.len().min(labels.len());
    if n == 0 {
        return 1.0;
    }
    let mut best_t = 1.0f32;
    let mut best_nll = f64::INFINITY;
    for &t in &[0.5f32, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5, 3.0, 4.0] {
        let mut nll = 0.0f64;
        for (&logit, &ok) in logits.iter().zip(labels.iter()).take(n) {
            let s = f64::from((logit / t).clamp(-30.0, 30.0));
            let p = (1.0 / (1.0 + (-s).exp())).clamp(1e-6, 1.0 - 1e-6);
            nll -= if ok { p.ln() } else { (1.0 - p).ln() };
        }
        if nll < best_nll {
            best_nll = nll;
            best_t = t;
        }
    }
    best_t
}
