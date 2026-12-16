use std::sync::atomic::Ordering::SeqCst;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::build_device::buildDevice;
use std::option::Option::None;

#[test]
fn enumeration_errors_are_backend_errors() {
    let backend = MockBackendFixture::single();
    backend.fail_devices.store(true, SeqCst);
    let err = buildDevice(&backend, None).err().unwrap();
    assert!(matches!(err, GpuError::Backend(_)), "{err:?}");
}
