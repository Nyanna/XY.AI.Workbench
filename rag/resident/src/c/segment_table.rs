use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

/// Ordered list of segment regions of one epoch. Immutable once published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SegmentTable {
    pub(crate) epoch: Epoch,
    pub(crate) segments: Vec<RegionHandle>,
}
