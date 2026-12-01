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
use std::collections::HashMap;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::vec::Vec;

#[test]
fn parallel_apply_and_gap_apply_each_mapping_once() {
    let (p, swap, _) = publisher();
    let p = Arc::new(p);
    let counts: Arc<Mutex<HashMap<Epoch, usize>>> = Arc::default();
    let appliers: Vec<_> = (0..4)
        .map(|t| {
            let (p, counts) = (Arc::clone(&p), Arc::clone(&counts));
            thread::spawn(move || {
                for i in 0..25u64 {
                    let counts = Arc::clone(&counts);
                    p.apply_with_mapping(
                        |tb| tb.add(segConsistency((t * 25 + i) * 64)),
                        Box::new(move |e| {
                                *counts.lock().unwrap().entry(e).or_default() += 1;
                            }),
                        )
                        .unwrap();
                }
            })
        })
        .collect();
    let gappers: Vec<_> = (0..2)
        .map(|_| {
            let p = Arc::clone(&p);
            thread::spawn(move || {
                for _ in 0..50 {
                    p.run_gap();
                }
            })
        })
        .collect();
    for h in appliers.into_iter().chain(gappers) {
        h.join().unwrap();
    }
    p.run_gap();
    let counts = counts.lock().unwrap();
    assert_eq!(swap.published_epoch(), 100);
    assert_eq!(counts.len(), 100);
    assert!(counts.values().all(|& n | n == 1));
}
