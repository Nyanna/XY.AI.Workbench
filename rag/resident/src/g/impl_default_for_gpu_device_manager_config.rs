use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use std::default::Default;
use std::option::Option::None;

impl Default for GpuDeviceManagerConfig {
    fn default() -> Self {
        GpuDeviceManagerConfig {
            devices: None,
            gpu: GpuConfig::default(),
        }
    }
}
