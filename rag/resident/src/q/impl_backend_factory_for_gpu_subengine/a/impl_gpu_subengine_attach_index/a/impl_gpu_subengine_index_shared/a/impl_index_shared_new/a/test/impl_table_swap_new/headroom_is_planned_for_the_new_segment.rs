use crate::f::allocator::Allocator;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::default::Default;

#[test]
fn headroom_is_planned_for_the_new_segment() {
    let arena = arenaSegment(1500, SegmentArenaConfig::default());
    arena.allocate(256).unwrap();
    let err = arena.allocate(256).unwrap_err();
    assert_eq!(
        err, SegmentArenaError::Exhausted { requested : 511, available : 1500 - 511 - 511
        }
    );
    assert_eq!(arena.stats().live_segments, 1);
}
