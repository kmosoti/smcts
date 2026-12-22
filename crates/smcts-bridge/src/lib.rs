#![forbid(unsafe_code)]

use core::fmt;
use smcts_core::types::CellId;

pub mod cegar;
pub mod cell;
pub mod conformal;

pub use cegar::{CegarOutcome, CegarPolicy, classify_and_refine, classify_and_refine_with_policy};
pub use cell::{CELL_DIM, CellRegistry, D_MAX, HyperCell};
pub use conformal::{ConformalCalibrator, ConformalSchedule};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeReady {
    CegarAndConformal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeError {
    DimensionOutOfBounds { dim: usize, max: usize },
    MaxDepthReached { depth: u8, max_depth: u8 },
    UnknownCell(CellId),
    NoInfeasibleWitness,
    NonFiniteWitness,
    EmptyResiduals,
    InvalidResidual,
    InvalidDelta,
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionOutOfBounds { dim, max } => {
                write!(f, "dimension {dim} out of bounds (max {max})")
            }
            Self::MaxDepthReached { depth, max_depth } => {
                write!(f, "cell depth {depth} reached D_max={max_depth}")
            }
            Self::UnknownCell(id) => write!(f, "unknown cell id {}", id.0),
            Self::NoInfeasibleWitness => {
                write!(
                    f,
                    "cannot refute or split cell with zero infeasible witnesses"
                )
            }
            Self::NonFiniteWitness => write!(f, "witness contains non-finite coordinate"),
            Self::EmptyResiduals => write!(f, "conformal calibration requires non-empty residuals"),
            Self::InvalidResidual => {
                write!(f, "conformal residual must be finite and non-negative")
            }
            Self::InvalidDelta => write!(f, "conformal delta must be finite and in (0, 1)"),
        }
    }
}

impl std::error::Error for BridgeError {}
