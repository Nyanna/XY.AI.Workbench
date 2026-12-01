use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::b::region_handle::RegionHandle;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::allocators::allocators;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn begin_replace_checks_swap_need() {
    let (a, _) = allocators(2000);
    let arena = SegmentArena::new(Arc::clone(&a), SegmentArenaConfig::default())
        .unwrap();
    let s = arena.allocate(256).unwrap();
    let _foreign = a.allocate(1000).unwrap();
    let err = arena.begin_replace(&s).unwrap_err();
    assert_eq!(
        err, SegmentArenaError::Exhausted { requested : 511, available : 2000 - 1511 }
    );
    assert_eq!(arena.replacement(), None);
}
