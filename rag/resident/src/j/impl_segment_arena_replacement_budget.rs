use crate::f::allocator::Allocator;
use crate::a::replacement_budget::ReplacementBudget;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::e::state_segment::StateSegment;
use std::borrow::Borrow;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn replacement_budget(&self) -> ReplacementBudget {
        let st = self.lock();
        ReplacementBudget {
            live_bytes: self.occupied(),
            replacements: self.config.concurrent_replacements,
            largest_segment: st.largest(),
        }
    }
}
