use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::p::gpu_subengine::GpuSubengine;
use std::sync::Arc;
use std::vec::Vec;

/// Manager of the GPU devices: retains one primary context per usable device and keeps it
/// for its own lifetime.
pub(crate) struct GpuDeviceManager {
    pub(crate) _backend: Arc<dyn GpuBackendBackend>,
    pub(crate) infos: Vec<GpuDeviceInfo>,
    pub(crate) engines: Vec<Arc<GpuSubengine>>,
}

#[cfg(test)]
#[path = "test/gpu_device_manager.rs"]
mod tests;
