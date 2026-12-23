use crate::checkpoint::NEURAL_LATENT_DIM;
use crate::core_mode::{DOMAIN_ZENDO, DomainFilter};
use crate::neural_train_types::RichTrainSample;
use crate::world_model::splitmix64;

/// Exact `O(N log N)` Mann-Whitney U ROC-AUC with mid-rank tie handling.
#[must_use]
pub fn roc_auc_fast(scores: &[(f32, bool)]) -> Option<f32> {
    let n_pos = scores.iter().filter(|x| x.1).count();
    let n_neg = scores.len().saturating_sub(n_pos);
    if n_pos == 0 || n_neg == 0 {
        return None;
    }
    let mut sorted: Vec<(f32, bool)> = scores
        .iter()
        .copied()
        .filter(|(s, _)| s.is_finite())
        .collect();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut rank_sum_pos = 0.0f64;
    let mut i = 0usize;
    while i < sorted.len() {
        let mut j = i + 1;
        while j < sorted.len() && (sorted[j].0 - sorted[i].0).abs() < 1e-12 {
            j += 1;
        }
        let avg_rank = 0.5 * ((i + 1) as f64 + j as f64);
        for &(_, is_pos) in &sorted[i..j] {
            if is_pos {
                rank_sum_pos += avg_rank;
            }
        }
        i = j;
    }
    let p = n_pos as f64;
    let n = n_neg as f64;
    let u = rank_sum_pos - p * (p + 1.0) * 0.5;
    Some((u / (p * n)).clamp(0.0, 1.0) as f32)
}

#[must_use]
pub fn compute_domain_means(
    latents: &[[f32; NEURAL_LATENT_DIM]],
    domains: &[u8],
) -> ([f32; NEURAL_LATENT_DIM], [f32; NEURAL_LATENT_DIM], f32, f32) {
    let mut c_sum = [0.0f64; NEURAL_LATENT_DIM];
    let mut z_sum = [0.0f64; NEURAL_LATENT_DIM];
    let (mut cn, mut zn) = (0usize, 0usize);
    for (z, &d) in latents.iter().zip(domains.iter()) {
        if d == DOMAIN_ZENDO {
            zn += 1;
            for (s, &v) in z_sum.iter_mut().zip(z.iter()) {
                *s += f64::from(v);
            }
        } else {
            cn += 1;
            for (s, &v) in c_sum.iter_mut().zip(z.iter()) {
                *s += f64::from(v);
            }
        }
    }
    let mut c_mu = [0.0f32; NEURAL_LATENT_DIM];
    let mut z_mu = [0.0f32; NEURAL_LATENT_DIM];
    if cn > 0 {
        for (dst, &s) in c_mu.iter_mut().zip(c_sum.iter()) {
            *dst = (s / cn as f64) as f32;
        }
    }
    if zn > 0 {
        for (dst, &s) in z_mu.iter_mut().zip(z_sum.iter()) {
            *dst = (s / zn as f64) as f32;
        }
    }
    let c_norm = c_mu.iter().map(|&v| v * v).sum::<f32>().sqrt();
    let z_norm = z_mu.iter().map(|&v| v * v).sum::<f32>().sqrt();
    (c_mu, z_mu, c_norm, z_norm)
}

pub fn filter_samples_by_domain_rich(
    samples: &[RichTrainSample],
    domains: &[u8],
    filter: DomainFilter,
) -> (Vec<RichTrainSample>, Vec<u8>, Vec<usize>) {
    let mut out_s = Vec::with_capacity(samples.len());
    let mut out_d = Vec::with_capacity(samples.len());
    let mut kept_idx = Vec::with_capacity(samples.len());
    for (i, s) in samples.iter().enumerate() {
        let d = domains.get(i).copied().unwrap_or(s.domain_id);
        if filter.matches(d) {
            out_s.push(s.clone());
            out_d.push(d);
            kept_idx.push(i);
        }
    }
    (out_s, out_d, kept_idx)
}

pub fn fisher_yates_shuffle(slice: &mut [usize], rng: &mut u64) {
    for i in (1..slice.len()).rev() {
        *rng = splitmix64(*rng);
        let j = (*rng as usize) % (i + 1);
        slice.swap(i, j);
    }
}
