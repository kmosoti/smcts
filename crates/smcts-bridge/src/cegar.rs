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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CegarPolicy {
    pub min_pos_witnesses: usize,
    pub min_neg_witnesses: usize,
    pub min_separation_ratio: f64,
}

impl CegarPolicy {
    #[must_use]
    pub const fn eager() -> Self {
        Self {
            min_pos_witnesses: 1,
            min_neg_witnesses: 1,
            min_separation_ratio: 0.0,
        }
    }

    #[must_use]
    pub const fn phase1_hysteresis() -> Self {
        Self {
            min_pos_witnesses: 2,
            min_neg_witnesses: 2,
            min_separation_ratio: 0.15,
        }
    }
}

pub fn classify_and_refine(
    cell: &HyperCell,
    witnesses: &[([f32; CELL_DIM], bool)],
    left_id: CellId,
    right_id: CellId,
) -> Result<CegarOutcome, BridgeError> {
    classify_and_refine_with_policy(cell, witnesses, left_id, right_id, CegarPolicy::eager())
}

pub fn classify_and_refine_with_policy(
    cell: &HyperCell,
    witnesses: &[([f32; CELL_DIM], bool)],
    left_id: CellId,
    right_id: CellId,
    policy: CegarPolicy,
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

    if neg_count == 0 {
        return Err(BridgeError::NoInfeasibleWitness);
    }
    if pos_count == 0 {
        return Ok(CegarOutcome::ConcreteRefutation {
            cell_id: cell.id,
            exactness: Exactness::Proved,
        });
    }
    if cell.depth >= D_MAX {
        return Ok(CegarOutcome::ConcreteRefutation {
            cell_id: cell.id,
            exactness: Exactness::Budget(0),
        });
    }
    if pos_count < policy.min_pos_witnesses.max(1) || neg_count < policy.min_neg_witnesses.max(1) {
        return Ok(CegarOutcome::ConcreteRefutation {
            cell_id: cell.id,
            exactness: Exactness::Budget(0),
        });
    }

    let pos_n = pos_count as f64;
    let neg_n = neg_count as f64;
    let min_width = f32::EPSILON * 4.0;
    let mut best_dim: Option<usize> = None;
    let mut best_score = -1.0f64;

    for dim in 0..CELL_DIM {
        let width = (cell.hi[dim] - cell.lo[dim]).abs();
        if width <= min_width {
            continue;
        }
        let span = f64::from(width);
        let mean_pos = pos_sum[dim] / pos_n;
        let mean_neg = neg_sum[dim] / neg_n;
        let score = (mean_pos - mean_neg).abs() / span;
        if score > best_score {
            best_score = score;
            best_dim = Some(dim);
        }
    }

    let Some(mut chosen_dim) = best_dim else {
        return Ok(CegarOutcome::ConcreteRefutation {
            cell_id: cell.id,
            exactness: Exactness::Budget(0),
        });
    };
    if policy.min_separation_ratio > 0.0 && best_score < policy.min_separation_ratio {
        return Ok(CegarOutcome::ConcreteRefutation {
            cell_id: cell.id,
            exactness: Exactness::Budget(0),
        });
    }

    if best_score <= 1e-6 {
        let mut widest_span = -1.0f64;
        for dim in 0..CELL_DIM {
            let width = (cell.hi[dim] - cell.lo[dim]).abs();
            if width <= min_width {
                continue;
            }
            let span = f64::from(width);
            if span > widest_span {
                widest_span = span;
                chosen_dim = dim;
            }
        }
    }

    let (left, right) = cell.bisect(chosen_dim, left_id, right_id)?;
    Ok(CegarOutcome::SpuriousSplit {
        parent: cell.id,
        left,
        right,
        split_dim: chosen_dim,
    })
}
