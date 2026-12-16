use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::build_device::buildDevice;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::ordinals::ordinals;
use std::option::Option::Some;

#[test]
fn an_explicit_list_selects_and_deduplicates() {
    let backend = MockBackendFixture::new(&[0, 1, 2]);
    let manager = buildDevice(&backend, Some(vec![2, 0, 2])).unwrap();
    assert_eq!(ordinals(& manager), vec![0, 2]);
    assert_eq!(backend.retain_count(0), 1);
    assert_eq!(backend.retain_count(1), 0);
    assert_eq!(backend.retain_count(2), 1);
}
