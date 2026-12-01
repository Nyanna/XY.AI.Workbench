use crate::c::deferred_segment::DeferredSegment;
use crate::b::region_handle::RegionHandle;
use crate::e::state_segment::StateSegment;
use std::iter::Iterator;

impl StateSegment {
    pub(crate) fn deferred_bytes(&self) -> u64 {
        self.deferred.iter().fold(0u64, |s, d| s.saturating_add(d.region.len()))
    }
}
