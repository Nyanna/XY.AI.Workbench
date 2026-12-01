#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::flag_sink::FlagSink;
use crate::i::impl_table_publisher_run_gap::a::gap_report_consistency::GapReportConsistency;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::h::table_publisher::TablePublisher;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publisher::publisher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_consistency::segConsistency;
use std::boxed::Box;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;
use std::thread;

#[test]
fn mapping_panic_drops_queue_and_locks_recover() {
    let (p, _, _) = publisher();
    let p = Arc::new(p);
    p.apply_with_mapping(|t| t.add(segConsistency(0)), Box::new(|_| panic!("mapping"))).unwrap();
    p.apply_with_mapping(|t| t.add(segConsistency(64)), Box::new(|_| {})).unwrap();
    let p2 = Arc::clone(&p);
    assert!(thread::spawn(move || p2.run_gap()).join().is_err());
    assert_eq!(p.pending_mappings(), 0);
    assert_eq!(p.run_gap(), GapReportConsistency { mappings_applied : 0, reclaimed : 1 });
    assert_eq!(p.run_gap(), GapReportConsistency::default());
    assert!(p.apply(| t | t.add(segConsistency(128))).is_ok());
}
