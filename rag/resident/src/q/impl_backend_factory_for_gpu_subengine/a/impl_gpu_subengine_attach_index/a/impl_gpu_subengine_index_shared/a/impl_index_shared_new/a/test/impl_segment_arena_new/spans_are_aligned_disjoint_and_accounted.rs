use crate::f::allocator::Allocator;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::write_span::WriteSpan;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::arena_index::arenaIndex;

#[test]
fn spans_are_aligned_disjoint_and_accounted() {
    let a = arenaIndex(8192);
    let mut b = IndexBuild::begin(&a, 1000).unwrap();
    let seg = *b.segment();
    assert_eq!(b.remaining(), seg.len);
    let s1 = b.reserve(3, 1).unwrap();
    let s2 = b.reserve(16, 64).unwrap();
    let s3 = b.reserve(0, 32).unwrap();
    assert_eq!(s1.offset, seg.offset);
    assert_eq!(s2.offset % 64, 0);
    assert!(s1.end() <= s2.offset && s2.end() <= s3.offset);
    assert_eq!(s3.len, 0);
    assert!(s3.end() <= seg.offset + seg.len);
    assert_eq!(b.written() + b.remaining(), seg.len);
}
