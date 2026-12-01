use crate::f::allocator::Allocator;
use crate::d::bump_segment::BumpSegment;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::e::readers::Readers;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use std::borrow::Borrow;
use std::result::Result::Ok;
use std::result::Result;

impl<'a, A: Borrow<Allocator>> IndexBuild<'a, A> {
    pub(crate) fn abort(self, readers: Readers) -> Result<(), IndexBuildError> {
        let (segment, _) = self.bump.into_parts();
        self.arena.release(&segment, readers)?;
        Ok(())
    }
}
