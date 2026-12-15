use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::a::priority::Priority;
use crate::b::stream_backend::StreamBackend;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;
use std::boxed::Box;
use std::sync::mpsc;
use std::time::Duration;
use crate::a::priority::Priority::High;
use std::sync::mpsc::channel;
use std::thread::current;

#[test]
fn the_stream_calls_back_when_its_work_is_done() {
    let (backend, _) = retained();
    let stream = backend.create_stream(0, High).unwrap();
    let (tx, rx) = channel();
    let registered = stream
        .notify_on_complete(
            Box::new(move || {
                let _ = tx.send(current().id());
            }),
        )
        .unwrap();
    assert!(registered);
    let ran_on = rx.recv_timeout(Duration::from_secs(10)).expect("callback did not run");
    assert_ne!(ran_on, std::thread::current().id());
}
