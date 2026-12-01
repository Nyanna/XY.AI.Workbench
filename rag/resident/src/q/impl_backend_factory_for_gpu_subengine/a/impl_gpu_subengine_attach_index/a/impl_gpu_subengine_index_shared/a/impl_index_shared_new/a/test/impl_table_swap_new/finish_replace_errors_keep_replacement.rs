use crate::f::allocator::Allocator;
use crate::d::replacement_info::ReplacementInfo;
use crate::c::segment::Segment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::allocators::allocators;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish_initial::publish_initial;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::swap_for::swap_for;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn finish_replace_errors_keep_replacement() {
    let (a, t) = allocators(8192);
    let arena = SegmentArena::new(a, SegmentArenaConfig::default()).unwrap();
    let swap = swap_for(t);
    let old = arena.allocate(256).unwrap();
    arena.begin_replace(&old).unwrap();
    assert_eq!(arena.finish_replace(& swap), Err(SegmentArenaError::OldNotInTable));
    assert!(arena.replacement().is_some());
    let _: SegmentTable = swap.next_table();
    publish_initial(&swap, &[&old]);
    arena.finish_replace(&swap).unwrap();
}
