use smcts_core::types::{CellId, Exactness};

use crate::BridgeError;
use crate::cell::{CELL_DIM, D_MAX, HyperCell};

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum CegarOutcome {
    SpuriousSplit {
        parent: CellId,
        left: HyperCell,
        right: HyperCell,
        split_dim: usize,
    },
    ConcreteRefutation {
        cell_id: CellId,
        exactness: Exactness,
    },
}

pub fn classify_and_refine(
    cell: &HyperCell,
    witnesses: &[([f32; CELL_DIM], bool)],
    left_id: CellId,
    right_id: CellId,
) -> Result<CegarOutcome, BridgeError> {
    let mut pos_sum = [0.0f64; CELL_DIM];
    let mut neg_sum = [0.0f64; CELL_DIM];
    let mut pos_count = 0usize;
    let mut neg_count = 0usize;

    for (point, feasible) in witnesses {
        for &coord in point {
            if !coord.is_finite() {
                return Err(BridgeError::NonFiniteWitness);
            }
        }
        if *feasible {
            pos_count += 1;
            for (sum, &coord) in pos_sum.iter_mut().zip(point.iter()) {
                *sum += f64::from(coord);
            }
        } else {
            neg_count += 1;
            for (sum, &coord) in neg_sum.iter_mut().zip(point.iter()) {
                *sum += f64::from(coord);
            }
        }
    }

    if pos_count == 0 {
        return Ok(CegarOutcome::ConcreteRefutation {
            cell_id: cell.id,
            exactness: Exactness::Proved,
        });
    }
    if neg_count == 0 {
        return Err(BridgeError::NoInfeasibleWitness);
    }
    if cell.depth >= D_MAX {
        return Ok(CegarOutcome::ConcreteRefutation {
            cell_id: cell.id,
            exactness: Exactness::Budget(0),
        });
    }

    let pos_n = pos_count as f64;
    let neg_n = neg_count as f64;
    let mut best_dim = 0usize;
    let mut best_score = -1.0f64;

    for dim in 0..CELL_DIM {
        let span = f64::from((cell.hi[dim] - cell.lo[dim]).abs()).max(1e-6);
        let mean_pos = pos_sum[dim] / pos_n;
        let mean_neg = neg_sum[dim] / neg_n;
        let score = (mean_pos - mean_neg).abs() / span;
        if score > best_score {
            best_score = score;
            best_dim = dim;
        }
    }

    if best_score <= 1e-6 {
        let mut widest_dim = 0usize;
        let mut widest_span = -1.0f64;
        for dim in 0..CELL_DIM {
            let span = f64::from((cell.hi[dim] - cell.lo[dim]).abs());
            if span > widest_span {
                widest_span = span;
                widest_dim = dim;
            }
        }
        best_dim = widest_dim;
    }

    let (left, right) = cell.bisect(best_dim, left_id, right_id)?;
    Ok(CegarOutcome::SpuriousSplit {
        parent: cell.id,
        left,
        right,
        split_dim: best_dim,
    })
}
