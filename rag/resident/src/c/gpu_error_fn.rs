use crate::b::event_error::EventError;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::string::String;

pub(crate) fn gpu_error(device: u32, cause: String) -> EventError {
    EventError {
        device: Gpu(device),
        cause,
    }
}
