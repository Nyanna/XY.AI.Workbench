use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::p::gpu_subengine::GpuSubengine;
use std::clone::Clone;
use std::sync::Arc;
use std::vec::Vec;

impl GpuDeviceManager {
    /// Ordered by ordinal.
    pub(crate) fn subengines(&self) -> Vec<Arc<GpuSubengine>> {
        self.engines.clone()
    }
}
