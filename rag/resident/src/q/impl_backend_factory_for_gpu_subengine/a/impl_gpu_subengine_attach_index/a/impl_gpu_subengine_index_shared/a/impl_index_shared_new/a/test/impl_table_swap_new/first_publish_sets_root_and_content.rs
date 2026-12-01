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
use std::clone::Clone;
use std::ops::Deref;
use std::ops::Index;
use std::result::Result::Ok;

#[test]
fn first_publish_sets_root_and_content() {
    let f = fixtureTable(1 << 16);
    let mut table = f.swap.next_table();
    table.add(segTable(0));
    table.add(segTable(64));
    assert_eq!(f.swap.publish(table.clone()), Ok(1));
    let region = f.sink.regions()[0];
    assert_eq!(f.swap.root_value(), region.offset());
    assert_eq!(f.swap.published_epoch(), 1);
    assert_eq!(region.len(), table.encoded_len() as u64);
    let stored = f.sink.bytes_at(region.offset()).unwrap();
    assert_eq!(SegmentTable::decode(& stored).unwrap(), table);
    assert_eq!(* f.swap.current_table().unwrap(), table);
    assert_eq!(f.swap.retired_count(), 0);
}
