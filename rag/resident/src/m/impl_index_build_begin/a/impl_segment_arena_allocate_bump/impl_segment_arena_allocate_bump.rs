use crate::f::allocator::Allocator;
use crate::d::bump_segment::BumpSegment;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use std::borrow::Borrow;
use std::result::Result;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn allocate_bump(&self, len: u64) -> Result<BumpSegment, SegmentArenaError> {
        self.allocate(len).map(BumpSegment::new)
    }
}
