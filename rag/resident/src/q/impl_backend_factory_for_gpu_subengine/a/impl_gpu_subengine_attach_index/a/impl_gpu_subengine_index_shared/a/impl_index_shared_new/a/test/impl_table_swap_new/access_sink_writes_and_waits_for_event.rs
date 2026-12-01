use crate::f::access_sink::AccessSink;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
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
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn access_sink_writes_and_waits_for_event() {
    let store = backendTable(64);
    let (event, control) = Event::mock();
    control.complete();
    let sink = access_sink(&store, Box::new(move || Ok(Some(event.clone()))));
    sink.write_visible(&segTable(0), &[1, 2, 3, 4]).unwrap();
    assert_eq!(& lock(& store.data) [..5], & [1, 2, 3, 4, 0]);
}
