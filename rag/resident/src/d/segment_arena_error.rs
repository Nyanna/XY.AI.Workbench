use crate::b::allocator_error::AllocatorError;
use crate::c::table_swap_error::TableSwapError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SegmentArenaError {
    Exhausted { requested: u64, available: u64 },
    StaleRegion,
    NoReplacement,
    ReplacementInProgress,
    ZeroLength,
    InvalidAlignment,
    InvalidConfig,
    /// Publication failed; the replacement stays pending.
    Publish(TableSwapError),
    /// The old segment is missing in the next table; the replacement stays pending.
    OldNotInTable,
    Allocator(AllocatorError),
}

#[cfg(test)]
#[path = "test/segment_arena_error.rs"]
mod tests;
