use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::build_device::buildDevice;
use crate::a::lock::lock;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn no_usable_device_is_an_error() {
    let backend = MockBackendFixture::new(&[]);
    assert!(matches!(buildDevice(& backend, None).err().unwrap(), GpuError::NoDevice));
    let backend = MockBackendFixture::new(&[0]);
    lock(&backend.fail_retain).insert(0);
    assert!(matches!(buildDevice(& backend, None).err().unwrap(), GpuError::NoDevice));
    let backend = MockBackendFixture::new(&[0]);
    assert!(matches!(buildDevice(& backend, Some(vec![])).err().unwrap(), GpuError::NoDevice));
}
