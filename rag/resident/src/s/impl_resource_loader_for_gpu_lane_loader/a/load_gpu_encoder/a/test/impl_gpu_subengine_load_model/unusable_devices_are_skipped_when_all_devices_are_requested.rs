use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::build_device::buildDevice;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::ordinals::ordinals;
use std::option::Option::None;

#[test]
fn unusable_devices_are_skipped_when_all_devices_are_requested() {
    let backend = MockBackendFixture::new(&[0, 1, 2]);
    lock(&backend.fail_retain).insert(0);
    lock(&backend.no_context).insert(2);
    let manager = buildDevice(&backend, None).unwrap();
    assert_eq!(ordinals(& manager), vec![1]);
    assert_eq!(backend.retain_count(0), 1);
    assert_eq!(backend.retain_count(1), 1);
}
