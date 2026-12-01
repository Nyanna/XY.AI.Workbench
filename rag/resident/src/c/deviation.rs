use crate::b::deviation_kind::DeviationKind;
use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Deviation {
    pub(crate) segment: SegmentId,
    pub(crate) query: usize,
    pub(crate) kind: DeviationKind,
}
