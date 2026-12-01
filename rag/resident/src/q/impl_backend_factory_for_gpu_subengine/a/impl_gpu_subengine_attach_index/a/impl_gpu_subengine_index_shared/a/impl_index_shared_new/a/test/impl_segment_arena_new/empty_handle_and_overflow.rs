use crate::f::allocator::Allocator;
use crate::d::built_index::BuiltIndex;
use crate::a::generation::Generation;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::arena_index::arenaIndex;
use std::result::Result::Err;

#[test]
fn empty_handle_and_overflow() {
    let a = arenaIndex(8192);
    let built = IndexBuild::begin(&a, 256).unwrap().finish();
    assert_eq!(built.written, 0);
    assert!(built.handle(Generation(1)).unwrap().is_empty());
    let mut bad = built;
    bad.segment.offset = u64::MAX;
    bad.written = 2;
    assert_eq!(
        bad.handle(Generation(1)),
        Err(IndexBuildError::Handle(RegionError::Overflow))
    );
}
