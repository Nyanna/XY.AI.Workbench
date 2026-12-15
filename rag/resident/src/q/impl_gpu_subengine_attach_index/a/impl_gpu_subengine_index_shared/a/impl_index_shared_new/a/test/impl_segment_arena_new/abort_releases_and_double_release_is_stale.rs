use crate::f::allocator::Allocator;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::e::readers::Readers;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::arena_index::arenaIndex;
use std::result::Result::Err;
use crate::e::readers::Readers::None;

#[test]
fn abort_releases_and_double_release_is_stale() {
    let a = arenaIndex(8192);
    let b = IndexBuild::begin(&a, 512).unwrap();
    let seg = *b.segment();
    b.abort(None).unwrap();
    assert_eq!(a.stats().live_segments, 0);
    assert_eq!(
        a.release(&seg, Readers::None),
        Err(SegmentArenaError::StaleRegion)
    );
}
