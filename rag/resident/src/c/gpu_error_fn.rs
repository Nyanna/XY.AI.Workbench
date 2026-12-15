use crate::a::device_handle::DeviceHandle;
use crate::b::event_error::EventError;
use std::string::String;
use crate::a::device_handle::DeviceHandle::GpuHandle;

pub(crate) fn gpu_error(device: u32, cause: String) -> EventError {
    EventError {
        device: GpuHandle(device),
        cause,
    }
}
