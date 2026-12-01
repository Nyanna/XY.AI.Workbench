use crate::f::allocator::Allocator;
use crate::a::arena_budget::ArenaBudget;
use crate::e::readers::Readers;
use crate::b::region_handle::RegionHandle;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::allocators::allocators;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish_initial::publish_initial;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::swap_for::swap_for;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn replacement_by_copy_and_reclaim() {
    let (a, t) = allocators(8192);
    let arena = SegmentArena::new(a, SegmentArenaConfig::default()).unwrap();
    let swap = swap_for(t);
    let old = arena.allocate(256).unwrap();
    publish_initial(&swap, &[&old]);
    assert_eq!(arena.finish_replace(& swap), Err(SegmentArenaError::NoReplacement));
    assert_eq!(arena.discard_replacement(), Err(SegmentArenaError::NoReplacement));
    let new = arena.begin_replace(&old).unwrap();
    assert_eq!(new.len, old.len);
    assert_ne!(new.region, old.region);
    assert_eq!(arena.replacement(), Some(ReplacementInfo { old, new }));
    assert_eq!(
        arena.begin_replace(& old), Err(SegmentArenaError::ReplacementInProgress)
    );
    assert_eq!(arena.stats().live_segments, 2);
    let epoch = arena.finish_replace(&swap).unwrap();
    assert_eq!(epoch, 2);
    assert_eq!(arena.replacement(), None);
    let st = arena.stats();
    assert_eq!((st.live_segments, st.deferred_segments, st.deferred_bytes), (1, 1, 511));
    assert_eq!(arena.budget().deferred, 511);
    assert_eq!(arena.reclaim(epoch - 1), 0);
    assert_eq!(arena.reclaim(epoch), 1);
    assert_eq!(arena.reclaim(epoch), 0);
    assert_eq!(arena.stats().deferred_segments, 0);
    assert_eq!(arena.release(& old, Readers::None), Err(SegmentArenaError::StaleRegion));
}
