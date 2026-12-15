use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::b::region_handle::RegionHandle;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::e::state_segment::StateSegment;
use crate::e::map_allocator_error::map_allocator_error;
use std::borrow::Borrow;
use std::result::Result;
use crate::d::segment_arena_error::SegmentArenaError::NoReplacement;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn discard_replacement(&self) -> Result<(), SegmentArenaError> {
        let mut st = self.lock();
        let info = st.replacement.take().ok_or(NoReplacement)?;
        st.live.remove(&info.new.region);
        self.alloc()
            .free(&info.new.region)
            .map_err(|e| map_allocator_error(e, info.new.region.len()))
    }
}
