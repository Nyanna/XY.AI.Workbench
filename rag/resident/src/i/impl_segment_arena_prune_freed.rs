use crate::f::allocator::Allocator;
use crate::b::region_handle::RegionHandle;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::e::state_segment::StateSegment;
use log::debug;
use std::borrow::Borrow;
use std::cmp::PartialEq;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    /// Drops `live` entries whose region was freed at the allocator directly
    /// (e.g. by eviction); the running replacement is never touched.
    pub(crate) fn prune_freed(&self, st: &mut StateSegment) {
        let alloc = self.alloc();
        let protected = st.replacement.map(|r| (r.old.region, r.new.region));
        let before = st.live.len();
        st.live
            .retain(|region, _| {
                alloc.is_live(region)
                    || protected
                        .is_some_and(|(old, new)| *region == old || *region == new)
            });
        let removed = before - st.live.len();
        if removed > 0 {
            debug!("pruned {removed} segment(s) freed outside the arena");
        }
    }
}
