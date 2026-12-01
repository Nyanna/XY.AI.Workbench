use crate::f::access_sink::AccessSink;
use crate::d::event::Event;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::vec_backend::VecBackend;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::access_sink_fn::access_sink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::backend_table::backendTable;
use crate::a::lock::lock;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::boxed::Box;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

#[test]
fn access_sink_without_event_only_runs_flush() {
    let store = backendTable(16);
    let flushed = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&flushed);
    let sink = access_sink(
        &store,
        Box::new(move || {
            flag.store(true, Ordering::SeqCst);
            Ok(None)
        }),
    );
    sink.write_visible(&segTable(0), &[7; 4]).unwrap();
    assert!(flushed.load(Ordering::SeqCst));
    assert_eq!(& lock(& store.data) [..4], & [7; 4]);
}
