use smcts_bridge::CellRegistry;
use smcts_core::SmctsCore;
use smcts_harness::config::AblationConfig;
use smcts_harness::core_loop::find_or_alloc_query_cell;
use smcts_harness::harvest::{HarvestOptions, run_harvest_with_rebalance};
use smcts_harness::report::{HypothesisStatus, generate_report};
use smcts_harness::stats::aggregate_seed_clusters;
use smcts_harness::telemetry::PilotRecord;
use std::fs;

fn mk_rec(env: &str, cfg: &str, task: &str, budget: u32, seed: u64, solved: bool) -> PilotRecord {
    PilotRecord {
        env: env.to_string(),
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
fn harvest_has_zero_clones_and_neural_query_cell_is_tight() {
    let dir = std::env::temp_dir().join(format!("smcts_harvest_distinct_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let m = run_harvest_with_rebalance(
        &HarvestOptions {
            out_dir: dir.clone(),
            train_seeds: 6,
            val_seeds: 2,
            cal_seeds: 2,
            max_steps: 48,
            base_seed: 30_000,
        },
        true,
    )
    .expect("harvest");
    assert_eq!(m.train.copied_transitions, 0);
    assert_eq!(m.train.distinct_transitions, m.train.transitions);
    assert_eq!(m.val.copied_transitions, 0);
    assert_eq!(m.d_cal.copied_transitions, 0);
    let _ = fs::remove_dir_all(&dir);

    let mut core = SmctsCore::new(AblationConfig::A3.core_config(64));
    let mut reg = CellRegistry::new();
    let z = [0.5f32; 24];
    let (cell, _) = find_or_alloc_query_cell(&mut core, &mut reg, &z, false);
    assert!(
        cell.hi[0] - cell.lo[0] <= 0.10,
        "neural query cell must stay tight, got width {}",
        cell.hi[0] - cell.lo[0]
    );
}

#[test]
fn clusters_by_env_and_seed_and_uniformly_downgrades_holm() {
    let a1 = mk_rec("crafter", "A3", "WoodTable", 256, 7, true);
    let b1 = mk_rec("crafter", "B0", "WoodTable", 256, 7, false);
    let a2 = mk_rec("crafter", "A3", "IronPickaxe", 256, 7, false);
    let b2 = mk_rec("crafter", "B0", "IronPickaxe", 256, 7, false);
    let clusters = aggregate_seed_clusters(&[(&a1, &b1), (&a2, &b2)], |t, b| {
        f64::from(u8::from(t.solved)) - f64::from(u8::from(b.solved))
    });
    assert_eq!(
        clusters.len(),
        1,
        "two tasks on same (env, seed) => 1 cluster"
    );

    // Empty slots must get p_holm == 1.0 without inflating active m.
    let recs: Vec<PilotRecord> = (0..8u64)
        .flat_map(|s| {
            [
                mk_rec("crafter", "A3", "StonePickaxe", 256, s, true),
                mk_rec("crafter", "B0", "StonePickaxe", 256, s, false),
            ]
        })
        .collect();
    let rep = generate_report(&recs, 1000, 77);
    let active_h1 = rep
        .evaluations
        .iter()
        .find(|e| e.hypothesis == "H1" && e.comparison == "A3 vs B0" && e.env.is_none())
        .expect("H1 A3 vs B0");
    assert!(active_h1.p_holm < 0.05 && active_h1.status == HypothesisStatus::Supported);
    for e in rep.evaluations.iter().skip(1).filter(|e| e.n_clusters == 0) {
        assert_eq!(e.p_holm, 1.0);
    }

    // With m = 3 active tests, n_boot = 40 yields p_raw = 1/41 < 0.05 and p_holm = 3/41 >= 0.05.
    let rep_dg = generate_report(&recs, 40, 77);
    let active_h1_dg = rep_dg
        .evaluations
        .iter()
        .find(|e| e.hypothesis == "H1" && e.comparison == "A3 vs B0" && e.env.is_none())
        .expect("H1 A3 vs B0 downgraded");
    assert_eq!(active_h1_dg.primary_ci.status, HypothesisStatus::Supported);
    assert!(active_h1_dg.p_holm >= 0.05);
    assert_eq!(active_h1_dg.status, HypothesisStatus::Inconclusive);
    for e in rep_dg.evaluations.iter().skip(1) {
        if e.p_holm >= 0.05 {
            assert_ne!(e.status, HypothesisStatus::Supported, "failed for {e:?}");
        }
    }
}
