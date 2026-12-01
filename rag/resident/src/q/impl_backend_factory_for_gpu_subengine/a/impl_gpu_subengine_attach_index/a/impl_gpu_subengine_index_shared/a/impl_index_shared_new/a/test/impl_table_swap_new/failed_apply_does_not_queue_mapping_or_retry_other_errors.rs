#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::flag_sink::FlagSink;
use crate::c::segment_table::SegmentTable;
use crate::h::table_publisher::TablePublisher;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publisher::publisher;
use std::boxed::Box;
use std::ops::Deref;
use std::ops::DerefMut;
use std::sync::Mutex;
use std::sync::atomic::Ordering;

#[test]
fn failed_apply_does_not_queue_mapping_or_retry_other_errors() {
    let (p, swap, sink) = publisher();
    sink.fail.store(true, Ordering::SeqCst);
    let calls = Mutex::new(0usize);
    let err = p
        .apply_with_mapping(
            |_| *calls.lock().unwrap() += 1,
            Box::new(|_| panic!("must not run")),
        )
        .unwrap_err();
    assert!(matches!(err, TableSwapError::Write(_)));
    assert_eq!(* calls.lock().unwrap(), 1);
    assert_eq!(p.pending_mappings(), 0);
    assert_eq!(swap.published_epoch(), 0);
}
