use crate::a::device_handle::DeviceHandle;
use crate::b::event_error::EventError;
use std::string::String;

pub(crate) fn mock_error(cause: String) -> EventError {
    EventError {
        device: DeviceHandle::Cpu,
        cause,
    }
}
