use crate::a::epoch::Epoch;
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
use std::ops::Deref;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

#[test]
fn mappings_run_only_in_gap_in_epoch_order() {
    let (p, _, _) = publisher();
    let log: Arc<Mutex<Vec<Epoch>>> = Arc::default();
    for i in 0..3u64 {
        let log = Arc::clone(&log);
        p.apply_with_mapping(
            |t| t.add(segConsistency(i * 64)),
            Box::new(move |e| log.lock().unwrap().push(e)),
            )
            .unwrap();
    }
    assert!(log.lock().unwrap().is_empty());
    assert_eq!(p.pending_mappings(), 3);
    let r = p.run_gap();
    assert_eq!(r.mappings_applied, 3);
    assert_eq!(* log.lock().unwrap(), vec![1, 2, 3]);
    assert_eq!(p.pending_mappings(), 0);
    assert_eq!(p.run_gap(), GapReportConsistency::default());
}
