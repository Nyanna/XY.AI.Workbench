use crate::f::allocator::Allocator;
use crate::h::index_build::IndexBuild;
use crate::e::index_build_error::IndexBuildError;
use crate::b::region_error::RegionError;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_segment_arena_new::tests::arena_index::arenaIndex;
use std::boxed::Box;
use std::convert::Into;
use std::error::Error;
use std::string::ToString;
use crate::b::region_error::RegionError::Overflow;
use crate::d::segment_arena_error::SegmentArenaError::ZeroLength;
use crate::e::index_build_error::IndexBuildError::Handle;

#[test]
fn builds_are_disjoint_and_error_displays() {
    let a = arenaIndex(8192);
    let b1 = IndexBuild::begin(&a, 512).unwrap();
    let b2 = IndexBuild::begin(&a, 512).unwrap();
    let (s1, s2) = (*b1.segment(), *b2.segment());
    assert!(s1.offset + s1.len <= s2.offset || s2.offset + s2.len <= s1.offset);
    let e: IndexBuildError = ZeroLength.into();
    assert!(!e.to_string().is_empty());
    let e: Box<dyn Error> = Box::new(Handle(Overflow));
    assert!(e.source().is_some());
}
