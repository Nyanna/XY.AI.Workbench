use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_budget::ArenaBudget;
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
fn stats_and_budget_ignore_regions_freed_at_the_allocator() {
    let (seg_alloc, _) = allocators(8192);
    let arena = SegmentArena::new(Arc::clone(&seg_alloc), SegmentArenaConfig::default())
        .unwrap();
    let a = arena.allocate(3072).unwrap();
    let b = arena.allocate(256).unwrap();
    assert_eq!(arena.budget().headroom, a.region.len());
    seg_alloc.free(&a.region).unwrap();
    let st = arena.stats();
    assert_eq!(st.live_segments, 1);
    assert_eq!(st.largest_segment, b.region.len());
    assert_eq!(st.live_bytes, b.region.len());
    let bud = arena.budget();
    assert_eq!(bud.live, b.region.len());
    assert_eq!(bud.headroom, b.region.len());
    assert_eq!(arena.stats(), st);
}
