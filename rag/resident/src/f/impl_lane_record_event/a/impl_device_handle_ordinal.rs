use crate::a::device_handle::DeviceHandle;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl DeviceHandle {
    pub(crate) fn ordinal(&self) -> Option<u32> {
        match self {
            DeviceHandle::Cpu => None,
            DeviceHandle::Gpu(n) => Some(*n),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_device_handle_ordinal.rs"]
mod tests;
