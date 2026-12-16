use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::config_fixture::configFixture;
use std::option::Option;
use std::vec::Vec;

pub(crate) fn manager_cfg(devices: Option<Vec<u32>>) -> GpuDeviceManagerConfig {
    GpuDeviceManagerConfig {
        devices,
        gpu: configFixture(),
    }
}
