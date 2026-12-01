use crate::c::segment_view::SegmentView;
use std::convert::From;

impl SegmentView {
    pub(crate) fn total_bytes(&self) -> u64 {
        u64::from(self.slot_count) * u64::from(self.slot_bytes)
    }
}
