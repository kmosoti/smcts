#![forbid(unsafe_code)]

pub use smcts_core::PhaseZeroMarker;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeReady {
    CegarAndConformal,
}
