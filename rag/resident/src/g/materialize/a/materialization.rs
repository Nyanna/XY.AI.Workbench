use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Flag set by the planner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Materialization {
    /// Copy the result to host memory when it completes.
    ToHost,
    /// The result stays in VRAM; only the reference is passed on.
    KeepOnDevice,
}

#[cfg(test)]
#[path = "test/materialization.rs"]
mod tests;
