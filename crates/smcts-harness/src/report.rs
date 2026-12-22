use crate::config::{EPSILON_LEVELS, EnvKind, TaskKind};
use crate::telemetry::{PilotRecord, read_jsonl};
use rand::RngCore;
use rand_chacha::ChaCha8Rng;
use rand_chacha::rand_core::SeedableRng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_N_BOOT: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HypothesisStatus {
    Supported,
    Falsified,
    Inconclusive,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BootstrapCi {
    pub n_pairs: usize,
    pub mean: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub status: HypothesisStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HypothesisEvaluation {
    pub hypothesis: String,
    pub comparison: String,
    pub epsilon: f64,
    pub primary_metric: String,
    pub status: HypothesisStatus,
    pub primary_ci: BootstrapCi,
    pub delta_solve: Option<BootstrapCi>,
    pub delta_eval_saved: Option<BootstrapCi>,
    pub delta_ood_saved: Option<BootstrapCi>,
    pub delta_symbolic_cpu_ns: Option<BootstrapCi>,
    pub solve_rate: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PilotReport {
    pub total_records: usize,
    pub n_boot: usize,
    pub evaluations: Vec<HypothesisEvaluation>,
}

#[must_use]
pub fn paired_bootstrap_ci(deltas: &[f64], n_boot: usize, seed: u64) -> BootstrapCi {
    let n = deltas.len();
    if n == 0 || n_boot == 0 {
        return BootstrapCi {
            n_pairs: n,
            mean: 0.0,
            ci_low: 0.0,
            ci_high: 0.0,
            status: HypothesisStatus::Inconclusive,
        };
    }

    let mean = deltas.iter().sum::<f64>() / (n as f64);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut boot_means = Vec::with_capacity(n_boot);
    for _ in 0..n_boot {
        let mut sum = 0.0f64;
        for _ in 0..n {
            let idx = (rng.next_u64() as usize) % n;
            sum += deltas[idx];
        }
        boot_means.push(sum / (n as f64));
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

    BootstrapCi {
        n_pairs: n,
        mean,
        ci_low,
        ci_high,
        status,
    }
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

type PairKey = (String, String, u32, u64);

fn is_long_horizon(env: &str, task: &str) -> bool {
    let Some(ek) = EnvKind::parse(env) else {
        return false;
    };
    TaskKind::parse(ek, task).is_some_and(TaskKind::is_long_horizon)
}

fn collect_pairs<'a>(
    records: &'a [PilotRecord],
    eps: f64,
    treatment: &str,
    baseline: &str,
    long_horizon_only: bool,
) -> Vec<(&'a PilotRecord, &'a PilotRecord)> {
    let mut treat_map: BTreeMap<PairKey, &'a PilotRecord> = BTreeMap::new();
    let mut base_map: BTreeMap<PairKey, &'a PilotRecord> = BTreeMap::new();
    for rec in records {
        if (rec.epsilon - eps).abs() > 1e-9 {
            continue;
        }
        if long_horizon_only && !is_long_horizon(&rec.env, &rec.task) {
            continue;
        }
        let key = (rec.env.clone(), rec.task.clone(), rec.budget, rec.seed);
        if rec.config == treatment {
            treat_map.insert(key, rec);
        } else if rec.config == baseline {
            base_map.insert(key, rec);
        }
    }
    treat_map
        .into_iter()
        .filter_map(|(k, tr)| base_map.get(&k).map(|&bl| (tr, bl)))
        .collect()
}

fn eval_h0(records: &[PilotRecord]) -> HypothesisEvaluation {
    let a3_zero: Vec<&PilotRecord> = records
        .iter()
        .filter(|r| r.config == "A3" && r.epsilon.abs() < 1e-9)
        .collect();
    let max_budget = a3_zero.iter().map(|r| r.budget).max().unwrap_or(256);
    let sanity: Vec<&PilotRecord> = a3_zero
        .into_iter()
        .filter(|r| r.budget == max_budget)
        .collect();
    let total = sanity.len();
    let solved = sanity.iter().filter(|r| r.solved).count();
    let rate = if total == 0 {
        0.0
    } else {
        (solved as f64) / (total as f64)
    };
    let status = if total > 0 && (rate - 1.0).abs() < 1e-12 {
        HypothesisStatus::Supported
    } else {
        HypothesisStatus::Falsified
    };
    let ci = BootstrapCi {
        n_pairs: total,
        mean: rate,
        ci_low: rate,
        ci_high: rate,
        status,
    };
    HypothesisEvaluation {
        hypothesis: "H0".to_string(),
        comparison: format!("A3 sanity @ budget={max_budget}"),
        epsilon: 0.0,
        primary_metric: "solve_rate".to_string(),
        status,
        primary_ci: ci,
        delta_solve: None,
        delta_eval_saved: None,
        delta_ood_saved: None,
        delta_symbolic_cpu_ns: None,
        solve_rate: Some(rate),
    }
}

fn eval_pair(
    hypothesis: &str,
    treatment: &str,
    baseline: &str,
    eps: f64,
    records: &[PilotRecord],
    n_boot: usize,
    seed: u64,
) -> HypothesisEvaluation {
    let long_only = hypothesis == "H1";
    let pairs = collect_pairs(records, eps, treatment, baseline, long_only);
    let d_solve: Vec<f64> = pairs
        .iter()
        .map(|(t, b)| f64::from(u8::from(t.solved)) - f64::from(u8::from(b.solved)))
        .collect();
    let d_eval_saved: Vec<f64> = pairs
        .iter()
        .map(|(t, b)| (b.predictor_step_evals as f64) - (t.predictor_step_evals as f64))
        .collect();
    let d_ood_saved: Vec<f64> = pairs
        .iter()
        .map(|(t, b)| (b.ood_events as f64) - (t.ood_events as f64))
        .collect();
    let d_cpu_ns: Vec<f64> = pairs
        .iter()
        .map(|(t, b)| (t.symbolic_cpu_ns as f64) - (b.symbolic_cpu_ns as f64))
        .collect();

    let solve_ci = paired_bootstrap_ci(&d_solve, n_boot, seed ^ 0x101);
    let eval_ci = paired_bootstrap_ci(&d_eval_saved, n_boot, seed ^ 0x202);
    let ood_ci = paired_bootstrap_ci(&d_ood_saved, n_boot, seed ^ 0x303);
    let cpu_ci = paired_bootstrap_ci(&d_cpu_ns, n_boot, seed ^ 0x404);

    let (primary_metric, primary_ci) = match hypothesis {
        "H4" => ("delta_ood_saved", ood_ci),
        "H2" => {
            let mean_base = if pairs.is_empty() {
                1.0
            } else {
                (pairs
                    .iter()
                    .map(|(_, b)| b.predictor_step_evals as f64)
                    .sum::<f64>()
                    / (pairs.len() as f64))
                    .max(1.0)
            };
            let composite: Vec<f64> = d_solve
                .iter()
                .zip(d_eval_saved.iter())
                .map(|(&ds, &de)| ds + de / mean_base)
                .collect();
            (
                "composite_solve_and_eval_saved",
                paired_bootstrap_ci(&composite, n_boot, seed ^ 0x505),
            )
        }
        _ => ("delta_solve", solve_ci),
    };

    HypothesisEvaluation {
        hypothesis: hypothesis.to_string(),
        comparison: format!("{treatment} vs {baseline}"),
        epsilon: eps,
        primary_metric: primary_metric.to_string(),
        status: primary_ci.status,
        primary_ci,
        delta_solve: Some(solve_ci),
        delta_eval_saved: Some(eval_ci),
        delta_ood_saved: if hypothesis == "H4" {
            Some(ood_ci)
        } else {
            None
        },
        delta_symbolic_cpu_ns: Some(cpu_ci),
        solve_rate: None,
    }
}

#[must_use]
pub fn generate_report(records: &[PilotRecord], n_boot: usize, seed: u64) -> PilotReport {
    let mut evaluations = vec![eval_h0(records)];
    let specs = [
        ("H1", "B1", "B0"),
        ("H1", "A3", "B0"),
        ("H2", "A3", "A1"),
        ("H2", "A3", "A2"),
        ("H3", "C2", "C1"),
        ("H4", "D2", "D1"),
    ];
    for (eps_idx, eps_lvl) in EPSILON_LEVELS.iter().enumerate() {
        let eps = eps_lvl.as_f64();
        for (pair_idx, &(hyp, tr, bl)) in specs.iter().enumerate() {
            let s = seed
                ^ ((eps_idx as u64).wrapping_mul(0x9e37_79b9))
                ^ ((pair_idx as u64).wrapping_mul(0xbf58_476d));
            evaluations.push(eval_pair(hyp, tr, bl, eps, records, n_boot, s));
        }
    }
    PilotReport {
        total_records: records.len(),
        n_boot,
        evaluations,
    }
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
