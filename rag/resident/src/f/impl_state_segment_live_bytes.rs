use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::e::state_segment::StateSegment;
use std::iter::Iterator;

impl StateSegment {
    pub(crate) fn live_bytes(&self) -> u64 {
        self.live.keys().fold(0u64, |s, r| s.saturating_add(r.len()))
    }
}
