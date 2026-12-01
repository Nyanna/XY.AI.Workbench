use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::build_device::buildDevice;
use std::option::Option::None;
use std::sync::atomic::Ordering;

#[test]
fn enumeration_errors_are_backend_errors() {
    let backend = MockBackendFixture::single();
    backend.fail_devices.store(true, Ordering::SeqCst);
    let err = buildDevice(&backend, None).err().unwrap();
    assert!(matches!(err, GpuError::Backend(_)), "{err:?}");
}
