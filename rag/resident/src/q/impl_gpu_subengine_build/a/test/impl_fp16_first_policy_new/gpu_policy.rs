use crate::a::device_handle::DeviceHandle;

pub(crate) fn gpuPolicy() -> DeviceHandle {
    GpuHandle(0)
}
