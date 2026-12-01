use crate::f::allocator::Allocator;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn allocate_overflow_is_exhausted() {
    let arena = arenaSegment(65536, SegmentArenaConfig::default());
    assert!(
        matches!(arena.allocate(u64::MAX), Err(SegmentArenaError::Exhausted { .. }))
    );
}
