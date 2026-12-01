use crate::c::range_cursor::RangeCursor;
use crate::b::region_handle::RegionHandle;

impl RangeCursor {
    pub(crate) fn remaining(&self) -> u64 {
        self.region.len().saturating_sub(self.pos)
    }
}
