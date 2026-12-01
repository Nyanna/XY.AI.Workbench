use crate::f::allocator::Allocator;
use crate::a::arena_budget::ArenaBudget;
use crate::g::segment_arena::SegmentArena;
use crate::e::state_segment::StateSegment;
use std::borrow::Borrow;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn budget(&self) -> ArenaBudget {
        let mut st = self.lock();
        self.prune_freed(&mut st);
        self.budget_locked(&st)
    }
}
