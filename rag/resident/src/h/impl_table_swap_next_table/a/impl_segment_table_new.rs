use crate::a::epoch::Epoch;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use std::vec::Vec;

impl SegmentTable {
    pub(crate) fn new(epoch: Epoch) -> SegmentTable {
        SegmentTable {
            epoch,
            segments: Vec::new(),
        }
    }
}
