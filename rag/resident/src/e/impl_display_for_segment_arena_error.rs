use crate::b::allocator_error::AllocatorError;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::c::table_swap_error::TableSwapError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for SegmentArenaError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Exhausted { requested, available } => {
                write!(
                    f,
                    "Arena erschöpft: requested {requested} bytes, available {available} bytes"
                )
            }
            StaleRegion => write!(f, "stale Region"),
            NoReplacement => write!(f, "kein Replacement"),
            ReplacementInProgress => {
                write!(f, "replacement in progress")
            }
            ZeroLength => write!(f, "zero length"),
            InvalidAlignment => write!(f, "invalid alignment"),
            InvalidConfig => write!(f, "invalid segment arena config"),
            Publish(e) => write!(f, "publish failed: {e}"),
            OldNotInTable => {
                write!(f, "old segment not in next table")
            }
            Allocator(e) => write!(f, "allocator error: {e}"),
        }
    }
}
