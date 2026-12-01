use crate::f::allocator::Allocator;
use crate::a::arena_budget::ArenaBudget;
use crate::e::readers::Readers;
use crate::a::replacement_budget::ReplacementBudget;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::default::Default;
use std::string::ToString;

#[test]
fn budget_and_stats_follow_bookkeeping() {
    let arena = arenaSegment(8192, SegmentArenaConfig::default());
    assert_eq!(arena.stats().largest_segment, 0);
    let a = arena.allocate(256).unwrap();
    let b = arena.allocate(512).unwrap();
    let st = arena.stats();
    assert_eq!(st.live_segments, 2);
    assert_eq!(st.live_bytes, 511 + 767);
    assert_eq!(st.largest_segment, 767);
    let bud = arena.budget();
    assert_eq!(bud.live, st.live_bytes);
    assert_eq!(bud.headroom, 767);
    assert_eq!(bud.available, 8192 - 1278 - 767);
    assert!(bud.to_string().contains('%'));
    assert_eq!(arena.replacement_budget().live_bytes, 1278);
    assert_eq!(arena.replacement_budget().headroom(), 767);
    arena.release(&b, Readers::None).unwrap();
    assert_eq!(arena.stats().largest_segment, 511);
    arena.release(&a, Readers::None).unwrap();
    assert_eq!(arena.stats().largest_segment, 0);
}
