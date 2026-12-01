use crate::b::allocator_error::AllocatorError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::a::root_sentinel::ROOT_SENTINEL;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;

#[test]
fn allocation_failure_keeps_state() {
    let f = fixtureTable(16);
    let mut table = f.swap.next_table();
    table.add(segTable(0));
    let err = f.swap.publish(table).unwrap_err();
    assert!(
        matches!(err, TableSwapError::Allocation(AllocatorError::OutOfMemory { .. }))
    );
    assert_eq!(f.swap.published_epoch(), 0);
    assert_eq!(f.swap.root_value(), ROOT_SENTINEL);
    assert_eq!(f.swap.retired_count(), 0);
    assert!(f.sink.regions().is_empty());
}
