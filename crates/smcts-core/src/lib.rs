#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseZeroMarker {
    CoreReady,
}
