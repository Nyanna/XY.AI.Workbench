use crate::f::allocator::Allocator;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::a::write_span::WriteSpan;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::arena_index::arenaIndex;
use std::result::Result::Err;

#[test]
fn failed_reserve_keeps_cursor() {
    let a = arenaIndex(8192);
    let mut b = IndexBuild::begin(&a, 512).unwrap();
    b.reserve(10, 1).unwrap();
    let w = b.written();
    let rem = b.remaining();
    assert_eq!(
        b.reserve(1, 3),
        Err(IndexBuildError::Arena(SegmentArenaError::InvalidAlignment))
    );
    assert_eq!(
        b.reserve(1, 0),
        Err(IndexBuildError::Arena(SegmentArenaError::InvalidAlignment))
    );
    assert_eq!(
        b.reserve(rem + 1, 1),
        Err(IndexBuildError::Arena(SegmentArenaError::Exhausted {
            requested: rem + 1,
            available: rem
        }))
    );
    assert!(b.reserve(u64::MAX, 1).is_err());
    assert_eq!(b.written(), w);
    assert_eq!(b.remaining(), rem);
}
