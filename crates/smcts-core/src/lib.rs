#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod bcp;
pub mod cache;
pub mod cdcl;
pub mod frame;
pub mod machine;
mod machine_conflict;
mod machine_i1;
mod machine_ops;
pub mod machine_types;
pub mod provenance;
pub mod registers;
pub mod types;

pub use machine::{
    BacktrackMode, CoreConfig, CoreStats, Directive, HaltReason, Mode, Observation, RMinusMode,
    SmctsCore,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseZeroMarker {
    CoreReady,
}
