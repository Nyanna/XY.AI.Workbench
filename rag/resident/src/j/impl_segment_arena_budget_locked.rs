use crate::f::allocator::Allocator;
use crate::a::arena_budget::ArenaBudget;
use crate::g::segment_arena::SegmentArena;
use crate::e::state_segment::StateSegment;
use std::borrow::Borrow;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn budget_locked(&self, st: &StateSegment) -> ArenaBudget {
        let occupied = self.occupied();
        let headroom = self.headroom_for(st.largest());
        ArenaBudget {
            capacity: self.capacity,
            reserve: self.reserve,
            live: st.live_bytes(),
            deferred: st.deferred_bytes(),
            headroom,
            available: self
                .capacity
                .saturating_sub(occupied)
                .saturating_sub(self.reserve)
                .saturating_sub(headroom),
        }
    }
}
