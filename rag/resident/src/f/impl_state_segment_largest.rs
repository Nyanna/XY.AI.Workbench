use crate::c::deferred_segment::DeferredSegment;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::e::state_segment::StateSegment;
use std::iter::Iterator;

impl StateSegment {
    pub(crate) fn largest(&self) -> u64 {
        self.live
            .keys()
            .map(|r| r.len())
            .chain(self.deferred.iter().map(|d| d.region.len()))
            .max()
            .unwrap_or(0)
    }
}
