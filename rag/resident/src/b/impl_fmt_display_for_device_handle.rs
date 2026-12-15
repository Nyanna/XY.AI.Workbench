use crate::a::device_handle::DeviceHandle;
use std::fmt;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for DeviceHandle {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            CpuHandle => write!(f, "cpu"),
            GpuHandle(n) => write!(f, "gpu:{n}"),
        }
    }
}
