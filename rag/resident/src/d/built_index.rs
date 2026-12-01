use crate::c::segment::Segment;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Result of a finished build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BuiltIndex {
    /// The whole pre-allocated segment, to be released through the arena.
    pub(crate) segment: Segment,
    /// Bytes from `segment.offset` granted by the cursor, including padding.
    pub(crate) written: u64,
}
