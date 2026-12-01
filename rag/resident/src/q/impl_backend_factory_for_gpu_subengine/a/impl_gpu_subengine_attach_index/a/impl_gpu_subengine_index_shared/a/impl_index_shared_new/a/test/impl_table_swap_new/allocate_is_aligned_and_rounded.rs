use crate::f::allocator::Allocator;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::arena_segment::arenaSegment;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn allocate_is_aligned_and_rounded() {
    let arena = arenaSegment(65536, SegmentArenaConfig::default());
    let s = arena.allocate(1).unwrap();
    assert_eq!(s.len, 256);
    assert_eq!(s.offset % 256, 0);
    assert!(s.offset >= s.region.offset());
    assert!(s.offset + s.len <= s.region.offset() + s.region.len());
    assert_eq!(s.region.len(), 256 + 255);
    assert_eq!(arena.allocate(0), Err(SegmentArenaError::ZeroLength));
}
