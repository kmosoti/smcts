use crate::config::{EPSILON_LEVELS, EnvKind, TaskKind};
pub use crate::report_types::{BootstrapCi, HypothesisEvaluation, HypothesisStatus, PilotReport};
use crate::report_types::{CORE_SPECS, PHASE1A_SPECS};
use crate::stats::{aggregate_seed_clusters, apply_holm_bonferroni, cluster_bootstrap_with_p};
pub use crate::stats::{load_records_from_dir, paired_bootstrap_ci, write_report_json};
use crate::telemetry::PilotRecord;
use std::collections::{BTreeMap, BTreeSet};

pub const DEFAULT_N_BOOT: usize = 2000;

type PairKey = (String, String, u32, u64);

fn is_long_horizon(env: &str, task: &str) -> bool {
    EnvKind::parse(env)
        .and_then(|ek| TaskKind::parse(ek, task))
        .is_some_and(TaskKind::is_long_horizon)
}

fn collect_pairs<'a>(
    records: &'a [PilotRecord],
    eps: f64,
    treatment: &str,
    baseline: &str,
    long_horizon_only: bool,
    target_budget: u32,
    env_filter: Option<&str>,
) -> Vec<(&'a PilotRecord, &'a PilotRecord)> {
    let mut treat_map: BTreeMap<PairKey, &'a PilotRecord> = BTreeMap::new();
    let mut base_map: BTreeMap<PairKey, &'a PilotRecord> = BTreeMap::new();
    for rec in records {
        if rec.budget != target_budget
            || (rec.epsilon - eps).abs() > 1e-9
            || (long_horizon_only && !is_long_horizon(&rec.env, &rec.task))
            || env_filter.is_some_and(|e| rec.env != e)
        {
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
    let p = if status == HypothesisStatus::Supported {
        0.0
    } else {
        1.0
    };
    HypothesisEvaluation {
        hypothesis: "H0".to_string(),
        comparison: format!("A3 sanity @ budget={max_budget}"),
        epsilon: 0.0,
        primary_metric: "solve_rate".to_string(),
        status,
        primary_ci: BootstrapCi {
            n_pairs: total,
            mean: rate,
            ci_low: rate,
            ci_high: rate,
            status,
        },
        delta_solve: None,
        delta_eval_saved: None,
        delta_ood_saved: None,
        delta_symbolic_cpu_ns: None,
        solve_rate: Some(rate),
        n_clusters: total,
        p_raw: p,
        p_holm: p,
        alias_of: None,
        env: None,
        wins: solved,
        losses: total.saturating_sub(solved),
    }
}

#[allow(clippy::too_many_arguments)]
fn eval_pair(
    hypothesis: &str,
    treatment: &str,
    baseline: &str,
    eps: f64,
    records: &[PilotRecord],
    target_budget: u32,
    env_filter: Option<&str>,
    n_boot: usize,
    seed: u64,
) -> HypothesisEvaluation {
    let pairs = collect_pairs(
        records,
        eps,
        treatment,
        baseline,
        hypothesis == "H1",
        target_budget,
        env_filter,
    );
    let raw_n = pairs.len();
    let cs_solve = aggregate_seed_clusters(&pairs, |t, b| {
        f64::from(u8::from(t.solved)) - f64::from(u8::from(b.solved))
    });
    let wins = cs_solve.iter().filter(|&&d| d > 1e-12).count();
    let losses = cs_solve.iter().filter(|&&d| d < -1e-12).count();
    let cs_eval = aggregate_seed_clusters(&pairs, |t, b| {
        (b.predictor_step_evals as f64) - (t.predictor_step_evals as f64)
    });
    let cs_ood =
        aggregate_seed_clusters(&pairs, |t, b| (b.ood_events as f64) - (t.ood_events as f64));
    let cs_cpu = aggregate_seed_clusters(&pairs, |t, b| {
        (t.symbolic_cpu_ns as f64) - (b.symbolic_cpu_ns as f64)
    });
    let n_clusters = cs_solve.len();

    let (solve_ci, p_solve) = cluster_bootstrap_with_p(&cs_solve, raw_n, n_boot, seed ^ 0x101);
    let (eval_ci, _) = cluster_bootstrap_with_p(&cs_eval, raw_n, n_boot, seed ^ 0x202);
    let (ood_ci, p_ood) = cluster_bootstrap_with_p(&cs_ood, raw_n, n_boot, seed ^ 0x303);
    let (cpu_ci, _) = cluster_bootstrap_with_p(&cs_cpu, raw_n, n_boot, seed ^ 0x404);

    let (primary_metric, primary_ci, p_raw) = match hypothesis {
        "H4" => ("delta_ood_saved", ood_ci, p_ood),
        "H2" => {
            let mean_base = if pairs.is_empty() {
                1.0
            } else {
                (pairs
                    .iter()
                    .map(|(_, b)| b.predictor_step_evals as f64)
                    .sum::<f64>()
                    / (raw_n as f64))
                    .max(1.0)
            };
            let comp = aggregate_seed_clusters(&pairs, |t, b| {
                let ds = f64::from(u8::from(t.solved)) - f64::from(u8::from(b.solved));
                let de = (b.predictor_step_evals as f64) - (t.predictor_step_evals as f64);
                ds + de / mean_base
            });
            let (ci, p) = cluster_bootstrap_with_p(&comp, raw_n, n_boot, seed ^ 0x505);
            ("composite_solve_and_eval_saved", ci, p)
        }
        _ => ("delta_solve", solve_ci, p_solve),
    };
    let alias_of = matches!(treatment, "C2" | "D2").then(|| "A3 (C2==D2==A3)".to_string());

    HypothesisEvaluation {
        hypothesis: hypothesis.to_string(),
        comparison: format!("{treatment} vs {baseline}"),
        epsilon: eps,
        primary_metric: primary_metric.to_string(),
        status: primary_ci.status,
        primary_ci,
        delta_solve: Some(solve_ci),
        delta_eval_saved: Some(eval_ci),
        delta_ood_saved: if matches!(hypothesis, "H4" | "H4-pareto") {
            Some(ood_ci)
        } else {
            None
        },
        delta_symbolic_cpu_ns: Some(cpu_ci),
        solve_rate: None,
        n_clusters,
        p_raw,
        p_holm: p_raw,
        alias_of,
        env: env_filter.map(str::to_string),
        wins,
        losses,
    }
}

#[must_use]
pub fn generate_report(records: &[PilotRecord], n_boot: usize, seed: u64) -> PilotReport {
    let mut evaluations = vec![eval_h0(records)];
    let target_budget = if records.iter().any(|r| r.budget == 256) {
        256
    } else {
        records.iter().map(|r| r.budget).max().unwrap_or(256)
    };
    for (eps_idx, eps_lvl) in EPSILON_LEVELS.iter().enumerate() {
        let eps = eps_lvl.as_f64();
        for (pair_idx, &(hyp, tr, bl)) in CORE_SPECS.iter().enumerate() {
            let s = seed
                ^ ((eps_idx as u64).wrapping_mul(0x9e37_79b9))
                ^ ((pair_idx as u64).wrapping_mul(0xbf58_476d));
            evaluations.push(eval_pair(
                hyp,
                tr,
                bl,
                eps,
                records,
                target_budget,
                None,
                n_boot,
                s,
            ));
        }
    }
    let present: BTreeSet<&str> = records.iter().map(|r| r.config.as_str()).collect();
    for (idx, &(hyp, tr, bl)) in PHASE1A_SPECS.iter().enumerate() {
        if present.contains(tr) && present.contains(bl) {
            let s = seed ^ 0xA1A0_0000 ^ ((idx as u64).wrapping_mul(0x94d0_49bb));
            evaluations.push(eval_pair(
                hyp,
                tr,
                bl,
                0.0,
                records,
                target_budget,
                None,
                n_boot,
                s,
            ));
            for env_name in ["crafter", "zendo"] {
                let ev = eval_pair(
                    hyp,
                    tr,
                    bl,
                    0.0,
                    records,
                    target_budget,
                    Some(env_name),
                    n_boot,
                    s ^ if env_name == "crafter" { 0xC1 } else { 0xD2 },
                );
                if ev.n_clusters > 0 {
                    evaluations.push(ev);
                }
            }
        }
    }
    // Apply Holm-Bonferroni strictly across active (n_clusters > 0) non-H0 evaluations.
    let active_idx: Vec<usize> = evaluations
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, e)| e.n_clusters > 0)
        .map(|(i, _)| i)
        .collect();
    let raw_ps: Vec<f64> = active_idx.iter().map(|&i| evaluations[i].p_raw).collect();
    let adj_ps = apply_holm_bonferroni(&raw_ps);
    for ev in evaluations.iter_mut().skip(1) {
        if ev.n_clusters == 0 {
            ev.p_holm = 1.0;
        }
    }
    for (idx, adj) in active_idx.into_iter().zip(adj_ps) {
        let ev = &mut evaluations[idx];
        ev.p_holm = adj;
        if ev.status == HypothesisStatus::Supported && adj >= 0.05 {
            ev.status = HypothesisStatus::Inconclusive;
        }
    }
    PilotReport {
        total_records: records.len(),
        n_boot,
        evaluations,
    }
}
