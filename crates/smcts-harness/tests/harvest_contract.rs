use smcts_harness::harvest::{
    HARVEST_SCHEMA_VERSION, HarvestManifest, HarvestOptions, TrajectoryRecord, run_harvest,
    sha256_hex,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn temp_dir(tag: &str) -> PathBuf {
    let base = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(".smcts-ci-tmp");
    let dir = base.join(format!("harvest-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp harvest dir");
    dir
}

fn load_split(path: &std::path::Path) -> Vec<TrajectoryRecord> {
    let raw = fs::read_to_string(path).expect("read split jsonl");
    raw.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<TrajectoryRecord>(l).expect("valid TrajectoryRecord"))
        .collect()
}

#[test]
fn harvest_emits_disjoint_deterministic_splits_with_valid_sha256() {
    let dir_a = temp_dir("det-a");
    let dir_b = temp_dir("det-b");
    let opts_a = HarvestOptions {
        out_dir: dir_a.clone(),
        train_seeds: 2,
        val_seeds: 1,
        cal_seeds: 1,
        max_steps: 48,
        base_seed: 10_000,
    };
    let opts_b = HarvestOptions {
        out_dir: dir_b.clone(),
        ..opts_a.clone()
    };

    let manifest_a = run_harvest(&opts_a).expect("harvest A");
    let manifest_b = run_harvest(&opts_b).expect("harvest B");

    assert_eq!(manifest_a.schema, HARVEST_SCHEMA_VERSION);
    assert_eq!(manifest_a.train.sha256, manifest_b.train.sha256);
    assert_eq!(manifest_a.val.sha256, manifest_b.val.sha256);
    assert_eq!(manifest_a.d_cal.sha256, manifest_b.d_cal.sha256);

    let disk_manifest: HarvestManifest = serde_json::from_str(
        &fs::read_to_string(dir_a.join("manifest.json")).expect("read manifest.json"),
    )
    .expect("parse manifest.json");
    assert_eq!(disk_manifest, manifest_a);

    for (fname, expected_sha, expected_recs) in [
        (
            "train.jsonl",
            &manifest_a.train.sha256,
            manifest_a.train.transitions,
        ),
        (
            "val.jsonl",
            &manifest_a.val.sha256,
            manifest_a.val.transitions,
        ),
        (
            "d_cal.jsonl",
            &manifest_a.d_cal.sha256,
            manifest_a.d_cal.transitions,
        ),
    ] {
        let bytes = fs::read(dir_a.join(fname)).expect("read shard bytes");
        assert_eq!(
            &sha256_hex(&bytes),
            expected_sha,
            "sha256 mismatch for {fname}"
        );
        let recs = load_split(&dir_a.join(fname));
        assert_eq!(recs.len(), expected_recs);
        assert!(!recs.is_empty(), "{fname} must not be empty");
    }

    let train = load_split(&dir_a.join("train.jsonl"));
    let val = load_split(&dir_a.join("val.jsonl"));
    let cal = load_split(&dir_a.join("d_cal.jsonl"));

    let train_seeds: BTreeSet<u64> = train.iter().map(|r| r.seed).collect();
    let val_seeds: BTreeSet<u64> = val.iter().map(|r| r.seed).collect();
    let cal_seeds: BTreeSet<u64> = cal.iter().map(|r| r.seed).collect();
    assert!(
        train_seeds.is_disjoint(&val_seeds),
        "train/val seeds overlap"
    );
    assert!(
        train_seeds.is_disjoint(&cal_seeds),
        "train/d_cal seeds leak"
    );
    assert!(val_seeds.is_disjoint(&cal_seeds), "val/d_cal seeds leak");

    let mut saw_crafter = false;
    let mut saw_zendo = false;
    let mut saw_feasible = false;
    let mut saw_infeasible = false;

    for r in train.iter().chain(val.iter()).chain(cal.iter()) {
        assert_eq!(r.schema, HARVEST_SCHEMA_VERSION);
        let max_act = smcts_jepa::domain_action_count(r.domain_id);
        assert!(
            r.action < max_act,
            "action {} out of range (< {max_act}) for domain {}",
            r.action,
            r.domain_id
        );
        assert!(r.reward.is_finite());
        assert!(r.progress.is_finite() && (0.0..=1.0).contains(&r.progress));
        assert!(r.obs_features.iter().all(|v| v.is_finite()));
        assert!(r.next_obs_features.iter().all(|v| v.is_finite()));
        if r.env == "crafter" {
            saw_crafter = true;
            assert_eq!(r.local_patch.len(), 25);
            assert_eq!(r.next_local_patch.len(), 25);
            assert!(r.local_patch.iter().all(|&t| t <= 13));
            assert!(r.next_local_patch.iter().all(|&t| t <= 13));
        } else if r.env == "zendo" {
            saw_zendo = true;
            assert!(r.local_patch.is_empty());
            assert!(r.next_local_patch.is_empty());
        } else {
            panic!("unexpected env {}", r.env);
        }
        if r.feasible {
            saw_feasible = true;
        } else {
            saw_infeasible = true;
        }
    }

    assert!(
        saw_crafter && saw_zendo,
        "must harvest both crafter and zendo"
    );
    assert!(
        saw_feasible && saw_infeasible,
        "must harvest both feasible and infeasible transitions for JEPA/conformal training"
    );

    let _ = fs::remove_dir_all(&dir_a);
    let _ = fs::remove_dir_all(&dir_b);
}

#[test]
fn cli_harvest_subcommand_writes_manifest() {
    let dir = temp_dir("cli");
    let out = Command::new(env!("CARGO_BIN_EXE_smcts"))
        .args([
            "harvest",
            "--out",
            dir.to_str().expect("utf8 path"),
            "--train-seeds",
            "1",
            "--val-seeds",
            "1",
            "--cal-seeds",
            "1",
            "--max-steps",
            "24",
        ])
        .output()
        .expect("run smcts harvest");
    assert!(
        out.status.success(),
        "smcts harvest failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let manifest: HarvestManifest =
        serde_json::from_slice(&out.stdout).expect("stdout must be HarvestManifest JSON");
    assert_eq!(manifest.schema, HARVEST_SCHEMA_VERSION);
    assert!(dir.join("manifest.json").exists());
    assert!(dir.join("train.jsonl").exists());
    assert!(dir.join("val.jsonl").exists());
    assert!(dir.join("d_cal.jsonl").exists());
    let _ = fs::remove_dir_all(&dir);
}
