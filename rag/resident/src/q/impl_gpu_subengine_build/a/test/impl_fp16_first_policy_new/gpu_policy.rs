use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::device_handle::DeviceHandle;

pub(crate) fn gpuPolicy() -> DeviceHandle {
    Gpu(0)
}
