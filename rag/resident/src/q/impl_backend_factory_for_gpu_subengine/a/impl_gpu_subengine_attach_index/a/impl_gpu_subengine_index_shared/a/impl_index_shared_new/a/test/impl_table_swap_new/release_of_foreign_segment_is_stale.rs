use crate::f::allocator::Allocator;
use crate::e::readers::Readers;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::allocators::allocators;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn release_of_foreign_segment_is_stale() {
    let arena = arenaSegment(8192, SegmentArenaConfig::default());
    let other = SegmentArena::new(allocators(8192).0, SegmentArenaConfig::default())
        .unwrap();
    let s = other.allocate(256).unwrap();
    assert_eq!(arena.release(& s, Readers::None), Err(SegmentArenaError::StaleRegion));
}
