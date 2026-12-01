use crate::f::allocator::Allocator;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use std::borrow::Borrow;
use std::convert::From;

impl<A: Borrow<Allocator>> SegmentArena<A> {
    pub(crate) fn headroom_for(&self, largest: u64) -> u64 {
        u64::from(self.config.concurrent_replacements).saturating_mul(largest)
    }
}
