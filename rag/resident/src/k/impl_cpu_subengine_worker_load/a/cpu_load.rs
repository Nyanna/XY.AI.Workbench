use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Load of the CPU sub-engine: the fewer workers are active against the cores, the more the CPU
/// is underserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CpuLoad {
    pub(crate) active_workers: usize,
    pub(crate) cores: usize,
}

#[cfg(test)]
#[path = "test/cpu_load.rs"]
mod tests;
