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
use std::ops::Deref;
use std::ops::DerefMut;
use std::sync::Mutex;

#[test]
fn apply_retries_stale_mapping_up_to_three_times() {
    let (p, swap, _) = publisher();
    let calls = Mutex::new(0usize);
    let epoch = p
        .apply(|t| {
            let mut n = calls.lock().unwrap();
            *n += 1;
            if *n == 1 {
                swap.publish(swap.next_table()).unwrap();
            }
            t.add(segConsistency(0));
        })
        .unwrap();
    assert_eq!(* calls.lock().unwrap(), 2);
    assert_eq!(epoch, 2);
    let calls = Mutex::new(0usize);
    let err = p
        .apply(|_| {
            *calls.lock().unwrap() += 1;
            swap.publish(swap.next_table()).unwrap();
        })
        .unwrap_err();
    assert!(matches!(err, TableSwapError::StaleMapping { .. }));
    assert_eq!(* calls.lock().unwrap(), 3);
}
