use smcts_harness::config::AblationConfig;
use smcts_harness::pilot::{PilotOptions, run_pilot};
use smcts_harness::report::{
    HypothesisStatus, PilotReport, generate_report, load_records_from_dir, paired_bootstrap_ci,
};
use smcts_harness::telemetry::{PilotRecord, write_jsonl};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("smcts_test_{}_{}", std::process::id(), tag));
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

#[test]
fn paired_bootstrap_ci_classifies_supported_falsified_and_inconclusive() {
    let pos = vec![1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0, 1.0];
    let ci_pos = paired_bootstrap_ci(&pos, 2000, 42);
    assert_eq!(ci_pos.n_pairs, 8);
    assert!(ci_pos.ci_low > 0.0);
    assert_eq!(ci_pos.status, HypothesisStatus::Supported);

    let neg = vec![-1.0, -1.0, -0.5, -1.0, -1.0, -1.0, -1.0, -1.0];
    let ci_neg = paired_bootstrap_ci(&neg, 2000, 42);
    assert!(ci_neg.ci_high < 0.0);
    assert_eq!(ci_neg.status, HypothesisStatus::Falsified);

    let mixed = vec![1.0, -1.0, 1.0, -1.0, 0.5, -0.5, 0.2, -0.2];
    let ci_mix = paired_bootstrap_ci(&mixed, 2000, 42);
    assert!(ci_mix.ci_low <= 0.0 && ci_mix.ci_high >= 0.0);
    assert_eq!(ci_mix.status, HypothesisStatus::Inconclusive);
}

#[test]
fn pilot_and_report_cli_emit_jsonl_and_h0_through_h4_cis() {
    let dir = temp_dir("pilot_cli");
    let runs_dir = dir.join("runs");
    let report_path = dir.join("report.json");
    let bin = env!("CARGO_BIN_EXE_smcts");

    let pilot_out = Command::new(bin)
        .args([
            "pilot",
            "--out",
            runs_dir.to_str().expect("utf8 path"),
            "--seeds",
            "1",
            "--max-budget",
            "256",
        ])
        .output()
        .expect("run smcts pilot");
    assert!(
        pilot_out.status.success(),
        "smcts pilot failed: {}",
        String::from_utf8_lossy(&pilot_out.stderr)
    );

    let loaded = load_records_from_dir(&runs_dir).expect("load jsonl records");
    // 8 task families * 9 configs * 4 epsilons * 3 budget rungs * 1 seed = 864 records
    assert_eq!(loaded.len(), 8 * 9 * 4 * 3);

    let report_out = Command::new(bin)
        .args([
            "report",
            "--in",
            runs_dir.to_str().expect("utf8 path"),
            "--out",
            report_path.to_str().expect("utf8 path"),
        ])
        .output()
        .expect("run smcts report");
    assert!(
        report_out.status.success(),
        "smcts report failed: {}",
        String::from_utf8_lossy(&report_out.stderr)
    );

    let report_text = fs::read_to_string(&report_path).expect("read report.json");
    let report: PilotReport = serde_json::from_str(&report_text).expect("parse PilotReport");
    assert_eq!(report.total_records, loaded.len());
    assert_eq!(report.n_boot, 2000);

    let hyps: BTreeSet<&str> = report
        .evaluations
        .iter()
        .map(|e| e.hypothesis.as_str())
        .collect();
    for expected in ["H0", "H1", "H2", "H3", "H4"] {
        assert!(hyps.contains(expected), "missing {expected} in report");
    }

    let h0 = report
        .evaluations
        .iter()
        .find(|e| e.hypothesis == "H0")
        .expect("H0 evaluation present");
    assert_eq!(h0.status, HypothesisStatus::Supported);
    assert_eq!(h0.solve_rate, Some(1.0));

    let h4_evals: Vec<_> = report
        .evaluations
        .iter()
        .filter(|e| e.hypothesis == "H4" && e.comparison == "D2 vs D1")
        .collect();
    assert_eq!(h4_evals.len(), 4);
    for e in h4_evals {
        assert!(e.delta_ood_saved.is_some());
        assert!(e.delta_solve.is_some());
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn report_detects_h4_d2_vs_d1_ood_savings_and_all_telemetry_fields() {
    let dir = temp_dir("h4_synth");
    let mut records = Vec::new();
    for seed in 0..8_u64 {
        for cfg in AblationConfig::ALL {
            let is_d1 = cfg == AblationConfig::D1;
            records.push(PilotRecord {
                env: "crafter".to_string(),
                task: "StonePickaxe".to_string(),
                config: cfg.as_str().to_string(),
                epsilon: 0.03,
                budget: 256,
                seed,
                solved: cfg != AblationConfig::B0 && cfg != AblationConfig::C1,
                steps: 40,
                predictor_step_evals: if cfg == AblationConfig::A2 {
                    4000
                } else {
                    2000
                },
                verifier_calls: 12,
                symbolic_cpu_ns: 25_000,
                ood_events: if is_d1 { 18 } else { 0 },
                cegar_splits: if cfg.cegar_d_max() > 0 { 2 } else { 0 },
                core_clauses: 4,
                cache_evictions: if cfg == AblationConfig::A3 { 3 } else { 0 },
            });
        }
        records.push(PilotRecord {
            env: "crafter".to_string(),
            task: "WoodTable".to_string(),
            config: "A3".to_string(),
            epsilon: 0.0,
            budget: 256,
            seed,
            solved: true,
            steps: 12,
            predictor_step_evals: 600,
            verifier_calls: 4,
            symbolic_cpu_ns: 10_000,
            ood_events: 0,
            cegar_splits: 0,
            core_clauses: 1,
            cache_evictions: 0,
        });
    }
    let jsonl = dir.join("pilot_synth.jsonl");
    write_jsonl(&jsonl, &records).expect("write synthetic jsonl");
    let loaded = load_records_from_dir(&dir).expect("reload synthetic jsonl");
    let report = generate_report(&loaded, 2000, 99);

    let h4 = report
        .evaluations
        .iter()
        .find(|e| e.hypothesis == "H4" && (e.epsilon - 0.03).abs() < 1e-9)
        .expect("H4 at eps=0.03");
    assert_eq!(h4.comparison, "D2 vs D1");
    assert_eq!(h4.status, HypothesisStatus::Supported);
    let ood_ci = h4.delta_ood_saved.expect("delta_ood_saved");
    assert!(ood_ci.ci_low > 0.0);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pilot_library_api_respects_max_budget_and_seed_count() {
    let dir = temp_dir("pilot_api");
    let summary = run_pilot(&PilotOptions {
        out_dir: dir.clone(),
        seeds: 1,
        max_budget: 64,
    })
    .expect("run_pilot max_budget=64");
    assert_eq!(summary.records_written, 8 * 9 * 4);
    let loaded = load_records_from_dir(&dir).expect("load records");
    assert!(loaded.iter().all(|r| r.budget == 64));
    let _ = fs::remove_dir_all(&dir);
}
