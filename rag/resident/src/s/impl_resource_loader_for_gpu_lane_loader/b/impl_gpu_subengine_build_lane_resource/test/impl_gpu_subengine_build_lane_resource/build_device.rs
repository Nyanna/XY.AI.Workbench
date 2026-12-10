use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::manager_cfg::manager_cfg;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::shared::shared;
use std::clone::Clone;
use std::option::Option;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn buildDevice(
    backend: &Arc<MockBackendFixture>,
    devices: Option<Vec<u32>>,
) -> Result<GpuDeviceManager, GpuError> {
    GpuDeviceManager::new(
        Arc::clone(backend) as Arc<dyn GpuBackendBackend>,
        shared(),
        manager_cfg(devices),
    )
}
