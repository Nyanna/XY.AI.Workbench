#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fake_sink::FakeSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table::FixtureTable;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::fixture_table_fn::fixtureTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::ops::Index;
use std::result::Result::Ok;

#[test]
fn epoch_rises_by_one_and_previous_region_is_retired() {
    let f = fixtureTable(1 << 16);
    for expected in 1..=4u64 {
        let mut table = f.swap.next_table();
        table.add(segTable(expected));
        assert_eq!(f.swap.publish(table), Ok(expected));
        assert_eq!(f.swap.published_epoch(), expected);
        assert_eq!(f.swap.retired_count(), (expected - 1) as usize);
    }
    let regions = f.sink.regions();
    assert_eq!(f.swap.root_value(), regions[3].offset());
    assert_eq!(f.swap.current_table().unwrap().len(), 4);
}
