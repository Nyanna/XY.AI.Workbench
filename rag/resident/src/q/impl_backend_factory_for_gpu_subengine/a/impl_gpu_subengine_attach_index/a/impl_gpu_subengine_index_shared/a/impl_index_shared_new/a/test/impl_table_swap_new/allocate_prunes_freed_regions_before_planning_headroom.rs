use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::allocators::allocators;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;

#[test]
fn allocate_prunes_freed_regions_before_planning_headroom() {
    let (seg_alloc, _) = allocators(8192);
    let arena = SegmentArena::new(Arc::clone(&seg_alloc), SegmentArenaConfig::default())
        .unwrap();
    let a = arena.allocate(3072).unwrap();
    arena.allocate(256).unwrap();
    seg_alloc.free(&a.region).unwrap();
    seg_alloc.allocate(4000).unwrap();
    arena.allocate(256).unwrap();
    assert_eq!(arena.stats().live_segments, 2);
}
