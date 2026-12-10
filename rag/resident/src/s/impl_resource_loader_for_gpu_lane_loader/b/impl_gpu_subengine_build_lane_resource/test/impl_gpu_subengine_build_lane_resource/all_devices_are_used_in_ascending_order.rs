use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::build_device::buildDevice;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::ordinals::ordinals;
use std::iter::Iterator;
use std::option::Option::None;
use std::vec::Vec;

#[test]
fn all_devices_are_used_in_ascending_order() {
    let backend = MockBackendFixture::new(&[2, 0, 1]);
    let manager = buildDevice(&backend, None).unwrap();
    assert_eq!(ordinals(& manager), vec![0, 1, 2]);
    let engines: Vec<u32> = manager
        .subengines()
        .iter()
        .map(|e| e.info().ordinal)
        .collect();
    assert_eq!(engines, vec![0, 1, 2]);
    assert_eq!(manager.subengine(1).unwrap().name(), "gpu:1");
    assert!(manager.subengine(7).is_none());
}
