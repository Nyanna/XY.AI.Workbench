use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExecConfig {
    /// Length of each step range in bytes (> 0).
    pub(crate) range_len: u64,
    /// Maximum number of ranges reserved per execution (> 0).
    pub(crate) max_ranges: usize,
}

#[cfg(test)]
#[path = "test/exec_config.rs"]
mod tests;
