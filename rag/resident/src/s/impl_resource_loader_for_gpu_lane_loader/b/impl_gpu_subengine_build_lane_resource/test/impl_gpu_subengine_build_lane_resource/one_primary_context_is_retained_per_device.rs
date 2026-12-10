use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::build_device::buildDevice;
use crate::a::lock::lock;
use std::option::Option::None;

#[test]
fn one_primary_context_is_retained_per_device() {
    let backend = MockBackendFixture::new(&[0, 1]);
    let manager = buildDevice(&backend, None).unwrap();
    assert_eq!(backend.retain_count(0), 1);
    assert_eq!(backend.retain_count(1), 1);
    let _engines = manager.subengines();
    assert_eq!(lock(& backend.retained).len(), 2);
}
