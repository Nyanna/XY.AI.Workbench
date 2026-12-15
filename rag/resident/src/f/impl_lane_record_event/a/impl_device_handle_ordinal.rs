use crate::a::device_handle::DeviceHandle;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;

impl DeviceHandle {
    pub(crate) fn ordinal(&self) -> Option<u32> {
        match self {
            CpuHandle => None,
            GpuHandle(n) => Some(*n),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_device_handle_ordinal.rs"]
mod tests;
