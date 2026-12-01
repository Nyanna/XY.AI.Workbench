use crate::f::allocator::Allocator;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use crate::a::root_sentinel::ROOT_SENTINEL;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
use std::result::Result::Err;

#[test]
fn wrong_epochs_are_rejected_without_side_effects() {
    let f = fixtureTable(1 << 16);
    let available = f.alloc.available();
    f.journal.take();
    for epoch in [0u64, 2, 99] {
        assert_eq!(
            f.swap.publish(SegmentTable::new(epoch)), Err(TableSwapError::StaleMapping {
            expected : 1, got : epoch })
        );
    }
    assert_eq!(f.alloc.available(), available);
    assert!(f.journal.take().is_empty());
    assert_eq!(f.swap.root_value(), ROOT_SENTINEL);
}
