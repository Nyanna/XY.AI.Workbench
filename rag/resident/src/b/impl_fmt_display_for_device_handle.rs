use crate::a::device_handle::DeviceHandle;
use std::fmt;
use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for DeviceHandle {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Cpu => write!(f, "cpu"),
            Gpu(n) => write!(f, "gpu:{n}"),
        }
    }
}
