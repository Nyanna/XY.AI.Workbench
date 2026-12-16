use crate::a::device_handle::DeviceHandle;
use crate::a::device_handle::DeviceHandle::Gpu;

pub(crate) fn device_rank(d: &DeviceHandle) -> (u8, u32) {
    match d {
        Gpu(n) => (1, *n),
        _ => (0, 0),
    }
}
