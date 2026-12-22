use smcts_bridge::{
    CELL_DIM, CegarOutcome, CegarPolicy, ConformalCalibrator, ConformalSchedule, HyperCell,
    classify_and_refine_with_policy,
};
use smcts_core::types::{CellId, Exactness};

fn unit_cell(id: u32) -> HyperCell {
    HyperCell::unit_hypercube(CellId(id))
}

#[test]
fn hysteresis_defers_single_mixed_pair_to_prevent_fragmentation() {
    let cell = unit_cell(1);
    let mut p_ok = [0.1f32; CELL_DIM];
    let mut p_bad = [0.9f32; CELL_DIM];
    p_ok[0] = 0.1;
    p_bad[0] = 0.9;
    let witnesses = vec![(p_ok, true), (p_bad, false)];

    let out = classify_and_refine_with_policy(
        &cell,
        &witnesses,
        CellId(2),
        CellId(3),
        CegarPolicy::phase1_hysteresis(),
    )
    .expect("valid witnesses");
    assert_eq!(
        out,
        CegarOutcome::ConcreteRefutation {
            cell_id: CellId(1),
            exactness: Exactness::Budget(0),
        }
    );
}

#[test]
fn hysteresis_defers_entangled_overlapping_centroids() {
    let cell = unit_cell(10);
    let mut a1 = [0.48f32; CELL_DIM];
    let mut a2 = [0.50f32; CELL_DIM];
    let mut b1 = [0.51f32; CELL_DIM];
    let mut b2 = [0.53f32; CELL_DIM];
    a1[0] = 0.48;
    a2[0] = 0.50;
    b1[0] = 0.51;
    b2[0] = 0.53;
    let witnesses = vec![(a1, true), (a2, true), (b1, false), (b2, false)];

    let out = classify_and_refine_with_policy(
        &cell,
        &witnesses,
        CellId(11),
        CellId(12),
        CegarPolicy::phase1_hysteresis(),
    )
    .expect("valid witnesses");
    assert_eq!(
        out,
        CegarOutcome::ConcreteRefutation {
            cell_id: CellId(10),
            exactness: Exactness::Budget(0),
        }
    );
}

#[test]
fn hysteresis_splits_when_well_separated_witnesses_meet_threshold() {
    let cell = unit_cell(20);
    let mut ok1 = [0.5f32; CELL_DIM];
    let mut ok2 = [0.5f32; CELL_DIM];
    let mut bad1 = [0.5f32; CELL_DIM];
    let mut bad2 = [0.5f32; CELL_DIM];
    ok1[3] = 0.15;
    ok2[3] = 0.25;
    bad1[3] = 0.80;
    bad2[3] = 0.90;
    let witnesses = vec![(ok1, true), (ok2, true), (bad1, false), (bad2, false)];

    let out = classify_and_refine_with_policy(
        &cell,
        &witnesses,
        CellId(21),
        CellId(22),
        CegarPolicy::phase1_hysteresis(),
    )
    .expect("valid witnesses");
    match out {
        CegarOutcome::SpuriousSplit {
            parent,
            left,
            right,
            split_dim,
        } => {
            assert_eq!(parent, CellId(20));
            assert_eq!(split_dim, 3);
            assert_eq!(left.depth, 1);
            assert_eq!(right.depth, 1);
        }
        other => panic!("expected SpuriousSplit, got {other:?}"),
    }
}

#[test]
fn budget_annealed_conformal_schedule_relaxes_monotonically_with_floor() {
    let cal = ConformalCalibrator::calibrate(&[0.05, 0.10, 0.15, 0.20, 0.25], 0.10, 5)
        .expect("calibrate");
    let fixed = ConformalSchedule::fixed(cal.quantile);
    assert!((fixed.radius_for_budget(64) - cal.quantile).abs() < 1e-6);
    assert!((fixed.radius_for_budget(256) - cal.quantile).abs() < 1e-6);

    let annealed = ConformalSchedule::budget_annealed(cal.quantile, 64, 0.50);
    let r64 = annealed.radius_for_budget(64);
    let r128 = annealed.radius_for_budget(128);
    let r256 = annealed.radius_for_budget(256);
    let r1024 = annealed.radius_for_budget(1024);

    assert!((r64 - cal.quantile).abs() < 1e-6);
    assert!(r128 < r64 && r128 > r256);
    assert!((r256 - cal.quantile * 0.50).abs() < 1e-5);
    assert!((r1024 - cal.quantile * 0.50).abs() < 1e-5);
}
