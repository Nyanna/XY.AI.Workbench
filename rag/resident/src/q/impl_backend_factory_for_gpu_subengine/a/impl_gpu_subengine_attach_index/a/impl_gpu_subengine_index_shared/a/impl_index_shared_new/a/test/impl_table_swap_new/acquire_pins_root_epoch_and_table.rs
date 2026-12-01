#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::a::reader_id::ReaderId;
use crate::c::segment_table::SegmentTable;
use crate::h::table_guard::TableGuard;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish_n::publish_n;
use std::result::Result::Ok;

#[test]
fn acquire_pins_root_epoch_and_table() {
    let f = fixtureTable(1 << 16);
    let id = f.swap.register_reader();
    publish_n(&f, 3);
    assert_eq!(f.swap.reader_epoch(id), Ok(0));
    let guard = f.swap.acquire(id).unwrap();
    assert_eq!(guard.epoch(), 3);
    assert_eq!(guard.root(), f.swap.root_value());
    assert_eq!(guard.table().len(), 3);
    assert_eq!(f.swap.reader_epoch(id), Ok(3));
    assert_eq!(f.swap.min_reader_epoch(), 3);
    publish_n(&f, 1);
    assert_eq!(guard.epoch(), 3);
    assert_eq!(guard.table().len(), 3);
    assert_eq!(f.swap.min_reader_epoch(), 3);
    assert_ne!(guard.root(), f.swap.root_value());
}
