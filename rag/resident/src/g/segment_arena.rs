use crate::f::allocator::Allocator;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::e::state_segment::StateSegment;
use std::borrow::Borrow;
use std::sync::Mutex;

pub(crate) struct SegmentArena<A: Borrow<Allocator>> {
    pub(crate) allocator: A,
    pub(crate) config: SegmentArenaConfig,
    pub(crate) capacity: u64,
    pub(crate) reserve: u64,
    pub(crate) state: Mutex<StateSegment>,
}
