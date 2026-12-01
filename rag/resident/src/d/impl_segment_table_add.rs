use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;

impl SegmentTable {
    pub(crate) fn add(&mut self, region: RegionHandle) {
        self.segments.push(region);
    }
}
