//! The recorded results must reproduce byte for byte. If a change is meant to alter the world,
//! record new results beside the old ones and say so in the spec; do not overwrite them.

use std::path::Path;
use std::process::Command;

#[track_caller]
fn reproduces(args: &str, recorded: &str) {
    let out = Command::new(env!("CARGO_BIN_EXE_meadow")).args(args.split(' ')).output().expect("meadow runs");
    assert!(out.status.success());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("results").join(recorded);
    let want = std::fs::read(&path).expect("recorded result exists");
    assert!(out.stdout == want, "`meadow {args}` no longer reproduces {}", path.display());
}

#[test]
fn version_1_gates() {
    reproduces("gates 3 2 0 0", "v1/gates.jsonl");
}

#[test]
fn version_2_gates() {
    reproduces("gates 1 2 1 100000", "v2/gates.jsonl");
}

#[test]
fn brier_gates() {
    reproduces("gates 1 2 1 300000 60 1", "followup/gates_brier.jsonl");
}

#[test]
fn scale_gates() {
    reproduces("scale 1 2 1 500000 60 1", "v3/scale.jsonl");
}

#[test]
fn outsider_gates() {
    reproduces("outsider 1 2 1 300000 960 1", "v3/outsider_300000.jsonl");
}
