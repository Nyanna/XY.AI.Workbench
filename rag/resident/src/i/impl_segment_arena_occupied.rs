use crate::f::allocator::Allocator;
use crate::g::segment_arena::SegmentArena;
use std::borrow::Borrow;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn occupied(&self) -> u64 {
        self.capacity.saturating_sub(self.alloc().available())
    }
}
