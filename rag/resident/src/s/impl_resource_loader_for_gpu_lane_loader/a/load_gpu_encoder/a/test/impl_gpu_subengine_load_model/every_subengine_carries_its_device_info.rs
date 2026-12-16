use crate::a::device_handle::DeviceHandle;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::build_device::buildDevice;
use std::iter::Iterator;
use std::option::Option::None;

#[test]
fn every_subengine_carries_its_device_info() {
    let backend = MockBackendFixture::new(&[0, 1]);
    let manager = buildDevice(&backend, None).unwrap();
    for (info, engine) in manager.devices().iter().zip(manager.subengines()) {
        assert_eq!(engine.info(), info);
        assert_eq!(engine.compute_units(), info.multiprocessors);
        assert_eq!(engine.device(), DeviceHandle::Gpu(info.ordinal));
    }
}
