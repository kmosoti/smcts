use crate::report::{BootstrapCi, HypothesisStatus, PilotReport};
use crate::telemetry::{PilotRecord, read_jsonl};
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub type SeedClusterKey = (String, String, u64);

/// Aggregates paired records across budget rungs into one mean delta per independent `(env, task, seed)`.
#[must_use]
pub fn aggregate_seed_clusters(
    pairs: &[(&PilotRecord, &PilotRecord)],
    metric: impl Fn(&PilotRecord, &PilotRecord) -> f64,
) -> Vec<f64> {
    let mut clusters: BTreeMap<SeedClusterKey, (f64, usize)> = BTreeMap::new();
    for &(t, b) in pairs {
        let key = (t.env.clone(), t.task.clone(), t.seed);
        let entry = clusters.entry(key).or_insert((0.0, 0));
        entry.0 += metric(t, b);
        entry.1 += 1;
    }
    clusters
        .into_values()
        .map(|(sum, cnt)| sum / (cnt.max(1) as f64))
        .collect()
}

/// Resamples independent seed-cluster means and returns `(BootstrapCi, two_sided_p_value)`.
#[must_use]
pub fn cluster_bootstrap_with_p(
    cluster_deltas: &[f64],
    raw_pair_count: usize,
    n_boot: usize,
    seed: u64,
) -> (BootstrapCi, f64) {
    let n = cluster_deltas.len();
    if n == 0 || n_boot == 0 {
        return (
            BootstrapCi {
                n_pairs: raw_pair_count,
                mean: 0.0,
                ci_low: 0.0,
                ci_high: 0.0,
                status: HypothesisStatus::Inconclusive,
            },
            1.0,
        );
    }

    let mean = cluster_deltas.iter().sum::<f64>() / (n as f64);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut boot_means = Vec::with_capacity(n_boot);
    let mut null_extreme = 0usize;
    let abs_obs = mean.abs();

    for _ in 0..n_boot {
        let mut sum = 0.0f64;
        for _ in 0..n {
            let idx = (rng.next_u64() as usize) % n;
            sum += cluster_deltas[idx];
        }
        let bm = sum / (n as f64);
        if (bm - mean).abs() >= abs_obs - 1e-12 {
            null_extreme += 1;
        }
        boot_means.push(bm);
    }
    boot_means.sort_by(f64::total_cmp);

    let lo_idx = ((0.025 * (n_boot as f64)).floor() as usize).min(n_boot - 1);
    let hi_idx = ((0.975 * (n_boot as f64)).ceil() as usize)
        .saturating_sub(1)
        .min(n_boot - 1);
    let ci_low = boot_means[lo_idx];
    let ci_high = boot_means[hi_idx];
    let status = if ci_low > 0.0 {
        HypothesisStatus::Supported
    } else if ci_high < 0.0 {
        HypothesisStatus::Falsified
    } else {
        HypothesisStatus::Inconclusive
    };
    let p_val = ((null_extreme + 1) as f64) / ((n_boot + 1) as f64);

    (
        BootstrapCi {
            n_pairs: raw_pair_count,
            mean,
            ci_low,
            ci_high,
            status,
        },
        p_val.clamp(0.0, 1.0),
    )
}

/// Step-down Holm-Bonferroni family-wise error correction preserving original slice order.
#[must_use]
pub fn apply_holm_bonferroni(p_values: &[f64]) -> Vec<f64> {
    let m = p_values.len();
    if m == 0 {
        return Vec::new();
    }
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|&a, &b| p_values[a].total_cmp(&p_values[b]));

    let mut adjusted = vec![1.0f64; m];
    let mut running_max = 0.0f64;
    for (rank, &orig_idx) in order.iter().enumerate() {
        let factor = (m - rank) as f64;
        let p = p_values[orig_idx].clamp(0.0, 1.0);
        let adj = (p * factor).min(1.0);
        if adj > running_max {
            running_max = adj;
        }
        adjusted[orig_idx] = running_max;
    }
    adjusted
}

#[must_use]
pub fn paired_bootstrap_ci(deltas: &[f64], n_boot: usize, seed: u64) -> BootstrapCi {
    cluster_bootstrap_with_p(deltas, deltas.len(), n_boot, seed).0
}

pub fn load_records_from_dir(dir: &Path) -> Result<Vec<PilotRecord>, String> {
    if !dir.exists() {
        return Err(format!("input directory does not exist: {}", dir.display()));
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("read_dir {}: {e}", dir.display()))? {
        let p = entry.map_err(|e| e.to_string())?.path();
        if p.is_file()
            && p.extension().and_then(|s| s.to_str()) == Some("jsonl")
            && p.file_name().and_then(|n| n.to_str()) != Some("events.jsonl")
        {
            paths.push(p);
        }
    }
    paths.sort();
    let mut records = Vec::new();
    for p in paths {
        records.extend(read_jsonl(&p)?);
    }
    Ok(records)
}

pub fn write_report_json(path: &Path, report: &PilotReport) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("create dir {}: {e}", parent.display()))?;
    }
    let json =
        serde_json::to_string_pretty(report).map_err(|e| format!("serialize report: {e}"))?;
    fs::write(path, format!("{json}\n")).map_err(|e| format!("write {}: {e}", path.display()))
}
