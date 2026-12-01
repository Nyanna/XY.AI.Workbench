use crate::c::range_cursor::RangeCursor;
use crate::b::region_handle::RegionHandle;

impl RangeCursor {
    pub(crate) fn new(region: RegionHandle) -> RangeCursor {
        RangeCursor { region, pos: 0 }
    }
}
