use crate::c::range_cursor::RangeCursor;
use crate::b::region_handle::RegionHandle;

impl RangeCursor {
    pub(crate) fn region(&self) -> RegionHandle {
        self.region
    }
}
