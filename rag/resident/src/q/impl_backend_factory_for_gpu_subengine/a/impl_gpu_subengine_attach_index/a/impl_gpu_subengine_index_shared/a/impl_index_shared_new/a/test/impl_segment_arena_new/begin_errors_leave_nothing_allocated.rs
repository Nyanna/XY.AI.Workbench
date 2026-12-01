use crate::f::allocator::Allocator;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::arena_index::arenaIndex;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn begin_errors_leave_nothing_allocated() {
    let a = arenaIndex(8192);
    assert_eq!(
        IndexBuild::begin(&a, 0).err(),
        Some(IndexBuildError::Arena(SegmentArenaError::ZeroLength))
    );
    assert!(matches!(
        IndexBuild::begin(&a, u64::MAX),
        Err(IndexBuildError::Arena(SegmentArenaError::Exhausted { .. }))
    ));
    assert_eq!(a.stats().live_segments, 0);
}
