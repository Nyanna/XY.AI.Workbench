use crate::e::gpu_config::GpuConfig;
use std::clone::Clone;
use std::option::Option;
use std::vec::Vec;

#[derive(Clone, Debug)]
pub(crate) struct GpuDeviceManagerConfig {
    /// `None`: all devices of the backend.
    pub(crate) devices: Option<Vec<u32>>,
    pub(crate) gpu: GpuConfig,
}
