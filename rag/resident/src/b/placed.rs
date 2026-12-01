use crate::a::segment_id::SegmentId;
use std::option::Option;

/// A slot that holds the entry.
pub(crate) struct Placed {
    pub(crate) bytes: u64,
    /// The segment if it is published.
    pub(crate) segment: Option<SegmentId>,
}
