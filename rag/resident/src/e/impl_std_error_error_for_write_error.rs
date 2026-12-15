use crate::b::event_error::EventError;
use crate::c::slot_error::SlotError;
use crate::d::write_error::WriteError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::d::write_error::WriteError::Event;
use crate::d::write_error::WriteError::Slot;
use std::error::Error;

impl Error for WriteError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Event(e) => Some(e),
            Slot(e) => Some(e),
            _ => None,
        }
    }
}
