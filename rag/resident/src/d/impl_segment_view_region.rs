use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;

impl SegmentView {
    pub(crate) fn region(&self) -> RegionHandle {
        self.region
    }
}
