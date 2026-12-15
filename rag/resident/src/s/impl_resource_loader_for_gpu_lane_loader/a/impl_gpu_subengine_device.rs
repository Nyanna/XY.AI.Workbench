use crate::a::device_handle::DeviceHandle;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::device_handle::DeviceHandle::GpuHandle;

impl GpuSubengine {
    pub(crate) fn device(&self) -> DeviceHandle {
        GpuHandle(self.info.ordinal)
    }
}
