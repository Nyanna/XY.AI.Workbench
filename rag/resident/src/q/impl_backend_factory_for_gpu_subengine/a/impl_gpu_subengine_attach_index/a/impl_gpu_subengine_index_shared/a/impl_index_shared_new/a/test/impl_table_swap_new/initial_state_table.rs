#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::a::root_sentinel::ROOT_SENTINEL;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;

#[test]
fn initial_stateTable() {
    let f = fixtureTable(1 << 16);
    assert_eq!(f.swap.root_value(), ROOT_SENTINEL);
    assert_eq!(f.swap.published_epoch(), 0);
    assert!(f.swap.current_table().is_none());
    assert_eq!(f.swap.retired_count(), 0);
    let next = f.swap.next_table();
    assert_eq!(next.epoch(), 1);
    assert!(next.is_empty());
    assert_eq!(f.swap.published_epoch(), 0);
}
