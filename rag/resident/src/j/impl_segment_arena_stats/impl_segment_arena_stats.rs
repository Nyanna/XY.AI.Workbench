use crate::f::allocator::Allocator;
use crate::c::deferred_segment::DeferredSegment;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::e::state_segment::StateSegment;
use std::borrow::Borrow;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn stats(&self) -> SegmentStats {
        let mut st = self.lock();
        self.prune_freed(&mut st);
        SegmentStats {
            live_bytes: st.live_bytes(),
            live_segments: st.live.len(),
            largest_segment: st.largest(),
            deferred_segments: st.deferred.len(),
            deferred_bytes: st.deferred_bytes(),
        }
    }
}
