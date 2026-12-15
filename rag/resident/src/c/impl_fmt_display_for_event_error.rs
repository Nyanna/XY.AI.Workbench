use crate::a::device_handle::DeviceHandle;
use crate::b::event_error::EventError;
use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for EventError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "event error on {}: {}", self.device, self.cause)
    }
}
