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
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Mutex;

#[test]
fn mapping_sees_published_table() {
    let (p, swap, _) = publisher();
    let seen = Arc::new(Mutex::new(None));
    let (s2, sw2) = (Arc::clone(&seen), Arc::clone(&swap));
    p.apply_with_mapping(
        |t| t.add(segConsistency(0)),
        Box::new(move |e| *s2.lock().unwrap() = Some((e, sw2.published_epoch()))),
        )
        .unwrap();
    p.run_gap();
    let (e, published) = seen.lock().unwrap().unwrap();
    assert!(published >= e);
}
