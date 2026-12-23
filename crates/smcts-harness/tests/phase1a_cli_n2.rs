use smcts_harness::neural_cli_args::parse_neural_pilot_args;
use smcts_harness::report::{HypothesisStatus, PilotReport, generate_report};
use smcts_harness::telemetry::PilotRecord;
use smcts_jepa::checkpoint::DenseWeights;
use smcts_jepa::{ACTION_DIM, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, OBS_INPUT_DIM};
use std::collections::{BTreeMap, BTreeSet};

type RunOutcomeMap = BTreeMap<(String, String, u64), (bool, u32, usize, usize)>;
use std::fs;
use std::process::Command;

fn mk_rec(cfg: &str, task: &str, budget: u32, seed: u64, solved: bool) -> PilotRecord {
    PilotRecord {
        env: "crafter".to_string(),
        task: task.to_string(),
        config: cfg.to_string(),
        epsilon: 0.0,
        budget,
        seed,
        solved,
        steps: 10,
        predictor_step_evals: 100,
        verifier_calls: 2,
        symbolic_cpu_ns: 1000,
        ood_events: 0,
        cegar_splits: 0,
        core_clauses: 0,
        cache_evictions: 0,
    }
}

#[test]
fn parse_neural_pilot_args_base_seed_default_and_override() {
    let def = parse_neural_pilot_args(&[]).expect("default args");
    assert_eq!(def.base_seed, 0);
    let ov = parse_neural_pilot_args(&[
        "--base-seed".to_string(),
        "300".to_string(),
        "--seeds".to_string(),
        "24".to_string(),
    ])
    .expect("override args");
    assert_eq!(ov.base_seed, 300);
    assert_eq!(ov.seeds, 24);
}

#[test]
fn report_gates_n2_denoiser_no_energy_on_holm_p_value() {
    let absent: Vec<PilotRecord> = (0..4u64)
        .flat_map(|s| {
            [
                mk_rec("NO_ENERGY", "StonePickaxe", 256, s, false),
                mk_rec("A3", "StonePickaxe", 256, s, true),
            ]
        })
        .collect();
    assert!(
        !generate_report(&absent, 300, 99)
            .evaluations
            .iter()
            .any(|e| e.hypothesis == "N2")
    );

    let recs: Vec<PilotRecord> = (0..8u64)
        .flat_map(|s| {
            [
                mk_rec("DENOISER_NO_ENERGY", "StonePickaxe", 256, s, true),
                mk_rec("NO_ENERGY", "StonePickaxe", 256, s, false),
            ]
        })
        .collect();
    let rep = generate_report(&recs, 1000, 77);
    let n2 = rep
        .evaluations
        .iter()
        .find(|e| {
            e.hypothesis == "N2"
                && e.comparison == "DENOISER_NO_ENERGY vs NO_ENERGY"
                && e.env.is_none()
        })
        .expect("N2 evaluation present");
    assert!(
        n2.p_holm < 0.05 && n2.status == HypothesisStatus::Supported,
        "expected N2 Supported with p_holm < 0.05, got p_holm={} status={:?}",
        n2.p_holm,
        n2.status
    );

    let rep_downgraded = generate_report(&recs, 30, 77);
    let n2_dg = rep_downgraded
        .evaluations
        .iter()
        .find(|e| {
            e.hypothesis == "N2"
                && e.comparison == "DENOISER_NO_ENERGY vs NO_ENERGY"
                && e.env.is_none()
        })
        .expect("N2 evaluation present");
    assert_eq!(n2_dg.primary_ci.status, HypothesisStatus::Supported);
    assert!(
        n2_dg.p_raw < 0.05 && n2_dg.p_holm >= 0.05,
        "expected p_raw < 0.05 <= p_holm, got p_raw={} p_holm={}",
        n2_dg.p_raw,
        n2_dg.p_holm
    );
    assert_eq!(n2_dg.status, HypothesisStatus::Inconclusive);

    let weak: Vec<PilotRecord> = (0..4u64)
        .flat_map(|s| {
            [
                mk_rec("DENOISER_NO_ENERGY", "StonePickaxe", 256, s, s < 2),
                mk_rec("NO_ENERGY", "StonePickaxe", 256, s, false),
            ]
        })
        .collect();
    let rep_w = generate_report(&weak, 500, 77);
    for ev in rep_w.evaluations.iter().filter(|e| e.hypothesis == "N2") {
        assert!(ev.p_holm >= 0.05 && ev.status != HypothesisStatus::Supported);
    }
}

#[test]
fn neural_pilot_cli_logs_base_seed_and_schedules_n2_control() {
    let bin = env!("CARGO_BIN_EXE_smcts");
    let root = std::env::temp_dir().join(format!("smcts_p1a_ctrl_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("mkdir");
    let make_head = || DenseWeights {
        rows: NEURAL_LATENT_DIM,
        cols: 1,
        weight: (0..NEURAL_LATENT_DIM)
            .map(|i| ((i % 7) as f32 - 3.0) * 0.5)
            .collect(),
        bias: vec![0.5],
    };
    let run_case = |tag: &str, ckpt_dw: f32, cli_dw: Option<&str>, base_seed: u64, seeds: u64| {
        let mut ckpt = JepaCheckpoint::untrained_seeded(
            NeuralArchConfig {
                input_dim: OBS_INPUT_DIM,
                hidden_dim: 8,
                latent_dim: NEURAL_LATENT_DIM,
                action_dim: ACTION_DIM,
            },
            53,
        );
        ckpt.head_rf.weight.fill(0.0);
        ckpt.head_rf.bias.fill(0.0);
        ckpt.denoiser_head = Some(make_head());
        ckpt.denoiser_weight = ckpt_dw;
        let ckpt_path = root.join(format!("{tag}.ckpt.json"));
        let out_dir = root.join(tag);
        fs::write(&ckpt_path, serde_json::to_string(&ckpt).expect("ser")).expect("write ckpt");
        let mut args = vec![
            "neural-pilot".to_string(),
            "--ckpt".to_string(),
            ckpt_path.to_string_lossy().into_owned(),
            "--out".to_string(),
            out_dir.to_string_lossy().into_owned(),
            "--base-seed".to_string(),
            base_seed.to_string(),
            "--seeds".to_string(),
            seeds.to_string(),
            "--max-budget".to_string(),
            "64".to_string(),
            "--controls".to_string(),
        ];
        if let Some(dw) = cli_dw {
            args.extend(["--denoiser-weight".to_string(), dw.to_string()]);
        }
        let out = Command::new(bin).args(&args).output().expect("run cli");
        assert!(
            out.status.success(),
            "neural-pilot {tag} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let sum_raw = fs::read_to_string(out_dir.join("summary.json")).expect("sum");
        let summary: serde_json::Value = serde_json::from_str(&sum_raw).expect("sum json");
        assert_eq!(summary["base_seed"], base_seed);
        let mut cfgs = BTreeSet::new();
        let mut seen_seeds = BTreeSet::new();
        let mut by_cfg_task: RunOutcomeMap = BTreeMap::new();
        let pilot = fs::read_to_string(out_dir.join("pilot.jsonl")).expect("pilot");
        for line in pilot.lines().filter(|l| !l.trim().is_empty()) {
            let rec: PilotRecord = serde_json::from_str(line).expect("rec");
            seen_seeds.insert(rec.seed);
            cfgs.insert(rec.config.clone());
            by_cfg_task.insert(
                (rec.config, rec.task, rec.seed),
                (rec.solved, rec.steps, rec.verifier_calls, rec.ood_events),
            );
        }
        let expected_seeds: BTreeSet<u64> = (0..seeds).map(|o| base_seed + o).collect();
        assert_eq!(seen_seeds, expected_seeds);
        let rep_raw = fs::read_to_string(out_dir.join("report.json")).expect("rep");
        let report: PilotReport = serde_json::from_str(&rep_raw).expect("rep json");
        (cfgs, report, by_cfg_task)
    };
    let diverged = |map: &RunOutcomeMap| {
        map.iter().any(|((cfg, task, seed), val)| {
            cfg == "DENOISER_NO_ENERGY"
                && map
                    .get(&("NO_ENERGY".to_string(), task.clone(), *seed))
                    .is_some_and(|ne| ne != val)
        })
    };
    let (cfgs_off, rep_off, _) = run_case("off", 0.0, None, 300, 2);
    assert!(cfgs_off.contains("NO_ENERGY") && !cfgs_off.contains("DENOISER_NO_ENERGY"));
    assert!(!rep_off.evaluations.iter().any(|e| e.hypothesis == "N2"));
    let (cfgs_ckpt, rep_ckpt, map_ckpt) = run_case("ckpt", 0.5, None, 410, 1);
    assert!(cfgs_ckpt.contains("NO_ENERGY") && cfgs_ckpt.contains("DENOISER_NO_ENERGY"));
    assert!(
        rep_ckpt
            .evaluations
            .iter()
            .any(|e| e.hypothesis == "N2" && e.comparison == "DENOISER_NO_ENERGY vs NO_ENERGY")
    );
    assert!(
        diverged(&map_ckpt),
        "ckpt denoiser_weight must activate DENOISER_NO_ENERGY while keeping NO_ENERGY at 0.0"
    );
    let (cfgs_cli, rep_cli, map_cli) = run_case("cli", 0.0, Some("2.0"), 520, 1);
    assert!(cfgs_cli.contains("DENOISER_NO_ENERGY"));
    assert!(
        rep_cli
            .evaluations
            .iter()
            .any(|e| e.hypothesis == "N2" && e.comparison == "DENOISER_NO_ENERGY vs NO_ENERGY")
    );
    assert!(
        diverged(&map_cli),
        "CLI --denoiser-weight must activate DENOISER_NO_ENERGY while keeping NO_ENERGY at 0.0"
    );

    let ov_dir = root.join("overflow");
    let ov_out = Command::new(bin)
        .args([
            "neural-pilot",
            "--ckpt",
            root.join("off.ckpt.json").to_str().expect("utf8"),
            "--out",
            ov_dir.to_str().expect("utf8"),
            "--base-seed",
            &u64::MAX.to_string(),
            "--seeds",
            "2",
        ])
        .output()
        .expect("run overflow cli");
    assert!(!ov_out.status.success());
    assert!(String::from_utf8_lossy(&ov_out.stderr).contains("seed overflow"));
    assert!(!ov_dir.join("pilot.jsonl").exists());
    let _ = fs::remove_dir_all(&root);
}
