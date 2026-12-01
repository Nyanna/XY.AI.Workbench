use crate::f::allocator::Allocator;
use crate::e::readers::Readers;
use crate::a::replacement_budget::ReplacementBudget;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::default::Default;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn discard_replacement_frees_copy() {
    let arena = arenaSegment(8192, SegmentArenaConfig::default());
    let old = arena.allocate(256).unwrap();
    let before = arena.replacement_budget().live_bytes;
    let new = arena.begin_replace(&old).unwrap();
    assert_eq!(arena.replacement_budget().live_bytes, before + 511);
    arena.discard_replacement().unwrap();
    assert_eq!(arena.replacement(), None);
    assert_eq!(arena.replacement_budget().live_bytes, before);
    assert_eq!(arena.release(& new, Readers::None), Err(SegmentArenaError::StaleRegion));
    assert!(arena.release(& old, Readers::None).is_ok());
}
