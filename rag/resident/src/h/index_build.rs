use crate::f::allocator::Allocator;
use crate::d::bump_segment::BumpSegment;
use crate::g::segment_arena::SegmentArena;
use std::borrow::Borrow;

/// Single-writer index build. Has no `Drop` effect: without `finish` or
/// `abort` the segment stays allocated.
pub(crate) struct IndexBuild<'a, A: Borrow<Allocator>> {
    pub(crate) arena: &'a SegmentArena<A>,
    pub(crate) bump: BumpSegment,
}
