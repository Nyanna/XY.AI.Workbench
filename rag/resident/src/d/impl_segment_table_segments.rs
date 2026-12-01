use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;

impl SegmentTable {
    pub(crate) fn segments(&self) -> &[RegionHandle] {
        &self.segments
    }
}
