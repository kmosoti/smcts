use smcts_harness::features::{crafter_snapshot_to_features, crafter_subgoal_anchor};
use smcts_harness::harvest::{HarvestOptions, TrajectoryRecord, run_harvest_with_rebalance};
use smcts_harness::neural_train_cli::parse_train_jepa_args;
use smcts_harness::report::PilotReport;
use smcts_harness::schemas::CrafterSubgoal;
use smcts_harness::telemetry::PilotRecord;
use smcts_harness::zendo_policy::{ZENDO_EXP_KOAN_SLOTS, synthesize_experiment_koan};
use smcts_jepa::checkpoint::DenseWeights;
use smcts_jepa::embed::l2_distance_sq;
use smcts_jepa::{
    ACTION_DIM, DomainFilter, JepaCheckpoint, NEURAL_LATENT_DIM, NeuralArchConfig, OBS_INPUT_DIM,
    compute_progress_weight, encode_crafter,
};
use smcts_verifier::{CrafterConfig, CrafterEnv, CrafterTask};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::Command;

#[test]
fn harvest_rebalance_does_not_triple_clone_zendo_and_preserves_crafter_windows() {
    let root = std::env::temp_dir().join(format!("smcts_wave1_reg_reb_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let base_dir = root.join("base");
    let reb_dir = root.join("reb");
    let base_m = run_harvest_with_rebalance(
        &HarvestOptions {
            out_dir: base_dir.clone(),
            train_seeds: 4,
            val_seeds: 1,
            cal_seeds: 1,
            max_steps: 64,
            base_seed: 900,
        },
        false,
    )
    .expect("base harvest");
    let reb_m = run_harvest_with_rebalance(
        &HarvestOptions {
            out_dir: reb_dir.clone(),
            train_seeds: 4,
            val_seeds: 1,
            cal_seeds: 1,
            max_steps: 64,
            base_seed: 900,
        },
        true,
    )
    .expect("reb harvest");
    assert_eq!(
        reb_m.train.zendo_transitions,
        2 * base_m.train.zendo_transitions,
        "rebalance must clone each Zendo episode exactly once (2x, not 3x)"
    );
    let read_recs = |dir: &std::path::Path| -> Vec<TrajectoryRecord> {
        fs::read_to_string(dir.join("train.jsonl"))
            .expect("read")
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).expect("rec"))
            .collect()
    };
    let base_recs = read_recs(&base_dir);
    let reb_recs = read_recs(&reb_dir);

    let mut base_ep_ids = BTreeSet::new();
    let mut qualifying_crafter_keys = BTreeSet::new();
    for r in &base_recs {
        base_ep_ids.insert(r.episode_id);
        if r.env == "crafter" && ((r.action >= 7 && r.feasible) || r.progress >= 0.25) {
            qualifying_crafter_keys.insert((r.task.clone(), r.seed));
        }
    }
    assert!(
        !qualifying_crafter_keys.is_empty(),
        "expected at least one qualifying Crafter episode in harvest"
    );

    let mut seen_ep_step = BTreeSet::new();
    let mut zendo_copies: BTreeMap<(String, u64, u16), usize> = BTreeMap::new();
    let mut cloned_crafter_step0 = BTreeSet::new();
    for r in &reb_recs {
        assert!(seen_ep_step.insert((r.episode_id, r.step)));
        if r.env == "zendo" {
            *zendo_copies
                .entry((r.task.clone(), r.seed, r.step))
                .or_insert(0) += 1;
        } else if !base_ep_ids.contains(&r.episode_id) && r.step == 0 {
            cloned_crafter_step0.insert((r.task.clone(), r.seed));
        }
    }
    assert!(
        zendo_copies.values().all(|&c| c == 2),
        "every Zendo transition must have exact 2 copies"
    );
    assert!(
        qualifying_crafter_keys.is_subset(&cloned_crafter_step0),
        "every qualifying Crafter episode must get a full contiguous clone starting at step 0"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn progress_weight_uses_signed_magnitude_and_clamps_nonfinite() {
    assert!((compute_progress_weight(-1.0, 0.0, 4.0) - 5.0).abs() < 1e-6);
    assert!((compute_progress_weight(-0.25, 0.0, 4.0) - 2.0).abs() < 1e-6);
    assert!((compute_progress_weight(-0.30, 0.0, 4.0) - 2.2).abs() < 1e-6);
    assert!((compute_progress_weight(0.0, -0.5, 4.0) - 3.0).abs() < 1e-6);
    assert!((compute_progress_weight(-2.5, 0.0, 3.0) - 4.0).abs() < 1e-6);
    assert!((compute_progress_weight(f32::INFINITY, f32::NEG_INFINITY, 4.0) - 1.0).abs() < 1e-6);
    assert!((compute_progress_weight(0.8, 0.9, 0.0) - 1.0).abs() < 1e-6);
    assert!(parse_train_jepa_args(&["--progress-boost".to_string(), "nan".to_string()]).is_err());
    assert!(parse_train_jepa_args(&["--progress-boost".to_string(), "inf".to_string()]).is_err());
    let z = parse_train_jepa_args(&["--domain-filter".to_string(), "zendo".to_string()])
        .expect("zendo filter");
    assert_eq!(z.domain_filter, DomainFilter::Zendo);
}

#[test]
fn crafter_subgoal_anchor_all_variants_and_distance_monotonicity() {
    let env = CrafterEnv::new(CrafterConfig::new(CrafterTask::IronPickaxe, 7));
    let snap = env.snapshot();
    let base_feat = crafter_snapshot_to_features(&snap);
    let base = encode_crafter(&base_feat);
    let wpick = crafter_subgoal_anchor(&snap, CrafterSubgoal::CraftWoodPickaxe);
    let spick = crafter_subgoal_anchor(&snap, CrafterSubgoal::CraftStonePickaxe);
    let coal = crafter_subgoal_anchor(&snap, CrafterSubgoal::GatherCoal(1));
    let furn = crafter_subgoal_anchor(&snap, CrafterSubgoal::PlaceFurnace);
    let ipick = crafter_subgoal_anchor(&snap, CrafterSubgoal::CraftIronPickaxe);

    assert!(wpick[9] > base[9] && spick[9] > base[9] && furn[9] > base[9] && ipick[9] > base[9]);
    assert!(coal[8] > base[8] && coal[9] == base[9]);
    assert_ne!(wpick, spick);
    assert_ne!(furn, ipick);
    // In encode_crafter, stone_pickaxe and iron_pickaxe both add 0.20 to tech[9];
    // on a real prerequisite state (stone_pickaxe already held), CraftIronPickaxe strictly exceeds it.
    let mut pre_iron = snap.clone();
    pre_iron.tables_placed = 1;
    pre_iron.furnaces_placed = 1;
    pre_iron.inventory.wood_pickaxe = 1;
    pre_iron.inventory.stone_pickaxe = 1;
    let pre_iron_base = encode_crafter(&crafter_snapshot_to_features(&pre_iron));
    let pre_iron_goal = crafter_subgoal_anchor(&pre_iron, CrafterSubgoal::CraftIronPickaxe);
    assert!(pre_iron_goal[9] > pre_iron_base[9]);
    assert!(pre_iron_goal[9] > spick[9]);

    let anchor = crafter_subgoal_anchor(&snap, CrafterSubgoal::GatherWood(1));
    let mut prev_d = f32::INFINITY;
    for step_dist in [3.0f32, 2.0, 1.0, 0.0] {
        let mut f = base_feat.clone();
        f.nearest_tree_dx = step_dist;
        f.nearest_tree_dy = 0.0;
        f.nearest_tree_dist = step_dist;
        if step_dist == 0.0 {
            f.wood += 1.0;
        }
        let d = l2_distance_sq(&encode_crafter(&f), &anchor);
        assert!(
            d < prev_d,
            "GatherWood anchor distance must shrink monotonically: {step_dist} -> {d} vs {prev_d}"
        );
        prev_d = d;
    }
}

#[test]
fn zendo_experiment_koans_are_pairwise_distinct() {
    let mut seen = BTreeSet::new();
    for slot in 0..ZENDO_EXP_KOAN_SLOTS {
        let k = synthesize_experiment_koan(slot);
        let repr = format!("{k:?}");
        assert!(
            seen.insert(repr),
            "slot {slot} collided with an earlier synthesized koan"
        );
    }
    assert_eq!(seen.len(), ZENDO_EXP_KOAN_SLOTS);
}

#[test]
fn neural_pilot_cli_schedules_potential_denoiser_and_respects_cem_horizon() {
    let bin = env!("CARGO_BIN_EXE_smcts");
    let root = std::env::temp_dir().join(format!("smcts_wave1_cli_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("mkdir");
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
    ckpt.denoiser_head = Some(DenseWeights {
        rows: NEURAL_LATENT_DIM,
        cols: 1,
        weight: (0..NEURAL_LATENT_DIM)
            .map(|i| ((i % 7) as f32 - 3.0) * 0.5)
            .collect(),
        bias: vec![0.5],
    });
    let ckpt_path = root.join("ckpt.json");
    fs::write(&ckpt_path, serde_json::to_string(&ckpt).expect("ser")).expect("write ckpt");

    let run = |tag: &str, horizon: &str| {
        let out_dir = root.join(tag);
        let out = Command::new(bin)
            .args([
                "neural-pilot",
                "--ckpt",
                ckpt_path.to_str().expect("utf8"),
                "--out",
                out_dir.to_str().expect("utf8"),
                "--base-seed",
                "700",
                "--seeds",
                "1",
                "--max-budget",
                "64",
                "--cem-horizon",
                horizon,
                "--controls",
            ])
            .output()
            .expect("run cli");
        assert!(
            out.status.success(),
            "neural-pilot {tag} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let recs: Vec<PilotRecord> = fs::read_to_string(out_dir.join("pilot.jsonl"))
            .expect("pilot")
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).expect("rec"))
            .collect();
        let rep: PilotReport =
            serde_json::from_str(&fs::read_to_string(out_dir.join("report.json")).expect("rep"))
                .expect("rep json");
        (recs, rep)
    };
    let (r_def, rep_def) = run("h0", "0");
    let (r_h5, _) = run("h5", "5");

    assert!(
        rep_def
            .evaluations
            .iter()
            .any(|e| e.hypothesis == "N3" && e.comparison == "POTENTIAL_DENOISER vs NO_ENERGY")
    );
    let mut map_def = BTreeMap::new();
    for r in &r_def {
        map_def.insert(
            (r.config.clone(), r.env.clone(), r.task.clone(), r.seed),
            (
                r.solved,
                r.steps,
                r.verifier_calls,
                r.predictor_step_evals,
                r.ood_events,
            ),
        );
    }
    let diverged = r_def.iter().any(|r| {
        r.config == "POTENTIAL_DENOISER"
            && map_def
                .get(&(
                    "NO_ENERGY".to_string(),
                    r.env.clone(),
                    r.task.clone(),
                    r.seed,
                ))
                .is_some_and(|ne| {
                    *ne != (
                        r.solved,
                        r.steps,
                        r.verifier_calls,
                        r.predictor_step_evals,
                        r.ood_events,
                    )
                })
    });
    assert!(diverged, "POTENTIAL_DENOISER must diverge from NO_ENERGY");

    for r in r_def
        .iter()
        .filter(|r| r.config == "A3" && r.env == "crafter")
    {
        assert!(r.predictor_step_evals > 0 && r.predictor_step_evals % 192 == 0);
    }
    for r in r_h5
        .iter()
        .filter(|r| r.config == "A3" && r.env == "crafter")
    {
        assert!(r.predictor_step_evals > 0 && r.predictor_step_evals % 320 == 0);
    }
    let z_def: Vec<usize> = r_def
        .iter()
        .filter(|r| r.config == "A3" && r.env == "zendo")
        .map(|r| r.predictor_step_evals)
        .collect();
    let z_h5: Vec<usize> = r_h5
        .iter()
        .filter(|r| r.config == "A3" && r.env == "zendo")
        .map(|r| r.predictor_step_evals)
        .collect();
    assert_eq!(z_def, z_h5, "Zendo horizon must stay fixed at 2");
    let _ = fs::remove_dir_all(&root);
}
