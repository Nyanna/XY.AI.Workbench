use crate::f::allocator::Allocator;
use crate::a::arena_budget::ArenaBudget;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn reserve_is_never_granted() {
    let cfg = SegmentArenaConfig {
        reserve_bp: 5_000,
        ..Default::default()
    };
    let arena = arenaSegment(4096, cfg);
    assert_eq!(arena.budget().reserve, 2048);
    assert!(matches!(arena.allocate(2048), Err(SegmentArenaError::Exhausted { .. })));
    assert!(arena.allocate(256).is_ok());
}
