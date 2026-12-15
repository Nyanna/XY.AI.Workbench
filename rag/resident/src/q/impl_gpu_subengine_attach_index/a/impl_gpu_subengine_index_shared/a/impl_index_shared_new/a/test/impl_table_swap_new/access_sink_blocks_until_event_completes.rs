use crate::f::access_sink::AccessSink;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::vec_backend::VecBackend;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::access_sink_fn::access_sink;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::backend_table::backendTable;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn access_sink_blocks_until_event_completes() {
    let store = backendTable(16);
    let (event, control) = Event::mock();
    let completed = Arc::new(AtomicBool::new(false));
    let completer = {
        let completed = Arc::clone(&completed);
        spawn(move || {
            sleep(Duration::from_millis(50));
            completed.store(true, SeqCst);
            control.complete();
        })
    };
    let sink = access_sink(&store, Box::new(move || Ok(Some(event.clone()))));
    sink.write_visible(&segTable(0), &[9; 8]).unwrap();
    assert!(completed.load(Ordering::SeqCst));
    completer.join().unwrap();
}
