use crate::a::device_handle::DeviceHandle;

pub(crate) fn gpuPolicy() -> DeviceHandle {
    DeviceHandle::Gpu(0)
}
