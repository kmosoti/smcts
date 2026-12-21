use proptest::prelude::*;
use smcts_bridge::BridgeError;
use smcts_bridge::cell::{CELL_DIM, HyperCell};
use smcts_bridge::conformal::ConformalCalibrator;
use smcts_core::types::CellId;

#[test]
fn conformal_quantile_matches_finite_sample_rank_and_horizon_scaling() {
    // 19 residuals 0.01..=0.19 with delta = 0.05, horizon = 1 => rank ceil(20 * 0.95) = 19 => idx = 18.
    let residuals_19: Vec<f32> = (1..=19).map(|i| i as f32 * 0.01).collect();
    let cal = ConformalCalibrator::calibrate(&residuals_19, 0.05, 1).expect("valid calibration");
    assert!((cal.quantile - 0.19).abs() < 1e-6);

    // 100 residuals 0.01..=1.00 with delta = 0.1, horizon = 1 => rank ceil(101 * 0.9) = 91 => idx = 90.
    let residuals_100: Vec<f32> = (1..=100).map(|i| i as f32 * 0.01).collect();
    let cal_h1 = ConformalCalibrator::calibrate(&residuals_100, 0.1, 1).expect("h=1");
    assert!((cal_h1.quantile - 0.91).abs() < 1e-6);

    // Increasing horizon reduces delta_bar = delta / horizon, raising or preserving quantile.
    let cal_h10 = ConformalCalibrator::calibrate(&residuals_100, 0.1, 10).expect("h=10");
    assert!(cal_h10.quantile >= cal_h1.quantile);
    assert!((cal_h10.quantile - 1.0).abs() < 1e-6);
}

#[test]
fn conformal_rejects_invalid_inputs() {
    assert_eq!(
        ConformalCalibrator::calibrate(&[], 0.05, 1),
        Err(BridgeError::EmptyResiduals)
    );
    assert_eq!(
        ConformalCalibrator::calibrate(&[0.1, -0.01], 0.05, 1),
        Err(BridgeError::InvalidResidual)
    );
    assert_eq!(
        ConformalCalibrator::calibrate(&[0.1, f32::NAN], 0.05, 1),
        Err(BridgeError::InvalidResidual)
    );
    assert_eq!(
        ConformalCalibrator::calibrate(&[0.1], 0.0, 1),
        Err(BridgeError::InvalidDelta)
    );
    assert_eq!(
        ConformalCalibrator::calibrate(&[0.1], 1.0, 1),
        Err(BridgeError::InvalidDelta)
    );
    assert_eq!(
        ConformalCalibrator::calibrate(&[0.1], f32::INFINITY, 1),
        Err(BridgeError::InvalidDelta)
    );
}

#[test]
fn conformal_widens_unsafe_cells_and_checks_point_exclusion() {
    let cal =
        ConformalCalibrator::calibrate(&[0.02, 0.04, 0.05, 0.08, 0.10], 0.1, 2).expect("calibrate");
    assert!((cal.quantile - 0.10).abs() < 1e-6);

    let unsafe_cell = HyperCell {
        id: CellId(7),
        lo: [0.3; CELL_DIM],
        hi: [0.5; CELL_DIM],
        depth: 1,
        split_dim: Some(0),
    };
    let widened = cal.widen_cell(&unsafe_cell);
    assert!((widened.lo[0] - 0.20).abs() < 1e-6);
    assert!((widened.hi[0] - 0.60).abs() < 1e-6);

    // Inside original unsafe cell -> not outside.
    assert!(!cal.is_point_outside_cells(&[0.4; CELL_DIM], &[unsafe_cell]));
    // Outside raw [0.3, 0.5] but inside conformal margin [0.2, 0.6] -> not outside.
    assert!(!cal.is_point_outside_cells(&[0.55; CELL_DIM], &[unsafe_cell]));
    // Beyond conformal margin on at least one coordinate -> safely outside.
    let mut safe_pt = [0.4; CELL_DIM];
    safe_pt[2] = 0.65;
    assert!(cal.is_point_outside_cells(&safe_pt, &[unsafe_cell]));
    // No unsafe cells -> always outside.
    assert!(cal.is_point_outside_cells(&[0.4; CELL_DIM], &[]));
}

#[test]
fn empirical_finite_sample_coverage_exceeds_target() {
    // Deterministic permutation via splitmix64 over 200 bounded residuals in [0, 1).
    let mut vals: Vec<f32> = (0..200)
        .map(|i| {
            let mut x = (i as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
            x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            x ^= x >> 31;
            ((x >> 40) as f32) / ((1u64 << 24) as f32)
        })
        .collect();
    let test_set = vals.split_off(100);
    let cal = ConformalCalibrator::calibrate(&vals, 0.1, 1).expect("calibrate");
    let covered = test_set.iter().filter(|&&r| r <= cal.quantile).count();
    let rate = covered as f32 / test_set.len() as f32;
    assert!(
        rate >= 0.85,
        "expected empirical coverage >= 0.85, got {rate}"
    );
}

proptest! {
    #[test]
    fn conformal_quantile_bounds_and_horizon_monotonicity(
        residuals in prop::collection::vec(0.0f32..5.0f32, 5..80),
        delta in 0.01f32..0.5f32,
        h1 in 1usize..10usize,
        extra_h in 0usize..20usize,
    ) {
        let h2 = h1 + extra_h;
        let c1 = ConformalCalibrator::calibrate(&residuals, delta, h1).expect("c1");
        let c2 = ConformalCalibrator::calibrate(&residuals, delta, h2).expect("c2");

        let min_r = residuals.iter().copied().fold(f32::INFINITY, f32::min);
        let max_r = residuals.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        prop_assert!(c1.quantile >= min_r && c1.quantile <= max_r);
        prop_assert!(c2.quantile >= c1.quantile);

        let cell = HyperCell::unit_hypercube(CellId(0));
        let widened = c1.widen_cell(&cell);
        prop_assert!(widened.contains(&[0.5; CELL_DIM]));
        let mut near_edge = [0.5; CELL_DIM];
        near_edge[0] = 1.0 + c1.quantile * 0.5;
        if c1.quantile > 1e-6 {
            prop_assert!(!c1.is_point_outside_cells(&near_edge, &[cell]));
        }
    }
}
