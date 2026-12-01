use crate::b::region_handle::RegionHandle;
use crate::c::segment_spec::SegmentSpec;

impl SegmentSpec {
    pub(crate) fn region(&self) -> RegionHandle {
        self.region
    }
}
