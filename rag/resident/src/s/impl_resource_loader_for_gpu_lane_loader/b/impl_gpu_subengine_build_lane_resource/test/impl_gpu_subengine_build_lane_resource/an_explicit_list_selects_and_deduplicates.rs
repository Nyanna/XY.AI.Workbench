use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::build_device::buildDevice;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::ordinals::ordinals;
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
