use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::p::gpu_subengine::GpuSubengine;
use std::iter::Iterator;
use std::option::Option;
use std::sync::Arc;

impl GpuDeviceManager {
    pub(crate) fn subengine(&self, ordinal: u32) -> Option<Arc<GpuSubengine>> {
        self.engines.iter().find(|e| e.info().ordinal == ordinal).cloned()
    }
}
