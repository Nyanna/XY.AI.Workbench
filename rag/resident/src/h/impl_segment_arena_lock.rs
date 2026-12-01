use crate::f::allocator::Allocator;
use crate::g::segment_arena::SegmentArena;
use crate::e::state_segment::StateSegment;
use std::borrow::Borrow;
use std::sync::MutexGuard;
use std::sync::PoisonError;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn lock(&self) -> MutexGuard<'_, StateSegment> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
