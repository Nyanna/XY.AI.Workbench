use crate::a::device_handle::DeviceHandle;
use std::fmt;

impl fmt::Display for DeviceHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceHandle::Cpu => write!(f, "cpu"),
            DeviceHandle::Gpu(n) => write!(f, "gpu:{n}"),
        }
    }
}
