use crate::f::allocator::Allocator;
use crate::d::bump_segment::BumpSegment;
use crate::h::index_build::IndexBuild;
use std::borrow::Borrow;

impl<'a, A: Borrow<Allocator>> IndexBuild<'a, A> {
    pub(crate) fn remaining(&self) -> u64 {
        self.bump.remaining()
    }
}
