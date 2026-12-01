use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SourceErrorQuery {
    SlotRange { segment: SegmentId, start: u32, end: u32, slot_count: u32 },
}

#[cfg(test)]
#[path = "test/source_error_query.rs"]
mod tests;
