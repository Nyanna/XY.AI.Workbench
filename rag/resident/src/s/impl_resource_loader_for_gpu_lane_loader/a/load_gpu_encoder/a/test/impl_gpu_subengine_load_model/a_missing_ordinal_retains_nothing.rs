use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::build_device::buildDevice;
use crate::a::lock::lock;
use std::option::Option::Some;

#[test]
fn a_missing_ordinal_retains_nothing() {
    let backend = MockBackendFixture::new(&[0, 1]);
    let err = buildDevice(&backend, Some(vec![0, 5])).err().unwrap();
    assert!(matches!(err, GpuError::InvalidConfig(_)), "{err:?}");
    assert!(lock(& backend.retained).is_empty());
}
