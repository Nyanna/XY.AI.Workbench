use crate::a::device_handle::DeviceHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;

pub(crate) fn gpuPolicy() -> DeviceHandle {
    GpuHandle(0)
}
