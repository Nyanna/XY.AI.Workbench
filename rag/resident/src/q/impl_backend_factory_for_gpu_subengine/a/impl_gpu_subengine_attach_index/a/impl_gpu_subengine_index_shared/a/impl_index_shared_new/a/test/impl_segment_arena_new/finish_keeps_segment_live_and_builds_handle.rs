use crate::f::allocator::Allocator;
use crate::a::arena_kind::ArenaKind;
use crate::d::built_index::BuiltIndex;
use crate::a::generation::Generation;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::e::readers::Readers;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::a::write_span::WriteSpan;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::arena_index::arenaIndex;

#[test]
fn finish_keeps_segment_live_and_builds_handle() {
    let a = arenaIndex(8192);
    let mut b = IndexBuild::begin(&a, 512).unwrap();
    b.reserve(100, 8).unwrap();
    let built = b.finish();
    assert_eq!(built.written, 100);
    assert_eq!(a.stats().live_segments, 1);
    let h = built.handle(Generation(7)).unwrap();
    assert_eq!(h.arena(), ArenaKind::IndexSegments);
    assert_eq!(h.offset(), built.segment.offset);
    assert_eq!(h.len(), 100);
    assert_eq!(h.generation(), Generation(7));
    a.release(&built.segment, Readers::None).unwrap();
    assert_eq!(a.stats().live_segments, 0);
}
