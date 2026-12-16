use crate::a::device_handle::DeviceHandle;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::device_handle::DeviceHandle::Gpu;

impl GpuSubengine {
    pub(crate) fn device(&self) -> DeviceHandle {
        Gpu(self.info.ordinal)
    }
}
