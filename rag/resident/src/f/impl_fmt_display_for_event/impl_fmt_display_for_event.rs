use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use std::fmt;
use std::result::Result::Err;
use std::result::Result::Ok;

impl Display for Event {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let device = self.device();
        match self.is_complete() {
            Ok(true) => write!(f, "Event({device}, complete)"),
            Ok(false) => write!(f, "Event({device}, pending)"),
            Err(e) => write!(f, "Event({device}, failed: {})", e.cause),
        }
    }
}
