use crate::b::allocator_error::AllocatorError;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::c::table_swap_error::TableSwapError;
use std::fmt;

impl fmt::Display for SegmentArenaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SegmentArenaError::Exhausted { requested, available } => {
                write!(
                    f,
                    "Arena erschöpft: requested {requested} bytes, available {available} bytes"
                )
            }
            SegmentArenaError::StaleRegion => write!(f, "stale Region"),
            SegmentArenaError::NoReplacement => write!(f, "kein Replacement"),
            SegmentArenaError::ReplacementInProgress => {
                write!(f, "replacement in progress")
            }
            SegmentArenaError::ZeroLength => write!(f, "zero length"),
            SegmentArenaError::InvalidAlignment => write!(f, "invalid alignment"),
            SegmentArenaError::InvalidConfig => write!(f, "invalid segment arena config"),
            SegmentArenaError::Publish(e) => write!(f, "publish failed: {e}"),
            SegmentArenaError::OldNotInTable => {
                write!(f, "old segment not in next table")
            }
            SegmentArenaError::Allocator(e) => write!(f, "allocator error: {e}"),
        }
    }
}
