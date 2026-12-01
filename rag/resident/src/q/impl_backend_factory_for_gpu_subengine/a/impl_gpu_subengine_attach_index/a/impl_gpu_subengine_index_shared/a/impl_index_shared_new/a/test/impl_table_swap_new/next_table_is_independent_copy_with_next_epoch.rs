#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish_n::publish_n;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;

#[test]
fn next_table_is_independent_copy_with_next_epoch() {
    let f = fixtureTable(1 << 16);
    publish_n(&f, 2);
    let current = f.swap.current_table().unwrap();
    let mut next = f.swap.next_table();
    assert_eq!(next.epoch(), 3);
    assert_eq!(next.segments(), current.segments());
    next.add(segTable(4096));
    assert_eq!(current.len(), 2);
    assert_eq!(f.swap.current_table().unwrap().len(), 2);
    assert_eq!(f.swap.published_epoch(), 2);
}
