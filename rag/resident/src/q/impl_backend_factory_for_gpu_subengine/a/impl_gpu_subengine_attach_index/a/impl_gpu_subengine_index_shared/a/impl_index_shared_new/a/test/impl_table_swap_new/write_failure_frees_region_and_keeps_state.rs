use crate::f::allocator::Allocator;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::journal::Journal;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish_n::publish_n;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn write_failure_frees_region_and_keeps_state() {
    let f = fixtureTable(1 << 16);
    publish_n(&f, 1);
    let available = f.alloc.available();
    let root = f.swap.root_value();
    f.journal.take();
    f.sink.fail.store(true, Ordering::SeqCst);
    let mut table = f.swap.next_table();
    table.add(segTable(5));
    assert_eq!(f.swap.publish(table), Err(TableSwapError::Write("boom".to_string())));
    assert_eq!(f.alloc.available(), available);
    assert_eq!(f.swap.root_value(), root);
    assert_eq!(f.swap.published_epoch(), 1);
    assert_eq!(f.swap.retired_count(), 0);
    assert!(f.journal.take().is_empty());
    f.sink.fail.store(false, Ordering::SeqCst);
    let mut table = f.swap.next_table();
    table.add(segTable(5));
    assert_eq!(f.swap.publish(table), Ok(2));
}
