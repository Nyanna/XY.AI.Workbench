use crate::b::batch_error_kernel::BatchErrorKernel;
use crate::b::region_error::RegionError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ExecError {
    /// `max_ranges` was already reached before a step.
    ArenaExhausted { max_ranges: usize },
    InvalidConfig,
    Arena(SegmentArenaError),
    Region(RegionError),
    Batch(BatchErrorKernel),
    Progress(String),
    ProgressOutOfRange { processed: u64, input_len: u64 },
}

#[cfg(test)]
#[path = "test/exec_error.rs"]
mod tests;
