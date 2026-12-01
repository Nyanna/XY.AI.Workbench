#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::flag_sink::FlagSink;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::h::table_publisher::TablePublisher;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publisher::publisher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_consistency::segConsistency;

#[test]
fn apply_publishes_copy_on_write() {
    let (p, swap, _) = publisher();
    assert_eq!(p.apply(| t | t.add(segConsistency(0))).unwrap(), 1);
    let first = swap.current_table().unwrap();
    assert_eq!(p.apply(| t | t.add(segConsistency(64))).unwrap(), 2);
    assert_eq!(swap.published_epoch(), 2);
    assert_eq!(first.len(), 1);
    assert_eq!(swap.current_table().unwrap().len(), 2);
}
