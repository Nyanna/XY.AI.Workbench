use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::gpu_error::GpuError;
use std::default::Default;

#[test]
fn device_manager_config_defaults_to_all_devices() {
    let cfg = GpuDeviceManagerConfig::default();
    assert!(cfg.devices.is_none());
    assert!(cfg.gpu.validate().is_ok());
}
