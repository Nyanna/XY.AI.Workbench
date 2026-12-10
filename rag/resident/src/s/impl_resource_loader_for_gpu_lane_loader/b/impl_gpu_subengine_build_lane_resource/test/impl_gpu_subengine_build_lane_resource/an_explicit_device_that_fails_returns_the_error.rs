use crate::a::detect_error::DetectError;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::build_device::buildDevice;
use crate::a::lock::lock;
use std::option::Option::Some;

#[test]
fn an_explicit_device_that_fails_returns_the_error() {
    let backend = MockBackendFixture::new(&[0, 1]);
    lock(&backend.fail_retain).insert(1);
    let err = buildDevice(&backend, Some(vec![0, 1])).err().unwrap();
    assert!(matches!(err, GpuError::Backend(_)), "{err:?}");
    let backend = MockBackendFixture::new(&[0, 1]);
    lock(&backend.no_context).insert(1);
    let err = buildDevice(&backend, Some(vec![1])).err().unwrap();
    assert!(
        matches!(err, GpuError::Capability(DetectError::NoDeviceContext)), "{err:?}"
    );
}
