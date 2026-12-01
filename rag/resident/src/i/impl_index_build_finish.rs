use crate::f::allocator::Allocator;
use crate::d::built_index::BuiltIndex;
use crate::d::bump_segment::BumpSegment;
use crate::h::index_build::IndexBuild;
use crate::c::segment::Segment;
use std::borrow::Borrow;

impl<'a, A: Borrow<Allocator>> IndexBuild<'a, A> {
    pub(crate) fn finish(self) -> BuiltIndex {
        let (segment, written) = self.bump.into_parts();
        BuiltIndex { segment, written }
    }
}
