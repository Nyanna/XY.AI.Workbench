use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Byte layout of the device buffers of one scoring launch inside one workspace region: slot
/// ring, query, scores and the completion counters. Offsets are relative to the region start and
/// aligned in device memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ScoreLayout {
    pub(crate) slots: usize,
    pub(crate) query: usize,
    pub(crate) scores: usize,
    /// 4 bytes block counter, 4 bytes padding, 8 bytes completion counter.
    pub(crate) counters: usize,
    pub(crate) len: usize,
}
