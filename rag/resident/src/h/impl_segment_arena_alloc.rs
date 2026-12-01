use crate::f::allocator::Allocator;
use crate::g::segment_arena::SegmentArena;
use std::borrow::Borrow;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn alloc(&self) -> &Allocator {
        self.allocator.borrow()
    }
}
