use crate::a::device_handle::DeviceHandle;
use crate::a::device_handle::DeviceHandle::Gpu;

pub(crate) fn gpuPolicy() -> DeviceHandle {
    Gpu(0)
}
