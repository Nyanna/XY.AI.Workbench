use crate::a::epoch::Epoch;
use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MapError {
    EmptySegment,
    DuplicateId(SegmentId),
    Overlap { with: SegmentId },
    RangeOverflow,
    EpochOverflow,
    StaleMapping { base: Epoch, published: Epoch },
}
