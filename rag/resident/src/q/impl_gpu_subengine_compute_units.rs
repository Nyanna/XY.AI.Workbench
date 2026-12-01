use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::p::gpu_subengine::GpuSubengine;

impl GpuSubengine {
    pub(crate) fn compute_units(&self) -> u32 {
        self.info.multiprocessors
    }
}
