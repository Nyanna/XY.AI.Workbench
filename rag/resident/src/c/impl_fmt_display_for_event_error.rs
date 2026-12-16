use crate::a::device_handle::DeviceHandle;
use crate::b::event_error::EventError;
use std::fmt;

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "event error on {}: {}", self.device, self.cause)
    }
}
