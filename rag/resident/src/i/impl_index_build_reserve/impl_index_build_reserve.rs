use crate::f::allocator::Allocator;
use crate::d::bump_segment::BumpSegment;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::a::write_span::WriteSpan;
use std::borrow::Borrow;
use std::result::Result::Ok;
use std::result::Result;

impl<'a, A: Borrow<Allocator>> IndexBuild<'a, A> {
    pub(crate) fn reserve(
        &mut self,
        len: u64,
        align: u64,
    ) -> Result<WriteSpan, IndexBuildError> {
        let offset = self.bump.claim(len, align)?;
        Ok(WriteSpan { offset, len })
    }
}
