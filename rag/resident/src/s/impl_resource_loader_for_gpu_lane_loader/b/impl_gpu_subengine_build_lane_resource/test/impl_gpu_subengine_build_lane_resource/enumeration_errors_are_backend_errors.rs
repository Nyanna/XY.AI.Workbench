use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::build_device::buildDevice;
use std::option::Option::None;
use std::sync::atomic::Ordering;

#[test]
fn enumeration_errors_are_backend_errors() {
    let backend = MockBackendFixture::single();
    backend.fail_devices.store(true, Ordering::SeqCst);
    let err = buildDevice(&backend, None).err().unwrap();
    assert!(matches!(err, GpuError::Backend(_)), "{err:?}");
}
