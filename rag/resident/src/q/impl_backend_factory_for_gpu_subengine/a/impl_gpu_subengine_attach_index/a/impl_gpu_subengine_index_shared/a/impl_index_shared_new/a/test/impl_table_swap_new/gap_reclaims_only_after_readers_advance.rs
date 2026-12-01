#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::flag_sink::FlagSink;
use crate::i::impl_table_publisher_run_gap::a::gap_report_consistency::GapReportConsistency;
use crate::a::reader_id::ReaderId;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::h::table_guard::TableGuard;
use crate::h::table_publisher::TablePublisher;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publisher::publisher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_consistency::segConsistency;
use std::mem::drop;

#[test]
fn gap_reclaims_only_after_readers_advance() {
    let (p, swap, _) = publisher();
    p.apply(|t| t.add(segConsistency(0))).unwrap();
    let reader: ReaderId = swap.register_reader();
    let guard = swap.acquire(reader).unwrap();
    p.apply(|t| t.add(segConsistency(64))).unwrap();
    assert_eq!(p.run_gap().reclaimed, 0);
    drop(guard);
    swap.report_epoch(reader, 2).unwrap();
    assert_eq!(p.run_gap().reclaimed, 1);
    assert_eq!(p.run_gap().reclaimed, 0);
}
