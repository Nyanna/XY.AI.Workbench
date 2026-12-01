use crate::a::entry_id::EntryId;
use crate::b::region_handle::RegionHandle;
use crate::a::segment_id::SegmentId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReleasedSegment {
    pub(crate) id: SegmentId,
    pub(crate) region: RegionHandle,
    /// Entries whose residency was removed, ascending.
    pub(crate) cleared: Vec<EntryId>,
}
