use crate::f::allocator::Allocator;
use crate::d::bump_segment::BumpSegment;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use std::borrow::Borrow;
use std::result::Result::Ok;
use std::result::Result;

impl<'a, A: Borrow<Allocator>> IndexBuild<'a, A> {
    pub(crate) fn begin(
        arena: &'a SegmentArena<A>,
        capacity: u64,
    ) -> Result<Self, IndexBuildError> {
        let bump = arena.allocate_bump(capacity)?;
        Ok(IndexBuild { arena, bump })
    }
}
